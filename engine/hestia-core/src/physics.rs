use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};

use rapier3d::math::{IVector, Matrix, Pose, Rotation, Vector};
use rapier3d::na::Matrix3;
use rapier3d::parry::bounding_volume::Aabb;
use rapier3d::parry::shape::Voxels;
use rapier3d::prelude::*;
use serde::Serialize;

use crate::einsturz;
use crate::fragment::{Mass, bounds, mass_from_cells};
use crate::haufen::{self, Exit, Haufen};
use crate::impact::{self, BodyFracture, BodySplit, Motion, PendingImpact, Target};
use crate::material::Stock;
use crate::retirement::{self, BodyRetirementStatus, Placement, Stats, Transfer};
use crate::sprengplatz;
use crate::stability::{StabilitySearch, StructureRegions};
use crate::structure::{
    AppliedChanges, CELL_METERS, Cell, Changes, Connectivity, ConnectivitySearch, Face, Status,
    Terrain, Voxel, WIDTH, neighbors,
};
use crate::work::WorkBudget;

mod state_hash;

const CELL_SIZE: f32 = CELL_METERS as f32;
const WORLD_ORIGIN: Cell = Cell([0; 3]);
const RETURN_AFTER_STEPS: u64 = 12;
const QUIET_CONTACT_STEPS: u32 = 8;
const QUIET_CONTACT_GRACE_STEPS: u64 = 30;
const QUIET_SLEEP_SECONDS: f32 = 0.125;
const MOVING_LINEAR_MPS: f32 = 0.05;
const MOVING_ANGULAR_RADPS: f32 = 0.1;
const MAX_COLLISION_SUBSTEPS: usize = 8;
const MAX_ATTACHED_WAIT_STEPS: u64 = 60;
const LARGE_FALLBACK_CELLS: usize = 64;
const LARGE_FALLBACK_WAIT_STEPS: u64 = 180;
const LARGE_STRUCTURE_CELLS: usize = 20_000;
const LARGE_COLLIDER_INSERT_UNITS: usize = 4;
const STEP_TARGET_MS: f64 = 1000.0 / 60.0;
const PHYSICS_RESERVE_DECAY_MS: f64 = 0.55;
const COLLIDER_BLOCK_UNITS: usize = 200;
const STAGED_COLLIDER_BLOCK_UNITS: usize = 650;
const MAX_RASTERIZED_BODY_CELLS: usize = 8_192;
const MAX_ESCAPED_DEBRIS_PER_STEP: usize = 4;
const DEFAULT_WORK_BUDGET_MS: f64 = 6.0;
const DEFAULT_PARTICLE_THRESHOLD: usize = 8;
const SPRENGPLATZ_BODY_LIMIT: usize = 150;
const MAX_PENDING_IMPACTS: usize = 96;
const FIRST_RELEASE_BODY_LIMIT: usize = 2;
const RELEASE_BODIES_PER_STEP: usize = 3;
const LOW_LOAD_RELEASE_BODIES_PER_STEP: usize = 5;
const RELEASE_STEP_LOAD_LIMIT: usize = 17_000;
const MAX_FORECAST_WAIT_STEPS: u64 = 12;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn now_ms() -> f64 {
    static CLOCK: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    CLOCK
        .get_or_init(std::time::Instant::now)
        .elapsed()
        .as_secs_f64()
        * 1000.0
}

#[cfg(target_arch = "wasm32")]
pub(crate) use crate::wasm::now_ms;

#[derive(serde::Serialize, Clone, Copy, Debug)]
pub enum TerrainKind {
    Sprengplatz,
    Haufen,
    Halle,
    Turm,
    Haus,
    Platte,
    Bauwerk(crate::BuildingScene),
}

#[derive(serde::Serialize)]
pub struct WorldConfig {
    pub terrain: TerrainKind,
    pub seed: u64,
    pub haufen_count: usize,
}

#[derive(serde::Serialize, Clone, Copy, Debug)]
pub enum Edit {
    SupportGroup {
        index: u32,
    },
    StructureBlast,
    HouseSideBlast,
    HouseWallHole,
    Impact {
        cell: [i32; 3],
        force_n: f32,
        energy_j_kg: f32,
    },
    Cut {
        cell: [i32; 3],
    },
    Grenade {
        cell: [i32; 3],
    },
    Sphere {
        center: [i32; 3],
        radius: u32,
        impulse: f32,
    },
}

#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StepReport {
    pub step: u64,
    pub total_ms: f64,
    pub generate_ms: f64,
    pub apply_ms: f64,
    pub connectivity_ms: f64,
    pub stability_ms: f64,
    pub stability_work_units: usize,
    pub connectivity_work_units: usize,
    pub formation_ms: f64,
    pub rapier_transfer_ms: f64,
    pub physics_ms: f64,
    pub physics_substeps: usize,
    pub active_bodies_before_physics: usize,
    pub contact_pairs: usize,
    pub awake_contact_pairs: usize,
    pub awake_contact_points: usize,
    pub max_terrain_penetration_m: f32,
    pub physics_reserve_ms: f64,
    pub removed_cells: usize,
    pub new_bodies: usize,
    pub moving_bodies: usize,
    pub released_bodies: usize,
    pub release_queue_length: usize,
    pub release_wait_max_steps: u64,
    pub release_wait_mean_steps: f64,
    pub oldest_queued_wait_steps: u64,
    pub overload_particle_fragments: usize,
    pub overload_particle_cells: usize,
    pub reused_awake_parent_slots: usize,
    pub connectivity_pending: usize,
    pub generation_pending: usize,
    pub fracture_plans_accepted: usize,
    pub fracture_plans_completed: usize,
    pub fracture_plans_pending: usize,
    pub edit_search_restarts: usize,
    pub stability_passes_completed: usize,
    pub direct_edits_ms: f64,
    pub damage_ms: f64,
    pub search_setup_ms: f64,
    pub queue_disconnected_ms: f64,
    pub invalidate_releases_ms: f64,
    pub physics_step_ms: f64,
    pub physics_sweep_ms: f64,
    pub impact_observation_ms: f64,
    pub penetration_check_ms: f64,
    pub active_bodies: usize,
    pub body_count: usize,
    pub particles: usize,
    pub returned_bodies: usize,
    pub return_transfer: Option<Transfer>,
    pub return_transfers: Vec<Transfer>,
    pub return_stats: Stats,
    pub release_ms: f64,
    pub release_collider_ms: f64,
    pub release_prepare_ms: f64,
    pub release_prepared_blocks: usize,
    pub release_predicted_physics_units: usize,
    pub release_deferred_steps: usize,
    pub return_ms: f64,
    pub return_collider_ms: f64,
    pub escaped_debris_bodies: usize,
    pub escaped_debris_cells: usize,
    pub spawned_haufen_bodies: usize,
    pub escaped_over_wall: usize,
    pub escaped_through_wall: usize,
    pub escaped_through_floor: usize,
    pub haufen_height_m: f32,
    pub initial_cells: usize,
    pub terrain_cells: usize,
    pub body_cells: usize,
    pub particle_cells: usize,
    pub direct_removed_cells_total: usize,
    pub unspawned_cells: usize,
    pub initial_mass_kg: f64,
    pub terrain_mass_kg: f64,
    pub body_mass_kg: f64,
    pub particle_mass_kg: f64,
    pub direct_removed_mass_kg: f64,
    pub unspawned_mass_kg: f64,
    pub impact_terrain_cells: usize,
    pub impact_body_cells: usize,
    pub impact_body_fragments: usize,
    pub impact_body_planning_ms: f64,
    pub impact_body_transfer_ms: f64,
    pub impact_pending: usize,
    pub work_units: usize,
    pub work_budget_units: usize,
    pub work_available_units: usize,
    pub fragment_cells_total: usize,
    pub fragment_particle_cells_total: usize,
    pub stability_released_cells: usize,
    pub quiet_awake_bodies: usize,
    pub max_quiet_pose_delta_mm_per_second: f32,
    pub max_pose_delta_mm_per_second: f32,
    pub rest_quiet_window_end_step: Option<u64>,
    pub rest_settled_step: Option<u64>,
    pub rest_stable_steps: u64,
    pub retirement_wake_waves: u64,
    pub rest_retained_large_bodies: usize,
    pub rest_retained_geometry_bodies: usize,
    pub changed_terrain_blocks: usize,
    pub unchanged_dirty_blocks_suppressed: usize,
}

pub struct BodyState {
    pub id: u32,
    pub position: [f32; 3],
    pub rotation: [f32; 4],
    pub sleeping: bool,
}

pub type BodyStates = Vec<BodyState>;

pub struct BlockChange {
    pub key: [i32; 3],
    pub bits: [u8; 512],
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct NewBody {
    pub id: u32,
    pub origin: [i32; 3],
    pub cells: Vec<[i32; 3]>,
}

#[derive(Default)]
pub struct WorldChanges {
    pub blocks: Vec<BlockChange>,
    pub material_blocks: crate::structure::MaterialBlocks,
    pub body_materials: Vec<u8>,
    pub new_bodies: Vec<NewBody>,
    pub removed_ids: Vec<u32>,
    pub particles: Vec<Particle>,
}

#[derive(serde::Serialize)]
pub struct Particle {
    pub position: [f32; 3],
    pub velocity: [f32; 3],
    pub cell_count: u32,
}

pub(crate) const MAX_SPHERE_RADIUS: u32 = 16;
const THREAD_RESIDENT_LIMIT: usize = if cfg!(all(feature = "threads", not(feature = "threads-stress-test"))) {
    256
} else {
    usize::MAX
};

#[derive(serde::Serialize, Clone, Copy)]
#[serde(rename_all = "camelCase")]
pub struct WorkLimits {
    pub work_budget_ms: f64,
    pub particle_threshold: usize,
    pub active_limit: usize,
}

impl WorkLimits {
    pub fn for_terrain(terrain: TerrainKind) -> Self {
        Self {
            work_budget_ms: DEFAULT_WORK_BUDGET_MS,
            particle_threshold: DEFAULT_PARTICLE_THRESHOLD,
            active_limit: match terrain {
                TerrainKind::Sprengplatz => SPRENGPLATZ_BODY_LIMIT,
                TerrainKind::Haufen => haufen::POPULATION,
                TerrainKind::Halle
                | TerrainKind::Turm
                | TerrainKind::Haus
                | TerrainKind::Platte
                | TerrainKind::Bauwerk(_) => 240,
            },
        }
    }
}

struct FragmentBody {
    id: u32,
    handle: RigidBodyHandle,
    origin: Cell,
    members: Vec<Voxel>,
    released_faces: BTreeSet<Face>,
    mass_kg: f64,
    sleeping_since: Option<u64>,
    return_attempts: u32,
    raster_rejected_at: Option<u64>,
    size: Vector,
    previous_pose: Pose,
    previous_center: Vector,
    center_drift_per_step: Vector,
    quiet_contact_steps: u32,
    last_active_contact: Option<u64>,
    contact_drift_mm_per_second: f32,
    escaped: bool,
}

impl FragmentBody {
    fn quiet_in_contact(&self, step: u64, linear: f32, angular: f32) -> bool {
        self.quiet_contact_steps >= QUIET_CONTACT_STEPS
            && self.last_active_contact == Some(step)
            && linear <= MOVING_LINEAR_MPS
            && angular <= MOVING_ANGULAR_RADPS
            && self.center_drift_per_step.length() * 60.0 <= MOVING_LINEAR_MPS
    }

    fn update_sleep_threshold(
        &mut self,
        physics: &mut PhysicsWorld,
        step: u64,
        center_rate: f32,
        envelope_rate: f32,
    ) {
        let rigid = &physics.bodies[self.handle];
        let linear = rigid.linvel().length();
        let angular = rigid.angvel().length();
        let settling = !rigid.is_sleeping() && linear <= 0.25 && angular <= 0.6;
        if settling
            && physics
                .contact_pairs_with(rigid.colliders()[0])
                .any(|pair| pair.has_any_active_contact())
        {
            self.last_active_contact = Some(step);
        }
        let supported = settling
            && self
                .last_active_contact
                .is_some_and(|contact| step - contact <= QUIET_CONTACT_GRACE_STEPS);
        if supported {
            if linear <= 0.075 && angular <= 0.20 {
                self.quiet_contact_steps = (self.quiet_contact_steps + 1).min(32);
            } else {
                self.quiet_contact_steps = self.quiet_contact_steps.saturating_sub(1);
            }
            // The solver tests motion across the whole hull. Follow its peak
            // correction only when the center also stays within the quiet range.
            // The measured pose rate remains independent of sleep eligibility.
            let correction_rate = if linear <= 0.025
                && angular <= 0.08
                && self.center_drift_per_step.length() * 60.0 <= 0.15
            {
                envelope_rate
            } else {
                center_rate
            };
            self.contact_drift_mm_per_second =
                (self.contact_drift_mm_per_second * 0.99).max(correction_rate);
        } else {
            self.quiet_contact_steps = self.quiet_contact_steps.saturating_sub(4);
        }
        if self.quiet_contact_steps == 0 {
            self.contact_drift_mm_per_second = 0.0;
        }
        // Rapier's island timer measures pose drift. In persistently quiet
        // voxel contacts, this includes the solver's overlap correction.
        let allowance = if self.quiet_contact_steps >= QUIET_CONTACT_STEPS {
            (self.contact_drift_mm_per_second * 0.0006).min(3.0)
        } else {
            0.0
        };
        let threshold = CELL_SIZE + allowance;
        if !rigid.is_sleeping() {
            let sleep_time = if self.quiet_in_contact(step, linear, angular) {
                QUIET_SLEEP_SECONDS
            } else {
                RigidBodyActivation::default_time_until_sleep()
            };
            let damping = if supported {
                (1.0 - (linear / 0.16).max(angular / 0.45)).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let linear_damping = 0.35 + 5.0 * damping;
            let angular_damping = debris_angular_damping(self.members.len()) + 8.0 * damping;
            let retune_sleep = rigid.activation().normalized_linear_threshold != threshold
                || rigid.activation().time_until_sleep != sleep_time;
            if retune_sleep
                || rigid.linear_damping() != linear_damping
                || rigid.angular_damping() != angular_damping
            {
                let rigid = &mut physics.bodies[self.handle];
                if retune_sleep {
                    let activation = rigid.activation_mut();
                    activation.normalized_linear_threshold = threshold;
                    activation.time_until_sleep = sleep_time;
                }
                rigid.set_linear_damping(linear_damping);
                rigid.set_angular_damping(angular_damping);
            }
        }
    }
}

#[derive(serde::Serialize, Default)]
struct DamageWork {
    plans: VecDeque<sprengplatz::FracturePlan>,
    #[serde(serialize_with = "crate::checksum::sorted_set")]
    affected_blocks: HashSet<Cell>,
    applied: AppliedChanges,
    seeds: Vec<Cell>,
    search: Option<ConnectivitySearch>,
    preliminary: Option<Connectivity>,
    stability: Option<StabilitySearch>,
    stability_complete: bool,
    #[serde(serialize_with = "crate::checksum::sorted_map")]
    waiting_since: HashMap<Cell, u64>,
    oldest_waiting_since: Option<u64>,
}

impl DamageWork {
    fn pending(&self) -> bool {
        !self.applied.removed.is_empty() || !self.applied.released_faces.is_empty() || !self.seeds.is_empty()
    }

    fn invalidate(&mut self, cells: &[Cell], blocks: &HashSet<Cell>) -> bool {
        if self
            .search
            .as_ref()
            .is_some_and(|search| search.touches_blocks(blocks))
            || self
                .stability
                .as_ref()
                .is_some_and(|search| cells.iter().any(|&cell| search.touches(cell)))
        {
            self.search = None;
            self.preliminary = None;
            self.stability = None;
            self.stability_complete = false;
            return true;
        }
        false
    }

    fn append(&mut self, mut other: Self) {
        self.plans.append(&mut other.plans);
        self.affected_blocks.extend(other.affected_blocks);
        self.applied.removed.append(&mut other.applied.removed);
        self.applied
            .released_faces
            .append(&mut other.applied.released_faces);
        self.seeds.append(&mut other.seeds);
        for (cell, since) in other.waiting_since {
            self.waiting_since
                .entry(cell)
                .and_modify(|old| *old = (*old).min(since))
                .or_insert(since);
        }
        self.oldest_waiting_since = self
            .oldest_waiting_since
            .into_iter()
            .chain(other.oldest_waiting_since)
            .min();
    }
}

struct SphereImpulse {
    center: Vector,
    reach: f32,
    speed: f32,
}

struct Release {
    members: Vec<Voxel>,
    body: Option<PreparedFragment>,
    velocity: Vector,
    waited_steps: u64,
    overload_particle: bool,
}

#[derive(serde::Serialize)]
struct QueuedFragment {
    members: Vec<Voxel>,
    detached_step: u64,
    distance_squared: i32,
}

struct ReleaseColliderPreview {
    revision: u64,
    removed: Vec<Cell>,
    shape: Option<SharedShape>,
}

struct ReleasePhysicsLoad {
    awake: usize,
    substeps: usize,
    contact_points: usize,
    admitted_faces: usize,
}

impl ReleasePhysicsLoad {
    fn with_new_body(&self, faces: usize) -> usize {
        // Browser traces separate the awake-set baseline from contact work.
        // The table leaves headroom for the high cost of a newly touching pair.
        const AWAKE_COST: [(usize, usize); 6] = [
            (0, 0),
            (32, 2_400),
            (64, 6_400),
            (96, 11_200),
            (128, 16_800),
            (160, 23_000),
        ];
        let awake = self.awake + 1;
        let per_step = AWAKE_COST
            .windows(2)
            .find_map(|pair| {
                let [(lo, lo_cost), (hi, hi_cost)] = [pair[0], pair[1]];
                (awake <= hi).then(|| lo_cost + (awake - lo) * (hi_cost - lo_cost) / (hi - lo))
            })
            .unwrap_or_else(|| 23_000 + (awake - 160) * 200);
        self.substeps * (per_step + 4 * self.contact_points + 5 * (self.admitted_faces + faces))
    }

    fn admit(&mut self, faces: usize) {
        self.awake += 1;
        self.admitted_faces += faces;
    }
}

impl ReleaseColliderPreview {
    fn matches(&self, revision: u64, removed: &[Cell]) -> bool {
        self.revision == revision && self.removed == removed
    }
}

#[derive(serde::Serialize, Default)]
struct ReleaseWait {
    fragments: u64,
    sum_steps: u64,
    max_steps: u64,
}

impl ReleaseWait {
    fn record(&mut self, waited_steps: u64) {
        self.fragments += 1;
        self.sum_steps += waited_steps;
        self.max_steps = self.max_steps.max(waited_steps);
    }
}

struct PreparedFragment {
    origin: Cell,
    size: Vector,
    mass: Mass,
    collider: ColliderBuilder,
    released_faces: BTreeSet<Face>,
}

struct PreparedImpact {
    split: BodySplit,
    colliders: Vec<Option<PreparedFragment>>,
    transfer_paid: usize,
}

impl PreparedImpact {
    fn new(split: BodySplit) -> Self {
        Self {
            split,
            colliders: Vec::new(),
            transfer_paid: 0,
        }
    }
}

struct LargeRelease {
    next_cell: usize,
    bounds: crate::fragment::BoxCells,
    shape: Voxels,
    blocks: BTreeSet<Cell>,
    removed_cells: HashSet<Cell>,
    released_faces: BTreeSet<Face>,
    terrain_shapes: Vec<(Cell, Option<SharedShape>)>,
}

impl LargeRelease {
    fn new(members: &[Voxel]) -> Self {
        Self {
            next_cell: 0,
            bounds: bounds(members),
            shape: Voxels::new(Vector::splat(CELL_SIZE), &[]),
            blocks: BTreeSet::new(),
            removed_cells: HashSet::new(),
            released_faces: BTreeSet::new(),
            terrain_shapes: Vec::new(),
        }
    }
}

#[derive(Clone, Copy)]
struct SleepingMember {
    id: u32,
    handle: RigidBodyHandle,
    pose: Pose,
}

struct RetirementBatch {
    members: Vec<SleepingMember>,
    nearby: Vec<SleepingMember>,
    bounds: Aabb,
    terrain_revision: u64,
    current: usize,
    raster: retirement::Rasterization,
    staged_cells: HashSet<Cell>,
    placements: Vec<(SleepingMember, Placement)>,
    rejected: Vec<SleepingMember>,
    changed_blocks: BTreeMap<Cell, Vec<Cell>>,
    prepared_shapes: Vec<(Cell, Option<SharedShape>)>,
    wakes: Option<Vec<RigidBodyHandle>>,
    retained_supports: Vec<SleepingMember>,
}

struct RetirementContacts {
    wakes: Vec<RigidBodyHandle>,
    supports_to_keep: HashSet<RigidBodyHandle>,
}

#[derive(serde::Serialize, Default)]
struct RestObservation {
    quiet_steps: u64,
    quiet_window_end: Option<u64>,
    settled_step: Option<u64>,
    stable_steps: u64,
    wake_waves: u64,
    previous_awake: usize,
}

impl RestObservation {
    fn observe(&mut self, report: &mut StepReport, pending: bool, preparing_return: bool) {
        if report.new_bodies > 0 || report.removed_cells > 0 || report.impact_terrain_cells > 0 {
            self.quiet_steps = 0;
            self.quiet_window_end = None;
        }
        if !pending && report.max_pose_delta_mm_per_second <= 10.0 {
            self.quiet_steps += 1;
            if self.quiet_steps == 30 {
                self.quiet_window_end.get_or_insert(report.step);
            }
        } else {
            self.quiet_steps = 0;
        }
        if self.previous_awake == 0 && report.active_bodies > 0 && report.returned_bodies > 0 {
            self.wake_waves += 1;
        }
        self.previous_awake = report.active_bodies;
        if self.quiet_window_end.is_some()
            && !pending
            && !preparing_return
            && report.active_bodies == 0
            && report.max_pose_delta_mm_per_second <= 1.0
            && report.returned_bodies == 0
            && report.changed_terrain_blocks == 0
        {
            self.settled_step.get_or_insert(report.step);
            self.stable_steps += 1;
        } else {
            self.settled_step = None;
            self.stable_steps = 0;
        }
        report.rest_quiet_window_end_step = self.quiet_window_end;
        report.rest_settled_step = self.settled_step;
        report.rest_stable_steps = self.stable_steps;
        report.retirement_wake_waves = self.wake_waves;
    }
}

impl PreparedFragment {
    fn new(cells: &[Voxel]) -> Self {
        let bounds = bounds(cells);
        let origin = bounds.min;
        let collider = ColliderBuilder::voxels(
            Vector::splat(CELL_SIZE),
            &cells
                .iter()
                .map(|voxel| grid_offset(voxel.cell, origin))
                .collect::<Vec<_>>(),
        );
        Self {
            origin,
            size: local_meters(bounds.max, origin),
            mass: mass_from_cells(cells, origin),
            collider: collider.density(0.0).friction(0.8),
            released_faces: BTreeSet::new(),
        }
    }

