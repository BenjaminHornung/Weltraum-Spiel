use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};

use rapier3d::math::{IVector, Matrix, Pose, Rotation, Vector};
use rapier3d::na::Matrix3;
use rapier3d::parry::bounding_volume::Aabb;
use rapier3d::parry::shape::Voxels;
use rapier3d::prelude::*;
use serde::Serialize;

use crate::einsturz;
use crate::fragment::{BoxCells, Mass, bounds, mass_from_cells};
use crate::haufen::{self, Exit, Haufen};
use crate::impact::{self, BodyFracture, BodySplit, Motion, PendingImpact, Target};
use crate::material::Stock;
use crate::retirement::{self, BodyRetirementStatus, Placement, Stats, Transfer};
use crate::sprengplatz;
use crate::stability::{StabilitySearch, StructureRegions};
#[cfg(test)]
use crate::structure::Changes;
use crate::structure::{
    AppliedChanges, BlockCellSet, CELL_METERS, Cell, Connectivity, ConnectivitySearch,
    Face, ReleasedBlock, ReturnedTerrain, Status, Terrain, Voxel, WIDTH, neighbors,
};
use crate::work::WorkBudget;

mod collider_work;
mod edits;
mod loading;
pub(crate) use loading::WorldLoader;
mod state_hash;
pub mod toy_container;

use collider_work::{COLLIDER_CHUNK_UNITS, ColliderSeamWork, ColliderShapeWork};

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
const LARGE_STRUCTURE_PLAN_UNITS: usize = 4_000;
const STAGED_RELEASE_CELLS: usize = 1_024;
const RELEASE_COMMIT_UNITS: usize = 64;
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
    pub oldest_plan_wait_steps: u64,
    pub body_plan_work_units: usize,
    pub return_work_units: usize,
    pub return_collider_work_units: usize,
    pub return_collider_operations: usize,
    pub return_collider_full_operations: usize,
    pub return_commit_demand_units: usize,
    pub return_commit_splits: usize,
    pub return_budget_blocked_bodies: usize,
    pub overload_particle_fragments: usize,
    pub overload_particle_cells: usize,
    pub reused_awake_parent_slots: usize,
    pub connectivity_pending: usize,
    pub generation_pending: usize,
    pub fracture_plans_accepted: usize,
    pub fracture_plans_completed: usize,
    pub fracture_plans_pending: usize,
    pub edit_search_restarts: usize,
    pub edits_offered: usize,
    pub edits_accepted: usize,
    pub edits_waiting: usize,
    pub edits_in_progress: usize,
    pub oldest_edit_wait_steps: u64,
    pub edit_work_units: usize,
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
    pub pending_impact_cells: usize,
    pub particle_cells: usize,
    pub direct_removed_cells_total: usize,
    pub implicit_lost_cells_total: usize,
    pub implicit_losses: Vec<ImplicitLoss>,
    pub unspawned_cells: usize,
    pub initial_mass_kg: f64,
    pub terrain_mass_kg: f64,
    pub body_mass_kg: f64,
    pub pending_impact_mass_kg: f64,
    pub particle_mass_kg: f64,
    pub direct_removed_mass_kg: f64,
    pub implicit_lost_mass_kg: f64,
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
    pub material_id: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ImplicitLossReason {
    ReturnRemnant,
    BelowFloor,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImplicitLoss {
    pub reason: ImplicitLossReason,
    pub body_id: u32,
    pub position_m: [f32; 3],
    pub material_id: u8,
    pub cell_count: u32,
    pub mass_kg: f64,
}

pub(crate) const MAX_SPHERE_RADIUS: u32 = 16;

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
    return_budget_blocked_at: Option<(u64, usize)>,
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
    fn return_budget_blocks(&self, revision: u64, ceiling: usize) -> bool {
        self.return_budget_blocked_at.is_some_and(|(blocked_revision, blocked_ceiling)| {
            revision == blocked_revision && ceiling <= blocked_ceiling
        })
    }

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
    face_batch: Option<DamageFaces>,
    enqueue: Option<EnqueueFragments>,
    enqueue_age: Option<EnqueueAgeCarry>,
    #[serde(serialize_with = "crate::checksum::sorted_map")]
    waiting_since: HashMap<Cell, u64>,
    oldest_waiting_since: Option<u64>,
}

impl DamageWork {
    fn pending(&self) -> bool {
        !self.plans.is_empty()
            || self.face_batch.is_some()
            || self.enqueue.is_some()
            || self.enqueue_age.is_some()
            || !self.applied.removed.is_empty()
            || !self.applied.released_faces.is_empty()
            || !self.seeds.is_empty()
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
            self.restart_search();
            return true;
        }
        false
    }

    fn restart_search(&mut self) {
        self.search = None;
        self.preliminary = None;
        self.stability = None;
        self.stability_complete = false;
        if let Some(enqueue) = self.enqueue.take() {
            self.enqueue_age = Some(EnqueueAgeCarry::new(enqueue));
        }
        if self.face_batch.as_ref().is_some_and(|batch| batch.stability.is_some()) {
            self.face_batch = None;
        }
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

#[derive(Serialize, Default)]
struct DamageFaces {
    faces: Vec<Face>,
    cursor: usize,
    applied: bool,
    stability: Option<(usize, Vec<Cell>)>,
}

type FragmentPriority = (u64, i32, [i32; 3]);

#[derive(Serialize)]
struct EnqueueFragments {
    remaining: VecDeque<Vec<Voxel>>,
    member: usize,
    center: usize,
    distance: Option<i32>,
    detached_step: Option<u64>,
    found_at: u64,
    center_count: usize,
    blocks: BTreeSet<Cell>,
    overlaps_next_damage: bool,
    #[serde(serialize_with = "serialize_fragment_priorities")]
    ordered: BTreeMap<FragmentPriority, QueuedFragment>,
    ready: VecDeque<QueuedFragment>,
    final_search: bool,
}

#[derive(Serialize)]
struct EnqueueAgeCarry {
    discarded: EnqueueFragments,
    members: Vec<Voxel>,
    member: usize,
    age: Option<u64>,
    finding_age: bool,
    seeded: bool,
}

impl EnqueueAgeCarry {
    fn new(discarded: EnqueueFragments) -> Self {
        Self { discarded, members: Vec::new(), member: 0, age: None, finding_age: false, seeded: false }
    }

    fn advance(
        &mut self,
        terrain: &Terrain,
        damage: &mut DamageWork,
        work: &mut WorkBudget,
    ) -> bool {
        while work.try_charge(1) {
            for _ in 0..16 {
                let Some(voxel) = self.members.get(self.member) else {
                    if self.finding_age {
                        self.age = Some(self.age.unwrap_or(self.discarded.found_at));
                        self.finding_age = false;
                        self.member = 0;
                        continue;
                    }
                    let fragment = self.discarded.ready.pop_front()
                        .or_else(|| self.discarded.ordered.pop_first().map(|(_, fragment)| fragment));
                    if let Some(fragment) = fragment {
                        self.members = fragment.members;
                        self.age = Some(fragment.detached_step);
                    } else if let Some(members) = self.discarded.remaining.pop_front() {
                        self.members = members;
                        self.age = None;
                        self.finding_age = true;
                    } else {
                        return true;
                    }
                    self.member = 0;
                    self.seeded = false;
                    continue;
                };
                self.member += 1;
                if self.finding_age {
                    if let Some(&age) = damage.waiting_since.get(&voxel.cell) {
                        self.age = Some(self.age.map_or(age, |old| old.min(age)));
                    }
                } else if terrain.contains(voxel.cell) {
                    let age = self.age.unwrap();
                    damage.waiting_since.entry(voxel.cell)
                        .and_modify(|old| *old = (*old).min(age))
                        .or_insert(age);
                    if !self.seeded {
                        damage.seeds.push(voxel.cell);
                        damage.oldest_waiting_since = Some(
                            damage.oldest_waiting_since.map_or(age, |old| old.min(age)),
                        );
                        self.seeded = true;
                    }
                }
            }
        }
        false
    }
}

fn serialize_fragment_priorities<S: serde::Serializer>(
    ordered: &BTreeMap<FragmentPriority, QueuedFragment>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.collect_seq(ordered)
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
    overload_started: bool,
}

impl EnqueueFragments {
    fn new(fragments: Vec<Vec<Voxel>>, found_at: u64, center_count: usize, final_search: bool) -> Self {
        Self {
            remaining: fragments.into(),
            member: 0,
            center: 0,
            distance: None,
            detached_step: None,
            found_at,
            center_count,
            blocks: BTreeSet::new(),
            overlaps_next_damage: false,
            ordered: BTreeMap::new(),
            ready: VecDeque::new(),
            final_search,
        }
    }

    fn advance(
        &mut self,
        waiting_since: &HashMap<Cell, u64>,
        centers: &[Cell],
        next_damage_blocks: &HashSet<Cell>,
        work: &mut WorkBudget,
    ) -> bool {
        while !self.remaining.is_empty() || !self.ordered.is_empty() {
            if !work.try_charge(1) {
                return false;
            }
            for _ in 0..16 {
                let Some(members) = self.remaining.front() else {
                    if let Some((_, fragment)) = self.ordered.pop_first() {
                        self.ready.push_back(fragment);
                        continue;
                    }
                    return true;
                };
                let Some(voxel) = members.get(self.member) else {
                    let members = self.remaining.pop_front().unwrap();
                    let detached_step = self.detached_step.take().unwrap_or(self.found_at);
                    let distance_squared = self.distance.take().unwrap_or(0);
                    let priority = (detached_step, distance_squared, members[0].cell.order_zyx());
                    self.ordered.insert(priority, QueuedFragment {
                        members,
                        distance_squared,
                        detached_step,
                        overload_started: false,
                    });
                    self.member = 0;
                    continue;
                };
                if self.center == 0 {
                    let block = voxel.cell.block();
                    self.blocks.insert(block);
                    self.overlaps_next_damage |= next_damage_blocks.contains(&block);
                    if let Some(&step) = waiting_since.get(&voxel.cell) {
                        self.detached_step = Some(self.detached_step.map_or(step, |old| old.min(step)));
                    }
                }
                if let Some(&center) = centers.get(self.center) {
                    let distance = cell_distance_squared(voxel.cell, center);
                    self.distance = Some(self.distance.map_or(distance, |best| best.min(distance)));
                    self.center += 1;
                } else {
                    self.center = 0;
                    self.member += 1;
                }
            }
        }
        true
    }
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

struct BodyFormation {
    next_bound: usize,
    next_cell: usize,
    next_inertia: usize,
    bounds: BoxCells,
    mass: Mass,
    shape: Voxels,
    released_faces: BTreeSet<Face>,
    body_cells: Vec<[i32; 3]>,
    body_materials: Vec<u8>,
}

impl BodyFormation {
    fn new(first: Cell, count: usize, track_materials: bool) -> Self {
        Self {
            next_bound: 0,
            next_cell: 0,
            next_inertia: 0,
            bounds: BoxCells::at(first),
            mass: Mass::default(),
            shape: Voxels::new(Vector::splat(CELL_SIZE), &[]),
            released_faces: BTreeSet::new(),
            body_cells: Vec::with_capacity(count),
            body_materials: Vec::with_capacity(if track_materials { count } else { 0 }),
        }
    }

    fn advance(
        &mut self,
        members: &[Voxel],
        work: &mut WorkBudget,
        mut visit: impl FnMut(&Voxel, &mut BTreeSet<Face>),
    ) -> bool {
        while let Some(voxel) = members.get(self.next_bound) {
            if !work.try_charge(1) {
                return false;
            }
            self.bounds.include(voxel.cell);
            self.next_bound += 1;
        }
        let origin = self.bounds.min;
        while let Some(voxel) = members.get(self.next_cell) {
            if !work.try_charge(1) {
                return false;
            }
            let offset = grid_offset(voxel.cell, origin);
            self.shape.set_voxel(offset, true);
            self.body_cells.push(offset.to_array());
            if self.body_materials.capacity() != 0 {
                self.body_materials.push(voxel.material_id);
            }
            self.mass.add_moment(voxel, origin);
            visit(voxel, &mut self.released_faces);
            self.next_cell += 1;
            if self.next_cell == members.len() {
                self.mass.finish_center();
            }
        }
        while let Some(voxel) = members.get(self.next_inertia) {
            if !work.try_charge(1) {
                return false;
            }
            self.mass.add_inertia(voxel, origin);
            self.next_inertia += 1;
        }
        true
    }

    fn finish(self) -> (PreparedFragment, Vec<[i32; 3]>, Vec<u8>) {
        let origin = self.bounds.min;
        let fragment = PreparedFragment {
            origin,
            size: local_meters(self.bounds.max, origin),
            mass: self.mass,
            released_faces: self.released_faces,
            collider: ColliderBuilder::new(SharedShape::new(self.shape)).density(0.0).friction(0.8),
        };
        (fragment, self.body_cells, self.body_materials)
    }

    fn hash_state(&self) -> impl Serialize + '_ {
        (
            self.next_bound,
            self.next_cell,
            self.next_inertia,
            &self.bounds,
            &self.mass,
            &self.released_faces,
        )
    }
}

struct PreparedImpact {
    split: BodySplit,
    parts: Vec<ImpactPart>,
    priorities: BTreeSet<(Reverse<usize>, usize)>,
    body_count: usize,
    particle_count: usize,
    formation: Option<BodyFormation>,
    particles: Vec<PreparedParticle>,
    next_particle: usize,
    processed_cells: usize,
}

struct ImpactPart {
    body: Option<(PreparedFragment, Vec<[i32; 3]>, Vec<u8>)>,
    particles: Vec<PreparedParticle>,
}

struct ImpactMotion {
    pose: Pose,
    origin: Cell,
    center: Vector,
    linear: Vector,
    angular: Vector,
}

impl ImpactMotion {
    fn velocity_at(&self, point: Vector) -> Vector {
        self.linear + self.angular.cross(point - self.center)
    }
}

struct ImpactTransfer {
    prepared: PreparedImpact,
    motion: ImpactMotion,
    stock: Stock,
    queued_step: u64,
    bodies_remaining: usize,
    admission_limit: usize,
    ordered_by_size: bool,
    part_count: usize,
    next_part: usize,
    active_part: Option<usize>,
    active_part_overloaded: bool,
    no_slot_since: Option<u64>,
    next_particle: usize,
}

#[derive(Serialize)]
struct PreparedParticle {
    local_position: [f32; 3],
    material_id: u8,
    cell_count: u32,
}

impl PreparedImpact {
    fn new(split: BodySplit) -> Self {
        let processed_cells = usize::from(split.chip.is_some());
        Self {
            split,
            parts: Vec::new(),
            priorities: BTreeSet::new(),
            body_count: 0,
            particle_count: 0,
            formation: None,
            particles: Vec::new(),
            next_particle: 0,
            processed_cells,
        }
    }

    fn advance(
        &mut self,
        parent: &FragmentBody,
        particle_threshold: usize,
        track_materials: bool,
        work: &mut WorkBudget,
    ) -> bool {
        while let Some(members) = self.split.fragments.get(self.parts.len()) {
            while self.next_particle < members.len() {
                let end = (self.next_particle + LARGE_FALLBACK_CELLS).min(members.len());
                let chunk = &members[self.next_particle..end];
                if !work.try_charge(chunk.len().div_ceil(4)) {
                    return false;
                }
                self.particles.extend(material_centers(chunk, parent.origin, Pose::IDENTITY).map(
                    |(material_id, cell_count, position)| PreparedParticle {
                        local_position: position.to_array(),
                        material_id,
                        cell_count,
                    },
                ));
                self.next_particle = end;
            }
            let makes_body = members.len() >= particle_threshold;
            if makes_body {
                let formation = self.formation.get_or_insert_with(|| {
                    BodyFormation::new(members[0].cell, members.len(), track_materials)
                });
                if !formation.advance(members, work, |voxel, released_faces| {
                    let lower = voxel.cell;
                    for &face in parent.released_faces.range(Face { lower, axis: 0 }..=Face { lower, axis: 2 }) {
                        if contains_member(members, face.upper()) {
                            released_faces.insert(face);
                        }
                    }
                }) {
                    return false;
                }
            }
            if !work.try_charge(1) {
                return false;
            }
            self.priorities.insert((Reverse(members.len()), self.parts.len()));
            self.body_count += usize::from(makes_body);
            self.particle_count += self.particles.len();
            self.processed_cells += members.len();
            self.next_particle = 0;
            self.parts.push(ImpactPart {
                body: self.formation.take().map(BodyFormation::finish),
                particles: std::mem::take(&mut self.particles),
            });
        }
        assert_eq!(
            self.processed_cells, parent.members.len(),
            "body fracture must preserve every source cell",
        );
        true
    }

    fn commit_units(&self, children: usize) -> usize {
        3 + 4 * children + self.parts.len().div_ceil(4) + self.particle_count.div_ceil(4)
    }
}

struct EscapedLoss {
    body_id: u32,
    body_index: usize,
    next_cell: usize,
    centers: MaterialCenters,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize)]