    fn child(cells: &[Voxel], parent_faces: &BTreeSet<Face>) -> Self {
        let mut child = Self::new(cells);
        if !parent_faces.is_empty() {
            for voxel in cells {
                let lower = voxel.cell;
                for &face in parent_faces.range(Face { lower, axis: 0 }..=Face { lower, axis: 2 }) {
                    if contains_member(cells, face.upper()) {
                        child.released_faces.insert(face);
                    }
                }
            }
        }
        child
    }
}

fn contains_member(members: &[Voxel], cell: Cell) -> bool {
    members
        .binary_search_by_key(&cell.order_zyx(), |v| v.cell.order_zyx())
        .is_ok()
}

fn collect_inner_faces(
    terrain: &Terrain,
    members: &[Voxel],
    lower: Cell,
    faces: &mut BTreeSet<Face>,
) {
    let mask = terrain.released_mask(lower);
    if mask != 0 {
        for axis in 0..3 {
            let face = Face { lower, axis };
            if mask & (1 << axis) != 0 && contains_member(members, face.upper()) {
                faces.insert(face);
            }
        }
    }
}

pub struct World {
    config: WorldConfig,
    terrain: Terrain,
    structure_regions: Option<StructureRegions>,
    physics: PhysicsWorld,
    terrain_colliders: HashMap<Cell, ColliderHandle>,
    bodies: Vec<FragmentBody>,
    step: u64,
    pending_edits: Vec<Edit>,
    dirty_blocks: BTreeSet<Cell>,
    published_block_bits: HashMap<Cell, [u8; 512]>,
    new_bodies: Vec<NewBody>,
    new_body_materials: Vec<u8>,
    particles: Vec<Particle>,
    particle_history: crate::checksum::Checksum,
    removed_ids: Vec<u32>,
    next_body_id: u32,
    damage: DamageWork,
    next_damage: DamageWork,
    release_queue: VecDeque<QueuedFragment>,
    release_payment: Option<(Cell, usize)>,
    large_release: Option<LargeRelease>,
    release_collider_previews: BTreeMap<Cell, ReleaseColliderPreview>,
    terrain_block_revisions: HashMap<Cell, u64>,
    queued_blocks: BTreeSet<Cell>,
    release_wait: ReleaseWait,
    return_stats: Stats,
    retirement_batch: Option<RetirementBatch>,
    rest: RestObservation,
    terrain_revision: u64,
    first_release_pending: bool,
    impulses: Vec<SphereImpulse>,
    structure_launch: Option<einsturz::Blast>,
    edit_centers: Vec<Cell>,
    limits: WorkLimits,
    haufen: Option<Haufen>,
    physics_reserve_ms: f64,
    previous_awake_contact_points: usize,
    previous_physics_substeps: usize,
    initial_stock: Stock,
    unspawned_stock: Stock,
    direct_removed: Stock,
    particle_stock: Stock,
    fragment_cells_total: usize,
    fragment_particle_cells_total: usize,
    impacts: VecDeque<PendingImpact>,
    structure_yields_to_body: bool,
    body_fracture: Option<BodyFracture>,
    prepared_body_impact: Option<PreparedImpact>,
}

impl World {
    pub fn has_support_group(&self, index: u32) -> bool {
        matches!(self.config.terrain, TerrainKind::Bauwerk(scene) if index < scene.group_count())
    }

    pub fn new(config: WorldConfig) -> Self {
        let haufen = matches!(config.terrain, TerrainKind::Haufen)
            .then(|| Haufen::new(config.seed, config.haufen_count));
        let terrain = match config.terrain {
            TerrainKind::Sprengplatz => sprengplatz::terrain(),
            TerrainKind::Haufen => haufen.as_ref().unwrap().basin.terrain(),
            TerrainKind::Halle => einsturz::hall(),
            TerrainKind::Turm => einsturz::tower(),
            TerrainKind::Haus => einsturz::house(),
            TerrainKind::Platte => einsturz::plate(),
            TerrainKind::Bauwerk(scene) => scene.terrain(),
        };
        Self::from_terrain(config, terrain, haufen)
            .expect("built-in scene must have stable initial geometry (scene, released faces, unsupported cells)")
    }

    pub fn lagoon(seed: u64, heights: &[u8]) -> Result<Self, &'static str> {
        Self::heightfield(seed, heights, crate::material::STONE)
    }

    pub fn terrain_material_at(&self, x: i32, y: i32, z: i32) -> u8 {
        self.terrain.material_at(Cell([x, y, z])).unwrap_or(0)
    }

    pub fn heightfield(seed: u64, heights: &[u8], base: u8) -> Result<Self, &'static str> {
        let terrain = Terrain::heightfield(heights, base)?;
        Self::from_landscape(seed, terrain, false).map_err(|_| "lagoon terrain has unstable initial geometry")
    }

    pub fn material_columns(seed: u64, offsets: &[u32], runs: &[u32], palette: &[u8]) -> Result<Self, String> {
        let mut terrain = Terrain::material_columns(offsets, runs, palette)?;
        terrain.track_material_changes();
        Self::from_landscape(seed, terrain, true).map_err(|(_, faces, unsupported)| {
            format!("material columns have unstable initial geometry: {faces} released faces, {unsupported} unsupported cells")
        })
    }

    fn from_landscape(seed: u64, terrain: Terrain, settle: bool) -> Result<Self, (TerrainKind, usize, usize)> {
        let config = WorldConfig {
            terrain: TerrainKind::Sprengplatz,
            seed,
            haufen_count: 0,
        };
        Self::initialize_terrain(config, terrain, None, settle)
    }

    fn from_terrain(
        config: WorldConfig,
        terrain: Terrain,
        haufen: Option<Haufen>,
    ) -> Result<Self, (TerrainKind, usize, usize)> {
        Self::initialize_terrain(config, terrain, haufen, false)
    }

    fn initialize_terrain(
        config: WorldConfig,
        mut terrain: Terrain,
        haufen: Option<Haufen>,
        settle: bool,
    ) -> Result<Self, (TerrainKind, usize, usize)> {
        let mut limits = WorkLimits::for_terrain(config.terrain);
        let structure_regions = matches!(config.terrain, TerrainKind::Haus)
            .then(|| StructureRegions::prepare(&terrain, config.seed));
        let mut validation = StabilitySearch::from_seeds(terrain.structure_cells(), config.seed);
        let initial = validation
            .advance(
                &terrain,
                &mut WorkBudget::new(usize::MAX),
                structure_regions.as_ref(),
            )
            .expect("initial stability check must finish");
        let mut damage = DamageWork::default();
        if !initial.faces.is_empty() || initial.unsupported_cells != 0 {
            if !settle {
                return Err((config.terrain, initial.faces.len(), initial.unsupported_cells));
            }
            // Import retains every occupied cell. The normal budgeted connectivity
            // and release jobs handle detached geometry on subsequent steps.
            if initial.unsupported_cells != 0 {
                damage.seeds = validation.checked_structure_cells();
            }
            damage.applied = terrain.apply(&Changes {
                removed: Vec::new(),
                released_faces: initial.faces,
            });
            damage.stability_complete = initial.remainder.is_empty();
            if !damage.stability_complete {
                damage.stability = Some(StabilitySearch::from_seeds(initial.remainder, config.seed));
            }
        }
        if let Some(haufen) = &haufen {
            limits.active_limit = haufen.stock.len().min(THREAD_RESIDENT_LIMIT);
        }
        let keys = terrain.block_keys();
        let mut unspawned_stock = Stock::default();
        if let Some(haufen) = &haufen {
            for cells in &haufen.stock {
                unspawned_stock.add(Stock::from_voxels(cells));
            }
        }
        let mut initial_stock = terrain.stock();
        initial_stock.add(unspawned_stock);
        let mut physics = PhysicsWorld::new();
        physics.integration_parameters.dt = 1.0 / 60.0;
        let mut terrain_colliders = HashMap::with_capacity(keys.len());
        for &key in &keys {
            let collider = ColliderBuilder::new(terrain_shape(&terrain, key).unwrap())
                .translation(local_meters(key.origin(), WORLD_ORIGIN))
                .friction(0.8);
            terrain_colliders.insert(key, physics.colliders.insert(collider));
        }
        for &key in &keys {
            for axis in 0..3 {
                let neighbor = key.offset(axis, 1);
                join_terrain_colliders(&mut physics, &terrain_colliders, key, neighbor);
            }
        }
        physics.step();
        Ok(Self {
            config,
            terrain,
            structure_regions,
            physics,
            terrain_colliders,
            bodies: Vec::new(),
            step: 0,
            pending_edits: Vec::new(),
            dirty_blocks: keys.into_iter().collect(),
            published_block_bits: HashMap::new(),
            new_bodies: Vec::new(),
            new_body_materials: Vec::new(),
            particles: Vec::new(),
            particle_history: Default::default(),
            removed_ids: Vec::new(),
            next_body_id: 1,
            damage,
            next_damage: DamageWork::default(),
            release_queue: VecDeque::new(),
            release_payment: None,
            large_release: None,
            release_collider_previews: BTreeMap::new(),
            terrain_block_revisions: HashMap::new(),
            queued_blocks: BTreeSet::new(),
            release_wait: ReleaseWait::default(),
            return_stats: Stats::default(),
            retirement_batch: None,
            rest: RestObservation::default(),
            terrain_revision: 0,
            first_release_pending: false,
            impulses: Vec::new(),
            structure_launch: None,
            edit_centers: Vec::new(),
            limits,
            haufen,
            physics_reserve_ms: 0.0,
            previous_awake_contact_points: 0,
            previous_physics_substeps: 1,
            initial_stock,
            unspawned_stock,
            direct_removed: Stock::default(),
            particle_stock: Stock::default(),
            fragment_cells_total: 0,
            fragment_particle_cells_total: 0,
            impacts: VecDeque::new(),
            structure_yields_to_body: false,
            body_fracture: None,
            prepared_body_impact: None,
        })
    }

    pub fn submit(&mut self, edit: Edit) {
        self.pending_edits.push(edit);
    }

    pub fn configure_work(&mut self, limits: WorkLimits) -> bool {
        if self.step != 0
            || !limits.work_budget_ms.is_finite()
            || !(0.25..=12.0).contains(&limits.work_budget_ms)
            || limits.particle_threshold != DEFAULT_PARTICLE_THRESHOLD
            || !(1..=haufen::MAX_POPULATION).contains(&limits.active_limit)
            || limits.active_limit > THREAD_RESIDENT_LIMIT
        {
            return false;
        }
        self.limits = limits;
        true
    }

    pub fn work_limits(&self) -> WorkLimits {
        self.limits
    }

    pub fn step(&mut self) -> StepReport {
        let start = now_ms();
        self.step += 1;
        let work_budget_units = (self.limits.work_budget_ms * 1_000.0).round() as usize;
        // Contact solving gets half the step allowance in dense debris.
        // Admission depends on the current state and never on measured time.
        let work_available_units = if self.haufen.is_none() && self.rest.previous_awake >= 80 {
            work_budget_units.div_ceil(2)
        } else {
            work_budget_units
        };
        let mut work = WorkBudget::new(work_available_units);
        let mut report = StepReport {
            step: self.step,
            physics_reserve_ms: self.physics_reserve_ms,
            work_budget_units,
            work_available_units,
            ..StepReport::default()
        };
        self.enqueue_terrain_impact();
        let started = now_ms();
        let had_direct_changes = self.apply_direct_edits(&mut report);
        report.direct_edits_ms = now_ms() - started;
        if self.haufen.is_none() {
            self.retire_escaped_debris(&mut report);
        }
        let structure = self.is_structure_scene();
        work.charge(report.removed_cells + report.impact_terrain_cells);
        let competing_damage = self.damage.pending()
            || self.next_damage.pending()
            || !self.release_queue.is_empty();
        if competing_damage && !self.bodies.is_empty() && self.haufen.is_none() {
            match self.step % 4 {
                0 => self.return_debris(&mut work, &mut report),
                2 => self.apply_body_impact(&mut work, &mut report),
                _ => {}
            }
        }
        let release_already_waiting = !self.release_queue.is_empty();
        let started = now_ms();
        self.advance_damage(&mut work, &mut report);
        report.damage_ms = now_ms() - started;
        let expires_now = self
            .release_queue
            .front()
            .is_some_and(|fragment| self.step - fragment.detached_step >= MAX_ATTACHED_WAIT_STEPS);
        if !self.release_queue.is_empty()
            && (!had_direct_changes || release_already_waiting)
            && (expires_now || work.remaining() > 0)
        {
            if !structure
                && !expires_now
                && self.haufen.is_none()
                && self.awake_bodies() >= self.limits.active_limit
            {
                self.return_debris(&mut work, &mut report);
            }
            if report.returned_bodies == 0 {
                self.release_fragments(&mut work, &mut report);
            }
        }
        if !had_direct_changes && work.remaining() > 0 {
            if let Some(haufen) = &self.haufen {
                if report.released_bodies == 0 {
                    for before in 0..haufen.spawn_per_step {
                        if !work.try_charge(400) {
                            break;
                        }
                        self.spawn_haufen_body(&mut report);
                        if report.released_bodies == before {
                            break;
                        }
                    }
                }
            } else if report.released_bodies == 0
                && !self.damage.pending()
                && self.release_queue.is_empty()
            {
                if structure {
                    if self.impacts.is_empty() {
                        self.return_debris(&mut work, &mut report);
                    } else if !self.impacts.is_empty() {
                        self.apply_body_impact(&mut work, &mut report);
                    }
                } else if report.returned_bodies == 0 {
                    self.return_debris(&mut work, &mut report);
                    if report.returned_bodies == 0 && work.remaining() > 0 {
                        self.apply_body_impact(&mut work, &mut report);
                    }
                }
            }
        }
        self.prepare_queued_release_colliders(&mut work, &mut report);
        report.active_bodies_before_physics = self.awake_bodies();
        let started = now_ms();
        self.step_physics(structure, &mut report);
        report.physics_step_ms = now_ms() - started;
        self.physics_reserve_ms = report
            .physics_ms
            .min(STEP_TARGET_MS)
            .max(self.physics_reserve_ms - PHYSICS_RESERVE_DECAY_MS);
        for body in &mut self.bodies {
            let rigid = &self.physics.bodies[body.handle];
            let pose = *rigid.position();
            let pose_delta = pose_delta_mm_per_second(body.previous_pose, pose, body.size);
            report.max_pose_delta_mm_per_second =
                report.max_pose_delta_mm_per_second.max(pose_delta);
            let sleeping = rigid.is_sleeping();
            let quiet = rigid.linvel().length() <= MOVING_LINEAR_MPS
                && rigid.angvel().length() <= MOVING_ANGULAR_RADPS;
            if sleeping {
                body.sleeping_since.get_or_insert(self.step);
                report.rest_retained_large_bodies +=
                    usize::from(body.members.len() > MAX_RASTERIZED_BODY_CELLS);
                report.rest_retained_geometry_bodies +=
                    usize::from(body.raster_rejected_at == Some(self.terrain_revision));
            } else {
                body.sleeping_since = None;
                body.raster_rejected_at = None;
                report.active_bodies += 1;
                if quiet {
                    report.quiet_awake_bodies += 1;
                } else {
                    report.moving_bodies += 1;
                }
            }
            if sleeping || quiet {
                report.max_quiet_pose_delta_mm_per_second =
                    report.max_quiet_pose_delta_mm_per_second.max(pose_delta);
            }
            if self.haufen.is_none() {
                let center = rigid.center_of_mass();
                let center_delta = center - body.previous_center;
                let center_rate = center_delta.length() * 60_000.0;
                body.center_drift_per_step = body.center_drift_per_step.lerp(center_delta, 0.125);
                body.previous_center = center;
                body.previous_pose = pose;
                body.update_sleep_threshold(&mut self.physics, self.step, center_rate, pose_delta);
            }
        }
        self.observe_haufen_exits(&mut report);
        self.report_contacts(&mut report);
        report.body_count = self.bodies.len();
        report.release_queue_length = self.release_queue.len();
        report.release_wait_max_steps = self.release_wait.max_steps;
        if self.release_wait.fragments > 0 {
            report.release_wait_mean_steps =
                self.release_wait.sum_steps as f64 / self.release_wait.fragments as f64;
        }
        report.oldest_queued_wait_steps = self
            .release_queue
            .iter()
            .map(|fragment| fragment.detached_step)
            .chain(self.damage.oldest_waiting_since)
            .min()
            .map_or(0, |detached_step| self.step - detached_step);
        report.return_stats = self.return_stats;
        report.fracture_plans_pending = self.damage.plans.len() + self.next_damage.plans.len();
        report.generation_pending = usize::from(report.fracture_plans_pending > 0);
        report.connectivity_pending = usize::from(
            self.damage.pending() || self.next_damage.pending(),
        );
        report.impact_pending = self.impacts.len();
        report.work_units = work.used();
        self.report_balance(&mut report);
        let dirty_before = self.dirty_blocks.len();
        self.dirty_blocks.retain(|&key| {
            changed_block_bits(&self.terrain, &self.published_block_bits, key).is_some()
        });
        report.changed_terrain_blocks = self.dirty_blocks.len();
        report.unchanged_dirty_blocks_suppressed = dirty_before - report.changed_terrain_blocks;
        let pending = report.generation_pending
            + report.connectivity_pending
            + report.release_queue_length
            + report.impact_pending
            > 0;
        self.rest
            .observe(&mut report, pending, self.retirement_batch.is_some());
        report.total_ms = now_ms() - start;
        report
    }

    fn is_structure_scene(&self) -> bool {
        matches!(
            self.config.terrain,
            TerrainKind::Halle
                | TerrainKind::Turm
                | TerrainKind::Haus
                | TerrainKind::Platte
                | TerrainKind::Bauwerk(_)
        )
    }

    fn step_physics(&mut self, structure: bool, report: &mut StepReport) {
        let dt = self.physics.integration_parameters.dt;
        let mut remaining = dt;
        for remaining_slots in (1..=MAX_COLLISION_SUBSTEPS).rev() {
            let started = now_ms();
            let parts = self
                .physics_substeps(structure, remaining)
                .min(remaining_slots);
            let slice = remaining / parts as f32;
            self.physics.integration_parameters.dt = slice;
            let previous_motion = self.impact_motion();
            report.physics_sweep_ms += now_ms() - started;
            let start = now_ms();
            self.physics.step();
            self.physics.narrow_phase.finish_collider_change_wakes();
            report.physics_ms += now_ms() - start;
            report.physics_substeps += 1;
            let started = now_ms();
            self.observe_impacts(&previous_motion, dt);
            report.impact_observation_ms += now_ms() - started;
            if structure {
                let started = now_ms();
                report.max_terrain_penetration_m = report
                    .max_terrain_penetration_m
                    .max(self.measure_terrain_penetration());
                report.penetration_check_ms += now_ms() - started;
            }
            if parts == 1 {
                break;
            }
            // A contact can stop the fast body in this slice. Check the
            // remaining path before repeating the collision pass.
            remaining -= slice;
        }
        self.physics.integration_parameters.dt = dt;
    }

    fn physics_substeps(&self, structure: bool, dt: f32) -> usize {
        if !structure {
            return 1;
        }
        let angular_surface_speed = |rigid: &RigidBody, size: Vector| {
            // Rapier bounds voxel chunks including empty slots. The body's
            // occupied box runs from zero to size in its own coordinates.
            let center = rigid.local_center_of_mass();
            let farthest_corner = center.abs().max((size - center).abs());
            rigid.angvel().length() * farthest_corner.length()
        };
        if self.bodies.iter().all(|body| {
            let rigid = &self.physics.bodies[body.handle];
            rigid.is_sleeping()
                || (rigid.linvel().length() + angular_surface_speed(rigid, body.size)) * dt
                    <= CELL_SIZE * 0.5
        }) {
            return 1;
        }
        let sweeps: Vec<_> = self
            .bodies
            .iter()
            .map(|body| {
                let rigid = &self.physics.bodies[body.handle];
                let (min, max) = box_envelope(*rigid.position(), body.size);
                let motion = if rigid.is_sleeping() {
                    Vector::ZERO
                } else {
                    rigid.linvel() * dt
                };
                let angular_speed = angular_surface_speed(rigid, body.size);
                let turn = angular_speed * dt;
                let margin = Vector::splat(turn + 0.01) + self.physics.gravity.abs() * dt * dt;
                let swept = Aabb::new(
                    min.min(min + motion) - margin,
                    max.max(max + motion) + margin,
                );
                let needed = if rigid.is_sleeping() {
                    1
                } else {
                    ((rigid.linvel().length() + angular_speed) * dt / (CELL_SIZE * 0.5)).ceil()
                        as usize
                };
                (needed.clamp(1, MAX_COLLISION_SUBSTEPS), swept)
            })
            .collect();
        sweeps
            .iter()
            .enumerate()
            .filter_map(|(index, (needed, swept))| {
                if *needed == 1 {
                    return None;
                }
                let min = grid_cell_at(swept.mins);
                let max = grid_cell_at(swept.maxs);
                let near_terrain = self.terrain.occupied_in_box(min, max);
                let near_body = !near_terrain
                    && sweeps.iter().enumerate().any(|(other, (_, bounds))| {
                        index != other
                            && (0..3).all(|axis| {
                                swept.mins[axis] <= bounds.maxs[axis]
                                    && bounds.mins[axis] <= swept.maxs[axis]
                            })
                    });
                (near_terrain || near_body).then_some(*needed)
            })
            .max()
            .unwrap_or(1)
    }

    fn report_contacts(&mut self, report: &mut StepReport) {
        for pair in self
            .physics
            .contact_pairs()
            .filter(|pair| pair.has_any_active_contact())
        {
            report.contact_pairs += 1;
            let awake = [pair.collider1, pair.collider2].into_iter().any(|handle| {
                self.physics
                    .colliders
                    .get(handle)
                    .and_then(Collider::parent)
                    .and_then(|parent| self.physics.bodies.get(parent))
                    .is_some_and(|body| body.is_dynamic() && !body.is_sleeping())
            });
            if awake {
                report.awake_contact_pairs += 1;
                report.awake_contact_points += pair
                    .solver_manifolds()
                    .iter()
                    .map(|manifold| manifold.data.solver_contacts.len())
                    .sum::<usize>();
            }
        }
        self.previous_awake_contact_points = report.awake_contact_points;
        self.previous_physics_substeps = report.physics_substeps;
    }

    fn measure_terrain_penetration(&self) -> f32 {
        let mut depth = 0.0_f32;
        for pair in self
            .physics
            .contact_pairs()
            .filter(|pair| pair.has_any_active_contact())
        {
            let first_body = self.physics.colliders[pair.collider1].parent().is_some();
            let second_body = self.physics.colliders[pair.collider2].parent().is_some();
            if first_body == second_body {
                continue;
            }
            for manifold in pair.solver_manifolds() {
                for contact in manifold.data.solver_contacts.iter() {
                    let [index] = contact.contact_indices();
                    if let Some(point) = manifold.points.get(index as usize) {
                        depth = depth.max(-point.dist);
                    }
                }
            }
        }
        // Voxel contact manifolds track surfaces. They can lose a fast body
        // that has traversed the thin foundation, so check the occupied
        // geometry against the foundation independently of active contacts.
        for body in &self.bodies {
            let rigid = &self.physics.bodies[body.handle];
            let pose = *rigid.position();
            let voxels = self.physics.colliders[rigid.colliders()[0]]
                .shape()
                .as_voxels()
                .unwrap();
            depth = floor_penetration(&self.terrain, voxels, pose, body.size, depth);
        }
        depth
    }

    fn report_balance(&self, report: &mut StepReport) {
        let terrain = self.terrain.stock();
        let bodies = self
            .bodies
            .iter()
            .fold(Stock::default(), |mut stock, body| {
                stock.add(Stock {
                    cells: body.members.len(),
                    mass_kg: body.mass_kg,
                });
                stock
            });
        report.initial_cells = self.initial_stock.cells;
        report.initial_mass_kg = self.initial_stock.mass_kg;
        report.terrain_cells = terrain.cells;
        report.terrain_mass_kg = terrain.mass_kg;
        report.body_cells = bodies.cells;
        report.body_mass_kg = bodies.mass_kg;
        report.particle_cells = self.particle_stock.cells;
        report.particle_mass_kg = self.particle_stock.mass_kg;
        report.direct_removed_cells_total = self.direct_removed.cells;
        report.direct_removed_mass_kg = self.direct_removed.mass_kg;
        report.unspawned_cells = self.unspawned_stock.cells;
        report.unspawned_mass_kg = self.unspawned_stock.mass_kg;
        report.fragment_cells_total = self.fragment_cells_total;
        report.fragment_particle_cells_total = self.fragment_particle_cells_total;
    }

    fn apply_direct_edits(&mut self, report: &mut StepReport) -> bool {
        let mut removed_now = Vec::new();
        let mut accepted = DamageWork::default();
        for edit in std::mem::take(&mut self.pending_edits) {
            if let Edit::SupportGroup { index } = edit {
                if let TerrainKind::Bauwerk(scene) = self.config.terrain {
                    for cell in scene.support_cells(index) {
                        if let Some(material_id) = self.terrain.material_at(cell) {
                            self.terrain.remove(cell);
                            self.direct_removed.record(Voxel { cell, material_id });
                            removed_now.push(cell);
                        }
                    }
                }
                continue;
            }
            if matches!(self.config.terrain, TerrainKind::Haus)
                && matches!(
                    edit,
                    Edit::StructureBlast | Edit::HouseSideBlast | Edit::HouseWallHole
                )
            {
                for cell in einsturz::house_wall_edit(matches!(edit, Edit::HouseWallHole)) {
                    if let Some(material_id) = self.terrain.material_at(cell) {
                        self.terrain.remove(cell);
                        self.direct_removed.record(Voxel { cell, material_id });
                        removed_now.push(cell);
                    }
                }
                continue;
            }
            if matches!(edit, Edit::HouseSideBlast | Edit::HouseWallHole) {
                continue;
            }
            if matches!(edit, Edit::StructureBlast) {
                if let Some(blast) = einsturz::Blast::for_terrain(self.config.terrain) {
                    let before = removed_now.len();
                    for cell in blast.cells() {
                        if let Some(material_id) = self.terrain.material_at(cell) {
                            self.terrain.remove(cell);
                            self.direct_removed.record(Voxel { cell, material_id });
                            removed_now.push(cell);
                        }
                    }
                    if removed_now.len() != before {
                        self.edit_centers.push(blast.center);
                        self.structure_launch = Some(blast);
                    }
                }
                continue;
            }
            let start = now_ms();
            let plan = sprengplatz::plan(&self.terrain, self.config.seed, edit);
            report.generate_ms += now_ms() - start;
            let Some(plan) = plan else { continue };
            report.fracture_plans_accepted += 1;
            self.edit_centers.push(Cell(match edit {
                Edit::Cut { cell } | Edit::Grenade { cell } | Edit::Impact { cell, .. } => cell,
                Edit::Sphere { center, .. } => center,
                Edit::StructureBlast
                | Edit::HouseSideBlast
                | Edit::HouseWallHole
                | Edit::SupportGroup { .. } => unreachable!(),
            }));
            let start = now_ms();
            let mut impact_chips = Vec::new();
            for &cell in &plan.removed {
                if let Some(material_id) = self.terrain.material_at(cell) {
                    self.terrain.remove(cell);
                    let voxel = Voxel { cell, material_id };
                    if matches!(edit, Edit::Impact { .. }) {
                        impact_chips.push(voxel);
                    } else {
                        self.direct_removed.record(voxel);
                    }
                    removed_now.push(cell);
                }
            }
            if !impact_chips.is_empty() {
                report.impact_terrain_cells += impact_chips.len();
                let center = fragment_center(&impact_chips);
                self.publish_particle(&impact_chips, center, Vector::Y * 0.5, report);
            }
            if let Edit::Sphere {
                center,
                radius,
                impulse,
            } = edit
                && impulse.is_finite()
                && impulse > 0.0
            {
                self.impulses.push(SphereImpulse {
                    center: local_meters(Cell(center), WORLD_ORIGIN)
                        + Vector::splat(0.5 * CELL_SIZE),
                    reach: (radius + sprengplatz::SPHERE_FRACTURE_MARGIN) as f32 * CELL_SIZE,
                    speed: impulse,
                });
            }
            accepted.affected_blocks.extend(plan.affected_blocks());
            accepted.plans.push_back(plan);
            report.apply_ms += now_ms() - start;
        }
        if removed_now.is_empty() {
            return false;
        }
        accepted
            .affected_blocks
            .extend(removed_now.iter().map(|cell| cell.block()));
        let interrupted = self
            .damage
            .invalidate(&removed_now, &accepted.affected_blocks);
        report.edit_search_restarts = usize::from(interrupted);
        let intersects_queue = accepted
            .affected_blocks
            .iter()
            .any(|block| self.queued_blocks.contains(block));
        accepted.applied.removed.extend(&removed_now);
        if intersects_queue {
            self.invalidate_changed_releases(&mut accepted, report);
        }
        if interrupted {
            // The old search must be repeated. Let the new edit form its
            // local cracks before returning to the interrupted support check.
            self.next_damage
                .append(std::mem::replace(&mut self.damage, accepted));
        } else {
            self.next_damage.append(accepted);
        }
        report.removed_cells = removed_now.len() - report.impact_terrain_cells;
        let start = now_ms();
        self.refresh_terrain_colliders(removed_now.into_iter());
        report.rapier_transfer_ms += now_ms() - start;
        true
    }

    fn invalidate_changed_releases(&mut self, changed: &mut DamageWork, report: &mut StepReport) {
        let started = now_ms();
        let original_len = self.release_queue.len();
        let removed: HashSet<_> = changed.applied.removed.iter().copied().collect();
        let mut retained = VecDeque::new();
        for (index, fragment) in self.release_queue.drain(..).enumerate() {
            let touches = changed
                .plans
                .iter()
                .any(|plan| plan.intersects(&fragment.members))
                || fragment
                    .members
                    .iter()
                    .any(|voxel| removed.contains(&voxel.cell));
            if !touches {
                retained.push_back(fragment);
                continue;
            }
            if index == 0 {
                self.large_release = None;
            }
            let mut seeded = false;
            for voxel in fragment.members {
                if !self.terrain.contains(voxel.cell) {
                    continue;
                }
                changed
                    .waiting_since
                    .insert(voxel.cell, fragment.detached_step);
                if !seeded {
                    changed.seeds.push(voxel.cell);
                    changed.oldest_waiting_since = Some(
                        changed
                            .oldest_waiting_since
                            .map_or(fragment.detached_step, |oldest| {
                                oldest.min(fragment.detached_step)
                            }),
                    );
                    seeded = true;
                }
            }
        }
        self.release_queue = retained;
        if self.release_queue.len() != original_len {
            self.queued_blocks = self
                .release_queue
                .iter()
                .flat_map(|fragment| fragment.members.iter().map(|voxel| voxel.cell.block()))
                .collect();
            self.release_payment = None;
        }
        report.invalidate_releases_ms += now_ms() - started;
    }

    fn advance_damage(&mut self, work: &mut WorkBudget, report: &mut StepReport) {
        if !self.release_queue.is_empty() {
            return;
        }
        if !self.damage.pending() {
            self.damage = std::mem::take(&mut self.next_damage);
        }
        while let Some(plan) = self.damage.plans.front_mut() {
            let start = now_ms();
            let faces = plan.advance(&self.terrain, work);
            report.generate_ms += now_ms() - start;
            let Some(released_faces) = faces else { return };
            self.damage.plans.pop_front();
            report.fracture_plans_completed += 1;
            let start = now_ms();
            let applied = self.terrain.apply(&Changes {
                removed: Vec::new(),
                released_faces,
            });
            self.damage
                .applied
                .released_faces
                .extend(applied.released_faces);
            report.apply_ms += now_ms() - start;
        }
        if !self.damage.pending() || work.remaining() == 0 {
            return;
        }
        // With no awake bodies, more visits can use the budget otherwise
        // needed for contacts. The rates remain fixed for a given state.
        let (stability_rate, connectivity_rate) = if self.awake_bodies() == 0 {
            match self.config.terrain {
                // Connectivity follows local slot indices when rebuilding labels.
                TerrainKind::Sprengplatz => (6, 8),
                TerrainKind::Haus => (3, 2),
                _ => (1, 1),
            }
        } else {
            (1, 1)
        };
        // Resolve the block graph first for buildings. A component without
        // any path to ground needs no center-of-mass or overhang calculation.
        let precheck = self.is_structure_scene();
        if precheck && !self.damage.stability_complete && self.damage.preliminary.is_none() {
            let started = now_ms();
            let search = self.damage.search.get_or_insert_with(|| {
                ConnectivitySearch::new(&self.damage.applied, self.damage.seeds.clone())
            });
            report.search_setup_ms += now_ms() - started;
            let start = now_ms();
            self.damage.preliminary = work.advance_at_rate(4, |budget| {
                let before = budget.used();
                let result = search.advance(&mut self.terrain, budget);
                report.connectivity_work_units += budget.used() - before;
                result
            });
            report.connectivity_ms += now_ms() - start;
            if self.damage.preliminary.is_none() {
                return;
            }
        }
        if !self.damage.stability_complete {
            let started = now_ms();
            self.damage.stability.get_or_insert_with(|| {
                let mut search = StabilitySearch::new(&self.damage.applied, self.config.seed);
                if let Some(connectivity) = &self.damage.search {
                    search.retain_seeds(|cell| !connectivity.is_detached(&self.terrain, cell));
                }
                search
            });
            report.search_setup_ms += now_ms() - started;
            if let Some(result) = &mut self.damage.preliminary
                && !result.fragments.is_empty()
            {
                let fragments = std::mem::take(&mut result.fragments);
                self.queue_disconnected(fragments, report);
                if !self.release_queue.is_empty() {
                    return;
                }
            }
            let search = self.damage.stability.as_mut().unwrap();
            let start = now_ms();
            let separation = work.advance_at_rate(stability_rate, |budget| {
                let before = budget.used();
                let separation =
                    search.advance(&self.terrain, budget, self.structure_regions.as_ref());
                report.stability_work_units += budget.used() - before;
                separation
            });
            report.stability_ms += now_ms() - start;
            let Some(separation) = separation else {
                return;
            };
            report.stability_passes_completed += 1;
            let applied = self.terrain.apply(&Changes {
                removed: Vec::new(),
                released_faces: separation.faces,
            });
            let recheck = !applied.released_faces.is_empty() && !separation.remainder.is_empty();
            if !applied.released_faces.is_empty() {
                self.damage.preliminary = None;
                self.damage.search = None;
            }
            self.damage
                .applied
                .released_faces
                .extend(applied.released_faces);
            report.stability_released_cells += separation.cells;
            self.damage.stability_complete = !recheck;
            self.damage.stability = recheck
                .then(|| StabilitySearch::from_seeds(separation.remainder, self.config.seed));
            if recheck {
                return;
            }
        }
        let result = self.damage.preliminary.take().or_else(|| {
            let started = now_ms();
            let search = self.damage.search.get_or_insert_with(|| {
                ConnectivitySearch::new(&self.damage.applied, self.damage.seeds.clone())
            });
            report.search_setup_ms += now_ms() - started;
            let start = now_ms();
            let result = work.advance_at_rate(connectivity_rate, |budget| {
                let before = budget.used();
                let result = search.advance(&mut self.terrain, budget);
                report.connectivity_work_units += budget.used() - before;
                result
            });
            report.connectivity_ms += now_ms() - start;
            result
        });
        let Some(result) = result else { return };
        assert_ne!(result.status, Status::UnknownBoundary);
        self.queue_disconnected(result.fragments, report);
        self.damage = DamageWork::default();
        if self.release_queue.is_empty() && !self.next_damage.pending() {
            self.impulses.clear();
            self.edit_centers.clear();
            self.structure_launch = None;
        }
    }

    fn queue_disconnected(&mut self, fragments: Vec<Vec<Voxel>>, report: &mut StepReport) {
        let started = now_ms();
        let mut queued: Vec<_> = fragments
            .into_iter()
            .map(|members| {
                let detached_step = members
                    .iter()
                    .filter_map(|voxel| self.damage.waiting_since.get(&voxel.cell).copied())
                    .min()
                    .unwrap_or(self.step);
                QueuedFragment {
                    distance_squared: fragment_distance(&members, &self.edit_centers),
                    members,
                    detached_step,
                }
            })
            .collect();
        queued.sort_by_key(|fragment| {
            (
                fragment.detached_step,
                fragment.distance_squared,
                fragment.members[0].cell.order_zyx(),
            )
        });
        self.queued_blocks.extend(
            queued
                .iter()
                .flat_map(|fragment| fragment.members.iter().map(|voxel| voxel.cell.block())),
        );
        self.release_queue.extend(queued);
        if self
            .next_damage
            .affected_blocks
            .iter()
            .any(|key| self.queued_blocks.contains(key))
        {
            let mut pending = std::mem::take(&mut self.next_damage);
            self.invalidate_changed_releases(&mut pending, report);
            self.next_damage = pending;
        }
        self.first_release_pending = !self.release_queue.is_empty();
        report.queue_disconnected_ms += now_ms() - started;
    }

    fn release_fragments(&mut self, work: &mut WorkBudget, report: &mut StepReport) {
        let start = now_ms();
        let mut batch = Vec::new();
        let awake_at_start = self.awake_bodies();
        let resident_slots = self.resident_slots();
        let mut admitted_bodies = 0;
        let mut rebuild = BTreeSet::new();
        let mut prepared_terrain = None;
        let mut load = self.release_physics_load(awake_at_start);
        while let Some(first) = self.release_queue.front() {
            let at_limit = awake_at_start + admitted_bodies >= self.limits.active_limit
                || admitted_bodies >= resident_slots;
            let expired = self.step - first.detached_step >= MAX_ATTACHED_WAIT_STEPS;
            let fallback = if at_limit && expired {
                self.overload_candidate()
            } else {
                None
            };
            let index =
                if let Some(index) = fallback {
                    index
                } else if at_limit {
                    let Some(index) = self.release_queue.iter().position(|fragment| {
                        fragment.members.len() < self.limits.particle_threshold
                    }) else {
                        break;
                    };
                    index
                } else {
                    0
                };
            let fragment = &self.release_queue[index];
            let waited_steps = self.step - fragment.detached_step;
            let wants_body = fragment.members.len() >= self.limits.particle_threshold;
            let overload_particle = wants_body && fallback.is_some();
            let makes_body = wants_body && !overload_particle;
            let batch_limit = self.release_batch_limit();
            if makes_body && admitted_bodies >= batch_limit {
                break;
            }
            if makes_body && fragment.members.len() >= LARGE_STRUCTURE_CELLS {
                if !batch.is_empty() {
                    break;
                }
                let mut plan = self
                    .large_release
                    .take()
                    .unwrap_or_else(|| LargeRelease::new(&fragment.members));
                while let Some(voxel) = fragment.members.get(plan.next_cell) {
                    // With an idle solver a unit buys four consecutive inserts.
                    let due = if awake_at_start == 0 {
                        usize::from(plan.next_cell % 4 == 0)
                    } else {
                        LARGE_COLLIDER_INSERT_UNITS
                    };
                    if !work.try_charge(due) {
                        break;
                    }
                    plan.shape
                        .set_voxel(grid_offset(voxel.cell, plan.bounds.min), true);
                    self.collect_collider_blocks(voxel.cell, &mut plan.blocks);
                    plan.removed_cells.insert(voxel.cell);
                    collect_inner_faces(
                        &self.terrain,
                        &fragment.members,
                        voxel.cell,
                        &mut plan.released_faces,
                    );
                    plan.next_cell += 1;
                }
                while plan.next_cell == fragment.members.len()
                    && !plan.blocks.is_empty()
                    && work.try_charge(STAGED_COLLIDER_BLOCK_UNITS.min(work.limit()))
                {
                    let key = plan.blocks.pop_first().unwrap();
                    let shape = terrain_shape_from_cells(
                        key,
                        self.terrain
                            .block_cells(key)
                            .filter(|cell| !plan.removed_cells.contains(cell)),
                    );
                    plan.terrain_shapes.push((key, shape));
                }
                if plan.next_cell != fragment.members.len()
                    || !plan.blocks.is_empty()
                    || !work.try_charge(
                        (800 + (plan.terrain_shapes.len() * 40).min(3_000)).min(work.limit()),
                    )
                {
                    self.large_release = Some(plan);
                    break;
                }
                let members = self.release_queue.remove(index).unwrap().members;
                let origin = plan.bounds.min;
                let body = PreparedFragment {
                    origin,
                    size: local_meters(plan.bounds.max, origin),
                    mass: mass_from_cells(&members, origin),
                    released_faces: plan.released_faces,
                    collider: ColliderBuilder::new(SharedShape::new(plan.shape))
                        .density(0.0)
                        .friction(0.8),
                };
                batch.push(Release {
                    velocity: fragment_velocity(&members, &self.impulses),
                    members,
                    body: Some(body),
                    waited_steps,
                    overload_particle: false,
                });
                prepared_terrain = Some(plan.terrain_shapes);
                break;
            }
            let mut fragment_blocks = BTreeSet::new();
            for voxel in &fragment.members {
                self.collect_collider_blocks(voxel.cell, &mut fragment_blocks);
            }
            let additional_blocks = fragment_blocks.difference(&rebuild).count();
            // New contacts grow with the current awake set. The block cost
            // also includes neighbors whose voxel faces have to be rejoined.
            let awake = awake_at_start + admitted_bodies;
            let charge =
                release_work_charge(makes_body, awake, fragment.members.len(), additional_blocks);
            let faces = if makes_body {
                release_contact_faces(&self.terrain, &fragment.members)
            } else {
                0
            };
            if makes_body {
                let forecast = load.with_new_body(faces);
                report.release_predicted_physics_units = forecast;
                if !self.is_structure_scene()
                    && load.awake > 0
                    && forecast + charge > RELEASE_STEP_LOAD_LIMIT
                    && (waited_steps < MAX_FORECAST_WAIT_STEPS || admitted_bodies > 0)
                {
                    report.release_deferred_steps += 1;
                    break;
                }
            }
            // Keep the cells in terrain until this indivisible transfer has
            // earned its full budget. Existing batches publish first.
            let key = fragment.members[0].cell;
            let paid = self
                .release_payment
                .filter(|(cell, _)| *cell == key)
                .map_or(0, |(_, paid)| paid);
            let due = charge.saturating_sub(paid);
            if !work.try_charge(due) {
                if batch.is_empty() && work.remaining() > 0 {
                    let payment = work.remaining();
                    work.charge(payment);
                    self.release_payment = Some((key, paid + payment));
                }
                break;
            }
            self.release_payment = None;
            rebuild.append(&mut fragment_blocks);
            admitted_bodies += usize::from(makes_body);
            if makes_body {
                load.admit(faces);
            }
            let members = self.release_queue.remove(index).unwrap().members;
            if index == 0 {
                self.large_release = None;
            }
            let velocity = fragment_velocity(&members, &self.impulses);
            let body = makes_body.then(|| {
                let mut body = PreparedFragment::new(&members);
                for voxel in &members {
                    collect_inner_faces(
                        &self.terrain,
                        &members,
                        voxel.cell,
                        &mut body.released_faces,
                    );
                }
                body
            });
            batch.push(Release {
                members,
                body,
                velocity,
                waited_steps,
                overload_particle,
            });
        }
        let after_prepare = now_ms();
        report.formation_ms += after_prepare - start;
        for voxel in batch.iter().flat_map(|release| &release.members) {
            assert!(self.terrain.remove(voxel.cell));
        }
        let collider_started = now_ms();
        self.dirty_blocks.extend(
            batch
                .iter()
                .flat_map(|release| release.members.iter().map(|voxel| voxel.cell.block())),
        );
        if let Some(shapes) = prepared_terrain {
            self.install_terrain_colliders(shapes);
        } else {
            let mut removed = cells_by_block(
                batch
                    .iter()
                    .flat_map(|release| release.members.iter().map(|voxel| voxel.cell)),
            );
            let shapes = rebuild
                .into_iter()
                .map(|key| {
                    let mut removed = removed.remove(&key).unwrap_or_default();
                    removed.sort_unstable();
                    let revision = self.terrain_block_revision(key);
                    let shape = match self.release_collider_previews.remove(&key) {
                        Some(preview) if preview.matches(revision, &removed) => {
                            report.release_prepared_blocks += 1;
                            preview.shape
                        }
                        _ => terrain_shape(&self.terrain, key),
                    };
                    (key, shape)
                })
                .collect();
            self.install_terrain_colliders(shapes);
        }
        report.release_collider_ms += now_ms() - collider_started;
        for release in batch {
            self.release_wait.record(release.waited_steps);
            self.fragment_cells_total += release.members.len();
            report.overload_particle_fragments += usize::from(release.overload_particle);
            if release.overload_particle {
                report.overload_particle_cells += release.members.len();
            }
            if let Some(body) = release.body {
                let pose = Pose::from_translation(local_meters(body.origin, WORLD_ORIGIN));
                let is_structure = release.members.len() >= LARGE_STRUCTURE_CELLS;
                let handle = self.insert_fragment(body, release.members, pose, release.velocity);
                if is_structure
                    && let Some(blast) = self.structure_launch.take()
                    && blast.base_velocity > 0.0
                {
                    let rigid = &mut self.physics.bodies[handle];
                    rigid.recompute_mass_properties_from_colliders(&self.physics.colliders);
                    let foot = Vector::new(
                        blast.center.0[0] as f32 * CELL_SIZE,
                        pose.translation.y + CELL_SIZE * 0.5,
                        blast.center.0[2] as f32 * CELL_SIZE,
                    );
                    rigid.apply_impulse_at_point(
                        Vector::X * (rigid.mass() * blast.base_velocity),
                        foot,
                        true,
                    );
                }
                report.new_bodies += 1;
                report.released_bodies += 1;
                self.first_release_pending = false;
            } else {
                self.fragment_particle_cells_total += release.members.len();
                let center = fragment_center(&release.members);
                self.publish_particle(&release.members, center, release.velocity, report);
            }
        }
        if self.release_queue.is_empty() {
            self.queued_blocks.clear();
            if !self.next_damage.pending() && !self.damage.pending()
            {
                self.impulses.clear();
                self.edit_centers.clear();
                self.structure_launch = None;
            }
        }
        report.rapier_transfer_ms += now_ms() - after_prepare;
        report.release_ms = now_ms() - start;
    }