struct ReleasePacket {
    member_start: usize,
    makes_body: bool,
    overload_particle: bool,
}

struct LargeRelease {
    packet: ReleasePacket,
    formation: Option<BodyFormation>,
    next_particle_cell: usize,
    blocks: BTreeSet<Cell>,
    boundary_blocks: BTreeSet<Cell>,
    removed_by_block: BTreeMap<Cell, Vec<Cell>>,
    terrain_changes: BTreeMap<Cell, ReleasedBlock>,
    terrain_shapes: BTreeMap<Cell, Option<SharedShape>>,
    shape_work: Option<(Cell, ReleaseBlockWork)>,
    pending_seams: BTreeSet<Cell>,
    joined_shapes: BTreeMap<Cell, Option<SharedShape>>,
    seam_work: Option<(Cell, ColliderSeamWork)>,
}

#[derive(Default)]
struct ReleaseBlockWork {
    collider: ColliderShapeWork,
    terrain: Option<ReleasedBlock>,
    removed_cursor: usize,
}

impl LargeRelease {
    fn new(packet: ReleasePacket, first: Cell, count: usize, track_materials: bool) -> Self {
        Self {
            packet,
            formation: packet.makes_body.then(|| BodyFormation::new(first, count, track_materials)),
            next_particle_cell: 0,
            blocks: BTreeSet::new(),
            boundary_blocks: BTreeSet::new(),
            removed_by_block: BTreeMap::new(),
            terrain_changes: BTreeMap::new(),
            terrain_shapes: BTreeMap::new(),
            shape_work: None,
            pending_seams: BTreeSet::new(),
            joined_shapes: BTreeMap::new(),
            seam_work: None,
        }
    }

    fn invalidate_shapes(&mut self, keys: &BTreeSet<Cell>) {
        for &key in keys {
            if self.shape_work.as_ref().is_some_and(|(active, _)| *active == key) {
                self.shape_work = None;
            }
            if self.seam_work.as_ref().is_some_and(|(active, _)| {
                *active == key || neighbors(key).any(|(neighbor, _)| neighbor == *active)
            }) {
                self.seam_work = None;
            }
            if self.terrain_shapes.remove(&key).is_some() || self.boundary_blocks.contains(&key) {
                self.terrain_changes.remove(&key);
                self.joined_shapes.remove(&key);
                self.blocks.insert(key);
                self.pending_seams.insert(key);
            }
            for (neighbor, _) in neighbors(key) {
                if self.joined_shapes.remove(&neighbor).is_some() {
                    self.pending_seams.insert(neighbor);
                }
            }
        }
    }

    fn commit_units(&self, cells: usize) -> usize {
        RELEASE_COMMIT_UNITS
            + self.terrain_changes.len()
            + self.joined_shapes.len()
            + if self.packet.makes_body { 0 } else { cells }
    }
}

#[derive(Clone, Copy)]
struct SleepingMember {
    id: u32,
    handle: RigidBodyHandle,
    pose: Pose,
    size: Vector,
    sleeping: bool,
}

struct PreparingReturn {
    placement: Placement,
    origin: Cell,
    next_cell: usize,
    next_face: usize,
    next_remnant: usize,
    terrain_stock: Stock,
    particle_stock: Stock,
    centers: MaterialCenters,
    emissions: Vec<(u8, u32, Vector)>,
}

impl PreparingReturn {
    fn new(placement: Placement, origin: Cell) -> Self {
        Self {
            placement,
            origin,
            next_cell: 0,
            next_face: 0,
            next_remnant: 0,
            terrain_stock: Stock::default(),
            particle_stock: Stock::default(),
            centers: MaterialCenters::default(),
            emissions: Vec::new(),
        }
    }

    fn advance_remainder(
        &mut self,
        member: SleepingMember,
        pages: &mut ReturnedTerrain,
        terrain: &Terrain,
        work: &mut WorkBudget,
    ) -> Option<PreparedReturn> {
        while pages.advance_column(terrain, work) {
            let Some(&face) = self.placement.released_faces.get(self.next_face) else { break };
            if !work.try_charge(1) {
                return None;
            }
            self.next_face += 1;
            pages.stage_face(terrain, face);
        }
        if !pages.advance_column(terrain, work) {
            return None;
        }
        let remnants = &self.placement.particles;
        let implicit_loss = remnants.len() >= DEFAULT_PARTICLE_THRESHOLD;
        while self.next_remnant < remnants.len() {
            if !work.try_charge(1) {
                return None;
            }
            let end = (self.next_remnant + LARGE_FALLBACK_CELLS).min(remnants.len());
            let chunk = &remnants[self.next_remnant..end];
            if implicit_loss {
                self.centers.add(chunk, self.origin);
            } else {
                self.emissions.extend(material_centers(chunk, self.origin, member.pose));
                for &voxel in chunk {
                    self.particle_stock.record(voxel);
                }
            }
            self.next_remnant = end;
        }
        if implicit_loss {
            self.emissions.extend(std::mem::take(&mut self.centers).into_world(member.pose));
        }
        Some(PreparedReturn {
            member,
            terrain_stock: self.terrain_stock,
            particle_stock: self.particle_stock,
            emissions: std::mem::take(&mut self.emissions),
            implicit_loss,
        })
    }
}

struct PreparedReturn {
    member: SleepingMember,
    terrain_stock: Stock,
    particle_stock: Stock,
    emissions: Vec<(u8, u32, Vector)>,
    implicit_loss: bool,
}

#[derive(Default)]
struct ReturnPages {
    terrain: ReturnedTerrain,
    dirty: BTreeSet<Cell>,
    connectivity: HashSet<Cell>,
    returned: BlockCellSet,
    adjacent: BlockCellSet,
}

impl ReturnPages {
    fn stage_voxel(&mut self, terrain: &Terrain, voxel: Voxel) {
        self.terrain.stage_voxel(terrain, voxel);
        self.dirty.insert(voxel.cell.block());
        self.returned.insert(voxel.cell);
        self.adjacent.insert(voxel.cell);
        self.connectivity.insert(voxel.cell.block());
        for (neighbor, _) in neighbors(voxel.cell) {
            self.adjacent.insert(neighbor);
            self.connectivity.insert(neighbor.block());
        }
    }
}

struct RetirementBatch {
    seed: SleepingMember,
    members: Vec<SleepingMember>,
    prefixes: Option<RetirementPrefixes>,
    nearby: Vec<SleepingMember>,
    bounds: Aabb,
    terrain_revision: u64,
    current: usize,
    raster: retirement::Rasterization,
    staging: Option<PreparingReturn>,
    staged_cells: HashSet<Cell>,
    staged_handles: HashSet<RigidBodyHandle>,
    placements: Vec<PreparedReturn>,
    rejected: Vec<SleepingMember>,
    changed_blocks: BTreeMap<Cell, Vec<Cell>>,
    unjoined_shapes: BTreeMap<Cell, Option<SharedShape>>,
    pending_seams: BTreeSet<Cell>,
    prepared_shapes: Vec<(Cell, Option<SharedShape>)>,
    shape_work: Option<collider_work::ColliderShapeWork>,
    seam_work: Option<collider_work::ColliderSeamWork>,
    collider_sources: BTreeMap<Cell, u64>,
    wakes: Option<Vec<RigidBodyHandle>>,
    contact_scan: RetirementContacts,
    retained_supports: Vec<SleepingMember>,
    pages: ReturnPages,
}

struct RetirementPrefixes {
    members: Vec<SleepingMember>,
    next_len: usize,
}

impl RetirementBatch {
    fn commit_units(&self, live_bodies: usize, new_bodies: usize) -> usize {
        RELEASE_COMMIT_UNITS
            + self.pages.terrain.commit_units()
            + self.pages.connectivity.len()
            + 4 * (self.pages.dirty.len() + self.changed_blocks.len() + self.unjoined_shapes.len())
            + 8 * self.placements.len()
            + self.placements.iter().map(|plan| plan.emissions.len()).sum::<usize>()
            + self.rejected.len()
            + self.retained_supports.len()
            + self.wakes.as_ref().map_or(0, Vec::len)
            + live_bodies.div_ceil(16)
            + new_bodies.div_ceil(16)
    }

    fn restart(&mut self) {
        self.current = 0;
        self.staged_cells.clear();
        self.staged_handles.clear();
        self.placements.clear();
        self.rejected.clear();
        self.changed_blocks.clear();
        self.unjoined_shapes.clear();
        self.pending_seams.clear();
        self.prepared_shapes.clear();
        self.shape_work = None;
        self.seam_work = None;
        self.collider_sources.clear();
        self.wakes = None;
        self.contact_scan = RetirementContacts::default();
        self.pages = ReturnPages::default();
    }

    fn next_prefix(&mut self) -> bool {
        let prefixes = self.prefixes.get_or_insert_with(|| RetirementPrefixes {
            members: self.members.clone(),
            next_len: 1,
        });
        if prefixes.next_len >= prefixes.members.len() {
            return false;
        }
        self.members = prefixes.members[..prefixes.next_len].to_vec();
        prefixes.next_len += 1;
        self.retained_supports.clear();
        self.restart();
        true
    }
}

#[derive(Default)]
struct RetirementContacts {
    next_nearby: usize,
    support_chain: Vec<ColliderHandle>,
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

#[derive(Clone, Copy, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConstructionTimings {
    pub input_preparation_ms: f64,
    pub structure_preparation_ms: f64,
    pub standing_validation_ms: f64,
    pub settlement_preparation_ms: f64,
    pub collider_preparation_ms: f64,
    pub initial_physics_ms: f64,
    pub slice_count: usize,
    pub peak_slice_work_units: usize,
    pub peak_slice_ms: f64,
}

pub struct World {
    construction_timings: ConstructionTimings,
    config: WorldConfig,
    terrain: Terrain,
    structure_regions: Option<StructureRegions>,
    physics: PhysicsWorld,
    terrain_colliders: HashMap<Cell, ColliderHandle>,
    bodies: Vec<FragmentBody>,
    step: u64,
    pending_edits: VecDeque<edits::EditOffer>,
    active_edit: Option<edits::DirectEdit>,
    edits_offered: usize,
    release_invalidation: Option<edits::ReleaseInvalidation>,
    dirty_blocks: BTreeSet<Cell>,
    published_block_bits: HashMap<Cell, [u8; 512]>,
    new_bodies: Vec<NewBody>,
    new_body_materials: Vec<Vec<u8>>,
    particles: Vec<Particle>,
    particle_history: crate::checksum::Checksum,
    removed_ids: Vec<u32>,
    next_body_id: u32,
    damage: DamageWork,
    next_damage: DamageWork,
    release_queue: VecDeque<QueuedFragment>,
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
    implicit_lost: Stock,
    escaped_loss: Option<EscapedLoss>,
    escaped_scan: usize,
    particle_stock: Stock,
    fragment_cells_total: usize,
    fragment_particle_cells_total: usize,
    impacts: VecDeque<PendingImpact>,
    structure_yields_to_body: bool,
    body_fracture: Option<BodyFracture>,
    prepared_body_impact: Option<PreparedImpact>,
    body_impact_transfer: Option<ImpactTransfer>,
}

impl World {
    pub fn has_support_group(&self, index: u32) -> bool {
        matches!(self.config.terrain, TerrainKind::Bauwerk(scene) if index < scene.group_count())
    }

    pub fn new(config: WorldConfig) -> Self {
        Self::builtin_loader(config).complete()
            .expect("built-in scene must have stable initial geometry (scene, released faces, unsupported cells)")
    }

    pub(crate) fn builtin_loader(config: WorldConfig) -> WorldLoader {
        let started = now_ms();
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
        WorldLoader::new(config, terrain, haufen, false, started)
    }