    fn terrain_block_revision(&self, key: Cell) -> u64 {
        self.terrain_block_revisions.get(&key).copied().unwrap_or(0)
    }

    fn release_batch_limit(&self) -> usize {
        if self.first_release_pending {
            FIRST_RELEASE_BODY_LIMIT
        } else if self.is_structure_scene() {
            RELEASE_BODIES_PER_STEP
        } else {
            LOW_LOAD_RELEASE_BODIES_PER_STEP
        }
    }

    fn release_physics_load(&self, awake: usize) -> ReleasePhysicsLoad {
        ReleasePhysicsLoad {
            awake,
            substeps: self.previous_physics_substeps,
            contact_points: self.previous_awake_contact_points,
            admitted_faces: 0,
        }
    }

    fn prepare_queued_release_colliders(&mut self, work: &mut WorkBudget, report: &mut StepReport) {
        if self.release_queue.is_empty() {
            self.release_collider_previews.clear();
            return;
        }
        let block_cost = STAGED_COLLIDER_BLOCK_UNITS.min(work.limit());
        if work.remaining() < block_cost || self.large_release.is_some() {
            return;
        }
        let start = now_ms();
        let already_awake = self.awake_bodies();
        let resident_slots = self.resident_slots();
        let mut admitted = 0;
        let mut next_step = WorkBudget::new(work.limit());
        let mut blocks = BTreeSet::new();
        let mut selected = Vec::new();
        let batch_limit = self.release_batch_limit();
        let mut load = self.release_physics_load(already_awake);
        for fragment in self.release_queue.iter().take(64) {
            if fragment.members.len() >= LARGE_STRUCTURE_CELLS {
                break;
            }
            let makes_body = fragment.members.len() >= self.limits.particle_threshold;
            if makes_body
                && (admitted == batch_limit || already_awake + admitted >= self.limits.active_limit
                    || admitted >= resident_slots)
            {
                break;
            }
            let mut fragment_blocks = BTreeSet::new();
            for voxel in &fragment.members {
                self.collect_collider_blocks(voxel.cell, &mut fragment_blocks);
            }
            let charge = release_work_charge(
                makes_body,
                already_awake + admitted,
                fragment.members.len(),
                fragment_blocks.difference(&blocks).count(),
            );
            if makes_body {
                let faces = release_contact_faces(&self.terrain, &fragment.members);
                if !self.is_structure_scene()
                    && load.awake > 0
                    && load.with_new_body(faces) + charge > RELEASE_STEP_LOAD_LIMIT
                    && (self.step + 1 - fragment.detached_step < MAX_FORECAST_WAIT_STEPS
                        || admitted > 0)
                {
                    break;
                }
                load.admit(faces);
            }
            if !next_step.try_charge(charge) && !selected.is_empty() {
                break;
            }
            blocks.append(&mut fragment_blocks);
            selected.push(fragment);
            admitted += usize::from(makes_body);
        }
        let mut removed = cells_by_block(
            selected
                .into_iter()
                .flat_map(|fragment| fragment.members.iter().map(|voxel| voxel.cell)),
        );
        self.release_collider_previews
            .retain(|key, _| blocks.contains(key));
        for key in blocks {
            let mut removed = removed.remove(&key).unwrap_or_default();
            removed.sort_unstable();
            let revision = self.terrain_block_revision(key);
            if self
                .release_collider_previews
                .get(&key)
                .is_some_and(|shape| shape.matches(revision, &removed))
            {
                continue;
            }
            if !work.try_charge(block_cost) {
                break;
            }
            let shape = terrain_shape_from_cells(
                key,
                self.terrain
                    .block_cells(key)
                    .filter(|cell| removed.binary_search(cell).is_err()),
            );
            self.release_collider_previews.insert(
                key,
                ReleaseColliderPreview {
                    revision,
                    removed,
                    shape,
                },
            );
        }
        report.release_prepare_ms += now_ms() - start;
    }

    fn overload_candidate(&self) -> Option<usize> {
        self.release_queue
            .iter()
            .enumerate()
            .filter(|(_, fragment)| {
                let wait_steps = if fragment.members.len() >= LARGE_FALLBACK_CELLS {
                    LARGE_FALLBACK_WAIT_STEPS
                } else {
                    MAX_ATTACHED_WAIT_STEPS
                };
                self.step - fragment.detached_step >= wait_steps
            })
            .min_by_key(|(_, fragment)| {
                (fragment.members.len(), Reverse(fragment.distance_squared))
            })
            .map(|(index, _)| index)
    }

    fn awake_bodies(&self) -> usize {
        self.bodies
            .iter()
            .filter(|body| !self.physics.bodies[body.handle].is_sleeping())
            .count()
    }

    fn resident_slots(&self) -> usize {
        THREAD_RESIDENT_LIMIT.saturating_sub(self.physics.bodies.len())
    }

    fn retire_escaped_debris(&mut self, report: &mut StepReport) {
        for _ in 0..MAX_ESCAPED_DEBRIS_PER_STEP {
            let Some(index) = self.bodies.iter().position(|body| {
                let rigid = &self.physics.bodies[body.handle];
                let pose = *rigid.position();
                pose.translation.y < -1.0
                    && rigid.linvel().y < 0.0
                    && box_envelope(pose, body.size).1.y < -1.0
            }) else {
                break;
            };
            let body = self.bodies.swap_remove(index);
            self.remove_fragment(body.id, body.handle);
            self.direct_removed.add(Stock::from_voxels(&body.members));
            report.escaped_debris_bodies += 1;
            report.escaped_debris_cells += body.members.len();
        }
    }

    fn publish_particle(
        &mut self,
        members: &[Voxel],
        center: Vector,
        velocity: Vector,
        report: &mut StepReport,
    ) {
        let particle = Particle {
            position: center.to_array(),
            velocity: velocity.to_array(),
            cell_count: members.len() as u32,
        };
        self.particle_history.bytes(&self.step.to_le_bytes());
        self.particle_history.bytes(&particle.cell_count.to_le_bytes());
        for value in particle.position.into_iter().chain(particle.velocity) {
            self.particle_history.bytes(&value.to_le_bytes());
        }
        self.particles.push(particle);
        self.particle_stock.add(Stock::from_voxels(members));
        report.particles += 1;
    }

    fn impact_motion(&self) -> HashMap<RigidBodyHandle, Motion> {
        if self.haufen.is_some() {
            return HashMap::new();
        }
        self.bodies
            .iter()
            .filter_map(|body| {
                let rigid = &self.physics.bodies[body.handle];
                (!rigid.is_sleeping()).then_some((
                    body.handle,
                    Motion {
                        center: rigid.center_of_mass(),
                        linear: rigid.linvel(),
                        angular: rigid.angvel(),
                        specific_kinetic_energy: rigid.kinetic_energy() / rigid.mass(),
                    },
                ))
            })
            .collect()
    }

    fn observe_impacts(&mut self, motion: &HashMap<RigidBodyHandle, Motion>, step_dt: f32) {
        for load in impact::sample(&self.physics, motion, step_dt) {
            if self.impacts.len() >= MAX_PENDING_IMPACTS {
                break;
            }
            let surface = load.point + load.inward * (CELL_SIZE * 0.35);
            let collider = &self.physics.colliders[load.collider];
            let (target, force_n) = if let Some(handle) = collider.parent() {
                let Some(body) = self.bodies.iter().find(|body| body.handle == handle) else {
                    continue;
                };
                let pose = *self.physics.bodies[handle].position();
                let position = pose.inverse() * surface + local_meters(body.origin, WORLD_ORIGIN);
                let Some((cell, material)) = surface_voxel(position, |cell| {
                    body.members
                        .binary_search_by_key(&cell.order_zyx(), |voxel| voxel.cell.order_zyx())
                        .ok()
                        .map(|i| body.members[i].material_id)
                }) else {
                    continue;
                };
                let force_n =
                    impact::body_force(material, pose, body.size, body.members.len(), &load);
                if !impact::breaks(material, force_n, load.energy_j_kg) {
                    continue;
                }
                (Target::Body { id: body.id, cell }, force_n)
            } else {
                let Some((cell, material)) =
                    surface_voxel(surface, |cell| self.terrain.material_at(cell))
                else {
                    continue;
                };
                if !impact::breaks(material, load.force_n, load.energy_j_kg) {
                    continue;
                }
                (Target::Terrain { cell, material }, load.force_n)
            };
            let already_pending =
                self.impacts
                    .iter()
                    .any(|pending| match (pending.target, target) {
                        (Target::Body { id: a, .. }, Target::Body { id: b, .. }) => a == b,
                        _ => pending.target == target,
                    });
            if !already_pending {
                self.impacts.push_back(PendingImpact {
                    target,
                    force_n,
                    energy_j_kg: load.energy_j_kg,
                });
            }
        }
    }

    fn enqueue_terrain_impact(&mut self) {
        let body_waiting = self
            .impacts
            .iter()
            .any(|impact| matches!(impact.target, Target::Body { .. }));
        let structure = self.is_structure_scene();
        let yield_to_body = if structure {
            self.structure_yields_to_body
        } else {
            self.step % 2 == 0
        };
        if yield_to_body && body_waiting {
            return;
        }
        let Some(index) = self
            .impacts
            .iter()
            .position(|impact| matches!(impact.target, Target::Terrain { .. }))
        else {
            return;
        };
        let impact = self.impacts.remove(index).unwrap();
        if let Target::Terrain { cell, material } = impact.target
            && self.terrain.material_at(cell) == Some(material)
        {
            self.structure_yields_to_body = structure && body_waiting;
            self.pending_edits.push(Edit::Impact {
                cell: cell.0,
                force_n: impact.force_n,
                energy_j_kg: impact.energy_j_kg,
            });
        }
    }

    fn apply_body_impact(&mut self, work: &mut WorkBudget, report: &mut StepReport) {
        let Some(index) = self
            .impacts
            .iter()
            .position(|impact| matches!(impact.target, Target::Body { .. }))
        else {
            return;
        };
        self.structure_yields_to_body = false;
        let impact = self.impacts[index];
        let Target::Body { id, cell } = impact.target else {
            unreachable!()
        };
        let Some(body_index) = self.bodies.iter().position(|body| body.id == id) else {
            self.impacts.remove(index);
            return;
        };
        let body = &self.bodies[body_index];
        if self
            .prepared_body_impact
            .as_ref()
            .is_none_or(|impact| impact.split.body_id != id)
        {
            let start = now_ms();
            let fracture = self.body_fracture.get_or_insert_with(|| {
                BodyFracture::new(
                    id,
                    body.origin,
                    body.size
                        .to_array()
                        .map(|dimension| (dimension / CELL_SIZE).round() as i32),
                    &body.members,
                    cell,
                    impact.energy_j_kg,
                    self.config.seed,
                )
            });
            assert_eq!(fracture.body_id, id);
            self.prepared_body_impact = fracture
                .advance(&body.members, &body.released_faces, work)
                .map(PreparedImpact::new);
            report.impact_body_planning_ms += now_ms() - start;
            if self.prepared_body_impact.is_some() {
                self.body_fracture = None;
            }
            // Keep the parent in Rapier while planning and transfer on a fresh budget.
            return;
        }
        let mut prepared = self.prepared_body_impact.take().unwrap();
        let large = body.members.len() >= LARGE_STRUCTURE_CELLS;
        if large && prepared.colliders.len() < prepared.split.fragments.len() {
            let start = now_ms();
            while let Some(members) = prepared.split.fragments.get(prepared.colliders.len()) {
                let makes_body = members.len() >= self.limits.particle_threshold;
                let cost = if makes_body {
                    100 + members.len().div_ceil(2)
                } else {
                    1
                };
                if !work.try_charge(cost.min(work.limit())) {
                    break;
                }
                prepared.colliders.push(
                    makes_body.then(|| PreparedFragment::child(members, &body.released_faces)),
                );
            }
            self.prepared_body_impact = Some(prepared);
            report.impact_body_planning_ms += now_ms() - start;
            return;
        }
        let child_count = prepared
            .split
            .fragments
            .iter()
            .filter(|cells| cells.len() >= self.limits.particle_threshold)
            .count();
        let rigid = &self.physics.bodies[body.handle];
        let replaced_awake = usize::from(!rigid.is_sleeping());
        let awake = self.awake_bodies();
        let free = self.limits.active_limit.saturating_sub(awake);
        // The parent is removed before inserting its replacements, including when it was asleep.
        let allowed = child_count
            .min(free + replaced_awake)
            .min(self.resident_slots().saturating_add(1));
        let charge = if large {
            200 + 100 * allowed + body.members.len().div_ceil(64)
        } else {
            220 * allowed + body.members.len()
        };
        let due = charge.saturating_sub(prepared.transfer_paid);
        let payment = due.min(work.remaining());
        work.charge(payment);
        prepared.transfer_paid += payment;
        if payment < due {
            self.prepared_body_impact = Some(prepared);
            return;
        }
        let start = now_ms();
        if awake > self.limits.active_limit && replaced_awake == 1 && allowed > 0 {
            report.reused_awake_parent_slots += 1;
        }
        let BodySplit {
            chip, fragments, ..
        } = prepared.split;
        assert_eq!(
            body.members.len(),
            usize::from(chip.is_some()) + fragments.iter().map(Vec::len).sum::<usize>(),
            "body fracture must preserve every source cell",
        );
        let pose = *rigid.position();
        let origin = body.origin;
        let angular = rigid.angvel();
        let linear = rigid.linvel();
        let center = rigid.center_of_mass();
        let velocity_at = |point: Vector| linear + angular.cross(point - center);
        let world_point = |point: Vector| pose * (point - local_meters(origin, WORLD_ORIGIN));
        let body = self.bodies.swap_remove(body_index);
        self.remove_fragment(body.id, body.handle);
        self.impacts.remove(index);
        self.fragment_cells_total += body.members.len();
        if allowed > 1 {
            report.impact_body_fragments += allowed;
        }
        if let Some(chip) = chip {
            report.impact_body_cells += 1;
            self.fragment_particle_cells_total += 1;
            let center = world_point(fragment_center(&[chip]));
            self.publish_particle(&[chip], center, velocity_at(center), report);
        }
        prepared.colliders.resize_with(fragments.len(), || None);
        let mut fragments: Vec<_> = fragments.into_iter().zip(prepared.colliders).collect();
        if allowed < child_count {
            fragments.sort_by_key(|(members, _)| Reverse(members.len()));
        }
        let mut admitted = 0;
        for (members, collider) in fragments {
            let center = world_point(fragment_center(&members));
            let velocity = velocity_at(center);
            if members.len() < self.limits.particle_threshold || admitted == allowed {
                if members.len() >= self.limits.particle_threshold {
                    report.overload_particle_fragments += 1;
                    report.overload_particle_cells += members.len();
                }
                self.fragment_particle_cells_total += members.len();
                self.publish_particle(&members, center, velocity, report);
            } else {
                admitted += 1;
                let fragment = collider
                    .unwrap_or_else(|| PreparedFragment::child(&members, &body.released_faces));
                let child_pose = Pose::from_parts(
                    world_point(local_meters(fragment.origin, WORLD_ORIGIN)),
                    pose.rotation,
                );
                let handle = self.insert_fragment(fragment, members, child_pose, velocity);
                self.physics.bodies[handle].set_angvel(angular, true);
                report.new_bodies += 1;
                report.released_bodies += 1;
            }
        }
        report.impact_body_transfer_ms += now_ms() - start;
    }

    fn remove_fragment(&mut self, body_id: u32, handle: RigidBodyHandle) {
        if self
            .body_fracture
            .as_ref()
            .is_some_and(|fracture| fracture.body_id == body_id)
        {
            self.body_fracture = None;
        }
        if self
            .prepared_body_impact
            .as_ref()
            .is_some_and(|impact| impact.split.body_id == body_id)
        {
            self.prepared_body_impact = None;
        }
        self.physics.remove_body(handle);
        self.new_bodies.retain(|entry| entry.id != body_id);
        self.removed_ids.push(body_id);
    }

    fn spawn_haufen_body(&mut self, report: &mut StepReport) {
        if self.awake_bodies() >= self.limits.active_limit || self.resident_slots() == 0 {
            return;
        }
        let haufen = self.haufen.as_mut().unwrap();
        let Some(cells) = haufen.stock.front() else {
            return;
        };
        let start = now_ms();
        let bounds = bounds(cells);
        let size = local_meters(bounds.max, bounds.min);
        let pose = haufen.spawn_pose(size, self.step, |min, max| {
            self.bodies
                .iter()
                .filter(|body| !body.escaped)
                .filter_map(|body| {
                    let (body_min, body_max) =
                        box_envelope(*self.physics.bodies[body.handle].position(), body.size);
                    (body_min.x < max.x
                        && body_max.x > min.x
                        && body_min.z < max.z
                        && body_max.z > min.z)
                        .then_some(body_max.y)
                })
                .fold(haufen::FLOOR_TOP, f32::max)
        });
        let Some(pose) = pose else { return };
        let cells = haufen.stock.pop_front().unwrap();
        let prepared = PreparedFragment::new(&cells);
        self.unspawned_stock.subtract(Stock {
            cells: cells.len(),
            mass_kg: prepared.mass.total_mass_kg,
        });
        haufen.spawned += 1;
        self.insert_fragment(prepared, cells, pose, Vector::ZERO);
        report.new_bodies += 1;
        report.released_bodies += 1;
        report.release_ms += now_ms() - start;
    }

    fn observe_haufen_exits(&mut self, report: &mut StepReport) {
        let Some(haufen) = &mut self.haufen else {
            return;
        };
        for body in &mut self.bodies {
            if body.escaped {
                continue;
            }
            let current = *self.physics.bodies[body.handle].position();
            let (min, max) = box_envelope(current, body.size);
            if haufen.basin.outside_aabb(min, max) {
                let mut exit = None;
                for voxel in &body.members {
                    let local = local_meters(voxel.cell, body.origin);
                    match haufen.basin.cell_exit(local, body.previous_pose, current) {
                        Some(Exit::ThroughWall) => {
                            exit = Some(Exit::ThroughWall);
                            break;
                        }
                        Some(kind) => exit = Some(kind),
                        None => {}
                    }
                }
                body.escaped = exit.is_some();
                match exit {
                    Some(Exit::OverWall) => haufen.over_wall += 1,
                    Some(Exit::ThroughWall) => haufen.through_wall += 1,
                    Some(Exit::ThroughFloor) => haufen.through_floor += 1,
                    None => {}
                }
            }
            body.previous_pose = current;
            if !body.escaped {
                report.haufen_height_m = report.haufen_height_m.max(max.y - haufen::FLOOR_TOP);
            }
        }
        report.spawned_haufen_bodies = haufen.spawned;
        report.escaped_over_wall = haufen.over_wall;
        report.escaped_through_wall = haufen.through_wall;
        report.escaped_through_floor = haufen.through_floor;
    }

    fn return_debris(&mut self, work: &mut WorkBudget, report: &mut StepReport) {
        let start = now_ms();
        self.advance_retirement(work, report);
        report.return_ms += now_ms() - start;
    }

    fn advance_retirement(&mut self, work: &mut WorkBudget, report: &mut StepReport) {
        let Some(mut batch) = self
            .retirement_batch
            .take()
            .filter(|batch| self.retirement_batch_valid(batch))
            .or_else(|| self.begin_retirement())
        else {
            return;
        };
        // Sleeping islands leave the contact solver idle. Raster projection can
        // use that headroom while collider construction keeps its own rate.
        let raster_rate = if self.awake_bodies() == 0 { 3 } else { 1 };
        while let Some(member) = batch.members.get(batch.current).copied() {
            let index = self
                .bodies
                .iter()
                .position(|body| body.handle == member.handle)
                .unwrap();
            let staged = |handle| {
                batch
                    .placements
                    .iter()
                    .any(|(planned, _)| planned.handle == handle)
            };
            if self.rests_on_body_without(index, staged) {
                batch.rejected.push(member);
                batch.current += 1;
                continue;
            }
            let body = &self.bodies[index];
            let blockers = self.retirement_blockers(index, staged);
            let mut raster_work = WorkBudget::new(work.remaining() * raster_rate);
            let placement = batch.raster.advance(
                &body.members,
                &body.released_faces,
                body.origin,
                member.pose,
                &self.terrain,
                &batch.staged_cells,
                &blockers,
                &mut raster_work,
            );
            work.charge(raster_work.used().div_ceil(raster_rate));
            let Some(placement) = placement else {
                self.retirement_batch = Some(batch);
                return;
            };
            batch.current += 1;
            batch.raster = retirement::Rasterization::default();
            // Losing a large fraction of the original geometry is a poor
            // approximation of the settled rigid body.
            if placement.terrain.len() * 4 < body.members.len() * 3 {
                batch.rejected.push(member);
                continue;
            }
            batch
                .staged_cells
                .extend(placement.terrain.iter().map(|voxel| voxel.cell));
            for voxel in &placement.terrain {
                let cell = voxel.cell;
                batch
                    .changed_blocks
                    .entry(cell.block())
                    .or_default()
                    .push(cell);
                for (axis, coordinate) in cell.local().0.into_iter().enumerate() {
                    let direction = match coordinate {
                        0 => -1,
                        v if v == WIDTH - 1 => 1,
                        _ => continue,
                    };
                    if self.terrain.contains(cell.offset(axis, direction)) {
                        batch
                            .changed_blocks
                            .entry(cell.block().offset(axis, direction))
                            .or_default();
                    }
                }
            }
            batch.placements.push((member, placement));
        }
        if batch.wakes.is_none() {
            let contacts = self.retirement_contacts(&batch);
            if !contacts.supports_to_keep.is_empty() {
                // Keep the old load path when the raster cannot carry an
                // unconverted sleeper at its current pose. Replan the rest
                // against those unchanged colliders before publishing.
                batch.retained_supports.extend(
                    batch
                        .members
                        .iter()
                        .copied()
                        .filter(|member| contacts.supports_to_keep.contains(&member.handle)),
                );
                batch
                    .members
                    .retain(|member| !contacts.supports_to_keep.contains(&member.handle));
                batch.current = 0;
                batch.staged_cells.clear();
                batch.placements.clear();
                batch.rejected.clear();
                batch.changed_blocks.clear();
                self.retirement_batch = Some(batch);
                return;
            }
            batch.wakes = Some(contacts.wakes);
        }
        let collider_start = now_ms();
        while !batch.changed_blocks.is_empty() {
            if !work.try_charge(STAGED_COLLIDER_BLOCK_UNITS.min(work.limit())) {
                self.retirement_batch = Some(batch);
                report.return_collider_ms += now_ms() - collider_start;
                return;
            }
            let (key, additions) = batch.changed_blocks.pop_first().unwrap();
            let shape =
                terrain_shape_from_cells(key, self.terrain.block_cells(key).chain(additions));
            batch.prepared_shapes.push((key, shape));
        }
        report.return_collider_ms += now_ms() - collider_start;
        for (member, _) in &batch.placements {
            let collider = self.physics.bodies[member.handle].colliders()[0];
            self.physics
                .narrow_phase
                .delegate_collider_change_wake(collider);
        }
        for (member, placement) in batch.placements {
            let index = self
                .bodies
                .iter()
                .position(|body| body.handle == member.handle)
                .unwrap();
            self.bodies[index].return_attempts += 1;
            self.return_body(index, placement, report);
        }
        if report.returned_bodies > 0 {
            self.bodies
                .retain(|body| self.physics.bodies.contains(body.handle));
            let start = now_ms();
            let rebuilt_keys: Vec<_> = batch.prepared_shapes.iter().map(|(key, _)| *key).collect();
            self.install_terrain_colliders(batch.prepared_shapes);
            for key in rebuilt_keys {
                if let Some(&handle) = self.terrain_colliders.get(&key) {
                    self.physics
                        .narrow_phase
                        .delegate_collider_change_wake(handle);
                }
            }
            for handle in batch.wakes.unwrap_or_default() {
                self.physics.wake_up(handle, true);
            }
            report.return_collider_ms += now_ms() - start;
        }
        for member in batch.rejected.into_iter().chain(batch.retained_supports) {
            if let Some(body) = self
                .bodies
                .iter_mut()
                .find(|body| body.handle == member.handle)
            {
                body.return_attempts += 1;
                body.raster_rejected_at = Some(self.terrain_revision);
            }
        }
    }

    fn retirement_contacts(&self, batch: &RetirementBatch) -> RetirementContacts {
        let retiring: HashSet<_> = batch
            .placements
            .iter()
            .map(|(member, _)| self.physics.bodies[member.handle].colliders()[0])
            .collect();
        let mut support_chain = Vec::new();
        let tolerance = self.physics.integration_parameters.allowed_linear_error();
        let wakes = batch
            .nearby
            .iter()
            .filter_map(|member| {
                let body = self
                    .bodies
                    .iter()
                    .find(|body| body.handle == member.handle)?;
                let rigid = &self.physics.bodies[member.handle];
                let collider_handle = rigid.colliders()[0];
                if !rigid.is_sleeping() || retiring.contains(&collider_handle) {
                    return None;
                }
                let collider = &self.physics.colliders[collider_handle];
                let pose = *collider.position();
                let (min, max) = box_envelope(pose, body.size);
                let hull = retirement::Blocker {
                    world_bounds: Aabb::new(min, max),
                    world_to_local: pose.inverse(),
                    voxels: collider.shape().as_voxels().unwrap(),
                    tolerance,
                };
                let overlaps_new_cell = batch.staged_cells.iter().any(|&cell| hull.overlaps(cell));
                for pair in self.physics.contact_pairs_with(collider_handle) {
                    if !pair.has_any_active_contact() {
                        continue;
                    }
                    let first = pair.collider1 == collider_handle;
                    let (other, sign) = if first {
                        (pair.collider2, -1.0)
                    } else {
                        (pair.collider1, 1.0)
                    };
                    if !retiring.contains(&other) {
                        continue;
                    }
                    for manifold in pair.solver_manifolds().iter().filter(|manifold| {
                        sign * manifold.data.normal.y > 0.25
                            && !manifold.data.solver_contacts.is_empty()
                    }) {
                        let upward = manifold.data.normal * sign;
                        let replaced = upward.y >= 0.999
                            && manifold.data.solver_contacts.iter().all(|contact| {
                                let (a, b) = manifold
                                    .data
                                    .solver_contact_world_points(contact, &self.physics.bodies);
                                let witness = if first { b } else { a };
                                let cell = grid_cell_at(witness - Vector::Y * tolerance.max(0.002));
                                let top = (cell.0[1] + 1) as f32 * CELL_SIZE;
                                let occupied = |cell| {
                                    batch.staged_cells.contains(&cell)
                                        || self.terrain.contains(cell)
                                };
                                (top - witness.y).abs() <= tolerance
                                    && occupied(cell)
                                    && !occupied(cell.offset(1, 1))
                            });
                        if !replaced {
                            support_chain.push(other);
                            break;
                        }
                    }
                }
                overlaps_new_cell.then_some(member.handle)
            })
            .collect();
        let mut supports_to_keep = HashSet::new();
        while let Some(collider) = support_chain.pop() {
            let handle = self.physics.colliders[collider].parent().unwrap();
            if supports_to_keep.insert(handle) {
                support_chain.extend(
                    support_contacts(&self.physics, collider)
                        .filter(|other| retiring.contains(other)),
                );
            }
        }
        RetirementContacts {
            wakes,
            supports_to_keep,
        }
    }

    fn begin_retirement(&self) -> Option<RetirementBatch> {
        let mut candidates: Vec<_> = self
            .bodies
            .iter()
            .filter_map(|body| {
                let rigid = &self.physics.bodies[body.handle];
                if !rigid.is_sleeping()
                    || body.members.len() > MAX_RASTERIZED_BODY_CELLS
                    || body.raster_rejected_at == Some(self.terrain_revision)
                    || self.impacts.iter().any(|impact| {
                        matches!(
                            impact.target, Target::Body { id, .. } if id == body.id
                        )
                    })
                {
                    return None;
                }
                let pose = *rigid.position();
                let (min, max) = box_envelope(pose, body.size);
                self.away_from_queued_terrain(min, max).then_some((
                    SleepingMember {
                        id: body.id,
                        handle: body.handle,
                        pose,
                    },
                    Aabb::new(min, max),
                ))
            })
            .collect();
        candidates.sort_unstable_by(|(a, x), (b, y)| {
            x.mins.y.total_cmp(&y.mins.y).then_with(|| a.id.cmp(&b.id))
        });
        let &(first, mut bounds) = candidates.iter().find(|(member, _)| {
            self.bodies.iter().any(|body| {
                body.handle == member.handle
                    && body
                        .sleeping_since
                        .is_some_and(|step| self.step - step >= RETURN_AFTER_STEPS)
            })
        })?;
        let candidate_handles: HashSet<_> =
            candidates.iter().map(|(body, _)| body.handle).collect();
        let mut connected = HashSet::from([first.handle]);
        let mut frontier = VecDeque::from([first.handle]);
        while let Some(handle) = frontier.pop_front() {
            let collider = self.physics.bodies[handle].colliders()[0];
            for pair in self.physics.contact_pairs_with(collider) {
                if !pair.has_any_active_contact() {
                    continue;
                }
                let other = if pair.collider1 == collider {
                    pair.collider2
                } else {
                    pair.collider1
                };
                if let Some(other) = self.physics.colliders[other].parent()
                    && candidate_handles.contains(&other)
                    && connected.insert(other)
                {
                    frontier.push_back(other);
                }
            }
        }
        let members: Vec<_> = candidates
            .into_iter()
            .filter_map(|(body, envelope)| {
                if connected.contains(&body.handle) {
                    bounds.mins = bounds.mins.min(envelope.mins);
                    bounds.maxs = bounds.maxs.max(envelope.maxs);
                    Some(body)
                } else {
                    None
                }
            })
            .collect();
        let nearby = self.retirement_nearby(bounds);
        Some(RetirementBatch {
            members,
            nearby,
            bounds,
            terrain_revision: self.terrain_revision,
            current: 0,
            raster: retirement::Rasterization::default(),
            staged_cells: HashSet::new(),
            placements: Vec::new(),
            rejected: Vec::new(),
            changed_blocks: BTreeMap::new(),
            prepared_shapes: Vec::new(),
            wakes: None,
            retained_supports: Vec::new(),
        })
    }

    fn retirement_batch_valid(&self, batch: &RetirementBatch) -> bool {
        let margin = Vector::splat(retirement::PLACEMENT_MARGIN + CELL_SIZE);
        let min = grid_cell_at(batch.bounds.mins - margin).block();
        let max = grid_cell_at(batch.bounds.maxs + margin).block();
        let blocks = crate::structure::cells(
            min,
            Cell(std::array::from_fn(|axis| max.0[axis] - min.0[axis] + 1)),
        );
        if blocks
            .into_iter()
            .any(|key| self.terrain_block_revision(key) > batch.terrain_revision)
            || !self.away_from_queued_terrain(batch.bounds.mins, batch.bounds.maxs)
            || !batch.members.iter().all(|member| {
                self.physics
                    .bodies
                    .get(member.handle)
                    .is_some_and(|rigid| rigid.is_sleeping() && *rigid.position() == member.pose)
            })
        {
            return false;
        }
        let nearby = self.retirement_nearby(batch.bounds);
        nearby.len() == batch.nearby.len()
            && nearby
                .iter()
                .zip(&batch.nearby)
                .all(|(a, b)| a.id == b.id && a.pose == b.pose)
    }

    fn retirement_nearby(&self, bounds: Aabb) -> Vec<SleepingMember> {
        let margin = Vector::splat(retirement::PLACEMENT_MARGIN + CELL_SIZE);
        let mut nearby: Vec<_> = self
            .bodies
            .iter()
            .filter_map(|body| {
                let rigid = self.physics.bodies.get(body.handle)?;
                let pose = *rigid.position();
                let (min, max) = box_envelope(pose, body.size);
                (0..3)
                    .all(|axis| {
                        bounds.mins[axis] - margin[axis] <= max[axis]
                            && min[axis] <= bounds.maxs[axis] + margin[axis]
                    })
                    .then_some(SleepingMember {
                        id: body.id,
                        handle: body.handle,
                        pose,
                    })
            })
            .collect();
        nearby.sort_unstable_by_key(|member| member.id);
        nearby
    }

    fn away_from_queued_terrain(&self, min: Vector, max: Vector) -> bool {
        if self.queued_blocks.is_empty() {
            return true;
        }
        // Include the rerasterization search radius and one adjacent cell.
        // A returning cell must not anchor to or weld onto a queued piece.
        let margin = Vector::splat(retirement::PLACEMENT_MARGIN + CELL_SIZE);
        let block_at = |position: Vector| {
            Cell(
                (position / CELL_SIZE)
                    .floor()
                    .to_array()
                    .map(|value| value as i32),
            )
            .block()
        };
        let min = block_at(min - margin);
        let max = block_at(max + margin);
        !self
            .queued_blocks
            .iter()
            .any(|block| (0..3).all(|axis| (min.0[axis]..=max.0[axis]).contains(&block.0[axis])))
    }

    fn return_body(&mut self, index: usize, placement: Placement, report: &mut StepReport) {
        if self.damage.search.is_some() || self.damage.stability.is_some() {
            let cells: Vec<_> = placement.terrain.iter().map(|voxel| voxel.cell).collect();
            let blocks = cells
                .iter()
                .flat_map(|&cell| {
                    std::iter::once(cell.block())
                        .chain(neighbors(cell).map(|(neighbor, _)| neighbor.block()))
                })
                .collect();
            self.damage.invalidate(&cells, &blocks);
        }
        let body = &self.bodies[index];
        let rigid = &self.physics.bodies[body.handle];
        let center = rigid.center_of_mass();
        let before = Stock {
            cells: body.members.len(),
            mass_kg: body.mass_kg,
        };
        let body_id = body.id;
        self.remove_fragment(body_id, body.handle);
        for &voxel in &placement.terrain {
            self.terrain.weld_insert(voxel);
            self.dirty_blocks.insert(voxel.cell.block());
        }
        self.terrain.apply(&Changes {
            released_faces: placement.released_faces,
            ..Changes::default()
        });
        let unplaced = Stock::from_voxels(&placement.particles);
        let (particles, removed) = if unplaced.cells >= DEFAULT_PARTICLE_THRESHOLD {
            self.direct_removed.add(unplaced);
            (Stock::default(), unplaced)
        } else {
            if unplaced.cells > 0 {
                self.publish_particle(&placement.particles, center, Vector::ZERO, report);
            }
            (unplaced, Stock::default())
        };
        let transfer = self.return_stats.record(
            body_id,
            before,
            Stock::from_voxels(&placement.terrain),
            particles,
            removed,
        );
        report.return_transfer = Some(transfer);
        report.return_transfers.push(transfer);
        report.returned_bodies += 1;
    }

    fn rests_on_body(&self, index: usize) -> bool {
        self.rests_on_body_without(index, |_| false)
    }

    fn rests_on_body_without(
        &self,
        index: usize,
        staged: impl Fn(RigidBodyHandle) -> bool,
    ) -> bool {
        let rigid = &self.physics.bodies[self.bodies[index].handle];
        let collider = rigid.colliders()[0];
        let mut body_support = false;
        for other in support_contacts(&self.physics, collider) {
            if self
                .physics
                .colliders
                .get(other)
                .is_some_and(|other| other.parent().is_none_or(&staged))
            {
                return false;
            }
            body_support = true;
        }
        body_support
    }

    fn plan_retirement(&self, index: usize) -> Placement {
        let body = &self.bodies[index];
        let pose = *self.physics.bodies[body.handle].position();
        let blockers = self.retirement_blockers(index, |_| false);
        retirement::rasterize(
            &body.members,
            &body.released_faces,
            body.origin,
            pose,
            &self.terrain,
            &blockers,
        )
    }