    pub fn lagoon(seed: u64, heights: &[u8]) -> Result<Self, &'static str> {
        Self::heightfield(seed, heights, crate::material::STONE)
    }

    pub fn terrain_material_at(&self, x: i32, y: i32, z: i32) -> u8 {
        self.terrain.material_at(Cell([x, y, z])).unwrap_or(0)
    }

    pub fn heightfield(seed: u64, heights: &[u8], base: u8) -> Result<Self, &'static str> {
        Self::heightfield_loader(seed, heights, base)?.complete()
            .map_err(|_| "lagoon terrain has unstable initial geometry")
    }

    pub fn material_columns(seed: u64, offsets: &[u32], runs: &[u32], palette: &[u8]) -> Result<Self, String> {
        Self::material_columns_loader(seed, offsets, runs, palette)?.complete().map_err(|(_, faces, unsupported)| {
            format!("material columns have unstable initial geometry: {faces} released faces, {unsupported} unsupported cells")
        })
    }

    pub(crate) fn city_view(seed: u64, bytes: &[u8]) -> Result<Self, String> {
        Self::city_loader(seed, bytes)?.complete().map_err(|(_, faces, unsupported)| {
            format!("city has unstable initial geometry: {faces} released faces, {unsupported} unsupported cells")
        })
    }

    pub(crate) fn heightfield_loader(seed: u64, heights: &[u8], base: u8) -> Result<WorldLoader, &'static str> {
        let started = now_ms();
        let terrain = Terrain::heightfield(heights, base)?;
        Ok(Self::landscape_loader(seed, terrain, false, started))
    }

    pub(crate) fn material_columns_loader(
        seed: u64, offsets: &[u32], runs: &[u32], palette: &[u8],
    ) -> Result<WorldLoader, String> {
        let started = now_ms();
        let mut terrain = Terrain::material_columns(offsets, runs, palette)?;
        terrain.track_material_changes();
        Ok(Self::landscape_loader(seed, terrain, true, started))
    }

    pub(crate) fn city_loader(seed: u64, bytes: &[u8]) -> Result<WorldLoader, String> {
        let started = now_ms();
        let terrain = crate::voxel_scene::city_terrain(bytes)?;
        Ok(Self::landscape_loader(seed, terrain, false, started))
    }

    fn landscape_loader(seed: u64, terrain: Terrain, settle: bool, started: f64) -> WorldLoader {
        let config = WorldConfig { terrain: TerrainKind::Sprengplatz, seed, haufen_count: 0 };
        WorldLoader::new(config, terrain, None, settle, started)
    }

    #[cfg(test)]
    fn from_terrain(
        config: WorldConfig,
        terrain: Terrain,
        haufen: Option<Haufen>,
    ) -> Result<Self, (TerrainKind, usize, usize)> {
        WorldLoader::new(config, terrain, haufen, false, now_ms()).complete()
    }

    fn from_loader(loader: WorldLoader) -> Self {
        let WorldLoader {
            config,
            terrain,
            haufen,
            structure_regions,
            physics,
            terrain_colliders,
            dirty_blocks,
            damage,
            timings,
            unspawned_stock,
            ..
        } = loader;
        let mut limits = WorkLimits::for_terrain(config.terrain);
        if let Some(haufen) = &haufen {
            limits.active_limit = haufen.stock.len();
        }
        let mut initial_stock = terrain.stock();
        initial_stock.add(unspawned_stock);
        Self {
            construction_timings: timings,
            config,
            terrain,
            structure_regions,
            physics,
            terrain_colliders,
            bodies: Vec::new(),
            step: 0,
            pending_edits: VecDeque::new(),
            active_edit: None,
            edits_offered: 0,
            release_invalidation: None,
            dirty_blocks,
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
            implicit_lost: Stock::default(),
            escaped_loss: None,
            escaped_scan: 0,
            particle_stock: Stock::default(),
            fragment_cells_total: 0,
            fragment_particle_cells_total: 0,
            impacts: VecDeque::new(),
            structure_yields_to_body: false,
            body_fracture: None,
            prepared_body_impact: None,
            body_impact_transfer: None,
        }
    }

    pub fn submit(&mut self, edit: Edit) {
        self.offer_edit(edit, None);
    }

    fn offer_edit(&mut self, edit: Edit, expected_material: Option<u8>) {
        self.pending_edits.push_back(edits::EditOffer { edit, step: self.step, expected_material });
        self.edits_offered += 1;
    }

    pub fn configure_work(&mut self, limits: WorkLimits) -> bool {
        if self.step != 0
            || !limits.work_budget_ms.is_finite()
            || !(0.25..=12.0).contains(&limits.work_budget_ms)
            || limits.particle_threshold != DEFAULT_PARTICLE_THRESHOLD
            || !(1..=haufen::MAX_POPULATION).contains(&limits.active_limit)
        {
            return false;
        }
        self.limits = limits;
        true
    }

    pub fn work_limits(&self) -> WorkLimits {
        self.limits
    }

    pub fn construction_timings(&self) -> ConstructionTimings {
        self.construction_timings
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
        let structure = self.is_structure_scene();
        let competing_damage = self.damage.pending()
            || self.next_damage.pending()
            || self.release_queue_count() > 0
            || !self.pending_edits.is_empty()
            || self.active_edit.is_some();
        let guaranteed = work_available_units / 6;
        let wants_impact = self.body_impact_transfer.is_some()
            || self.impacts.iter().any(|i| matches!(i.target, Target::Body { .. }));
        let return_ceiling = work_available_units - if wants_impact { guaranteed } else { 0 };
        let wants_return = self.haufen.is_none() && (self.retirement_batch.is_some()
            || self.bodies.iter().any(|body| body.sleeping_since.is_some_and(|since|
                self.step - since >= RETURN_AFTER_STEPS)
                && body.members.len() <= MAX_RASTERIZED_BODY_CELLS
                && !body.return_budget_blocks(self.terrain_revision, return_ceiling)
                && body.raster_rejected_at != Some(self.terrain_revision)));
        let return_reserve = if wants_return {
            let next_work = self.retirement_next_work(return_ceiling);
            guaranteed.max(next_work)
        } else {
            0
        };
        let maximum_impact_units = work_available_units - if wants_return { guaranteed } else { 0 };
        let impact_share = work_available_units - return_reserve;
        let impact_minimum = guaranteed.min(impact_share);
        let impact_reserve = if wants_impact {
            let quote = self.impact_commit_units();
            if quote <= maximum_impact_units { impact_minimum.max(quote.min(impact_share)) } else { impact_minimum }
        } else {
            0
        };
        let release_reserve = self.minimum_release_work(work_available_units)
            .min(work_available_units - return_reserve - impact_reserve);
        // The two reservations are offered every step. Unspent work returns to
        // the shared budget. All limits depend only on the simulation state.
        let edit_allowance = if competing_damage {
            (work_available_units / 2)
                .min(work_available_units - return_reserve - impact_reserve - release_reserve)
        } else {
            work_available_units
        };
        let started = now_ms();
        let had_direct_changes = work.with_allowance(edit_allowance, |slice| {
            self.apply_direct_edits(slice, &mut report)
        });
        report.direct_edits_ms = now_ms() - started;
        if self.haufen.is_none() {
            let allowance = work.remaining().saturating_sub(return_reserve + impact_reserve + release_reserve);
            work.with_allowance(allowance.min(guaranteed), |slice| self.retire_escaped_debris(slice, &mut report));
        }
        if wants_impact {
            let allowance = if competing_damage { impact_reserve }
                else { work.remaining().saturating_sub(return_reserve) };
            let before = work.used();
            work.with_allowance(allowance, |slice| self.apply_body_impact(slice, maximum_impact_units, &mut report));
            report.body_plan_work_units = work.used() - before;
        }
        if wants_return {
            let allowance = if competing_damage { return_reserve } else { work.remaining().min(return_ceiling) };
            let before = work.used();
            work.with_allowance(allowance, |slice| self.return_debris(slice, return_ceiling, &mut report));
            report.return_work_units = work.used() - before;
        }
        let release_already_waiting = !self.release_queue.is_empty();
        let started = now_ms();
        if self.release_invalidation.is_none() {
            let allowance = work.remaining().saturating_sub(release_reserve);
            work.with_allowance(allowance, |slice| self.advance_damage(slice, &mut report));
        }
        report.damage_ms = now_ms() - started;
        let expires_now = self
            .release_queue
            .front()
            .is_some_and(|fragment| self.step - fragment.detached_step >= MAX_ATTACHED_WAIT_STEPS);
        if self.release_invalidation.is_none() && !self.release_queue.is_empty()
            && (release_already_waiting || structure)
            && (expires_now || work.remaining() > 0)
        {
            self.release_fragments(&mut work, &mut report);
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
            }
        }
        if self.release_invalidation.is_none() {
            self.prepare_queued_release_colliders(&mut work, &mut report);
        }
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
                report.return_budget_blocked_bodies +=
                    usize::from(body.return_budget_blocks(self.terrain_revision, return_ceiling));
                report.rest_retained_large_bodies +=
                    usize::from(body.members.len() > MAX_RASTERIZED_BODY_CELLS);
                report.rest_retained_geometry_bodies +=
                    usize::from(body.raster_rejected_at == Some(self.terrain_revision));
            } else {
                body.sleeping_since = None;
                body.raster_rejected_at = None;
                body.return_budget_blocked_at = None;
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
        report.release_queue_length = self.release_queue_count();
        report.release_wait_max_steps = self.release_wait.max_steps;
        if self.release_wait.fragments > 0 {
            report.release_wait_mean_steps =
                self.release_wait.sum_steps as f64 / self.release_wait.fragments as f64;
        }
        let oldest_plan = self.damage.plans.iter().chain(&self.next_damage.plans)
            .map(|plan| plan.queued_step)
            .chain(self.impacts.iter().map(|impact| impact.queued_step))
            .chain(self.body_impact_transfer.as_ref().map(|transfer| transfer.queued_step))
            .min();
        report.oldest_plan_wait_steps = oldest_plan.map_or(0, |since| self.step - since);
        report.oldest_queued_wait_steps = self.oldest_release_step().into_iter()
            .chain(self.oldest_edit_step())
            .chain(self.damage.oldest_waiting_since)
            .chain(self.next_damage.oldest_waiting_since)
            .chain(self.damage.enqueue.as_ref().map(|job| job.found_at))
            .chain(self.damage.enqueue_age.as_ref().map(|job| job.discarded.found_at))
            .chain(oldest_plan)
            .min()
            .map_or(0, |detached_step| self.step - detached_step);
        report.return_stats = self.return_stats;
        report.fracture_plans_pending = self.damage.plans.len() + self.next_damage.plans.len();
        report.generation_pending = usize::from(report.fracture_plans_pending > 0);
        report.connectivity_pending = usize::from(
            self.damage.pending() || self.next_damage.pending(),
        );
        report.impact_pending = self.impacts.len() + usize::from(self.body_impact_transfer.is_some());
        report.work_units = work.used();
        self.report_balance(&mut report);
        let dirty_before = self.dirty_blocks.len();
        self.dirty_blocks.retain(|&key| {
            changed_block_bits(&self.terrain, &self.published_block_bits, key).is_some()
        });
        report.changed_terrain_blocks = self.dirty_blocks.len();
        report.unchanged_dirty_blocks_suppressed = dirty_before - report.changed_terrain_blocks;
        let pending = report.edits_waiting + report.edits_in_progress + report.generation_pending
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
        // The body balance includes prepared remnants that have left Rapier and
        // retain fragment ownership until their individual publication.
        let pending = self.body_impact_transfer.as_ref().map_or_else(Stock::default, |transfer| transfer.stock);
        report.initial_cells = self.initial_stock.cells;
        report.initial_mass_kg = self.initial_stock.mass_kg;
        report.terrain_cells = terrain.cells;
        report.terrain_mass_kg = terrain.mass_kg;
        report.body_cells = bodies.cells + pending.cells;
        report.body_mass_kg = bodies.mass_kg + pending.mass_kg;
        report.pending_impact_cells = pending.cells;
        report.pending_impact_mass_kg = pending.mass_kg;
        report.particle_cells = self.particle_stock.cells;
        report.particle_mass_kg = self.particle_stock.mass_kg;
        report.direct_removed_cells_total = self.direct_removed.cells;
        report.direct_removed_mass_kg = self.direct_removed.mass_kg;
        report.implicit_lost_cells_total = self.implicit_lost.cells;
        report.implicit_lost_mass_kg = self.implicit_lost.mass_kg;
        report.unspawned_cells = self.unspawned_stock.cells;
        report.unspawned_mass_kg = self.unspawned_stock.mass_kg;
        report.fragment_cells_total = self.fragment_cells_total;
        report.fragment_particle_cells_total = self.fragment_particle_cells_total;
    }

    fn advance_damage(&mut self, work: &mut WorkBudget, report: &mut StepReport) {
        if !self.release_queue.is_empty() {
            return;
        }
        if !self.damage.pending() {
            self.damage = std::mem::take(&mut self.next_damage);
        }
        if let Some(mut carry) = self.damage.enqueue_age.take() {
            let started = now_ms();
            let before = work.used();
            let ready = carry.advance(&self.terrain, &mut self.damage, work);
            report.queue_disconnected_ms += now_ms() - started;
            report.connectivity_work_units += work.used() - before;
            if !ready {
                self.damage.enqueue_age = Some(carry);
                return;
            }
        }
        if self.damage.enqueue.is_some() && !self.advance_enqueue(work, report) {
            return;
        }
        if !self.advance_damage_faces(work, report) {
            return;
        }
        while let Some(plan) = self.damage.plans.front_mut() {
            let start = now_ms();
            let faces = plan.advance(&self.terrain, work);
            report.generate_ms += now_ms() - start;
            let Some(released_faces) = faces else { return };
            self.damage.plans.pop_front();
            report.fracture_plans_completed += 1;
            self.damage.face_batch = Some(DamageFaces {
                faces: released_faces,
                ..DamageFaces::default()
            });
            if !self.advance_damage_faces(work, report) {
                return;
            }
        }
        if !self.damage.pending() || work.remaining() == 0 {
            return;
        }
        // With no awake bodies, more visits can use the budget otherwise
        // needed for contacts. The rates remain fixed for a given state.
        let (stability_rate, connectivity_rate) = if self.awake_bodies() == 0 {
            match self.config.terrain {
                // Connectivity follows local slot indices when rebuilding labels.
                TerrainKind::Sprengplatz => (2, 4),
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
            self.damage.preliminary = self.advance_connectivity(work, 4, report);
            if self.damage.preliminary.is_none() {
                return;
            }
        }
        if !self.damage.stability_complete {
            let search = self.damage.stability.get_or_insert_with(|| StabilitySearch::pending(self.config.seed));
            let started = now_ms();
            let before = work.used();
            let prepared = work.advance_at_rate(stability_rate, |budget| {
                search.prepare(&self.damage.applied, budget, |cell| {
                    self.damage.search.as_ref().is_none_or(|search| !search.is_detached(&self.terrain, cell))
                })
            });
            report.search_setup_ms += now_ms() - started;
            report.stability_work_units += work.used() - before;
            if !prepared {
                return;
            }
            if let Some(result) = &mut self.damage.preliminary
                && !result.fragments.is_empty()
            {
                let fragments = std::mem::take(&mut result.fragments);
                self.queue_disconnected(fragments, false);
                self.advance_enqueue(work, report);
                return;
            }
            let search = self.damage.stability.as_mut().unwrap();
            let start = now_ms();
            let before = work.used();
            let separation = work.advance_at_rate(stability_rate, |budget| {
                search.advance(&self.terrain, budget, self.structure_regions.as_ref())
            });
            report.stability_work_units += work.used() - before;
            report.stability_ms += now_ms() - start;
            let Some(separation) = separation else {
                return;
            };
            self.damage.face_batch = Some(DamageFaces {
                faces: separation.faces,
                stability: Some((separation.cells, separation.remainder)),
                ..DamageFaces::default()
            });
            if !self.advance_damage_faces(work, report) {
                return;
            }
        }
        let result = self.damage.preliminary.take()
            .or_else(|| self.advance_connectivity(work, connectivity_rate, report));
        let Some(result) = result else { return };
        assert_ne!(result.status, Status::UnknownBoundary);
        self.queue_disconnected(result.fragments, true);
        self.advance_enqueue(work, report);
    }

    fn advance_connectivity(
        &mut self,
        work: &mut WorkBudget,
        rate: usize,
        report: &mut StepReport,
    ) -> Option<Connectivity> {
        let search = self.damage.search.get_or_insert_with(ConnectivitySearch::default);
        let started = now_ms();
        let before = work.used();
        let prepared = work.advance_at_rate(rate, |budget| {
            search.prepare(&self.damage.applied, &self.damage.seeds, budget)
        });
        report.connectivity_work_units += work.used() - before;
        report.search_setup_ms += now_ms() - started;
        if !prepared {
            return None;
        }
        let started = now_ms();
        let before = work.used();
        let result = work.advance_at_rate(rate, |budget| search.advance(&mut self.terrain, budget));
        report.connectivity_work_units += work.used() - before;
        report.connectivity_ms += now_ms() - started;
        result
    }

    fn advance_damage_faces(&mut self, work: &mut WorkBudget, report: &mut StepReport) -> bool {
        let Some(batch) = &mut self.damage.face_batch else { return true };
        let started = now_ms();
        let before = work.used();
        while let Some(&face) = batch.faces.get(batch.cursor) {
            if !work.try_charge(1) {
                break;
            }
            batch.cursor += 1;
            if self.terrain.release_face(face) {
                self.damage.applied.released_faces.push(face);
                batch.applied = true;
            }
        }
        report.apply_ms += now_ms() - started;
        if batch.stability.is_some() {
            report.stability_work_units += work.used() - before;
        }
        if batch.cursor < batch.faces.len() {
            return false;
        }
        let batch = self.damage.face_batch.take().unwrap();
        if let Some((cells, remainder)) = batch.stability {
            report.stability_passes_completed += 1;
            report.stability_released_cells += cells;
            if batch.applied {
                self.damage.preliminary = None;
                self.damage.search = None;
            }
            let recheck = batch.applied && !remainder.is_empty();
            self.damage.stability_complete = !recheck;
            self.damage.stability = recheck.then(|| StabilitySearch::from_seeds(remainder, self.config.seed));
            return !recheck;
        }
        true
    }

    fn queue_disconnected(&mut self, fragments: Vec<Vec<Voxel>>, final_search: bool) {
        self.damage.enqueue = Some(EnqueueFragments::new(fragments, self.step, self.edit_centers.len(), final_search));
    }

    fn advance_enqueue(&mut self, work: &mut WorkBudget, report: &mut StepReport) -> bool {
        let started = now_ms();
        let before = work.used();
        let enqueue = self.damage.enqueue.as_mut().unwrap();
        let ready = enqueue.advance(
            &self.damage.waiting_since,
            &self.edit_centers[..enqueue.center_count],
            &self.next_damage.affected_blocks,
            work,
        );
        report.queue_disconnected_ms += now_ms() - started;
        report.connectivity_work_units += work.used() - before;
        if !ready {
            return false;
        }
        let enqueue = self.damage.enqueue.take().unwrap();
        let queued = !enqueue.ready.is_empty();
        if queued {
            self.queued_blocks = enqueue.blocks;
            self.release_queue = enqueue.ready;
            if enqueue.overlaps_next_damage {
                self.start_release_invalidation();
            }
            self.first_release_pending = true;
        }
        if enqueue.final_search {
            self.damage = DamageWork::default();
            if !queued && !self.next_damage.pending() && self.active_edit.is_none() {
                self.impulses.clear();
                self.edit_centers.clear();
                self.structure_launch = None;
            }
            return false;
        }
        !queued
    }

    fn release_fragments(&mut self, work: &mut WorkBudget, report: &mut StepReport) {
        let start = now_ms();
        let mut batch = Vec::new();
        let awake_at_start = self.awake_for_admission();
        let mut admitted_bodies = 0;
        let mut rebuild = BTreeSet::new();
        let mut load = self.release_physics_load(awake_at_start);
        while let Some(first) = self.release_queue.front() {
            let at_limit = awake_at_start + admitted_bodies >= self.limits.active_limit;
            let wait_limit = if first.members.len() >= LARGE_FALLBACK_CELLS {
                LARGE_FALLBACK_WAIT_STEPS
            } else {
                MAX_ATTACHED_WAIT_STEPS
            };
            let fragment = first;
            let waited_steps = self.step - fragment.detached_step;
            let wants_body = fragment.members.len() >= self.limits.particle_threshold;
            let overload_particle =
                fragment.overload_started || (wants_body && at_limit && waited_steps >= wait_limit);
            let makes_body = wants_body && !overload_particle;
            if makes_body && at_limit {
                break;
            }
            let member_start = if overload_particle {
                // A corner cell can affect four collider blocks in addition to stock and output.
                let packet_limit = (work.limit().saturating_sub(RELEASE_COMMIT_UNITS) / 6)
                    .clamp(1, LARGE_FALLBACK_CELLS);
                fragment.members.len().saturating_sub(packet_limit)
            } else {
                0
            };
            let release_members = &fragment.members[member_start..];
            let batch_limit = self.release_batch_limit();
            if makes_body && admitted_bodies >= batch_limit {
                break;
            }
            let packet = ReleasePacket { member_start, makes_body, overload_particle };
            if self.large_release.as_ref().is_some_and(|plan| plan.packet == packet)
                || (makes_body && fragment.members.len() >= STAGED_RELEASE_CELLS)
                || work.limit() < STAGED_COLLIDER_BLOCK_UNITS
                || !work.try_charge(release_members.len().div_ceil(4))
            {
                if !batch.is_empty() {
                    break;
                }
                self.advance_large_release(packet, work, report);
                report.release_ms = now_ms() - start;
                return;
            }
            let mut fragment_blocks = BTreeSet::new();
            for voxel in release_members {
                self.collect_collider_blocks(voxel.cell, &mut fragment_blocks);
            }
            let additional_blocks = fragment_blocks.difference(&rebuild).count();
            // New contacts grow with the current awake set. The block cost
            // also includes neighbors whose voxel faces have to be rejoined.
            let awake = awake_at_start + admitted_bodies;
            let charge =
                release_work_charge(makes_body, awake, release_members.len(), additional_blocks);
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
            if !work.try_charge(charge) {
                if batch.is_empty() {
                    self.advance_large_release(packet, work, report);
                    report.release_ms = now_ms() - start;
                    return;
                }
                break;
            }
            rebuild.append(&mut fragment_blocks);
            admitted_bodies += usize::from(makes_body);
            if makes_body {
                load.admit(faces);
            }
            let members = self.take_release_packet(packet);
            self.large_release = None;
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
        if !batch.is_empty() {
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
                self.insert_fragment(body, release.members, pose, release.velocity);
                report.new_bodies += 1;
                report.released_bodies += 1;
                self.first_release_pending = false;
            } else {
                self.fragment_particle_cells_total += release.members.len();
                self.publish_particle(
                    &release.members, WORLD_ORIGIN, Pose::IDENTITY, |_| release.velocity, report,
                );
            }
        }
        self.finish_release_batch();
        report.rapier_transfer_ms += now_ms() - after_prepare;
        report.release_ms = now_ms() - start;
    }

    fn finish_release_batch(&mut self) {
        if self.release_queue.is_empty() {
            self.queued_blocks.clear();
            if self.active_edit.is_none() && !self.next_damage.pending() && !self.damage.pending()
            {
                self.impulses.clear();
                self.edit_centers.clear();
                self.structure_launch = None;
            }
        }
    }

    fn take_release_packet(&mut self, packet: ReleasePacket) -> Vec<Voxel> {
        if packet.member_start == 0 {
            self.release_queue.pop_front().unwrap().members
        } else {
            let fragment = self.release_queue.front_mut().unwrap();
            fragment.overload_started = true;
            fragment.members.split_off(packet.member_start)
        }
    }

    fn minimum_release_work(&self, step_limit: usize) -> usize {
        let (Some(plan), Some(fragment), None) = (
            &self.large_release,
            self.release_queue.front(),
            &self.release_invalidation,
        ) else {
            return 0;
        };
        if plan.packet.makes_body && self.awake_for_admission() >= self.limits.active_limit {
            return 0;
        }
        let cells = fragment.members.len() - plan.packet.member_start;
        let formed = plan.formation.as_ref().map_or_else(
            || plan.next_particle_cell == cells,
            |formation| formation.next_inertia == cells,
        );
        if !formed {
            1
        } else if !plan.blocks.is_empty() {
            if plan.shape_work.is_some() || step_limit < STAGED_COLLIDER_BLOCK_UNITS {
                COLLIDER_CHUNK_UNITS
            } else {
                STAGED_COLLIDER_BLOCK_UNITS
            }
        } else if !plan.pending_seams.is_empty() {
            if plan.seam_work.is_some() || step_limit < STAGED_COLLIDER_BLOCK_UNITS {
                COLLIDER_CHUNK_UNITS
            } else {
                STAGED_COLLIDER_BLOCK_UNITS
            }
        } else {
            let commit = plan.commit_units(cells);
            if commit > step_limit { 1 } else { commit }
        }
    }

    fn advance_large_release(
        &mut self,
        packet: ReleasePacket,
        work: &mut WorkBudget,
        report: &mut StepReport,
    ) {
        if work.remaining() == 0 {
            return;
        }
        let started = now_ms();
        let queued = self.release_queue.front().unwrap();
        let members = &queued.members[packet.member_start..];
        let waited_steps = self.step - queued.detached_step;
        let track_materials = self.terrain.tracks_material_changes();
        let mut plan = self.large_release.take()
            .filter(|plan| plan.packet == packet)
            .unwrap_or_else(|| LargeRelease::new(packet, members[0].cell, members.len(), track_materials));
        let mut record_cell = |voxel: &Voxel| {
            let key = voxel.cell.block();
            plan.blocks.insert(key);
            plan.removed_by_block.entry(key).or_default().push(voxel.cell);
            for neighbor in collider_seam_neighbors(voxel.cell) {
                let key = neighbor.block();
                plan.boundary_blocks.insert(key);
                if self.terrain.contains(neighbor) {
                    plan.blocks.insert(key);
                }
            }
        };
        let formed = if let Some(formation) = &mut plan.formation {
            formation.advance(members, work, |voxel, faces| {
                record_cell(voxel);
                collect_inner_faces(&self.terrain, members, voxel.cell, faces);
            })
        } else {
            while let Some(voxel) = members.get(plan.next_particle_cell) {
                if !work.try_charge(1) {
                    break;
                }
                record_cell(voxel);
                plan.next_particle_cell += 1;
            }
            plan.next_particle_cell == members.len()
        };
        report.formation_ms += now_ms() - started;
        if !formed {
            self.large_release = Some(plan);
            return;
        }
        let prepare_started = now_ms();
        while let Some(key) = plan.shape_work.as_ref().map(|(key, _)| *key)
            .or_else(|| plan.blocks.first().copied())
        {
            let Some((shape, change)) = self.prepare_release_shape(&mut plan, key, work) else {
                self.large_release = Some(plan);
                report.release_prepare_ms += now_ms() - prepare_started;
                return;
            };
            plan.blocks.remove(&key);
            if let Some(change) = change {
                plan.terrain_changes.insert(key, change);
            }
            plan.terrain_shapes.insert(key, shape);
            plan.pending_seams.insert(key);
        }
        while let Some(key) = plan.seam_work.as_ref().map(|(key, _)| *key)
            .or_else(|| plan.pending_seams.first().copied())
        {
            let mut seam = plan.seam_work.take().map(|(_, seam)| seam).unwrap_or_default();
            let Some(shape) = seam.advance(self, key, &plan.terrain_shapes, work) else {
                if seam.started() {
                    plan.seam_work = Some((key, seam));
                }
                self.large_release = Some(plan);
                report.release_prepare_ms += now_ms() - prepare_started;
                return;
            };
            plan.pending_seams.remove(&key);
            plan.joined_shapes.insert(key, shape);
        }
        report.release_prepare_ms += now_ms() - prepare_started;
        let commit_units = plan.commit_units(members.len());
        let configured_units = (self.limits.work_budget_ms * 1_000.0).round() as usize;
        if packet.makes_body
            && commit_units > configured_units
            && waited_steps >= LARGE_FALLBACK_WAIT_STEPS
        {
            // Even a full step cannot activate this many affected blocks atomically.
            self.release_queue.front_mut().unwrap().overload_started = true;
            report.release_deferred_steps += 1;
            return;
        }
        if !work.try_charge(commit_units) {
            self.large_release = Some(plan);
            report.release_deferred_steps += 1;
            return;
        }
        // A nearby edit can change the support role of a column above its own collider.
        for (&key, change) in &plan.terrain_changes {
            if !self.terrain.release_block_current(change) {
                plan.blocks.insert(key);
            }
        }
        if !plan.blocks.is_empty() {
            self.large_release = Some(plan);
            return;
        }
        let commit_started = now_ms();
        let members = self.take_release_packet(packet);
        for (key, change) in plan.terrain_changes {
            self.terrain.commit_release_block(change);
            self.dirty_blocks.insert(key);
        }
        self.terrain_revision += 1;
        for (key, shape) in plan.joined_shapes {
            self.set_terrain_collider(key, shape);
            report.release_prepared_blocks += 1;
        }
        report.release_collider_ms += now_ms() - commit_started;
        self.release_wait.record(waited_steps);
        self.fragment_cells_total += members.len();
        if !packet.makes_body {
            if packet.overload_particle {
                report.overload_particle_fragments += 1;
                report.overload_particle_cells += members.len();
            }
            self.fragment_particle_cells_total += members.len();
            let velocity = fragment_velocity(&members, &self.impulses);
            self.publish_particle(&members, WORLD_ORIGIN, Pose::IDENTITY, |_| velocity, report);
            self.finish_release_batch();
            report.rapier_transfer_ms += now_ms() - commit_started;
            return;
        }
        let (body, body_cells, body_materials) = plan.formation.unwrap().finish();
        let pose = Pose::from_translation(local_meters(body.origin, WORLD_ORIGIN));
        let velocity = velocity_at_center(
            pose.translation + Vector::from_array(body.mass.center.map(|m| m as f32)),
            &self.impulses,
        );
        let body_count = members.len();
        let handle = self.insert_prepared_fragment(
            body, members, body_cells, body_materials, pose, velocity,
        );
        if body_count >= LARGE_STRUCTURE_CELLS {
            self.launch_released_structure(handle, pose);
        }
        self.first_release_pending = false;
        self.finish_release_batch();
        report.new_bodies += 1;
        report.released_bodies += 1;
        report.rapier_transfer_ms += now_ms() - commit_started;
    }

    fn prepare_release_shape(
        &self,
        plan: &mut LargeRelease,
        key: Cell,
        work: &mut WorkBudget,
    ) -> Option<(Option<SharedShape>, Option<ReleasedBlock>)> {
        let removed = plan.removed_by_block.get(&key);
        let mut partial = plan.shape_work.take().map(|(_, progress)| progress).unwrap_or_default();
        if partial.terrain.as_ref().is_some_and(|change| !self.terrain.release_block_current(change)) {
            partial = ReleaseBlockWork::default();
        }
        if !partial.collider.started() && work.limit() >= STAGED_COLLIDER_BLOCK_UNITS {
            if !work.try_charge(STAGED_COLLIDER_BLOCK_UNITS) {
                return None;
            }
            return Some(if let Some(removed) = removed {
                let change = self.terrain.prepare_release_block(key, removed);
                (terrain_shape_from_cells(key, change.cells()), Some(change))
            } else {
                (terrain_shape(&self.terrain, key), None)
            });
        }
        let result = partial.collider.advance(key, |range| {
            if let Some(removed) = removed {
                let change = partial.terrain.get_or_insert_with(|| self.terrain.begin_release_block(key));
                partial.removed_cursor += change.remove_before(&removed[partial.removed_cursor..], range.end);
                change.cells_in(range).collect()
            } else {
                self.terrain.block_cells_in(key, range).collect()
            }
        }, &[], work);
        if let Some(shape) = result {
            debug_assert_eq!(partial.removed_cursor, removed.map_or(0, Vec::len));
            Some((shape, partial.terrain))
        } else {
            if partial.collider.started() {
                plan.shape_work = Some((key, partial));
            }
            None
        }
    }

    fn launch_released_structure(&mut self, handle: RigidBodyHandle, pose: Pose) {
        if let Some(blast) = self.structure_launch.take()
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
                Vector::X * (rigid.mass() * blast.base_velocity), foot, true,
            );
        }
    }

    fn terrain_block_revision(&self, key: Cell) -> u64 {
        self.terrain_block_revisions.get(&key).copied().unwrap_or(0)
    }

    fn release_batch_limit(&self) -> usize {
        if self.first_release_pending {
            // Dense landscape colliders need a smaller first batch while Rapier builds contact pairs.
            if self.is_structure_scene() { 2 } else { 1 }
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
        let block_cost = STAGED_COLLIDER_BLOCK_UNITS;
        if work.remaining() < block_cost || self.large_release.is_some() {
            return;
        }
        let start = now_ms();
        let already_awake = self.awake_for_admission();
        let mut admitted = 0;
        let mut next_step = WorkBudget::new(work.limit());
        let mut blocks = BTreeSet::new();
        let mut selected = Vec::new();
        let batch_limit = self.release_batch_limit();
        let mut load = self.release_physics_load(already_awake);
        for fragment in self.release_queue.iter().take(64) {
            if fragment.members.len() >= STAGED_RELEASE_CELLS || fragment.overload_started {
                break;
            }
            let makes_body = fragment.members.len() >= self.limits.particle_threshold;
            if makes_body
                && (admitted == batch_limit || already_awake + admitted >= self.limits.active_limit)
            {
                break;
            }
            if !work.try_charge(fragment.members.len().div_ceil(4)) {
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

    fn awake_bodies(&self) -> usize {
        self.bodies
            .iter()
            .filter(|body| !self.physics.bodies[body.handle].is_sleeping())
            .count()
    }

    fn awake_for_admission(&self) -> usize {
        self.awake_bodies() + self.body_impact_transfer.as_ref().map_or(0, |transfer| transfer.bodies_remaining)
    }

    fn retire_escaped_debris(&mut self, work: &mut WorkBudget, report: &mut StepReport) {
        for _ in 0..MAX_ESCAPED_DEBRIS_PER_STEP {
            let Some(index) = self.next_escaped_body(work) else {
                break;
            };
            let body = &self.bodies[index];
            let job = self.escaped_loss.get_or_insert_with(|| EscapedLoss {
                body_id: body.id,
                body_index: index,
                next_cell: 0,
                centers: MaterialCenters::default(),
            });
            while job.next_cell < body.members.len() {
                if !work.try_charge(1) {
                    return;
                }
                let end = (job.next_cell + 16).min(body.members.len());
                job.centers.add(&body.members[job.next_cell..end], body.origin);
                job.next_cell = end;
            }
            if !work.try_charge(1) {
                return;
            }
            let job = self.escaped_loss.take().unwrap();
            let body = self.bodies.swap_remove(index);
            self.escaped_scan = index;
            let pose = *self.physics.bodies[body.handle].position();
            self.remove_fragment(body.id, body.handle);
            self.record_implicit_groups(
                body.id,
                job.centers.into_world(pose),
                ImplicitLossReason::BelowFloor,
                report,
            );
            report.escaped_debris_bodies += 1;
            report.escaped_debris_cells += body.members.len();
        }
    }

    fn next_escaped_body(&mut self, work: &mut WorkBudget) -> Option<usize> {
        let below_floor = |body: &FragmentBody| {
            let rigid = &self.physics.bodies[body.handle];
            let pose = *rigid.position();
            pose.translation.y < -1.0
                && rigid.linvel().y < 0.0
                && box_envelope(pose, body.size).1.y < -1.0
        };
        if let Some(job) = &self.escaped_loss {
            if self.bodies.get(job.body_index).is_some_and(|body| body.id == job.body_id && below_floor(body)) {
                return Some(job.body_index);
            }
            self.escaped_loss = None;
        }
        let len = self.bodies.len();
        let mut checked = 0;
        while checked < len && work.try_charge(1) {
            for _ in 0..(len - checked).min(16) {
                let index = self.escaped_scan % len;
                self.escaped_scan = index + 1;
                checked += 1;
                if below_floor(&self.bodies[index]) {
                    return Some(index);
                }
            }
        }
        None
    }

    fn publish_particle(
        &mut self,
        members: &[Voxel],
        origin: Cell,
        pose: Pose,
        velocity_at: impl Fn(Vector) -> Vector,
        report: &mut StepReport,
    ) {
        let groups = members
            .chunks(LARGE_FALLBACK_CELLS)
            .flat_map(|chunk| material_centers(chunk, origin, pose));
        for (material_id, cell_count, center) in groups {
            self.record_particle(material_id, cell_count, center, velocity_at(center), report);
        }
    }

    fn record_particle(
        &mut self,
        material_id: u8,
        cell_count: u32,
        position: Vector,
        velocity: Vector,
        report: &mut StepReport,
    ) {
        let particle = Particle {
            position: position.to_array(),
            velocity: velocity.to_array(),
            cell_count,
            material_id,
        };
        self.particle_history.bytes(&self.step.to_le_bytes());
        self.particle_history.bytes(&particle.cell_count.to_le_bytes());
        self.particle_history.bytes(&[particle.material_id]);
        for value in particle.position.into_iter().chain(particle.velocity) {
            self.particle_history.bytes(&value.to_le_bytes());
        }
        self.particles.push(particle);
        self.particle_stock.add(Stock {
            cells: cell_count as usize,
            mass_kg: f64::from(cell_count) * crate::material::cell_mass(material_id),
        });
        report.particles += 1;
    }

    fn record_implicit_groups(
        &mut self,
        body_id: u32,
        groups: impl Iterator<Item = (u8, u32, Vector)>,
        reason: ImplicitLossReason,
        report: &mut StepReport,
    ) -> Stock {
        let mut lost = Stock::default();
        for (material_id, cell_count, position) in groups {
            let mass_kg = f64::from(cell_count) * crate::material::cell_mass(material_id);
            lost.add(Stock {
                cells: cell_count as usize,
                mass_kg,
            });
            report.implicit_losses.push(ImplicitLoss {
                reason,
                body_id,
                position_m: position.to_array(),
                material_id,
                cell_count,
                mass_kg,
            });
        }
        self.implicit_lost.add(lost);
        lost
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
                    queued_step: self.step,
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
            self.offer_edit(
                Edit::Impact {
                    cell: cell.0,
                    force_n: impact.force_n,
                    energy_j_kg: impact.energy_j_kg,
                },
                Some(material),
            );
        }
    }

    fn apply_body_impact(&mut self, work: &mut WorkBudget, maximum_atomic_units: usize, report: &mut StepReport) {
        if self.body_impact_transfer.is_some() {
            let start = now_ms();
            self.advance_body_impact_transfer(work, report);
            report.impact_body_transfer_ms += now_ms() - start;
            return;
        }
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
        // A whole structure can spend the entire step classifying voxels.
        // Bound its planning slices while keeping the ready atomic transfer independent.
        let planning_units = if body.members.len() >= LARGE_STRUCTURE_CELLS {
            work.remaining().min(LARGE_STRUCTURE_PLAN_UNITS)
        } else {
            work.remaining()
        };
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
            self.prepared_body_impact = work.with_allowance(planning_units, |slice| {
                fracture.advance(&body.members, &body.released_faces, slice)
            }).map(PreparedImpact::new);
            report.impact_body_planning_ms += now_ms() - start;
            if self.prepared_body_impact.is_some() {
                self.body_fracture = None;
            }
            // Keep the parent in Rapier while planning and transfer on a fresh budget.
            return;
        }
        let start = now_ms();
        let prepared = self.prepared_body_impact.as_mut().unwrap();
        let ready = work.with_allowance(planning_units, |slice| {
            prepared.advance(body, self.limits.particle_threshold, self.terrain.tracks_material_changes(), slice)
        });
        report.impact_body_planning_ms += now_ms() - start;
        if !ready {
            return;
        }
        let prepared = self.prepared_body_impact.as_ref().unwrap();
        let child_count = prepared.body_count;
        let rigid = &self.physics.bodies[body.handle];
        let replaced_awake = usize::from(!rigid.is_sleeping());
        let awake = self.awake_bodies();
        let free = self.limits.active_limit.saturating_sub(awake);
        let allowed = child_count.min(free + replaced_awake);
        let quote = prepared.commit_units(allowed);
        let staged = quote > maximum_atomic_units;
        if !work.try_charge(if staged { 3 } else { quote }) {
            return;
        }
        let prepared = self.prepared_body_impact.take().unwrap();
        let start = now_ms();
        if !staged && awake > self.limits.active_limit && replaced_awake == 1 && allowed > 0 {
            report.reused_awake_parent_slots += 1;
        }
        let motion = ImpactMotion {
            pose: *rigid.position(),
            origin: body.origin,
            center: rigid.center_of_mass(),
            linear: rigid.linvel(),
            angular: rigid.angvel(),
        };
        let body = self.bodies.swap_remove(body_index);
        self.remove_fragment(body.id, body.handle);
        self.impacts.remove(index);
        self.fragment_cells_total += body.members.len();
        if allowed > 1 {
            report.impact_body_fragments += allowed;
        }
        if staged {
            let part_count = prepared.parts.len();
            self.body_impact_transfer = Some(ImpactTransfer {
                prepared,
                motion,
                stock: Stock { cells: body.members.len(), mass_kg: body.mass_kg },
                queued_step: impact.queued_step,
                bodies_remaining: allowed,
                admission_limit: awake.max(self.limits.active_limit),
                ordered_by_size: allowed < child_count,
                part_count,
                next_part: 0,
                active_part: None,
                active_part_overloaded: false,
                no_slot_since: None,
                next_particle: 0,
            });
            self.advance_body_impact_transfer(work, report);
            report.impact_body_transfer_ms += now_ms() - start;
            return;
        }
        let BodySplit { chip, mut fragments, .. } = prepared.split;
        if let Some(chip) = chip {
            self.publish_impact_chip(chip, &motion, report);
        }
        let mut parts = prepared.parts;
        let mut priorities = prepared.priorities.into_iter();
        let mut admitted = 0;
        for index in 0..fragments.len() {
            let index = if allowed < child_count { priorities.next().unwrap().1 } else { index };
            let members = std::mem::take(&mut fragments[index]);
            let part = &mut parts[index];
            if admitted < allowed && let Some(child) = part.body.take() {
                admitted += 1;
                self.insert_impact_child(child, members, &motion, report);
            } else {
                report.overload_particle_fragments += usize::from(part.body.is_some());
                if part.body.is_some() {
                    report.overload_particle_cells += members.len();
                }
                self.fragment_particle_cells_total += members.len();
                for particle in &part.particles {
                    self.publish_impact_particle(particle, &motion, report);
                }
            }
        }
        report.impact_body_transfer_ms += now_ms() - start;
    }

    fn advance_body_impact_transfer(&mut self, work: &mut WorkBudget, report: &mut StepReport) {
        let mut transfer = self.body_impact_transfer.take().unwrap();
        if let Some(chip) = transfer.prepared.split.chip {
            if !work.try_charge(1) {
                self.body_impact_transfer = Some(transfer);
                return;
            }
            transfer.prepared.split.chip = None;
            transfer.stock.subtract(Stock::from_voxels(&[chip]));
            self.publish_impact_chip(chip, &transfer.motion, report);
        }
        let members_by_part = &mut transfer.prepared.split.fragments;
        let mut awake = if transfer.bodies_remaining > 0 { self.awake_bodies() } else { 0 };
        while transfer.next_part < transfer.part_count {
            let index = if let Some(index) = transfer.active_part {
                index
            } else {
                if !work.try_charge(1) {
                    break;
                }
                let index = if transfer.ordered_by_size {
                    transfer.prepared.priorities.pop_first().unwrap().1
                } else {
                    let index = transfer.next_part;
                    transfer.prepared.priorities.remove(&(Reverse(members_by_part[index].len()), index));
                    index
                };
                transfer.active_part = Some(index);
                index
            };
            let part = &mut transfer.prepared.parts[index];
            let members = &mut members_by_part[index];
            if awake < transfer.admission_limit {
                transfer.no_slot_since = None;
            }
            if transfer.bodies_remaining > 0 && part.body.is_some() && !transfer.active_part_overloaded
                && awake >= transfer.admission_limit
            {
                // A wake wave can take a reserved slot. Give the body its normal
                // wait before sending its prepared material packets through.
                let since = *transfer.no_slot_since.get_or_insert(self.step);
                if self.step - since < LARGE_FALLBACK_WAIT_STEPS || !work.try_charge(1) {
                    break;
                }
                transfer.active_part_overloaded = true;
                transfer.bodies_remaining -= 1;
            }
            if transfer.bodies_remaining > 0 && part.body.is_some() && !transfer.active_part_overloaded {
                if !work.try_charge(4) {
                    break;
                }
                let child = part.body.take().unwrap();
                transfer.stock.subtract(Stock {
                    cells: members.len(),
                    mass_kg: child.0.mass.total_mass_kg,
                });
                self.insert_impact_child(child, std::mem::take(members), &transfer.motion, report);
                report.reused_awake_parent_slots += usize::from(awake >= self.limits.active_limit);
                awake += 1;
                transfer.bodies_remaining -= 1;
            } else {
                while let Some(particle) = part.particles.get(transfer.next_particle) {
                    if !work.try_charge(1) {
                        self.body_impact_transfer = Some(transfer);
                        return;
                    }
                    let cells = particle.cell_count as usize;
                    if part.body.is_some() {
                        report.overload_particle_fragments += usize::from(transfer.next_particle == 0);
                        report.overload_particle_cells += cells;
                    }
                    transfer.stock.subtract(Stock {
                        cells,
                        mass_kg: f64::from(particle.cell_count) * crate::material::cell_mass(particle.material_id),
                    });
                    self.fragment_particle_cells_total += cells;
                    self.publish_impact_particle(particle, &transfer.motion, report);
                    transfer.next_particle += 1;
                }
                *members = Vec::new();
            }
            part.body = None;
            part.particles = Vec::new();
            transfer.next_part += 1;
            transfer.active_part = None;
            transfer.active_part_overloaded = false;
            transfer.next_particle = 0;
        }
        if transfer.next_part == transfer.part_count {
            assert_eq!(transfer.stock.cells, 0, "body impact transfer retained cells");
            debug_assert!(transfer.stock.mass_kg.abs() <= 1e-8);
            while !members_by_part.is_empty() && work.try_charge(1) {
                let keep = members_by_part.len().saturating_sub(16);
                members_by_part.truncate(keep);
                transfer.prepared.parts.truncate(keep);
            }
        }
        if !members_by_part.is_empty() {
            self.body_impact_transfer = Some(transfer);
        }
    }

    fn insert_impact_child(
        &mut self,
        child: (PreparedFragment, Vec<[i32; 3]>, Vec<u8>),
        members: Vec<Voxel>,
        motion: &ImpactMotion,
        report: &mut StepReport,
    ) {
        let (fragment, positions, materials) = child;
        let offset = local_meters(fragment.origin, motion.origin);
        let local_center = Vector::from_array(fragment.mass.center.map(|value| value as f32));
        let center = motion.pose * (offset + local_center);
        let child_pose = Pose::from_parts(motion.pose * offset, motion.pose.rotation);
        let handle = self.insert_prepared_fragment(fragment, members, positions, materials, child_pose, motion.velocity_at(center));
        self.physics.bodies[handle].set_angvel(motion.angular, true);
        report.new_bodies += 1;
        report.released_bodies += 1;
    }

    fn publish_impact_chip(&mut self, chip: Voxel, motion: &ImpactMotion, report: &mut StepReport) {
        report.impact_body_cells += 1;
        self.fragment_particle_cells_total += 1;
        self.publish_particle(&[chip], motion.origin, motion.pose, |point| motion.velocity_at(point), report);
    }

    fn publish_impact_particle(&mut self, particle: &PreparedParticle, motion: &ImpactMotion, report: &mut StepReport) {
        let position = motion.pose * Vector::from_array(particle.local_position);
        self.record_particle(particle.material_id, particle.cell_count, position, motion.velocity_at(position), report);
    }

    fn impact_commit_units(&self) -> usize {
        let Some(prepared) = &self.prepared_body_impact else {
            return 0;
        };
        if prepared.parts.len() != prepared.split.fragments.len() {
            return 0;
        }
        let Some(parent) = self.bodies.iter().find(|body| body.id == prepared.split.body_id) else {
            return 0;
        };
        let awake = self.awake_bodies();
        let free = self.limits.active_limit.saturating_sub(awake);
        let replaced_awake = usize::from(!self.physics.bodies[parent.handle].is_sleeping());
        prepared.commit_units(prepared.body_count.min(free + replaced_awake))
    }

    fn remove_fragment(&mut self, body_id: u32, handle: RigidBodyHandle) {
        self.remove_fragment_physics(body_id, handle);
        self.new_bodies.retain(|entry| entry.id != body_id);
    }

    fn remove_fragment_physics(&mut self, body_id: u32, handle: RigidBodyHandle) {
        if self.escaped_loss.as_ref().is_some_and(|job| job.body_id == body_id) {
            self.escaped_loss = None;
        }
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
        self.removed_ids.push(body_id);
    }

    fn spawn_haufen_body(&mut self, report: &mut StepReport) {
        if self.awake_bodies() >= self.limits.active_limit {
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

    fn return_debris(&mut self, work: &mut WorkBudget, ceiling: usize, report: &mut StepReport) {
        let start = now_ms();
        self.advance_retirement(work, ceiling, report);
        report.return_ms += now_ms() - start;
    }

    fn retirement_next_work(&self, ceiling: usize) -> usize {
        let Some(batch) = self.retirement_batch.as_ref().filter(|batch| batch.wakes.is_some()) else {
            return 0;
        };
        let commit = batch.commit_units(self.bodies.len(), self.new_bodies.len());
        if commit > ceiling {
            return 0;
        }
        if batch.changed_blocks.is_empty() && batch.pending_seams.is_empty() {
            commit
        } else if ceiling >= STAGED_COLLIDER_BLOCK_UNITS
            && batch.shape_work.is_none() && batch.seam_work.is_none()
        {
            STAGED_COLLIDER_BLOCK_UNITS
        } else {
            0
        }
    }

    fn advance_retirement(&mut self, work: &mut WorkBudget, ceiling: usize, report: &mut StepReport) {
        let Some(mut batch) = self
            .retirement_batch
            .take()
            .filter(|batch| self.retirement_batch_valid(batch))
            .or_else(|| self.begin_retirement(ceiling))
        else {
            return;
        };
        // Sleeping islands leave the contact solver idle. Raster projection can
        // use that headroom while collider construction keeps its own rate.
        let raster_rate = if self.awake_bodies() == 0 { 3 } else { 1 };
        while let Some(member) = batch.members.get(batch.current).copied() {
            if batch.staging.is_none() {
                if !work.try_charge(1) {
                    self.retirement_batch = Some(batch);
                    return;
                }
                let index = self
                    .bodies
                    .iter()
                    .position(|body| body.handle == member.handle)
                    .unwrap();
                let staged = |handle| batch.staged_handles.contains(&handle);
                if self.rests_on_body_without(index, staged) {
                    batch.rejected.push(member);
                    batch.current += 1;
                    continue;
                }
                let body = &self.bodies[index];
                let blockers = self.retirement_blockers(index, staged);
                let placement = work.advance_at_rate(raster_rate, |slice| {
                    batch.raster.advance(
                        &body.members,
                        &body.released_faces,
                        body.origin,
                        member.pose,
                        &self.terrain,
                        &batch.staged_cells,
                        &blockers,
                        slice,
                    )
                });
                let Some(placement) = placement else {
                    self.retirement_batch = Some(batch);
                    return;
                };
                batch.raster = retirement::Rasterization::default();
                // Losing a large fraction of the original geometry is a poor
                // approximation of the settled rigid body.
                if placement.terrain.len() * 4 < body.members.len() * 3 {
                    batch.rejected.push(member);
                    batch.current += 1;
                    continue;
                }
                batch.staging = Some(PreparingReturn::new(placement, body.origin));
            }
            let staging = batch.staging.as_mut().unwrap();
            while let Some(&voxel) = staging.placement.terrain.get(staging.next_cell) {
                if !work.try_charge(1) {
                    self.retirement_batch = Some(batch);
                    return;
                }
                staging.next_cell += 1;
                let cell = voxel.cell;
                batch.pages.stage_voxel(&self.terrain, voxel);
                staging.terrain_stock.record(voxel);
                batch.staged_cells.insert(cell);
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
            let Some(prepared) = staging.advance_remainder(member, &mut batch.pages.terrain, &self.terrain, work) else {
                self.retirement_batch = Some(batch);
                return;
            };
            batch.placements.push(prepared);
            batch.staging = None;
            batch.staged_handles.insert(member.handle);
            batch.current += 1;
        }
        if batch.wakes.is_none() {
            let mut contacts = std::mem::take(&mut batch.contact_scan);
            if !self.advance_retirement_contacts(&batch, &mut contacts, work) {
                batch.contact_scan = contacts;
                self.retirement_batch = Some(batch);
                return;
            }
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
                batch.restart();
                self.retirement_batch = Some(batch);
                return;
            }
            batch.wakes = Some(contacts.wakes);
        }
        let commit_units = batch.commit_units(self.bodies.len(), self.new_bodies.len());
        report.return_commit_demand_units = commit_units;
        if commit_units > ceiling || (batch.prefixes.is_some() && batch.placements.is_empty()) {
            // A prefix keeps the original neighborhood so sleepers left outside
            // it still get the same support-patch check before it can commit.
            if batch.next_prefix() {
                report.return_commit_splits += 1;
                self.retirement_batch = Some(batch);
            } else if let Some(body) = self.bodies.iter_mut().find(|body| body.handle == batch.seed.handle) {
                body.return_budget_blocked_at = Some((self.terrain_revision, ceiling));
            }
            return;
        }
        let collider_start = now_ms();
        while let Some((&key, additions)) = batch.changed_blocks.first_key_value() {
            batch.collider_sources.entry(key).or_insert_with(|| self.terrain_block_revision(key));
            let before = work.used();
            let full = ceiling >= STAGED_COLLIDER_BLOCK_UNITS && batch.shape_work.is_none();
            let shape = if full {
                work.try_charge(STAGED_COLLIDER_BLOCK_UNITS).then(|| {
                    terrain_shape_from_cells(key, self.terrain.block_cells(key).chain(additions.iter().copied()))
                })
            } else if batch.shape_work.is_some() || work.remaining() >= collider_work::COLLIDER_CHUNK_UNITS {
                batch.shape_work.get_or_insert_with(Default::default).advance(
                    key,
                    |range| self.terrain.block_cells_in(key, range).collect(),
                    additions,
                    work,
                )
            } else {
                None
            };
            report.return_collider_work_units += work.used() - before;
            let Some(shape) = shape else {
                self.retirement_batch = Some(batch);
                report.return_collider_ms += now_ms() - collider_start;
                return;
            };
            report.return_collider_operations += 1;
            report.return_collider_full_operations += usize::from(full);
            batch.shape_work = None;
            batch.changed_blocks.pop_first();
            batch.unjoined_shapes.insert(key, shape);
            batch.pending_seams.insert(key);
        }
        while let Some(&key) = batch.pending_seams.first() {
            if batch.seam_work.is_none() {
                for (neighbor, _) in neighbors(key) {
                    if !batch.unjoined_shapes.contains_key(&neighbor) {
                        batch.collider_sources.entry(neighbor)
                            .or_insert_with(|| self.terrain_block_revision(neighbor));
                    }
                }
            }
            let before = work.used();
            let full = ceiling >= STAGED_COLLIDER_BLOCK_UNITS && batch.seam_work.is_none();
            let shape = if full {
                work.try_charge(STAGED_COLLIDER_BLOCK_UNITS).then(|| {
                    self.prepare_terrain_seams(key, &batch.unjoined_shapes)
                })
            } else if batch.seam_work.is_some() || work.remaining() >= collider_work::COLLIDER_CHUNK_UNITS {
                batch.seam_work.get_or_insert_with(Default::default)
                    .advance(self, key, &batch.unjoined_shapes, work)
            } else {
                None
            };
            report.return_collider_work_units += work.used() - before;
            let Some(shape) = shape else {
                self.retirement_batch = Some(batch);
                report.return_collider_ms += now_ms() - collider_start;
                return;
            };
            report.return_collider_operations += 1;
            report.return_collider_full_operations += usize::from(full);
            batch.seam_work = None;
            batch.pending_seams.pop_first();
            batch.prepared_shapes.push((key, shape));
        }
        report.return_collider_ms += now_ms() - collider_start;
        if !work.try_charge(commit_units) {
            self.retirement_batch = Some(batch);
            return;
        }
        if !batch.pages.terrain.is_current(&self.terrain) {
            return;
        }
        if self.damage.search.as_ref().is_some_and(|search| search.touches_blocks(&batch.pages.connectivity))
            || self.damage.stability.as_ref().is_some_and(|search| {
                search.touches_return(&batch.pages.returned, &batch.pages.adjacent)
            })
        {
            self.damage.restart_search();
        }
        batch.pages.terrain.commit(&mut self.terrain, &batch.pages.dirty);
        self.dirty_blocks.extend(batch.pages.dirty);
        let body_indices: HashMap<_, _> = self
            .bodies
            .iter()
            .enumerate()
            .map(|(index, body)| (body.handle, index))
            .collect();
        let retiring_ids: HashSet<_> = batch.placements.iter().map(|plan| plan.member.id).collect();
        self.new_bodies.retain(|entry| !retiring_ids.contains(&entry.id));
        for placement in &batch.placements {
            let collider = self.physics.bodies[placement.member.handle].colliders()[0];
            self.physics
                .narrow_phase
                .delegate_collider_change_wake(collider);
        }
        for placement in batch.placements {
            let index = body_indices[&placement.member.handle];
            self.bodies[index].return_attempts += 1;
            self.return_body(index, placement, report);
        }
        if report.returned_bodies > 0 {
            let start = now_ms();
            self.terrain_revision += u64::from(!batch.prepared_shapes.is_empty());
            if let Some(plan) = &mut self.large_release {
                plan.invalidate_shapes(&batch.prepared_shapes.iter().map(|(key, _)| *key).collect());
            }
            for (key, shape) in batch.prepared_shapes {
                self.set_terrain_collider(key, shape);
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
            if let Some(&index) = body_indices.get(&member.handle) {
                let body = &mut self.bodies[index];
                body.return_attempts += 1;
                body.raster_rejected_at = Some(self.terrain_revision);
            }
        }
        if report.returned_bodies > 0 {
            self.bodies
                .retain(|body| self.physics.bodies.contains(body.handle));
        }
    }

    fn advance_retirement_contacts(
        &self,
        batch: &RetirementBatch,
        scan: &mut RetirementContacts,
        work: &mut WorkBudget,
    ) -> bool {
        let retiring = |collider: ColliderHandle| {
            self.physics.colliders.get(collider).and_then(|collider| collider.parent())
                .is_some_and(|handle| batch.staged_handles.contains(&handle))
        };
        let tolerance = self.physics.integration_parameters.allowed_linear_error();
        while let Some(member) = batch.nearby.get(scan.next_nearby) {
                if !work.try_charge(1) {
                    return false;
                }
                scan.next_nearby += 1;
                let rigid = &self.physics.bodies[member.handle];
                let collider_handle = rigid.colliders()[0];
                if !rigid.is_sleeping() || retiring(collider_handle) {
                    continue;
                }
                let collider = &self.physics.colliders[collider_handle];
                let pose = *collider.position();
                let (min, max) = box_envelope(pose, member.size);
                let hull = retirement::Blocker {
                    world_bounds: Aabb::new(min, max),
                    world_to_local: pose.inverse(),
                    voxels: collider.shape().as_voxels().unwrap(),
                    tolerance,
                };
                let min_block = grid_cell_at(min).block().0;
                let max_block = grid_cell_at(max).block().0;
                let overlaps_new_cell = batch.changed_blocks
                    .range(Cell([min_block[0], i32::MIN, i32::MIN])..=Cell([max_block[0], i32::MAX, i32::MAX]))
                    .any(|(key, additions)| {
                        (1..3).all(|axis| (min_block[axis]..=max_block[axis]).contains(&key.0[axis]))
                            && additions.iter().any(|&cell| hull.overlaps(cell))
                    });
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
                    if !retiring(other) {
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
                            scan.support_chain.push(other);
                            break;
                        }
                    }
                }
                if overlaps_new_cell {
                    scan.wakes.push(member.handle);
                }
        }
        while let Some(&collider) = scan.support_chain.last() {
            if !work.try_charge(1) {
                return false;
            }
            scan.support_chain.pop();
            let Some(handle) = self.physics.colliders.get(collider).and_then(|collider| collider.parent()) else {
                continue;
            };
            if scan.supports_to_keep.insert(handle) {
                scan.support_chain.extend(
                    support_contacts(&self.physics, collider)
                        .filter(|&other| retiring(other)),
                );
            }
        }
        true
    }

    fn begin_retirement(&self, ceiling: usize) -> Option<RetirementBatch> {
        let impacted: HashSet<_> = self.impacts.iter().filter_map(|impact| match impact.target {
            Target::Body { id, .. } => Some(id),
            Target::Terrain { .. } => None,
        }).collect();
        let mut candidates: Vec<_> = self
            .bodies
            .iter()
            .filter_map(|body| {
                let rigid = &self.physics.bodies[body.handle];
                if !rigid.is_sleeping()
                    || body.members.len() > MAX_RASTERIZED_BODY_CELLS
                    || body.return_budget_blocks(self.terrain_revision, ceiling)
                    || body.raster_rejected_at == Some(self.terrain_revision)
                    || impacted.contains(&body.id)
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
                        size: body.size,
                        sleeping: true,
                    },
                    Aabb::new(min, max),
                    body.sleeping_since
                        .is_some_and(|step| self.step - step >= RETURN_AFTER_STEPS),
                ))
            })
            .collect();
        candidates.sort_unstable_by(|(a, x, _), (b, y, _)| {
            x.mins.y.total_cmp(&y.mins.y).then_with(|| a.id.cmp(&b.id))
        });
        let &(first, mut bounds, _) = candidates.iter().find(|(_, _, eligible)| *eligible)?;
        let candidate_handles: HashSet<_> =
            candidates.iter().map(|(body, _, _)| body.handle).collect();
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
                // The contact graph retains a removed collider until Rapier's next step.
                if let Some(other) = self.physics.colliders.get(other).and_then(|collider| collider.parent())
                    && candidate_handles.contains(&other)
                    && connected.insert(other)
                {
                    frontier.push_back(other);
                }
            }
        }
        let members: Vec<_> = candidates
            .into_iter()
            .filter_map(|(body, envelope, _)| {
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
            seed: first,
            members,
            prefixes: None,
            nearby,
            bounds,
            terrain_revision: self.terrain_revision,
            current: 0,
            raster: retirement::Rasterization::default(),
            staging: None,
            staged_cells: HashSet::new(),
            staged_handles: HashSet::new(),
            placements: Vec::new(),
            rejected: Vec::new(),
            changed_blocks: BTreeMap::new(),
            unjoined_shapes: BTreeMap::new(),
            pending_seams: BTreeSet::new(),
            prepared_shapes: Vec::new(),
            shape_work: None,
            seam_work: None,
            collider_sources: BTreeMap::new(),
            wakes: None,
            contact_scan: RetirementContacts::default(),
            retained_supports: Vec::new(),
            pages: ReturnPages::default(),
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
            || batch.collider_sources.iter().any(|(&key, &revision)| {
                self.terrain_block_revision(key) != revision
            })
            || !self.away_from_queued_terrain(batch.bounds.mins, batch.bounds.maxs)
            || self.impacts.iter().any(|impact| {
                matches!(impact.target, Target::Body { id, .. } if batch.members.iter().any(|member| member.id == id))
            })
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
                .all(|(a, b)| a.id == b.id && a.pose == b.pose && a.sleeping == b.sleeping)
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
                        size: body.size,
                        sleeping: rigid.is_sleeping(),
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

    fn return_body(&mut self, index: usize, placement: PreparedReturn, report: &mut StepReport) {
        let body = &self.bodies[index];
        let before = Stock {
            cells: body.members.len(),
            mass_kg: body.mass_kg,
        };
        let body_id = body.id;
        self.remove_fragment_physics(body_id, body.handle);
        let removed = if placement.implicit_loss {
            self.record_implicit_groups(
                body_id,
                placement.emissions.into_iter(),
                ImplicitLossReason::ReturnRemnant,
                report,
            )
        } else {
            for (material, count, position) in placement.emissions {
                self.record_particle(material, count, position, Vector::ZERO, report);
            }
            Stock::default()
        };
        let transfer = self.return_stats.record(
            body_id,
            before,
            placement.terrain_stock,
            placement.particle_stock,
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
            let Some(other) = self.physics.colliders.get(other) else {
                continue;
            };
            if other.parent().is_none_or(&staged) {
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
                } else if body.return_budget_blocked_at.is_some_and(|(revision, _)| revision == self.terrain_revision) {
                    "retainedByCommitBudget"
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
            body_materials: if self.new_body_materials.len() == 1 {
                self.new_body_materials.pop().unwrap()
            } else {
                std::mem::take(&mut self.new_body_materials).into_iter().flatten().collect()
            },
            new_bodies: std::mem::take(&mut self.new_bodies),
            removed_ids: std::mem::take(&mut self.removed_ids),
            particles: std::mem::take(&mut self.particles),
        }
    }

    #[cfg(test)]
    fn refresh_terrain_colliders(&mut self, changed: impl Iterator<Item = Cell>) {
        let mut rebuild = BTreeSet::new();
        for cell in changed {
            self.dirty_blocks.insert(cell.block());
            self.collect_collider_blocks(cell, &mut rebuild);
        }
        self.rebuild_terrain_colliders(rebuild);
    }

    fn collect_collider_blocks(&self, cell: Cell, rebuild: &mut BTreeSet<Cell>) {
        rebuild.insert(cell.block());
        rebuild.extend(
            collider_seam_neighbors(cell)
                .filter(|&neighbor| self.terrain.contains(neighbor))
                .map(Cell::block),
        );
    }

    #[cfg(test)]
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
            plan.invalidate_shapes(&rebuild);
        }
        for (key, shape) in shapes {
            self.set_terrain_collider(key, shape);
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

    fn prepare_terrain_seams(
        &self,
        key: Cell,
        shapes: &BTreeMap<Cell, Option<SharedShape>>,
    ) -> Option<SharedShape> {
        let mut shape = shapes[&key].clone()?;
        let voxels = shape.make_mut().as_voxels_mut().unwrap();
        for (neighbor, _) in neighbors(key) {
            if let Some(mut neighbor_shape) = collider_work::collider_shape(self, shapes, neighbor) {
                let neighbor_voxels = neighbor_shape.make_mut().as_voxels_mut().unwrap();
                join_voxel_faces(voxels, neighbor_voxels, grid_offset(neighbor.origin(), key.origin()));
            }
        }
        Some(shape)
    }

    fn set_terrain_collider(&mut self, key: Cell, shape: Option<SharedShape>) {
        self.terrain_block_revisions.insert(key, self.terrain_revision);
        match (self.terrain_colliders.get(&key).copied(), shape) {
            (Some(handle), Some(shape)) => self.physics.colliders[handle].set_shape(shape),
            (None, Some(shape)) => {
                let collider = ColliderBuilder::new(shape)
                    .translation(local_meters(key.origin(), WORLD_ORIGIN))
                    .friction(0.8);
                self.terrain_colliders.insert(key, self.physics.colliders.insert(collider));
            }
            (Some(handle), None) => {
                self.physics.remove_collider(handle);
                self.terrain_colliders.remove(&key);
            }
            (None, None) => {}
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
        cells.sort_unstable_by_key(|voxel| voxel.cell.order_zyx());
        let body_cells = cells.iter()
            .map(|voxel| grid_offset(voxel.cell, fragment.origin).to_array())
            .collect();
        let materials = if self.terrain.tracks_material_changes() {
            cells.iter().map(|voxel| voxel.material_id).collect()
        } else {
            Vec::new()
        };
        self.insert_prepared_fragment(fragment, cells, body_cells, materials, pose, velocity)
    }

    fn insert_prepared_fragment(
        &mut self,
        fragment: PreparedFragment,
        cells: Vec<Voxel>,
        body_cells: Vec<[i32; 3]>,
        materials: Vec<u8>,
        pose: Pose,
        velocity: Vector,
    ) -> RigidBodyHandle {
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
        if !materials.is_empty() {
            self.new_body_materials.push(materials);
        }
        self.new_bodies.push(NewBody {
            id,
            origin: fragment.origin.0,
            cells: body_cells,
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
            return_budget_blocked_at: None,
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

fn cell_distance_squared(cell: Cell, center: Cell) -> i32 {
    (0..3).map(|axis| (cell.0[axis] - center.0[axis]).pow(2)).sum()
}

#[cfg(test)]
fn fragment_distance(fragment: &[Voxel], centers: &[Cell]) -> i32 {
    fragment
        .iter()
        .flat_map(|voxel| {
            centers.iter().map(move |&center| cell_distance_squared(voxel.cell, center))
        })
        .min()
        .unwrap_or(0)
}

fn fragment_center(cells: &[Voxel]) -> Vector {
    let origin = bounds(cells).min;
    let mass = mass_from_cells(cells, origin);
    local_meters(origin, WORLD_ORIGIN) + Vector::from_array(mass.center.map(|m| m as f32))
}

fn material_centers(
    members: &[Voxel],
    origin: Cell,
    pose: Pose,
) -> impl Iterator<Item = (u8, u32, Vector)> {
    let mut centers = MaterialCenters::default();
    centers.add(members, origin);
    centers.into_world(pose)
}

#[derive(Default)]
struct MaterialCenters([(u32, Vector); crate::material::COUNT]);

impl MaterialCenters {
    fn add(&mut self, members: &[Voxel], origin: Cell) {
        for voxel in members {
            let (cells, sum) = &mut self.0[usize::from(voxel.material_id)];
            *cells += 1;
            *sum += local_meters(voxel.cell, origin);
        }
    }

    fn into_world(self, pose: Pose) -> impl Iterator<Item = (u8, u32, Vector)> {
        self.0
            .into_iter()
            .enumerate()
            .filter(|(_, (cells, _))| *cells > 0)
            .map(move |(id, (cells, sum))| {
                let center = sum / cells as f32 + Vector::splat(0.5 * CELL_SIZE);
                (id as u8, cells, pose * center)
            })
    }
}

fn fragment_velocity(cells: &[Voxel], impulses: &[SphereImpulse]) -> Vector {
    if impulses.is_empty() {
        return Vector::ZERO;
    }
    velocity_at_center(fragment_center(cells), impulses)
}

fn velocity_at_center(center: Vector, impulses: &[SphereImpulse]) -> Vector {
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

fn collider_seam_neighbors(cell: Cell) -> impl Iterator<Item = Cell> {
    cell.local().0.into_iter().enumerate().filter_map(move |(axis, value)| {
        match value {
            0 => Some(cell.offset(axis, -1)),
            value if value == WIDTH - 1 => Some(cell.offset(axis, 1)),
            _ => None,
        }
    })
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
    collider_work::join_voxel_face_range(first, second, shift, 0..(WIDTH * WIDTH) as usize);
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
    fn disconnected_queue_keeps_age_distance_and_position_order_across_slices() {
        let voxel = |x| Voxel { cell: Cell([x, 17, 0]), material_id: 1 };
        let centers = [Cell([0, 17, 0]); 8];
        let waiting = HashMap::from([(voxel(33).cell, 4)]);
        for limit in [1, 120] {
            let mut queue = EnqueueFragments::new(
                vec![vec![voxel(4)], vec![voxel(2)], vec![voxel(32), voxel(33)], vec![voxel(-2)]],
                40,
                centers.len(),
                true,
            );
            let completed = (0..100).find(|_| {
                let mut work = WorkBudget::new(limit);
                let ready = queue.advance(&waiting, &centers, &HashSet::new(), &mut work);
                assert!(work.used() <= limit);
                ready
            }).unwrap();
            if limit == 1 {
                assert!(completed > 0);
            }
            assert_eq!(
                queue.ready.iter().map(|f| (f.members[0].cell, f.detached_step, f.distance_squared))
                    .collect::<Vec<_>>(),
                [(voxel(32).cell, 4, 1024), (voxel(-2).cell, 40, 4), (voxel(2).cell, 40, 4), (voxel(4).cell, 40, 16)]
            );
            assert_eq!(queue.blocks, BTreeSet::from([Cell([-1, 1, 0]), Cell([0, 1, 0]), Cell([2, 1, 0])]));
        }
    }

    #[test]
    fn overlapping_edit_preserves_detachment_age_before_release_handoff() {
        let mut world = World::from_terrain(
            WorldConfig { terrain: TerrainKind::Sprengplatz, seed: 1, haufen_count: 0 },
            Terrain::default(),
            None,
        ).unwrap();
        let cell = |x| Cell([x, 18, 0]);
        for x in [1, 2, 3, 4, 20, 34] {
            world.terrain.insert(Voxel { cell: cell(x), material_id: 1 });
        }
        world.damage.seeds = vec![cell(1), cell(20)];
        world.damage.waiting_since.insert(cell(2), 4);
        world.step = 40;
        let mut report = StepReport::default();
        let disconnected = world.advance_connectivity(&mut WorkBudget::new(usize::MAX), 1, &mut report).unwrap();
        assert_eq!(disconnected.fragments.len(), 2);
        world.edit_centers = vec![Cell([0; 3]); 16];
        world.queue_disconnected(disconnected.fragments, true);
        assert!(!world.advance_enqueue(&mut WorkBudget::new(1), &mut report));
        assert!(world.release_queue.is_empty());

        assert!(world.terrain.remove(cell(2)));
        assert!(world.damage.invalidate(&[cell(2)], &HashSet::from([cell(2).block()])));
        world.damage.applied.removed.push(cell(2));
        world.damage.seeds.push(cell(34));
        world.step = 70;
        for _ in 0..1000 {
            let mut work = WorkBudget::new(8);
            world.advance_damage(&mut work, &mut report);
            assert!(work.used() <= 8);
            if !world.release_queue.is_empty() {
                break;
            }
        }
        assert_eq!(
            world.release_queue.iter().map(|fragment| (fragment.members[0].cell, fragment.detached_step))
                .collect::<Vec<_>>(),
            [(cell(1), 4), (cell(3), 4), (cell(20), 40), (cell(34), 70)],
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
    fn oversized_impact_drains_bodies_and_particles_within_the_250_unit_policy() {
        for (pieces, cells_per_piece, wake_blocks_slots) in [(56, 8, false), (512, 1, false), (56, 8, true)] {
            let mut world = World::landscape_loader(1, Terrain::default(), false, now_ms()).complete().unwrap();
            assert!(world.configure_work(WorkLimits {
                work_budget_ms: 0.25,
                particle_threshold: DEFAULT_PARTICLE_THRESHOLD,
                active_limit: if wake_blocks_slots { 56 } else { 240 },
            }));
            let fragments: Vec<Vec<_>> = (0..pieces)
                .map(|index| {
                    crate::structure::cells(
                        Cell([(index % 16) * 4, 0, (index / 16) * 4]),
                        if cells_per_piece == 8 { Cell([2, 2, 2]) } else { Cell([1, 1, 1]) },
                    )
                    .map(|cell| Voxel {
                        cell,
                        material_id: if index % 2 == 0 { crate::material::STONE } else { crate::material::SAND },
                    })
                    .collect()
                })
                .collect();
            let members: Vec<_> = fragments.iter().flatten().copied().collect();
            let source_stock = Stock::from_voxels(&members);
            world.initial_stock.add(source_stock);
            world.insert_fragment(
                PreparedFragment::new(&members), members,
                Pose::from_translation(Vector::Y * 200.0), Vector::ZERO,
            );
            world.take_changes();
            let body = &world.bodies[0];
            world.impacts.push_back(PendingImpact {
                queued_step: 0,
                target: Target::Body { id: body.id, cell: body.members[0].cell },
                force_n: 1.0e6,
                energy_j_kg: 50.0,
            });
            let mut prepared = PreparedImpact::new(BodySplit { body_id: body.id, chip: None, fragments });
            assert!(prepared.advance(body, DEFAULT_PARTICLE_THRESHOLD, false, &mut WorkBudget::new(usize::MAX)));
            assert_eq!(prepared.commit_units(prepared.body_count), if cells_per_piece == 8 { 255 } else { 259 });
            world.prepared_body_impact = Some(prepared);

            let mut bodies = 0;
            let mut first_body_batch = 0;
            let mut particle_cells = [0; 2];
            let mut outputs = BTreeSet::new();
            let mut despawns = Vec::new();
            let mut pending_seen = false;
            let mut complete = false;
            let mut total_stock = source_stock;
            let steps = if wake_blocks_slots { 192 } else { 16 };
            for step in 1..=steps {
                let report = world.step();
                assert!(report.work_units <= report.work_available_units);
                assert_eq!(report.body_cells + report.particle_cells, total_stock.cells);
                assert_eq!(report.body_mass_kg + report.particle_mass_kg, total_stock.mass_kg);
                let changes = world.take_changes();
                pending_seen |= report.pending_impact_cells > 0;
                despawns.extend(changes.removed_ids);
                bodies += changes.new_bodies.len();
                if !changes.new_bodies.is_empty() || !changes.particles.is_empty() {
                    outputs.insert(step);
                }
                for particle in changes.particles {
                    if wake_blocks_slots {
                        assert!(step >= LARGE_FALLBACK_WAIT_STEPS + 2);
                    }
                    let index = match particle.material_id {
                        crate::material::STONE => 0,
                        crate::material::SAND => 1,
                        id => panic!("unexpected material {id}"),
                    };
                    particle_cells[index] += particle.cell_count as usize;
                }
                if step == 1 && wake_blocks_slots {
                    first_body_batch = bodies;
                    assert!((1..56).contains(&first_body_batch));
                    let mut sleepers = Vec::new();
                    for column in 0..56 {
                        let members = vec![Voxel { cell: Cell([0; 3]), material_id: crate::material::STONE }];
                        let stock = Stock::from_voxels(&members);
                        world.initial_stock.add(stock);
                        total_stock.add(stock);
                        let handle = world.insert_fragment(
                            PreparedFragment::new(&members), members,
                            Pose::from_translation(Vector::new(100.0 + 2.0 * column as f32, 200.0, 0.0)),
                            Vector::ZERO,
                        );
                        world.physics.bodies[handle].sleep();
                        sleepers.push(handle);
                    }
                    for handle in sleepers {
                        world.physics.wake_up(handle, true);
                    }
                    world.take_changes();
                }
                if report.impact_pending == 0 {
                    assert_eq!(report.pending_impact_cells, 0);
                    complete = true;
                    break;
                }
            }
            assert!(complete && pending_seen && outputs.len() > 1, "transfer must finish across steps");
            assert_eq!(despawns, [1]);
            if wake_blocks_slots {
                assert_eq!(bodies, first_body_batch);
                assert_eq!(particle_cells.into_iter().sum::<usize>(), (56 - bodies) * 8);
            } else if cells_per_piece == 1 {
                assert_eq!(bodies, 0);
                assert_eq!(particle_cells, [256, 256]);
            } else {
                assert_eq!(bodies, 56);
                assert_eq!(particle_cells, [0, 0]);
                let mut body_cells = [0; 2];
                for voxel in world.bodies.iter().flat_map(|body| &body.members) {
                    let index = match voxel.material_id {
                        crate::material::STONE => 0,
                        crate::material::SAND => 1,
                        id => panic!("unexpected material {id}"),
                    };
                    body_cells[index] += 1;
                }
                assert_eq!(body_cells, [224, 224]);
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
            queued_step: world.step,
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
        let mut completed = None;
        let mut staged_steps = 0;
        for _ in 0..200 {
            let allowance = 31.max(world.impact_commit_units());
            let mut work = WorkBudget::new(allowance);
            let mut report = StepReport::default();
            world.apply_body_impact(&mut work, usize::MAX, &mut report);
            let changes = world.take_changes();
            if !changes.removed_ids.is_empty() {
                completed = Some((report, changes));
                break;
            }
            staged_steps += 1;
            assert!(changes.new_bodies.is_empty() && changes.particles.is_empty());
            assert_eq!(world.bodies.iter().find(|body| body.id == 1).unwrap().members.len(), 512);
            assert_eq!(world.particle_stock.cells, 0);
        }
        assert!(staged_steps > 1, "the preparation should span work slices");
        let (report, changes) = completed.expect("the atomic transfer eventually commits");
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
                assert!(report.direct_removed_cells_total <= removed);
                if report.edits_in_progress == 0 && report.edits_waiting == 0 {
                    assert_eq!(report.direct_removed_cells_total, removed);
                }
                assert_eq!(
                    report.initial_cells,
                    report.terrain_cells
                        + report.body_cells
                        + report.particle_cells
                        + report.direct_removed_cells_total
                        + report.implicit_lost_cells_total
                );
                assert_eq!(
                    report.initial_mass_kg,
                    report.terrain_mass_kg
                        + report.body_mass_kg
                        + report.particle_mass_kg
                        + report.direct_removed_mass_kg
                        + report.implicit_lost_mass_kg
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
                        + report.implicit_lost_cells_total
                );
                assert_eq!(
                    report.initial_mass_kg,
                    report.terrain_mass_kg
                        + report.body_mass_kg
                        + report.particle_mass_kg
                        + report.direct_removed_mass_kg
                        + report.implicit_lost_mass_kg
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
        world.return_debris(&mut WorkBudget::new(usize::MAX), usize::MAX, &mut report);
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
        let mut progress = Vec::new();
        let mut release_complete = false;
        // Include the standing search and the separately scheduled activation in the deadline.
        for _ in 0..48 {
            let report = world.step();
            assert!(
                report.work_units <= report.work_available_units,
                "step {}",
                report.step
            );
            progress.push((
                report.generation_pending,
                report.connectivity_pending,
                report.release_queue_length,
                report.released_bodies,
                report.work_units,
                world.release_queue.front().map(|fragment| fragment.members.len()),
            ));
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
        assert!(
            release_complete,
            "M must finish by step 48 (generation, connectivity, release queue, new bodies, work, next cells): {progress:?}"
        );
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
                    + last_report.direct_removed_cells_total
                    + last_report.implicit_lost_cells_total,
                "cell balance in step {}",
                last_report.step
            );
            assert_eq!(
                last_report.initial_mass_kg,
                last_report.terrain_mass_kg
                    + last_report.body_mass_kg
                    + last_report.particle_mass_kg
                    + last_report.direct_removed_mass_kg
                    + last_report.implicit_lost_mass_kg,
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
            overload_started: false,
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
    fn retirement_ignores_removed_collider_edges_before_the_next_physics_step() {
        let mut world = World::new(WorldConfig {
            terrain: TerrainKind::Sprengplatz,
            seed: sprengplatz::DEFAULT_SEED,
            haufen_count: 200,
        });
        let [bottom, middle, top, floor_supported] = [
            Cell([200, 32, 300]),
            Cell([200, 34, 300]),
            Cell([200, 36, 300]),
            Cell([205, 32, 300]),
        ].map(|origin| {
            let members: Vec<_> = crate::structure::cells(origin, Cell([3, 2, 3]))
                .map(|cell| Voxel { cell, material_id: crate::material::STONE })
                .collect();
            world.insert_fragment(
                PreparedFragment::new(&members),
                members,
                Pose::from_translation(local_meters(origin, WORLD_ORIGIN)),
                Vector::ZERO,
            )
        });
        let [bottom_collider, middle_collider, top_collider, floor_body_collider] =
            [bottom, middle, top, floor_supported].map(|handle| world.physics.bodies[handle].colliders()[0]);
        for _ in 0..12 {
            world.physics.step();
        }
        assert!(support_contacts(&world.physics, middle_collider).any(|other| other == bottom_collider));
        assert!(support_contacts(&world.physics, top_collider).any(|other| other == middle_collider));
        assert!(support_contacts(&world.physics, floor_body_collider)
            .any(|other| world.physics.colliders[other].parent().is_none()));

        let removed = world.bodies.swap_remove(0);
        assert_eq!(removed.handle, bottom);
        world.remove_fragment(removed.id, bottom);
        assert!(world.physics.colliders.get(bottom_collider).is_none());
        assert!(support_contacts(&world.physics, middle_collider).any(|other| other == bottom_collider),
            "Rapier still exposes the deleted support edge before the next pipeline step");
        world.step = RETURN_AFTER_STEPS;
        for body in &mut world.bodies {
            world.physics.bodies[body.handle].sleep();
            if body.handle != floor_supported {
                body.sleeping_since = Some(0);
            }
        }

        let batch = world.begin_retirement(usize::MAX).expect("live stack can still return");
        assert_eq!(batch.members.iter().map(|member| member.handle).collect::<Vec<_>>(), [middle, top]);
        let index = |handle| world.bodies.iter().position(|body| body.handle == handle).unwrap();
        assert!(!world.rests_on_body_without(index(middle), |_| false));
        assert!(world.rests_on_body_without(index(top), |_| false));
        assert!(!world.rests_on_body_without(index(floor_supported), |_| false));
        let mut contacts = RetirementContacts {
            next_nearby: batch.nearby.len(),
            support_chain: vec![middle_collider, bottom_collider],
            ..RetirementContacts::default()
        };
        assert!(world.advance_retirement_contacts(&batch, &mut contacts, &mut WorkBudget::new(8)));
        assert_eq!(contacts.supports_to_keep, HashSet::from([middle]));
    }

    #[test]
    fn retirement_collider_build_and_seams_keep_their_full_price_in_small_slices() {
        let origin = Cell([14, 1, 4]);
        let cells = |origin| crate::structure::cells(origin, Cell([4, 1, 2]));
        let voxel = |cell| Voxel { cell, material_id: crate::material::STONE };
        let mut reference = None;
        // 500 is the normal one-sixth share of a dense RX step (3000).
        for ceiling in [3_000, 500, 250] {
            let mut terrain = Terrain::default();
            for cell in cells(origin.offset(1, -1)) {
                terrain.insert(voxel(cell));
            }
            let mut world = World::from_terrain(
                WorldConfig {
                    terrain: TerrainKind::Sprengplatz,
                    seed: sprengplatz::DEFAULT_SEED,
                    haufen_count: 0,
                },
                terrain,
                None,
            ).unwrap();
            let members: Vec<_> = cells(origin).map(voxel).collect();
            world.initial_stock.add(Stock::from_voxels(&members));
            let handle = world.insert_fragment(
                PreparedFragment::new(&members), members,
                Pose::from_translation(local_meters(origin, WORLD_ORIGIN)), Vector::ZERO,
            );
            world.physics.step();
            world.physics.bodies[handle].sleep();
            world.bodies[0].sleeping_since = Some(0);
            world.step = RETURN_AFTER_STEPS;
            let mut too_small = WorkBudget::new(500);
            world.advance_retirement(&mut too_small, 3_000, &mut StepReport::default());
            let pending = world.retirement_batch.as_ref().unwrap();
            assert_eq!(pending.changed_blocks.len(), 2);
            assert!(pending.unjoined_shapes.is_empty());
            assert_eq!(world.retirement_next_work(3_000), STAGED_COLLIDER_BLOCK_UNITS);
            assert!(!world.terrain.contains(origin));

            let mut spent = 0;
            let mut completed = 0;
            if ceiling == 3_000 {
                world.rest.previous_awake = 80;
                world.submit(Edit::Sphere { center: [200, 32, 200], radius: 24, impulse: 0.0 });
                let report = world.step();
                assert_eq!(report.work_available_units, ceiling);
                assert!(report.edit_work_units > 0);
                assert_eq!(report.return_work_units, STAGED_COLLIDER_BLOCK_UNITS);
                assert_eq!(report.return_collider_work_units, STAGED_COLLIDER_BLOCK_UNITS);
                assert_eq!(report.return_collider_operations, 1);
                assert_eq!(report.return_collider_full_operations, 1);
                assert_eq!(world.retirement_batch.as_ref().unwrap().unjoined_shapes.len(), 1);
                spent += report.return_collider_work_units;
                completed += report.return_collider_operations;
            }
            for _ in 0..32 {
                let mut slice = WorkBudget::new(ceiling);
                let mut report = StepReport::default();
                world.advance_retirement(&mut slice, ceiling, &mut report);
                spent += report.return_collider_work_units;
                completed += report.return_collider_operations;
                assert!(report.return_collider_work_units >= report.return_collider_full_operations * STAGED_COLLIDER_BLOCK_UNITS);
                if !world.physics.bodies.contains(handle) {
                    break;
                }
                assert!(slice.used() > 0);
                assert!(!world.terrain.contains(origin));
            }
            assert!(!world.physics.bodies.contains(handle));
            assert!(spent >= 4 * STAGED_COLLIDER_BLOCK_UNITS);
            assert_eq!(completed, 4, "two collider blocks and their seams");
            assert_eq!(world.terrain.stock().cells, world.initial_stock.cells);
            let seam_states: Vec<_> = cells(origin)
                .chain(cells(origin.offset(1, -1)))
                .map(|cell| {
                    let block = cell.block();
                    let collider = world.terrain_colliders[&block];
                    world.physics.colliders[collider].shape().as_voxels().unwrap()
                        .voxel_state(grid_offset(cell, block.origin()))
                        .unwrap()
                })
                .collect();
            if let Some(reference) = &reference {
                assert_eq!(&seam_states, reference);
            } else {
                reference = Some(seam_states);
            }
        }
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
    fn particles_preserve_material_centers_and_cap_each_emission() {
        let mut world = World::landscape_loader(1, Terrain::default(), false, now_ms()).complete().unwrap();
        let origin = Cell([100, 0, 0]);
        let mut members: Vec<_> = (0..66)
            .map(|column| Voxel {
                cell: origin.offset(0, column),
                material_id: crate::material::STONE,
            })
            .collect();
        members.push(Voxel {
            cell: origin.offset(1, 2),
            material_id: crate::material::SAND,
        });
        let pose = Pose::from_translation(Vector::new(1.0, 2.0, 3.0));
        let mut report = StepReport::default();
        world.publish_particle(
            &members,
            origin,
            pose,
            |point| point - pose.translation,
            &mut report,
        );
        let particles = world.take_changes().particles;
        assert_eq!(
            particles.iter().map(|p| (p.material_id, p.cell_count)).collect::<Vec<_>>(),
            [
                (crate::material::STONE, 64),
                (crate::material::STONE, 2),
                (crate::material::SAND, 1),
            ],
        );
        assert_eq!(report.particles, 3);
        assert_eq!(particles[0].position, [5.0, 2.0625, 3.0625]);
        assert_eq!(particles[2].position, [1.0625, 2.3125, 3.0625]);
        assert_eq!(particles[2].velocity, [0.0625, 0.3125, 0.0625]);
        assert_eq!(world.particle_stock.cells, members.len());
        assert_eq!(world.particle_stock.mass_kg, Stock::from_voxels(&members).mass_kg);
    }

    #[test]
    fn return_remnants_report_loss_at_the_body_pose_by_material() {
        let mut world = World::landscape_loader(1, Terrain::default(), false, now_ms()).complete().unwrap();
        let origin = Cell([100, 8, 24]);
        let members: Vec<_> = (0..32)
            .map(|column| Voxel {
                cell: origin.offset(0, column).offset(1, if column < 24 { 0 } else { 4 }),
                material_id: if column < 28 {
                    crate::material::STONE
                } else {
                    crate::material::SAND
                },
            })
            .collect();
        world.initial_stock.add(Stock::from_voxels(&members));
        let pose = Pose::from_translation(Vector::new(1.0, 0.0, 3.0));
        let placement = retirement::rasterize(
            &members,
            &BTreeSet::new(),
            origin,
            pose,
            &world.terrain,
            &[],
        );
        assert_eq!(placement.terrain.len(), 24);
        assert_eq!(placement.no_room_cells, 0);
        world.insert_fragment(PreparedFragment::new(&members), members, pose, Vector::ZERO);
        let mut report = StepReport::default();
        let body = &world.bodies[0];
        let member = SleepingMember { id: body.id, handle: body.handle, pose, size: body.size, sleeping: true };
        let mut preparation = PreparingReturn::new(placement, origin);
        let mut pages = ReturnPages::default();
        for &voxel in &preparation.placement.terrain {
            pages.stage_voxel(&world.terrain, voxel);
            preparation.terrain_stock.record(voxel);
        }
        let prepared = preparation.advance_remainder(
            member, &mut pages.terrain, &world.terrain, &mut WorkBudget::new(100),
        ).unwrap();
        pages.terrain.commit(&mut world.terrain, &pages.dirty);
        world.return_body(0, prepared, &mut report);
        assert_eq!(report.return_transfer.unwrap().removed_cells, 8);
        assert_eq!(world.implicit_lost.cells, 8);
        assert_eq!(world.direct_removed.cells, 0);
        assert!(world.particles.is_empty());
        assert_eq!(report.implicit_losses.len(), 2);
        for (index, event) in report.implicit_losses.iter().enumerate() {
            let material = [crate::material::STONE, crate::material::SAND][index];
            assert_eq!(event.reason, ImplicitLossReason::ReturnRemnant);
            assert_eq!(event.body_id, 1);
            assert_eq!(event.material_id, material);
            assert_eq!(event.cell_count, 4);
            assert_eq!(event.mass_kg, 4.0 * crate::material::cell_mass(material));
            assert_eq!(event.position_m, [4.25 + 0.5 * index as f32, 0.5625, 3.0625]);
        }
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
                    material_id: if cell.0[0] == 200 {
                        crate::material::STONE
                    } else {
                        crate::material::SAND
                    },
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
        let mut work = WorkBudget::new(2);
        let mut staged = StepReport::default();
        world.retire_escaped_debris(&mut work, &mut staged);
        assert!(staged.implicit_losses.is_empty());
        assert_eq!(world.bodies.len(), 2);
        assert_eq!(world.escaped_loss.as_ref().unwrap().next_cell, 8);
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
        assert_eq!(report.direct_removed_cells_total, 0);
        assert_eq!(report.direct_removed_mass_kg, 0.0);
        assert_eq!(report.implicit_lost_cells_total, 8);
        assert_eq!(report.implicit_losses.len(), 2);
        for (index, event) in report.implicit_losses.iter().enumerate() {
            let material = [crate::material::STONE, crate::material::SAND][index];
            assert_eq!(event.reason, ImplicitLossReason::BelowFloor);
            assert_eq!(event.body_id, 1);
            assert_eq!(event.material_id, material);
            assert_eq!(event.cell_count, 4);
            assert_eq!(event.mass_kg, 4.0 * crate::material::cell_mass(material));
            assert!(event.position_m[1] < -1.0);
            assert!((event.position_m[0] - (25.0625 + index as f32 * CELL_SIZE)).abs() < 1e-4);
        }
        assert_eq!(
            report.initial_cells,
            report.terrain_cells
                + report.body_cells
                + report.particle_cells
                + report.direct_removed_cells_total
                + report.implicit_lost_cells_total
        );
        assert_eq!(
            report.initial_mass_kg,
            report.terrain_mass_kg
                + report.body_mass_kg
                + report.particle_mass_kg
                + report.direct_removed_mass_kg
                + report.implicit_lost_mass_kg
        );
        let next = world.step();
        assert!(next.implicit_losses.is_empty());
        assert_eq!(next.implicit_lost_cells_total, 8);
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
                overload_started: false,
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
    fn persistent_overload_drains_a_large_release_in_bounded_particles() {
        let mut world = World::new(WorldConfig {
            terrain: TerrainKind::Halle,
            seed: sprengplatz::DEFAULT_SEED,
            haufen_count: 200,
        });
        world.limits.active_limit = 1;
        let occupied = Voxel {
            cell: Cell([4, 4, 4]),
            material_id: 5,
        };
        world.insert_fragment(
            PreparedFragment::new(&[occupied]),
            vec![occupied],
            Pose::IDENTITY,
            Vector::ZERO,
        );
        let members: Vec<_> = crate::structure::cells(Cell([64, 70, 64]), Cell([20, 1, 15]))
            .map(|cell| Voxel { cell, material_id: 7 })
            .collect();
        for &voxel in &members {
            world.terrain.insert(voxel);
        }
        let total = world.terrain.stock();
        world.release_queue.push_back(QueuedFragment {
            members,
            detached_step: 0,
            distance_squared: 0,
            overload_started: false,
        });
        world.step = LARGE_FALLBACK_WAIT_STEPS - 1;
        world.release_fragments(&mut WorkBudget::new(300), &mut StepReport::default());
        assert_eq!(world.terrain.stock().cells, total.cells);
        assert!(world.take_changes().particles.is_empty());
        world.step += 1;
        let mut steps = 0;
        let mut released = 0;
        while !world.release_queue.is_empty() && steps < 100 {
            let mut work = WorkBudget::new(300);
            world.release_fragments(&mut work, &mut StepReport::default());
            assert!(work.used() <= 300);
            for particle in world.take_changes().particles {
                assert!((1..=64).contains(&particle.cell_count));
                released += particle.cell_count;
            }
            assert_eq!(total.cells, world.terrain.stock().cells + world.particle_stock.cells);
            assert_eq!(total.mass_kg, world.terrain.stock().mass_kg + world.particle_stock.mass_kg);
            steps += 1;
        }
        assert!(world.release_queue.is_empty());
        assert_eq!(released, 300);
        assert!(steps > 1);
    }

    #[test]
    fn overloaded_release_drains_fragments_in_queue_order() {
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
                overload_started: false,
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
        assert!(particles[0].position[0] < particles[1].position[0]);
        assert_eq!(report.overload_particle_fragments, 3);
        assert_eq!(world.release_wait.max_steps, 60);
        assert!(world.release_queue.is_empty());
    }

    #[test]
    fn staged_release_refreshes_changed_occupancy_and_new_seam_neighbors() {
        use rapier3d::parry::shape::AxisMask;

        let mut world = World::landscape_loader(1, Terrain::default(), false, now_ms()).complete().unwrap();
        let members: Vec<_> = crate::structure::cells(Cell([64, 70, 64]), Cell([32, 1, 4]))
            .map(|cell| Voxel { cell, material_id: 7 })
            .collect();
        let removed = Cell([64, 70, 69]);
        let survivor = Cell([64, 70, 70]);
        for voxel in members.iter().copied().chain(
            [removed, survivor].map(|cell| Voxel { cell, material_id: 7 }),
        ) {
            world.terrain.insert(voxel);
        }
        world.release_queue.push_back(QueuedFragment {
            members,
            detached_step: 0,
            distance_squared: 0,
            overload_started: false,
        });
        let key = removed.block();
        let mut charged = 0;
        for _ in 0..10 {
            let mut work = WorkBudget::new(250);
            world.release_fragments(&mut work, &mut StepReport::default());
            assert!(work.used() <= 250);
            charged += work.used();
            if world.large_release.as_ref().unwrap().terrain_shapes.contains_key(&key) {
                break;
            }
        }
        assert!(world.large_release.as_ref().unwrap().terrain_shapes.contains_key(&key));
        assert!(world.terrain.remove(removed));
        world.refresh_terrain_colliders(std::iter::once(removed));
        let seam_neighbor = Cell([96, 70, 64]);
        let seam_key = seam_neighbor.block();
        let seam_is_open = |world: &World| {
            world.physics.colliders[world.terrain_colliders[&seam_key]]
                .shape()
                .as_voxels()
                .unwrap()
                .voxel_state(grid_offset(seam_neighbor, seam_key.origin()))
                .unwrap()
                .free_faces()
                .contains(AxisMask::X_NEG)
        };
        assert!(!world.large_release.as_ref().unwrap().blocks.contains(&seam_key));
        world.terrain.insert(Voxel { cell: seam_neighbor, material_id: 7 });
        world.refresh_terrain_colliders(std::iter::once(seam_neighbor));
        assert!(!seam_is_open(&world));
        for _ in 0..40 {
            let mut work = WorkBudget::new(250);
            world.release_fragments(&mut work, &mut StepReport::default());
            assert!(work.used() <= 250);
            charged += work.used();
            if world.release_queue.is_empty() {
                break;
            }
        }
        assert!(world.release_queue.is_empty());
        assert!(charged >= 4 * STAGED_COLLIDER_BLOCK_UNITS, "used {charged} units");
        let body = &world.new_bodies[0];
        let expected: Vec<_> = crate::structure::cells(Cell([0; 3]), Cell([32, 1, 4]))
            .map(|cell| cell.0).collect();
        assert_eq!(body.cells, expected);
        assert!(!world.terrain.contains(removed));
        assert!(world.terrain.contains(survivor));
        let shape = world.physics.colliders[world.terrain_colliders[&key]]
            .shape()
            .as_voxels()
            .unwrap();
        assert!(shape.voxel_state(grid_offset(removed, key.origin())).is_none_or(|state| state.is_empty()));
        assert!(shape.voxel_state(grid_offset(survivor, key.origin())).is_some_and(|state| !state.is_empty()));
        assert!(seam_is_open(&world), "the new neighbor must expose its face after release");
    }

    #[test]
    fn sparse_release_larger_than_a_full_budget_falls_back_without_cell_loss() {
        let mut world = World::new(WorldConfig {
            terrain: TerrainKind::Halle,
            seed: sprengplatz::DEFAULT_SEED,
            haufen_count: 200,
        });
        world.limits.work_budget_ms = 0.25;
        let members: Vec<_> = crate::structure::cells(Cell([64, 70, 64]), Cell([1_536, 1, 1]))
            .map(|cell| Voxel { cell, material_id: 7 })
            .collect();
        for &voxel in &members {
            world.terrain.insert(voxel);
        }
        let total = world.terrain.stock();
        world.release_queue.push_back(QueuedFragment {
            members,
            detached_step: 0,
            distance_squared: 0,
            overload_started: false,
        });
        let mut released = 0;
        for step in 1..1_000 {
            world.step = step;
            let mut work = WorkBudget::new(250);
            world.release_fragments(&mut work, &mut StepReport::default());
            assert!(work.used() <= 250);
            let changes = world.take_changes();
            assert!(changes.new_bodies.is_empty());
            for particle in changes.particles {
                assert!(step >= LARGE_FALLBACK_WAIT_STEPS);
                assert!((1..=64).contains(&particle.cell_count));
                released += particle.cell_count;
            }
            if world.release_queue.is_empty() {
                break;
            }
        }
        assert!(world.release_queue.is_empty());
        assert_eq!(released, 1_536);
        assert_eq!(total.cells, world.terrain.stock().cells + world.particle_stock.cells);
        assert_eq!(total.mass_kg, world.terrain.stock().mass_kg + world.particle_stock.mass_kg);
    }
}