    fn retirement_blockers(
        &self,
        index: usize,
        staged: impl Fn(RigidBodyHandle) -> bool,
    ) -> Vec<retirement::Blocker<'_>> {
        let body = &self.bodies[index];
        let pose = *self.physics.bodies[body.handle].position();
        let (min, max) = box_envelope(pose, body.size);
        let margin = Vector::splat(retirement::PLACEMENT_MARGIN);
        self.bodies
            .iter()
            .enumerate()
            .filter(|(other_index, other)| *other_index != index && !staged(other.handle))
            .filter_map(|(_, other)| {
                let rigid = self.physics.bodies.get(other.handle)?;
                let collider = &self.physics.colliders[rigid.colliders()[0]];
                let pose = *collider.position();
                let (other_min, other_max) = box_envelope(pose, other.size);
                (0..3)
                    .all(|axis| {
                        min[axis] - margin[axis] < other_max[axis]
                            && other_min[axis] < max[axis] + margin[axis]
                    })
                    .then(|| retirement::Blocker {
                        world_bounds: Aabb::new(other_min, other_max),
                        world_to_local: pose.inverse(),
                        voxels: collider
                            .shape()
                            .as_voxels()
                            .expect("fragment voxel collider"),
                        tolerance: self.physics.integration_parameters.allowed_linear_error(),
                    })
            })
            .collect()
    }

    pub fn retirement_diagnostics(&self) -> Vec<BodyRetirementStatus> {
        let mut diagnostics: Vec<_> = self
            .bodies
            .iter()
            .enumerate()
            .map(|(index, body)| {
                let rigid = &self.physics.bodies[body.handle];
                let sleeping = rigid.is_sleeping();
                let sleeping_steps = body.sleeping_since.map_or(0, |start| self.step - start);
                let center_meters = rigid.center_of_mass().to_array();
                let outside_terrain = center_meters
                    .iter()
                    .zip(sprengplatz::SIZE_CELLS)
                    .any(|(&value, size)| !(0.0..size as f32 * CELL_SIZE).contains(&value));
                let placement = (body.members.len() <= MAX_RASTERIZED_BODY_CELLS)
                    .then(|| self.plan_retirement(index));
                let supporting_body = self.rests_on_body(index);
                let status = if !sleeping {
                    "awake"
                } else if sleeping_steps < RETURN_AFTER_STEPS {
                    "sleepTime"
                } else if body.members.len() > MAX_RASTERIZED_BODY_CELLS {
                    "retainedLargeBody"
                } else if body.raster_rejected_at == Some(self.terrain_revision) {
                    "retainedRasterGeometry"
                } else if supporting_body {
                    "waitingForSupportingBody"
                } else {
                    "waitingForBudget"
                };
                BodyRetirementStatus {
                    body_id: body.id,
                    cells: body.members.len(),
                    center_meters,
                    outside_terrain,
                    sleeping,
                    sleeping_steps,
                    eligible_seconds: rigid.activation().time_since_can_sleep,
                    speed_mps: rigid.linvel().length(),
                    rotation_speed_radps: rigid.angvel().length(),
                    return_attempts: body.return_attempts,
                    supporting_body,
                    status,
                    placement_terrain_cells: placement.as_ref().map_or(0, |p| p.terrain.len()),
                    placement_no_room_cells: placement.as_ref().map_or(0, |p| p.no_room_cells),
                    placement_unsupported_cells: placement
                        .as_ref()
                        .map_or(0, |p| p.particles.len() - p.no_room_cells),
                }
            })
            .collect();
        diagnostics.sort_unstable_by_key(|body| body.body_id);
        diagnostics
    }

    pub fn bodies(&self) -> BodyStates {
        self.bodies
            .iter()
            .map(|body| {
                let rigid = &self.physics.bodies[body.handle];
                let pose = rigid.position();
                BodyState {
                    id: body.id,
                    position: pose.translation.to_array(),
                    rotation: pose.rotation.to_array(),
                    sleeping: rigid.is_sleeping(),
                }
            })
            .collect()
    }

    pub fn take_changes(&mut self) -> WorldChanges {
        let blocks = std::mem::take(&mut self.dirty_blocks)
            .into_iter()
            .filter_map(|key| {
                let bits = changed_block_bits(&self.terrain, &self.published_block_bits, key)?;
                if bits == [0; 512] {
                    self.published_block_bits.remove(&key);
                } else {
                    self.published_block_bits.insert(key, bits);
                }
                Some(BlockChange { key: key.0, bits })
            })
            .collect();
        WorldChanges {
            blocks,
            material_blocks: self.terrain.take_material_blocks(),
            body_materials: std::mem::take(&mut self.new_body_materials),
            new_bodies: std::mem::take(&mut self.new_bodies),
            removed_ids: std::mem::take(&mut self.removed_ids),
            particles: std::mem::take(&mut self.particles),
        }
    }

    fn refresh_terrain_colliders(&mut self, changed: impl Iterator<Item = Cell>) {
        let mut rebuild = BTreeSet::new();
        for cell in changed {
            self.dirty_blocks.insert(cell.block());
            self.collect_collider_blocks(cell, &mut rebuild);
        }
        self.rebuild_terrain_colliders(rebuild);
    }

    fn collect_collider_blocks(&self, cell: Cell, rebuild: &mut BTreeSet<Cell>) {
        let key = cell.block();
        rebuild.insert(key);
        for (axis, value) in cell.local().0.into_iter().enumerate() {
            let neighbor = match value {
                0 => key.offset(axis, -1),
                v if v == WIDTH - 1 => key.offset(axis, 1),
                _ => continue,
            };
            let neighbor_cell = cell.offset(axis, if value == 0 { -1 } else { 1 });
            if self.terrain.contains(neighbor_cell) {
                rebuild.insert(neighbor);
            }
        }
    }

    fn rebuild_terrain_colliders(&mut self, rebuild: BTreeSet<Cell>) {
        // In the pinned Parry build, deleting the last voxel in an internal
        // chunk can panic during BVH removal. Rebuild from final occupancy.
        let shapes = rebuild
            .into_iter()
            .map(|key| (key, terrain_shape(&self.terrain, key)))
            .collect();
        self.install_terrain_colliders(shapes);
    }

    fn install_terrain_colliders(&mut self, shapes: Vec<(Cell, Option<SharedShape>)>) {
        self.terrain_revision += u64::from(!shapes.is_empty());
        let rebuild: BTreeSet<_> = shapes.iter().map(|(key, _)| *key).collect();
        if let Some(plan) = &mut self.large_release {
            plan.terrain_shapes.retain(|(key, _)| {
                if rebuild.contains(key) {
                    plan.blocks.insert(*key);
                    false
                } else {
                    true
                }
            });
        }
        for (key, shape) in shapes {
            self.terrain_block_revisions
                .insert(key, self.terrain_revision);
            match (self.terrain_colliders.get(&key).copied(), shape) {
                (Some(handle), Some(shape)) => self.physics.colliders[handle].set_shape(shape),
                (None, Some(shape)) => {
                    let collider = ColliderBuilder::new(shape)
                        .translation(local_meters(key.origin(), WORLD_ORIGIN))
                        .friction(0.8);
                    self.terrain_colliders
                        .insert(key, self.physics.colliders.insert(collider));
                }
                (Some(handle), None) => {
                    self.physics.remove_collider(handle);
                    self.terrain_colliders.remove(&key);
                }
                (None, None) => {}
            }
        }
        // A changed boundary also needs fresh flags on its neighbor. All
        // other seams keep their occupancy and can be joined as at startup.
        for &key in &rebuild {
            for axis in 0..3 {
                for direction in [-1, 1] {
                    let neighbor = key.offset(axis, direction);
                    if direction == -1 && rebuild.contains(&neighbor) {
                        continue;
                    }
                    if rebuild.contains(&neighbor) {
                        join_terrain_colliders(
                            &mut self.physics,
                            &self.terrain_colliders,
                            key,
                            neighbor,
                        );
                    } else {
                        self.join_rebuilt_to_unchanged(key, neighbor);
                    }
                }
            }
        }
    }

    fn join_rebuilt_to_unchanged(&mut self, key: Cell, neighbor: Cell) {
        let (Some(&first), Some(&second)) = (
            self.terrain_colliders.get(&key),
            self.terrain_colliders.get(&neighbor),
        ) else {
            return;
        };
        // Parry's seam operation mutates both shapes. The unchanged side
        // already has correct face flags and may support sleeping bodies.
        let mut unchanged = self.physics.colliders[second].shared_shape().clone();
        let first = self.physics.colliders[first]
            .shape_mut()
            .as_voxels_mut()
            .unwrap();
        let unchanged = unchanged.make_mut().as_voxels_mut().unwrap();
        join_voxel_faces(
            first,
            unchanged,
            grid_offset(neighbor.origin(), key.origin()),
        );
    }

    fn insert_fragment(
        &mut self,
        fragment: PreparedFragment,
        mut cells: Vec<Voxel>,
        pose: Pose,
        velocity: Vector,
    ) -> RigidBodyHandle {
        assert!(self.resident_slots() > 0, "threaded resident body limit exceeded");
        cells.sort_unstable_by_key(|voxel| voxel.cell.order_zyx());
        let mass = precise_inertia(fragment.mass);
        let mut body = RigidBodyBuilder::dynamic()
            .pose(pose)
            .linvel(velocity)
            .ccd_enabled(self.haufen.is_some())
            .gyroscopic_forces_enabled(false)
            .additional_mass_properties(mass);
        if self.haufen.is_none() {
            // Damp residual rolling in loaded voxel contacts so the whole
            // pile can reach Rapier's normal sleep state.
            body = body
                .linear_damping(0.35)
                .angular_damping(debris_angular_damping(cells.len()));
        }
        let (handle, _) = self.physics.insert(body, fragment.collider);
        if self.haufen.is_none() {
            // Voxel contact corrections can keep an otherwise still island
            // awake. Use one cell per second as Rapier's linear sleep scale.
            self.physics.bodies[handle]
                .activation_mut()
                .normalized_linear_threshold = CELL_SIZE;
        }
        let id = self.next_body_id;
        self.next_body_id = id.checked_add(1).expect("fragment ID range");
        if self.terrain.tracks_material_changes() {
            self.new_body_materials.extend(cells.iter().map(|voxel| voxel.material_id));
        }
        self.new_bodies.push(NewBody {
            id,
            origin: fragment.origin.0,
            cells: cells
                .iter()
                .map(|voxel| grid_offset(voxel.cell, fragment.origin).to_array())
                .collect(),
        });
        self.bodies.push(FragmentBody {
            id,
            handle,
            origin: fragment.origin,
            members: cells,
            released_faces: fragment.released_faces,
            mass_kg: fragment.mass.total_mass_kg,
            sleeping_since: None,
            return_attempts: 0,
            raster_rejected_at: None,
            size: fragment.size,
            previous_pose: pose,
            previous_center: self.physics.bodies[handle].center_of_mass(),
            center_drift_per_step: Vector::ZERO,
            quiet_contact_steps: 0,
            last_active_contact: None,
            contact_drift_mm_per_second: 0.0,
            escaped: false,
        });
        handle
    }
}

fn changed_block_bits(
    terrain: &Terrain,
    published: &HashMap<Cell, [u8; 512]>,
    key: Cell,
) -> Option<[u8; 512]> {
    let bits = terrain.block_bits(key);
    (bits != *published.get(&key).unwrap_or(&[0; 512])).then_some(bits)
}

fn debris_angular_damping(cells: usize) -> f32 {
    let volume_m3 = cells as f32 * CELL_SIZE.powi(3);
    4.0 / volume_m3.cbrt().max(1.0)
}

fn support_contacts(
    physics: &PhysicsWorld,
    collider: ColliderHandle,
) -> impl Iterator<Item = ColliderHandle> + '_ {
    physics
        .contact_pairs_with(collider)
        .filter_map(move |pair| {
            let (other, sign) = if pair.collider1 == collider {
                (pair.collider2, -1.0)
            } else {
                (pair.collider1, 1.0)
            };
            (pair.has_any_active_contact()
                && pair
                    .solver_manifolds()
                    .iter()
                    .any(|manifold| sign * manifold.data.normal.y > 0.25))
            .then_some(other)
        })
}

fn pose_delta_mm_per_second(before: Pose, after: Pose, size: Vector) -> f32 {
    let translation = (after.translation - before.translation).length();
    let a = before.rotation.to_array();
    let b = after.rotation.to_array();
    let sign = if (0..4).map(|axis| a[axis] * b[axis]).sum::<f32>() < 0.0 {
        -1.0
    } else {
        1.0
    };
    let quaternion_delta = (0..4)
        .map(|axis| (a[axis] - sign * b[axis]).powi(2))
        .sum::<f32>()
        .sqrt();
    (translation + 2.0 * quaternion_delta * size.length()) * 60_000.0
}

fn grid_cell_at(position: Vector) -> Cell {
    Cell((position / CELL_SIZE).floor().to_array().map(|v| v as i32))
}

fn surface_voxel(position: Vector, material_at: impl Fn(Cell) -> Option<u8>) -> Option<(Cell, u8)> {
    let cell = grid_cell_at(position);
    if let Some(material) = material_at(cell) {
        return Some((cell, material));
    }
    crate::structure::cells(Cell(cell.0.map(|v| v - 1)), Cell([3; 3]))
        .filter_map(|candidate| material_at(candidate).map(|material| (candidate, material)))
        .min_by(|(a, _), (b, _)| {
            let distance = |cell| {
                let center = local_meters(cell, WORLD_ORIGIN) + Vector::splat(CELL_SIZE * 0.5);
                (center - position).length_squared()
            };
            distance(*a).total_cmp(&distance(*b))
        })
}

fn floor_penetration(
    terrain: &Terrain,
    voxels: &Voxels,
    pose: Pose,
    size: Vector,
    mut depth: f32,
) -> f32 {
    const FLOOR_TOP: f32 = 2.0 * CELL_SIZE;
    let (min, max) = box_envelope(pose, size);
    let query_top = FLOOR_TOP - depth.max(0.002);
    if min.y >= query_top {
        return depth;
    }
    let local_query = Aabb::new(min, Vector::new(max.x, max.y.min(query_top), max.z))
        .transform_by(&pose.inverse());
    let corner_offsets: [Vector; 8] = std::array::from_fn(|corner| {
        pose.rotation
            * Vector::from_array(std::array::from_fn(|axis| {
                if corner & (1 << axis) == 0 {
                    -CELL_SIZE * 0.5
                } else {
                    CELL_SIZE * 0.5
                }
            }))
    });
    for voxel in voxels.voxels_intersecting_local_aabb(&local_query) {
        let center = pose * voxel.center;
        for offset in corner_offsets {
            let point = center + offset;
            if point.y >= FLOOR_TOP - depth {
                continue;
            }
            let column = Cell([
                (point.x / CELL_SIZE).floor() as i32,
                1,
                (point.z / CELL_SIZE).floor() as i32,
            ]);
            if terrain.contains(column) {
                depth = depth.max(FLOOR_TOP - point.y);
            } else if terrain.contains(column.offset(1, -1)) {
                depth = depth.max(CELL_SIZE - point.y);
            }
        }
    }
    depth
}

fn box_envelope(pose: Pose, size: Vector) -> (Vector, Vector) {
    let half = size * 0.5;
    let center = pose * half;
    let r = pose.rotation;
    let radius = (r * Vector::X).abs() * half.x
        + (r * Vector::Y).abs() * half.y
        + (r * Vector::Z).abs() * half.z;
    (center - radius, center + radius)
}

fn fragment_distance(fragment: &[Voxel], centers: &[Cell]) -> i32 {
    fragment
        .iter()
        .flat_map(|voxel| {
            centers.iter().map(move |center| {
                (0..3)
                    .map(|axis| (voxel.cell.0[axis] - center.0[axis]).pow(2))
                    .sum::<i32>()
            })
        })
        .min()
        .unwrap_or(0)
}

fn fragment_center(cells: &[Voxel]) -> Vector {
    let origin = bounds(cells).min;
    let mass = mass_from_cells(cells, origin);
    local_meters(origin, WORLD_ORIGIN) + Vector::from_array(mass.center.map(|m| m as f32))
}

fn fragment_velocity(cells: &[Voxel], impulses: &[SphereImpulse]) -> Vector {
    if impulses.is_empty() {
        return Vector::ZERO;
    }
    let center = fragment_center(cells);
    let mut velocity = Vector::ZERO;
    for impulse in impulses {
        let delta = center - impulse.center;
        let attenuation = (1.0 - delta.length() / impulse.reach).max(0.0);
        velocity += delta.normalize_or_zero() * (attenuation * impulse.speed);
    }
    velocity
}

fn terrain_shape(terrain: &Terrain, key: Cell) -> Option<SharedShape> {
    terrain_shape_from_cells(key, terrain.block_cells(key))
}

fn release_work_charge(makes_body: bool, awake: usize, cells: usize, blocks: usize) -> usize {
    let fragment_cost = if makes_body {
        220 + 5 * awake + cells
    } else {
        60 + cells.div_ceil(4)
    };
    fragment_cost + blocks * COLLIDER_BLOCK_UNITS
}

fn release_contact_faces(terrain: &Terrain, members: &[Voxel]) -> usize {
    members
        .iter()
        .map(|voxel| {
            neighbors(voxel.cell)
                .filter(|(cell, _)| {
                    terrain.contains(*cell)
                        && members
                            .binary_search_by_key(&cell.order_zyx(), |voxel| voxel.cell.order_zyx())
                            .is_err()
                })
                .count()
        })
        .sum()
}

fn cells_by_block(cells: impl Iterator<Item = Cell>) -> BTreeMap<Cell, Vec<Cell>> {
    let mut blocks = BTreeMap::<Cell, Vec<Cell>>::new();
    for cell in cells {
        blocks.entry(cell.block()).or_default().push(cell);
    }
    blocks
}

fn terrain_shape_from_cells(key: Cell, cells: impl Iterator<Item = Cell>) -> Option<SharedShape> {
    let origin = key.origin();
    let grid: Vec<_> = cells.map(|cell| grid_offset(cell, origin)).collect();
    (!grid.is_empty()).then(|| SharedShape::voxels(Vector::splat(CELL_SIZE), &grid))
}

fn join_terrain_colliders(
    physics: &mut PhysicsWorld,
    colliders: &HashMap<Cell, ColliderHandle>,
    key: Cell,
    neighbor: Cell,
) {
    let (Some(&first), Some(&second)) = (colliders.get(&key), colliders.get(&neighbor)) else {
        return;
    };
    let (first, second) = physics.colliders.get_pair_mut(first, second);
    let first = first.unwrap().shape_mut().as_voxels_mut().unwrap();
    let second = second.unwrap().shape_mut().as_voxels_mut().unwrap();
    join_voxel_faces(first, second, grid_offset(neighbor.origin(), key.origin()));
}

fn join_voxel_faces(first: &mut Voxels, second: &mut Voxels, shift: IVector) {
    let axis = (0..3).find(|&axis| shift[axis] != 0).unwrap();
    let first_cell = if shift[axis] > 0 { WIDTH - 1 } else { 0 };
    let mut local = IVector::ZERO;
    local[axis] = first_cell;
    for i in 0..WIDTH {
        local[(axis + 1) % 3] = i;
        for j in 0..WIDTH {
            local[(axis + 2) % 3] = j;
            first.propagate_voxel_change(second, local, shift);
        }
    }
}

fn precise_inertia(mass: Mass) -> MassProperties {
    let [xx, yy, zz, xy, xz, yz] = mass.inertia;
    let mut axes = Matrix3::new(xx, xy, xz, xy, yy, yz, xz, yz, zz).symmetric_eigen();
    if axes.eigenvectors.determinant() < 0.0 {
        axes.eigenvectors.swap_columns(1, 2);
        axes.eigenvalues.swap_rows(1, 2);
    }
    let basis = Matrix::from_cols_array(&std::array::from_fn(|i| {
        axes.eigenvectors.as_slice()[i] as f32
    }));
    MassProperties::with_principal_inertia_frame(
        Vector::from_array(mass.center.map(|v| v as f32)),
        mass.total_mass_kg as f32,
        Vector::from_array(std::array::from_fn(|i| axes.eigenvalues[i] as f32)),
        Rotation::from_mat3(&basis).normalize(),
    )
}

fn grid_offset(cell: Cell, origin: Cell) -> IVector {
    IVector::from_array(std::array::from_fn(|axis| cell.0[axis] - origin.0[axis]))
}

pub(crate) fn local_meters(cell: Cell, origin: Cell) -> Vector {
    Vector::from_array(
        grid_offset(cell, origin)
            .to_array()
            .map(|v| v as f32 * CELL_SIZE),
    )
}

#[cfg(test)]
mod ownership_tests;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lagoon_returns_an_error_for_an_isolated_floating_rock() {
        let [width, _, depth] = sprengplatz::SIZE_CELLS;
        let mut data = vec![0; (width * depth) as usize];
        data.extend_from_slice(b"LGN\x01");
        data.extend_from_slice(&0_u32.to_le_bytes());
        data.extend_from_slice(&[1, 2]);
        assert_eq!(
            World::lagoon(0, &data).err(),
            Some("lagoon terrain has unstable initial geometry")
        );
    }

    #[test]
    fn audit_beam_rechecks_the_seventeen_cell_remainder_under_budget() {
        let mut world = World::new(WorldConfig {
            terrain: TerrainKind::Bauwerk(crate::BuildingScene::Hall),
            seed: 17_845_293,
            haufen_count: 200,
        });
        // A separate island reproduces the audit coordinates exactly.
        let mut fixture_cells = Vec::new();
        for (x, y, width, material_id) in [
            (13, 0, 19, 1),
            (22, 1, 1, 4),
            (22, 2, 1, 4),
            (13, 3, 19, 4),
            (22, 4, 1, 4),
        ] {
            for cell in crate::structure::cells(Cell([x, y, 0]), Cell([width, 1, 1])) {
                world.terrain.insert(Voxel { cell, material_id });
                fixture_cells.push(cell);
            }
        }
        world.initial_stock = world.terrain.stock();
        let trigger = Cell([22, 4, 0]);
        world.direct_removed.record(Voxel {
            cell: trigger,
            material_id: 4,
        });
        world.damage.applied = world.terrain.apply(&Changes {
            removed: vec![trigger],
            released_faces: vec![],
        });
        world.refresh_terrain_colliders(fixture_cells.into_iter());
        world.take_changes();
        let mut releases = Vec::new();
        let mut particles = Vec::new();
        let mut bodies = Vec::new();
        let mut finished = false;
        for _ in 0..100 {
            // Keep the 16-unit audit slice. Only an already queued physics handoff
            // gets the normal 6 ms transfer budget.
            let limit = if world.release_queue.is_empty() {
                16
            } else {
                6_000
            };
            world.limits.work_budget_ms = limit as f64 / 1_000.0;
            let report = world.step();
            assert!(report.work_units <= limit);
            assert_eq!(
                report.initial_cells,
                report.terrain_cells + report.body_cells + report.particle_cells + 1
            );
            assert!(
                (report.initial_mass_kg
                    - report.terrain_mass_kg
                    - report.body_mass_kg
                    - report.particle_mass_kg
                    - report.direct_removed_mass_kg)
                    .abs()
                    < 1e-8
            );
            if report.stability_released_cells > 0 {
                releases.push(report.stability_released_cells);
            }
            let changes = world.take_changes();
            particles.extend(changes.particles.iter().map(|piece| piece.cell_count));
            bodies.extend(changes.new_bodies.iter().map(|piece| piece.cells.len()));
            if report.connectivity_pending == 0 && report.release_queue_length == 0 {
                assert_eq!(report.fragment_cells_total, 21);
                finished = true;
                break;
            }
        }
        assert!(
            finished,
            "the connected remainder must reach a fixed point and transfer"
        );
        assert_eq!(releases, [4, 17]);
        particles.sort_unstable();
        bodies.sort_unstable();
        assert_eq!(particles, [1, 3]);
        assert_eq!(bodies, [8, 9]);
    }

    #[test]
    fn a_local_hall_roof_hole_does_not_release_distant_roof_cells() {
        let mut world = World::new(WorldConfig {
            terrain: TerrainKind::Halle,
            seed: sprengplatz::DEFAULT_SEED,
            haufen_count: 200,
        });
        world.submit(Edit::Cut { cell: [80, 38, 64] });
        let mut finished = false;
        for _ in 0..350 {
            let report = world.step();
            assert_eq!(report.stability_released_cells, 0);
            for piece in world
                .release_queue
                .iter()
                .map(|piece| &piece.members)
                .chain(world.bodies.iter().map(|piece| &piece.members))
            {
                assert!(piece.iter().all(|voxel| {
                    let [x, y, z] = voxel.cell.0;
                    (79..85).contains(&x) && (37..43).contains(&y) && (63..69).contains(&z)
                }));
            }
            if report.connectivity_pending == 0 && report.release_queue_length == 0 {
                assert_eq!(report.direct_removed_cells_total, 64);
                finished = true;
                break;
            }
        }
        assert!(finished);
        for x in [24, 135] {
            for z in [8, 119] {
                assert!(world.terrain.contains(Cell([x, 38, z])));
            }
        }
    }

    #[test]
    fn waking_a_neighbor_preserves_the_awake_parents_slot_for_its_largest_child() {
        let mut world = World::new(WorldConfig {
            terrain: TerrainKind::Halle,
            seed: sprengplatz::DEFAULT_SEED,
            haufen_count: 200,
        });
        world.limits.active_limit = 1;
        let parent: Vec<_> = crate::structure::cells(Cell([0; 3]), Cell([16, 2, 16]))
            .map(|cell| Voxel {
                cell,
                material_id: einsturz::MASONRY,
            })
            .collect();
        world.initial_stock.add(Stock::from_voxels(&parent));
        world.insert_fragment(
            PreparedFragment::new(&parent),
            parent,
            Pose::from_translation(Vector::Y * 20.0),
            Vector::ZERO,
        );
        let neighbor = vec![Voxel {
            cell: Cell([0; 3]),
            material_id: einsturz::MASONRY,
        }];
        world.initial_stock.add(Stock::from_voxels(&neighbor));
        let handle = world.insert_fragment(
            PreparedFragment::new(&neighbor),
            neighbor,
            Pose::from_translation(Vector::new(10.0, 20.0, 0.0)),
            Vector::ZERO,
        );
        world.physics.bodies[handle].sleep();
        assert_eq!(world.awake_bodies(), 1);
        world.physics.wake_up(handle, true);
        assert_eq!(world.awake_bodies(), 2);
        world.take_changes();
        world.impacts.push_back(PendingImpact {
            target: Target::Body {
                id: 1,
                cell: Cell([4, 0, 4]),
            },
            force_n: 1.0e6,
            energy_j_kg: 50.0,
        });
        world.step();
        let fragments = &world.prepared_body_impact.as_ref().unwrap().split.fragments;
        let expected = fragments.iter().map(Vec::len).max().unwrap();
        assert!(fragments.iter().filter(|cells| cells.len() >= 8).count() > 1);
        let report = world.step();
        let changes = world.take_changes();
        assert_eq!(report.reused_awake_parent_slots, 1);
        assert_eq!(changes.removed_ids, [1]);
        assert_eq!(changes.new_bodies.len(), 1);
        assert_eq!(changes.new_bodies[0].cells.len(), expected);
        assert_eq!(
            changes
                .particles
                .iter()
                .map(|p| p.cell_count as usize)
                .sum::<usize>()
                + expected,
            512
        );
    }

    #[test]
    #[should_panic(expected = "key not present")]
    fn pinned_parry_panics_when_two_internal_chunks_are_emptied() {
        // Each cell belongs to a different 8³ internal Parry chunk.
        // Deleting both exposes the BVH leaf-index bug with no Hestia state.
        let cells = [IVector::ZERO, IVector::new(8, 0, 0)];
        let mut shape = SharedShape::voxels(Vector::splat(CELL_SIZE), &cells);
        let voxels = shape.make_mut().as_voxels_mut().unwrap();
        for cell in cells {
            voxels.set_voxel(cell, false);
        }
    }

    #[test]
    fn cut_preserves_ownership_and_mass_through_release_and_return() {
        {
            let mut world = World::new(WorldConfig {
                terrain: TerrainKind::Sprengplatz,
                seed: sprengplatz::DEFAULT_SEED,
                haufen_count: 200,
            });
            world.take_changes();
            let initial_cells = world.terrain.occupied();
            world.submit(Edit::Cut {
                cell: sprengplatz::CUT_CELL,
            });
            assert!(world.take_changes().blocks.is_empty());
            assert!(world.bodies().is_empty());
            let report = world.step();
            assert_eq!((report.removed_cells, report.new_bodies), (64, 0));
            assert_eq!(world.terrain.occupied(), initial_cells - 64);
            let mut released = false;
            for _ in 0..60 {
                if world.step().new_bodies == 1 {
                    released = true;
                    break;
                }
                assert_eq!(world.terrain.occupied(), initial_cells - 64);
            }
            assert!(released);
            let changes = world.take_changes();
            let fragment = &changes.new_bodies[0];
            let id = fragment.id;
            assert_eq!(world.terrain.occupied(), initial_cells - 64 - 384);
            assert_eq!(fragment.cells.len(), 384);
            assert_eq!(fragment.origin, [34, 36, 34]);
            for local in &fragment.cells {
                let cell = Cell(std::array::from_fn(|axis| {
                    fragment.origin[axis] + local[axis]
                }));
                assert!(!world.terrain.contains(cell));
            }
            let rigid = &world.physics.bodies[world.bodies[0].handle];
            // A solid 1 x 0.75 x 1 m fragment at 2400 kg/m³.
            assert!((rigid.mass() - 1800.0).abs() < 0.001);
            let center = rigid.local_center_of_mass();
            assert!((center - Vector::new(0.5, 0.375, 0.5)).length() < 1e-6);

            for _ in 0..14 {
                world.step();
            }
            assert!(world.bodies()[0].position[1] < 4.25);
            for _ in 15..90 {
                if world.bodies()[0].sleeping {
                    break;
                }
                world.step();
            }
            let settled = &world.bodies()[0];
            assert!(settled.sleeping);
            assert!((3.97..=4.03).contains(&settled.position[1]));
            let returned = (0..190).any(|_| world.step().returned_bodies == 1);
            assert!(returned, "the sleeping overhang must return to terrain");
            assert!(world.bodies().is_empty());
            assert_eq!(world.terrain.occupied(), initial_cells - 64);
            let returned = world.take_changes();
            assert_eq!(returned.removed_ids, [id]);
            assert!(!returned.blocks.is_empty());

            // Remove one corner. The opposite corner still touches the floor,
            // but the returned stone has no tensile bonds to that floor.
            let far_corner = Cell([41, 32, 41]);
            assert!(world.terrain.contains(far_corner));
            world.submit(Edit::Cut { cell: [34, 32, 34] });
            for _ in 0..60 {
                world.step();
                if world
                    .bodies
                    .iter()
                    .any(|body| contains_member(&body.members, far_corner))
                {
                    assert!(!world.terrain.contains(far_corner));
                    eprintln!("return and cut: {id} returned, opposite corner {far_corner:?} detached on step {}", world.step);
                    return;
                }
            }
            panic!("the far corner stayed welded to the ground after the follow-up cut");
        }
    }

    #[test]
    fn building_stays_whole_until_contact_then_fractures_with_exact_balance() {
        for (terrain, removed, original) in [
            (
                TerrainKind::Halle,
                einsturz::HALL_SUPPORT_CELLS,
                einsturz::HALL_ROOF_CELLS,
            ),
            (
                TerrainKind::Turm,
                einsturz::TOWER_CUT_CELLS,
                einsturz::TOWER_CELLS - einsturz::TOWER_CUT_CELLS,
            ),
        ] {
            let mut world = World::new(WorldConfig {
                terrain,
                seed: sprengplatz::DEFAULT_SEED,
                haufen_count: 200,
            });
            world.take_changes();
            world.submit(Edit::StructureBlast);
            let mut first_height = None;
            let mut first_body_contact = None;
            let mut body_damage = 0;
            let mut body_fragments = 0;
            let mut floor_damage = 0;
            for _ in 0..280 {
                let report = world.step();
                assert!(
                    report.work_units <= report.work_available_units,
                    "{terrain:?} step {} exceeded its allowance: {} > {}",
                    report.step,
                    report.work_units,
                    report.work_available_units
                );
                assert!(
                    report.max_terrain_penetration_m <= 2.0 * CELL_SIZE,
                    "{terrain:?} penetrated terrain by {:.3} m in step {}",
                    report.max_terrain_penetration_m,
                    report.step
                );
                assert_eq!(report.direct_removed_cells_total, removed);
                assert_eq!(
                    report.initial_cells,
                    report.terrain_cells
                        + report.body_cells
                        + report.particle_cells
                        + report.direct_removed_cells_total
                );
                assert_eq!(
                    report.initial_mass_kg,
                    report.terrain_mass_kg
                        + report.body_mass_kg
                        + report.particle_mass_kg
                        + report.direct_removed_mass_kg
                );
                if report.body_cells == original
                    && body_damage == 0
                    && report.impact_body_cells == 0
                {
                    assert_eq!(report.body_count, 1, "{terrain:?} must fall as one body");
                    let body = &world.bodies[0];
                    let pose = *world.physics.bodies[body.handle].position();
                    let start = *first_height.get_or_insert(pose.translation.y);
                    if first_body_contact.is_none()
                        && let Some((cell, force_n)) =
                            world.impacts.iter().find_map(|impact| match impact.target {
                                Target::Body { id, cell } if id == body.id => {
                                    Some((cell, impact.force_n))
                                }
                                _ => None,
                            })
                    {
                        first_body_contact = Some(report.step);
                        if matches!(terrain, TerrainKind::Halle) {
                            let fall = start - pose.translation.y;
                            assert!(
                                fall > 3.9,
                                "roof fell {fall:.3} m at the first damaging contact"
                            );
                            println!(
                                "Halle: first damaging roof contact step {}, fall {fall:.3} m, cell {:?}, force {force_n:.0} N",
                                report.step, cell.0
                            );
                        } else {
                            let tilt = (pose.rotation * Vector::Y)
                                .y
                                .clamp(-1.0, 1.0)
                                .acos()
                                .to_degrees();
                            let tip_corner = [0.0, body.size.x]
                                .into_iter()
                                .flat_map(|x| {
                                    [0.0, body.size.z]
                                        .map(|z| (pose * Vector::new(x, body.size.y, z)).y)
                                })
                                .fold(f32::INFINITY, f32::min);
                            let contact_height = (cell.0[1] - body.origin.0[1]) as f32 * CELL_SIZE;
                            assert!(
                                tilt > 80.0
                                    && tip_corner < 0.40
                                    && contact_height > 2.0 * CELL_SIZE,
                                "premature tower fracture in step {}: {tilt:.1}°, tip corner {tip_corner:.3} m, contact {contact_height:.3} m above cut",
                                report.step
                            );
                            println!(
                                "Turm: first damaging shaft contact step {}, {tilt:.1}°, tip corner {tip_corner:.3} m, contact {contact_height:.3} m above cut, force {force_n:.0} N",
                                report.step
                            );
                        }
                    }
                }
                body_damage += report.impact_body_cells;
                if body_fragments == 0 && report.impact_body_fragments > 1 {
                    let largest = world
                        .bodies
                        .iter()
                        .map(|body| body.members.len())
                        .max()
                        .unwrap();
                    assert!(
                        largest < original / 3,
                        "{terrain:?}: the first break left a core of {largest} of {original} cells"
                    );
                }
                body_fragments += report.impact_body_fragments;
                floor_damage += report.impact_terrain_cells;
                world.take_changes();
                if body_fragments > 1 && floor_damage > 0 {
                    println!(
                        "{terrain:?}: split by step {}, fragments {body_fragments}, body chips {body_damage}, floor chips {floor_damage}",
                        report.step
                    );
                    break;
                }
            }
            assert!(
                first_height.is_some(),
                "{terrain:?} never released as one body"
            );
            assert!(
                first_body_contact.is_some(),
                "{terrain:?} never had a damaging contact"
            );
            assert!(
                body_fragments > 1 && floor_damage > 0,
                "{terrain:?}: body damage {body_damage}, fragments {body_fragments}, floor damage {floor_damage}"
            );
        }
    }

    #[test]
    fn structural_impact_order_ignores_timing_telemetry() {
        for terrain in [TerrainKind::Halle, TerrainKind::Turm] {
            let impact_events = |pressured| {
                let mut world = World::new(WorldConfig {
                    terrain,
                    seed: sprengplatz::DEFAULT_SEED,
                    haufen_count: 200,
                });
                world.take_changes();
                world.submit(Edit::StructureBlast);
                let mut events = Vec::new();
                for step in 1..=320 {
                    if pressured {
                        world.physics_reserve_ms = 16.0;
                    }
                    let report = world.step();
                    if report.impact_body_cells > 0 || report.impact_terrain_cells > 0 {
                        events.push([
                            step,
                            report.impact_terrain_cells,
                            report.impact_body_cells,
                            report.impact_body_fragments,
                            report.body_count,
                            report.body_cells,
                        ]);
                    }
                    world.take_changes();
                }
                events
            };
            let reference = impact_events(false);
            let pressured = impact_events(true);
            assert!(
                reference.iter().any(|event| event[3] > 1),
                "{terrain:?} never split"
            );
            assert_eq!(
                reference, pressured,
                "{terrain:?} impact order depends on timing telemetry"
            );
            println!(
                "{terrain:?}: {} impact events and {} new bodies from splits in 320 steps",
                reference.len(),
                reference.iter().map(|event| event[3]).sum::<usize>()
            );
        }
    }

    #[test]
    fn repeat_sphere_replay_is_independent_of_measured_physics_time() {
        let scenario = crate::replay::Case::RepeatSphere;
        let reference = scenario.run(|_| {}).unwrap();
        let other = scenario
            .run(|world| world.physics_reserve_ms = 16.0)
            .unwrap();
        assert_eq!(
            reference, other,
            "profiling measurements changed the simulation"
        );
        assert_eq!(
            (reference.pending_fragments, reference.pending_changes),
            (0, 0)
        );
        assert!(reference.fragment_cells > 0);
        assert!(
            reference.final_second_pose_delta_mm_per_second <= 1.0,
            "{reference:?}"
        );
        assert!(
            reference.last_pose_change_step + 600 <= reference.steps,
            "{reference:?}"
        );
        assert_eq!(reference.final_second_block_changes, 0);
        assert!(
            reference.fragment_particle_cells * 10 <= reference.fragment_cells,
            "too many fragment cells became particles: {reference:?}",
        );
    }

    #[test]
    fn only_the_house_side_loss_brings_down_the_house() {
        for edit in [None, Some(Edit::HouseWallHole), Some(Edit::HouseSideBlast)] {
            let mut world = World::new(WorldConfig {
                terrain: TerrainKind::Haus,
                seed: sprengplatz::DEFAULT_SEED,
                haufen_count: 200,
            });
            let terrain_hash = |world: &World| {
                let mut hash = crate::checksum::Checksum::default();
                world.terrain.hash_into(|bytes| hash.bytes(bytes));
                hash.finish()
            };
            let initial_hash = terrain_hash(&world);
            if let Some(edit) = edit {
                world.submit(edit);
            }
            let mut detached = 0;
            let mut bodies_created = 0;
            let mut initial_height = HashMap::new();
            let mut fall = 0.0_f32;
            let mut angle = 0.0_f32;
            let mut final_second_pose_delta = 0.0_f32;
            let mut last_new_body_step = 0;
            let mut last_block_change_step = 0;
            let mut last_pose_change_step = 0;
            let steps = 3600;
            for index in 0..steps {
                let report = world.step();
                assert!(
                    report.max_terrain_penetration_m <= 2.0 * CELL_SIZE,
                    "Haus {edit:?} penetrated terrain by {:.3} m in step {}",
                    report.max_terrain_penetration_m,
                    report.step
                );
                detached += report.stability_released_cells;
                bodies_created += report.new_bodies;
                if report.new_bodies > 0 {
                    last_new_body_step = report.step;
                }
                if report.changed_terrain_blocks > 0 {
                    last_block_change_step = report.step;
                }
                if report.max_pose_delta_mm_per_second > 1.0 {
                    last_pose_change_step = report.step;
                }
                for body in world.bodies.iter().filter(|body| body.members.len() >= 100) {
                    let rigid = &world.physics.bodies[body.handle];
                    let y = rigid.center_of_mass().y;
                    fall = fall.max(*initial_height.entry(body.id).or_insert(y) - y);
                    angle = angle.max(
                        (rigid.rotation() * Vector::Y)
                            .y
                            .clamp(-1.0, 1.0)
                            .acos()
                            .to_degrees(),
                    );
                }
                if index + 60 >= steps {
                    final_second_pose_delta =
                        final_second_pose_delta.max(report.max_pose_delta_mm_per_second);
                }
                assert_eq!(
                    report.initial_cells,
                    report.terrain_cells
                        + report.body_cells
                        + report.particle_cells
                        + report.direct_removed_cells_total
                );
                assert_eq!(
                    report.initial_mass_kg,
                    report.terrain_mass_kg
                        + report.body_mass_kg
                        + report.particle_mass_kg
                        + report.direct_removed_mass_kg
                );
                world.take_changes();
            }
            match edit {
                None => {
                    assert_eq!(terrain_hash(&world), initial_hash);
                    assert_eq!(bodies_created, 0);
                }
                Some(Edit::HouseWallHole) => {
                    assert_eq!(world.direct_removed.cells, 72);
                    assert_eq!((detached, bodies_created), (0, 0));
                }
                Some(Edit::HouseSideBlast) => {
                    assert!(
                        detached > 15_000 && bodies_created > 1 && fall > 0.75 && angle > 15.0,
                        "house stayed up: {detached} detached cells, {bodies_created} bodies, fall {fall:.3} m, angle {angle:.1}°",
                    );
                    assert!(world.release_queue.is_empty());
                    let quiet = world
                        .rest
                        .quiet_window_end
                        .expect("30 quiet steps after the house fall");
                    let settled = world
                        .rest
                        .settled_step
                        .expect("house debris eventually settles");
                    assert!(
                        settled - quiet <= 120 && world.rest.stable_steps >= 600,
                        "house debris: quiet in step {quiet}, settled in {settled}, stable for {} steps",
                        world.rest.stable_steps
                    );
                    println!(
                        "Haus: {} directly removed cells, {detached} stability cells released, {bodies_created} bodies created by step {last_new_body_step}, last block change {last_block_change_step}, last pose change {last_pose_change_step}, fall {fall:.3} m, angle {angle:.1}°, rest pose rate {final_second_pose_delta:.3} mm/s",
                        world.direct_removed.cells
                    );
                }
                _ => unreachable!(),
            }
            assert!(
                final_second_pose_delta <= 1.0,
                "house pose drift: {final_second_pose_delta} mm/s"
            );
            assert!(
                last_pose_change_step + 600 <= steps as u64,
                "house moving at step {last_pose_change_step}"
            );
        }
    }

    #[test]
    fn collider_only_rebuild_does_not_republish_the_terrain_block() {
        let mut world = World::new(WorldConfig {
            terrain: TerrainKind::Haus,
            seed: sprengplatz::DEFAULT_SEED,
            haufen_count: 200,
        });
        assert!(!world.take_changes().blocks.is_empty());
        world.refresh_terrain_colliders(std::iter::once(Cell([16, 1, 16])));
        let report = world.step();
        assert_eq!(report.unchanged_dirty_blocks_suppressed, 1);
        assert!(world.take_changes().blocks.is_empty());
    }

    #[test]
    fn sleeping_body_that_cannot_fit_a_return_keeps_its_cells_without_rasterizing() {
        let mut world = World::new(WorldConfig {
            terrain: TerrainKind::Halle,
            seed: sprengplatz::DEFAULT_SEED,
            haufen_count: 200,
        });
        let members: Vec<_> = crate::structure::cells(Cell([4, 4, 4]), Cell([72, 4, 72]))
            .map(|cell| Voxel {
                cell,
                material_id: einsturz::MASONRY,
            })
            .collect();
        let prepared = PreparedFragment::new(&members);
        let pose = Pose::from_translation(Vector::new(0.5, 0.25, 0.5));
        let handle = world.insert_fragment(prepared, members, pose, Vector::ZERO);
        world.physics.bodies[handle].sleep();
        world.step = RETURN_AFTER_STEPS + 1;
        world.bodies[0].sleeping_since = Some(0);
        let before = world.terrain.stock();
        let mut report = StepReport::default();
        world.return_debris(&mut WorkBudget::new(usize::MAX), &mut report);
        assert_eq!(
            report.returned_bodies, 0,
            "an oversized body must stay in Rapier"
        );
        assert_eq!(world.bodies[0].return_attempts, 0);
        assert_eq!(world.bodies[0].members.len(), 72 * 4 * 72);
        assert_eq!(world.terrain.stock().cells, before.cells);
    }

    #[test]
    fn angular_sweep_bounds_occupied_voxels_about_the_rotated_bodys_mass_center() {
        let mut world = World::new(WorldConfig {
            terrain: TerrainKind::Halle,
            seed: sprengplatz::DEFAULT_SEED,
            haufen_count: 200,
        });
        let cells: Vec<_> = crate::structure::cells(WORLD_ORIGIN, Cell([4, 2, 2]))
            .filter(|cell| cell.0[0] == 0 || (cell.0[1] == 0 && cell.0[2] == 0))
            .map(|cell| Voxel {
                cell,
                material_id: einsturz::MASONRY,
            })
            .collect();
        let pose = Pose::from_parts(
            Vector::new(1.0, 0.25, 1.0),
            Rotation::from_scaled_axis(Vector::Y * 0.67),
        );
        let fragment = PreparedFragment::new(&cells);
        let size = fragment.size;
        let handle = world.insert_fragment(fragment, cells.clone(), pose, Vector::ZERO);
        world.physics.bodies[handle]
            .recompute_mass_properties_from_colliders(&world.physics.colliders);
        let rigid = &world.physics.bodies[handle];
        let center = rigid.center_of_mass();
        let chunk_radius = rigid.mass_properties().max_extent();
        let corners: Vec<_> = crate::structure::cells(WORLD_ORIGIN, Cell([2; 3]))
            .map(|corner| Vector::from_array(corner.0.map(|axis| axis as f32)))
            .collect();
        let occupied = cells
            .iter()
            .flat_map(|voxel| {
                let min = local_meters(voxel.cell, WORLD_ORIGIN);
                corners
                    .iter()
                    .map(move |corner| (pose * (min + *corner * CELL_SIZE) - center).length())
            })
            .fold(0.0, f32::max);
        let outer = corners
            .iter()
            .map(|corner| (pose * (*corner * size) - center).length())
            .fold(0.0, f32::max);
        let centered = size.length() * 0.5;
        assert!(
            occupied > centered && chunk_radius > outer * 2.0,
            "chunk {chunk_radius}, occupied {occupied}, occupied bound {outer}, centered {centered}"
        );
        let dt = world.physics.integration_parameters.dt;
        let half_cell = CELL_SIZE * 0.5;
        let safe = 0.9 * half_cell / (outer * dt);
        world.physics.bodies[handle].set_angvel(Vector::Y * safe, true);
        assert_eq!(world.physics_substeps(true, dt), 1);
        let fast = half_cell / ((centered + occupied) * 0.5 * dt);
        world.physics.bodies[handle].set_angvel(Vector::Y * fast, true);
        assert!(world.physics_substeps(true, dt) > 1);
        println!(
            "angular sweep: chunk radius {chunk_radius:.4} m, occupied {occupied:.4} m, outer {outer:.4} m, centered {centered:.4} m"
        );
    }

    #[test]
    fn a_fast_body_substeps_only_if_its_sweep_can_touch_terrain_or_a_body() {
        let mut world = World::new(WorldConfig {
            terrain: TerrainKind::Halle,
            seed: sprengplatz::DEFAULT_SEED,
            haufen_count: 200,
        });
        let make_cells = || {
            crate::structure::cells(Cell([0, 0, 0]), Cell([2, 2, 2]))
                .map(|cell| Voxel {
                    cell,
                    material_id: 1,
                })
                .collect::<Vec<_>>()
        };
        let cells = make_cells();
        let fast = world.insert_fragment(
            PreparedFragment::new(&cells),
            cells,
            Pose::from_translation(Vector::new(0.5, 4.0, 0.5)),
            -Vector::Y * 12.0,
        );
        let dt = world.physics.integration_parameters.dt;
        assert_eq!(world.physics_substeps(true, dt), 1, "free flight");
        let cells = make_cells();
        world.insert_fragment(
            PreparedFragment::new(&cells),
            cells,
            Pose::from_translation(Vector::new(0.5, 3.6, 0.5)),
            Vector::ZERO,
        );
        assert!(
            world.physics_substeps(true, dt) > 1,
            "intersecting body sweep"
        );
        world.physics.bodies[fast].set_translation(Vector::new(0.5, 0.25, 0.5), true);
        let before_contact = world.physics_substeps(true, dt);
        assert!(before_contact > 1, "sweep to the foundation");
        let mut report = StepReport::default();
        world.step_physics(true, &mut report);
        assert!(
            report.physics_substeps < before_contact,
            "a stopped body no longer needs the remaining substeps"
        );
        assert!(report.max_terrain_penetration_m <= 0.25);
    }

    #[test]
    fn actual_drop_breaks_only_with_enough_energy_and_contact_force() {
        for (side, height, must_break) in [(8, 0.5, false), (2, 4.0, false), (8, 4.0, true)] {
            let mut world = World::new(WorldConfig {
                terrain: TerrainKind::Halle,
                seed: sprengplatz::DEFAULT_SEED,
                haufen_count: 200,
            });
            let block: Vec<_> = crate::structure::cells(Cell([0, 1, 0]), Cell([side; 3]))
                .map(|cell| Voxel {
                    cell,
                    material_id: einsturz::MASONRY,
                })
                .collect();
            world.initial_stock.add(Stock::from_voxels(&block));
            let prepared = PreparedFragment::new(&block);
            let pose = Pose::from_translation(Vector::new(0.5, 0.25 + height, 0.5));
            world.insert_fragment(prepared, block, pose, Vector::ZERO);
            let mut terrain_damage = 0;
            let mut body_damage = 0;
            for _ in 0..150 {
                let report = world.step();
                terrain_damage += report.impact_terrain_cells;
                body_damage += report.impact_body_cells;
            }
            assert_eq!(
                terrain_damage > 0,
                must_break,
                "terrain, test block side {side}, drop {height} m"
            );
            assert_eq!(
                body_damage > 0,
                must_break,
                "body, test block side {side}, drop {height} m"
            );
        }
    }

    #[test]
    fn large_plate_keeps_terrain_ownership_while_its_collider_is_prepared() {
        let mut world = World::new(WorldConfig {
            terrain: TerrainKind::Platte,
            seed: sprengplatz::DEFAULT_SEED,
            haufen_count: 200,
        });
        world.take_changes();
        world.submit(Edit::StructureBlast);
        let mut waiting = 0;
        for _ in 0..240 {
            let report = world.step();
            assert!(
                report.work_units <= report.work_available_units,
                "plate exceeded its step work allowance in step {}: {} > {}",
                report.step,
                report.work_units,
                report.work_available_units,
            );
            assert_eq!(
                report.terrain_cells + report.body_cells + report.direct_removed_cells_total,
                report.initial_cells
            );
            assert_eq!(
                report.terrain_mass_kg + report.body_mass_kg + report.direct_removed_mass_kg,
                report.initial_mass_kg
            );
            world.take_changes();
            if report.released_bodies == 1 {
                assert!(
                    waiting > 1,
                    "large collider preparation finished in one step"
                );
                assert_eq!(report.body_cells, 100_352);
                return;
            }
            assert_eq!(report.body_cells, 0);
            waiting += usize::from(report.release_queue_length > 0);
        }
        panic!("the plate did not become a single rigid body");
    }

    #[test]
    fn grenade_releases_nearest_fragments_before_farther_ones() {
        let mut world = World::new(WorldConfig {
            terrain: TerrainKind::Sprengplatz,
            seed: sprengplatz::DEFAULT_SEED,
            haufen_count: 200,
        });
        world.take_changes();
        world.submit(Edit::Grenade {
            cell: sprengplatz::GRENADE_CELL,
        });
        let mut distances = Vec::new();
        let mut release_complete = false;
        for _ in 0..18 {
            let report = world.step();
            for body in world.take_changes().new_bodies {
                let nearest = body
                    .cells
                    .iter()
                    .map(|local| {
                        local
                            .iter()
                            .enumerate()
                            .map(|(axis, offset)| {
                                (body.origin[axis] + offset - sprengplatz::GRENADE_CELL[axis])
                                    .pow(2)
                            })
                            .sum::<i32>()
                    })
                    .min()
                    .unwrap();
                distances.push(nearest);
            }
            if report.generation_pending == 0
                && report.connectivity_pending == 0
                && report.release_queue_length == 0
            {
                release_complete = true;
                break;
            }
        }
        assert!(release_complete, "M must be fully released by step 18");
        assert!((40..=65).contains(&distances.len()), "{distances:?}");
        assert!(distances.first() < distances.last());
        assert!(
            distances.windows(2).all(|pair| pair[0] <= pair[1]),
            "{distances:?}"
        );
    }

    #[test]
    fn repeated_spheres_empty_the_release_queue_and_retire_sleepers() {
        let mut world = World::new(WorldConfig {
            terrain: TerrainKind::Sprengplatz,
            seed: sprengplatz::DEFAULT_SEED,
            haufen_count: 200,
        });
        assert!(world.configure_work(WorkLimits {
            active_limit: 4,
            ..WorkLimits::for_terrain(TerrainKind::Sprengplatz)
        }));
        world.take_changes();
        let hits = [sprengplatz::SPHERE_CENTER, [232, 31, 200], [350, 31, 224]];
        let mut peak_bodies = 0;
        let mut admitted_with_sleepers = false;
        let mut overload_particles = 0;
        let mut placed_rotated_cells = false;
        let mut last_report = StepReport::default();
        for index in 0..1200 {
            let hit = index / 120;
            if index % 120 == 0 && hit < hits.len() {
                world.submit(Edit::Sphere {
                    center: hits[hit],
                    radius: 14,
                    impulse: 2.0,
                });
            }
            let rotated_sleepers: Vec<_> = world
                .bodies
                .iter()
                .filter(|body| body.sleeping_since.is_some())
                .filter_map(|body| {
                    let rotation = world.physics.bodies[body.handle].position().rotation;
                    ((rotation * Vector::X).abs().max_element() < 0.999
                        || (rotation * Vector::Y).abs().max_element() < 0.999)
                        .then_some(body.id)
                })
                .collect();
            last_report = world.step();
            peak_bodies = peak_bodies.max(last_report.body_count);
            admitted_with_sleepers |= last_report.released_bodies > 0 && last_report.body_count > 4;
            for transfer in &last_report.return_transfers {
                assert_eq!(
                    transfer.before_cells,
                    transfer.terrain_cells + transfer.particle_cells + transfer.removed_cells
                );
                assert_eq!(
                    transfer.before_mass_kg,
                    transfer.terrain_mass_kg + transfer.particle_mass_kg + transfer.removed_mass_kg
                );
                placed_rotated_cells |=
                    transfer.terrain_cells > 0 && rotated_sleepers.contains(&transfer.body_id);
            }
            overload_particles += last_report.overload_particle_fragments;
            assert_eq!(
                last_report.initial_cells,
                last_report.terrain_cells
                    + last_report.body_cells
                    + last_report.particle_cells
                    + last_report.direct_removed_cells_total,
                "cell balance in step {}",
                last_report.step
            );
            assert_eq!(
                last_report.initial_mass_kg,
                last_report.terrain_mass_kg
                    + last_report.body_mass_kg
                    + last_report.particle_mass_kg
                    + last_report.direct_removed_mass_kg,
                "mass balance in step {}",
                last_report.step
            );
            world.take_changes();
        }
        assert!(last_report.direct_removed_cells_total > 12_000);
        assert_eq!(last_report.connectivity_pending, 0);
        assert_eq!(
            last_report.release_queue_length, 0,
            "detached fragments remain in terrain"
        );
        assert!(
            world.bodies.len() < peak_bodies,
            "the body count must drop after rest"
        );
        assert!(
            admitted_with_sleepers,
            "sleeping bodies must leave room for new fragments"
        );
        assert!(
            overload_particles > 0,
            "persistent overload must free waiting fragments as particles"
        );
        assert!(last_report.release_wait_max_steps >= MAX_ATTACHED_WAIT_STEPS);
        assert!(placed_rotated_cells, "rotated sleepers must rejoin terrain");
    }

    #[test]
    fn release_discards_prepared_collider_after_a_change_in_its_block() {
        let mut world = World::new(WorldConfig {
            terrain: TerrainKind::Sprengplatz,
            seed: sprengplatz::DEFAULT_SEED,
            haufen_count: 200,
        });
        let separate_hole = Cell([207, 30, 300]);
        let block = separate_hole.block();
        let members: Vec<_> = crate::structure::cells(Cell([200, 30, 300]), Cell([2, 2, 2]))
            .map(|cell| Voxel {
                cell,
                material_id: world.terrain.material_at(cell).unwrap(),
            })
            .collect();
        world.release_queue.push_back(QueuedFragment {
            members,
            detached_step: 0,
            distance_squared: 0,
        });
        world.prepare_queued_release_colliders(
            &mut WorkBudget::new(6000),
            &mut StepReport::default(),
        );
        assert!(world.release_collider_previews.contains_key(&block));
        assert!(world.terrain.remove(separate_hole));
        world.rebuild_terrain_colliders(BTreeSet::from([block]));
        let mut report = StepReport::default();
        world.release_fragments(&mut WorkBudget::new(6000), &mut report);
        assert_eq!(report.released_bodies, 1);
        let shape = world.physics.colliders[world.terrain_colliders[&block]]
            .shape()
            .as_voxels()
            .unwrap();
        assert!(
            shape
                .voxel_state(grid_offset(separate_hole, block.origin()))
                .is_none_or(|state| state.is_empty()),
            "a prepared collider restored a separately removed cell"
        );
    }

    #[test]
    fn retiring_a_fragment_leaves_unaffected_sleeper_on_same_block_asleep() {
        let mut world = World::new(WorldConfig {
            terrain: TerrainKind::Sprengplatz,
            seed: sprengplatz::DEFAULT_SEED,
            haufen_count: 200,
        });
        let mut handles = Vec::new();
        for x in [200, 205] {
            let origin = Cell([x, 32, 300]);
            let members: Vec<_> = crate::structure::cells(origin, Cell([2, 2, 2]))
                .map(|cell| Voxel {
                    cell,
                    material_id: 1,
                })
                .collect();
            world.initial_stock.add(Stock::from_voxels(&members));
            handles.push(world.insert_fragment(
                PreparedFragment::new(&members),
                members,
                Pose::from_translation(local_meters(origin, WORLD_ORIGIN)),
                Vector::ZERO,
            ));
        }
        let affected = handles[0];
        let sleeper = handles[1];
        for _ in 0..120 {
            let report = world.step();
            if report.returned_bodies == 0 {
                continue;
            }
            assert_eq!(report.returned_bodies, 1);
            assert!(!world.physics.bodies.contains(affected));
            assert!(
                world.physics.bodies[sleeper].is_sleeping(),
                "return changed a seam of the sleeper's floor block, far from its support"
            );

            // A later cut into the actual support must still wake the body.
            let mut rebuild = BTreeSet::new();
            for cell in crate::structure::cells(Cell([205, 30, 300]), Cell([2, 2, 2])) {
                assert!(world.terrain.remove(cell));
                world.collect_collider_blocks(cell, &mut rebuild);
            }
            world.rebuild_terrain_colliders(rebuild);
            world.physics.step();
            assert!(
                !world.physics.bodies[sleeper].is_sleeping(),
                "the actual support is gone"
            );
            return;
        }
        panic!("no retirement in the fixture");
    }

    #[test]
    fn sleeping_stack_returns_its_support_before_the_top() {
        let mut world = World::new(WorldConfig {
            terrain: TerrainKind::Sprengplatz,
            seed: sprengplatz::DEFAULT_SEED,
            haufen_count: 200,
        });
        for (min, size) in [
            ([200, 36, 300], [3, 2, 3]),
            ([200, 32, 300], [3, 4, 3]),
            ([400, 400, 400], [3, 2, 3]),
        ] {
            let min = Cell(min);
            let members: Vec<_> = crate::structure::cells(min, Cell(size))
                .map(|cell| Voxel {
                    cell,
                    material_id: 1,
                })
                .collect();
            world.initial_stock.add(Stock::from_voxels(&members));
            world.insert_fragment(
                PreparedFragment::new(&members),
                members,
                Pose::from_translation(local_meters(min, WORLD_ORIGIN)),
                Vector::ZERO,
            );
        }
        let mut transfers = Vec::new();
        for _ in 0..360 {
            let report = world.step();
            if report.returned_bodies != 0 {
                assert_eq!(
                    report.returned_bodies, 2,
                    "the connected stack must be published in one step, before the unrelated fall settles"
                );
            }
            transfers.extend(report.return_transfers);
            if transfers.len() >= 2 {
                break;
            }
        }
        let ids: Vec<_> = transfers.iter().map(|transfer| transfer.body_id).collect();
        assert_eq!(
            ids,
            [2, 1],
            "bottom must return before the top, with the falling body still active"
        );
        assert!(
            transfers
                .iter()
                .all(|transfer| transfer.terrain_cells == transfer.before_cells),
            "{transfers:?}"
        );
        assert!(world.terrain.contains(Cell([201, 37, 301])));
        assert_eq!(world.bodies.len(), 1);
        assert!(!world.physics.bodies[world.bodies[0].handle].is_sleeping());
    }

    #[test]
    fn debris_below_the_playable_floor_frees_capacity_without_losing_mass() {
        let mut world = World::new(WorldConfig {
            terrain: TerrainKind::Sprengplatz,
            seed: sprengplatz::DEFAULT_SEED,
            haufen_count: 200,
        });
        for height in [-2.0, 4.0] {
            let members: Vec<_> = crate::structure::cells(Cell([200, 16, 300]), Cell([2, 2, 2]))
                .map(|cell| Voxel {
                    cell,
                    material_id: 1,
                })
                .collect();
            world.initial_stock.add(Stock::from_voxels(&members));
            world.insert_fragment(
                PreparedFragment::new(&members),
                members,
                Pose::from_translation(Vector::new(25.0, height, 37.5)),
                Vector::NEG_Y,
            );
        }
        assert_eq!(world.awake_bodies(), 2);
        world.take_changes();
        let report = world.step();
        let changes = world.take_changes();
        assert_eq!(
            report.active_bodies, 1,
            "a body below the world must free its place"
        );
        assert_eq!(report.escaped_debris_bodies, 1);
        assert_eq!(report.escaped_debris_cells, 8);
        assert_eq!(changes.removed_ids, vec![1]);
        assert!(changes.particles.is_empty());
        assert_eq!(report.direct_removed_cells_total, 8);
        assert_eq!(
            report.initial_cells,
            report.terrain_cells
                + report.body_cells
                + report.particle_cells
                + report.direct_removed_cells_total
        );
        assert_eq!(
            report.initial_mass_kg,
            report.terrain_mass_kg
                + report.body_mass_kg
                + report.particle_mass_kg
                + report.direct_removed_mass_kg
        );
    }

    #[test]
    fn editing_a_block_seam_keeps_unaffected_collider_shapes() {
        use rapier3d::parry::shape::AxisMask;

        let mut world = World::new(WorldConfig {
            terrain: TerrainKind::Sprengplatz,
            seed: sprengplatz::DEFAULT_SEED,
            haufen_count: 200,
        });
        let affected = world.terrain_colliders[&Cell([1, 1, 0])];
        let unaffected = world.terrain_colliders[&Cell([0, 1, 1])];
        let unchanged_shape = world.physics.colliders[unaffected].shared_shape().clone();
        let seam_open = |world: &World| {
            world.physics.colliders[affected]
                .shape()
                .as_voxels()
                .unwrap()
                .voxel_state(IVector::new(0, 15, 8))
                .unwrap()
                .free_faces()
                .contains(AxisMask::X_NEG)
        };
        assert!(!seam_open(&world));
        let removed = Cell([15, 31, 8]);
        assert!(world.terrain.remove(removed));
        world.refresh_terrain_colliders(std::iter::once(removed));
        assert!(
            seam_open(&world),
            "the neighboring voxel must expose its newly free face"
        );
        assert!(
            std::sync::Arc::ptr_eq(
                &unchanged_shape.0,
                &world.physics.colliders[unaffected].shared_shape().0
            ),
            "unchanged neighbor shape must retain its cached contacts"
        );
    }

    #[test]
    fn waiting_fragments_still_become_bodies_below_the_limit() {
        let mut world = World::new(WorldConfig {
            terrain: TerrainKind::Sprengplatz,
            seed: sprengplatz::DEFAULT_SEED,
            haufen_count: 200,
        });
        let mut report = StepReport::default();
        world.step = 60;
        for (x, count, detached_step) in [(200, 12, 0), (232, 8, 1)] {
            let members = crate::structure::cells(Cell([x, 31, 300]), Cell([1, 1, count]))
                .map(|cell| Voxel {
                    cell,
                    material_id: 1,
                })
                .collect();
            world.release_queue.push_back(QueuedFragment {
                distance_squared: 0,
                detached_step,
                members,
            });
        }

        world.release_fragments(&mut WorkBudget::new(0), &mut report);
        assert_eq!(
            world.release_queue.len(),
            2,
            "below the body limit, release must respect the budget"
        );

        world.release_fragments(&mut WorkBudget::new(usize::MAX), &mut report);
        let particles = world.take_changes().particles;
        assert_eq!(
            report.overload_particle_fragments, 0,
            "age alone must not send a fragment to particles"
        );
        assert!(particles.is_empty());
        assert_eq!(report.released_bodies, 2, "both fragments should be bodies");
        assert!(world.release_queue.is_empty());
    }

    #[test]
    fn overloaded_release_sends_small_then_far_fragments_to_particles() {
        let mut world = World::new(WorldConfig {
            terrain: TerrainKind::Halle,
            seed: sprengplatz::DEFAULT_SEED,
            haufen_count: 200,
        });
        world.limits.active_limit = 1;
        let cell = Voxel {
            cell: Cell([4, 4, 4]),
            material_id: 5,
        };
        world.insert_fragment(
            PreparedFragment::new(&[cell]),
            vec![cell],
            Pose::from_translation(Vector::new(0.5, 0.5, 0.5)),
            Vector::ZERO,
        );
        let center = Cell([32, 1, 20]);
        for (x, count) in [(36, 8), (48, 8), (60, 12)] {
            let members: Vec<_> = crate::structure::cells(Cell([x, 1, 20]), Cell([1, 1, count]))
                .map(|cell| Voxel {
                    cell,
                    material_id: 7,
                })
                .collect();
            world.release_queue.push_back(QueuedFragment {
                distance_squared: fragment_distance(&members, &[center]),
                detached_step: 0,
                members,
            });
        }
        world.step = 60;
        let mut report = StepReport::default();
        world.release_fragments(&mut WorkBudget::new(usize::MAX), &mut report);
        let particles = world.take_changes().particles;
        assert_eq!(
            particles
                .iter()
                .map(|group| group.cell_count)
                .collect::<Vec<_>>(),
            [8, 8, 12]
        );
        assert!(particles[0].position[0] > particles[1].position[0]);
        assert_eq!(report.overload_particle_fragments, 3);
        assert_eq!(world.release_wait.max_steps, 60);
        assert!(world.release_queue.is_empty());
    }
}
