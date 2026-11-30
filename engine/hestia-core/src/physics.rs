use std::cmp::Reverse;
use std::collections::{BTreeSet, HashMap, VecDeque};

use rapier3d::math::{IVector, Matrix, Pose, Rotation, Vector};
use rapier3d::na::Matrix3;
use rapier3d::parry::bounding_volume::Aabb;
use rapier3d::parry::shape::Voxels;
use rapier3d::prelude::*;
use serde::Serialize;

use crate::einsturz;
use crate::fragment::{Mass, bounds, mass_from_cells};
use crate::haufen::{self, Exit, Haufen};
use crate::impact::{self, Motion, PendingImpact, Target};
use crate::material::Stock;
use crate::retirement::{self, BodyRetirementStatus, Placement, Stats, Transfer};
use crate::sprengplatz;
use crate::structure::{
    AppliedChanges, CELL_METERS, Cell, Changes, ConnectivitySearch, Status, Terrain, Voxel, WIDTH,
};

const CELL_SIZE: f32 = CELL_METERS as f32;
const WORLD_ORIGIN: Cell = Cell([0; 3]);
const RETURN_AFTER_STEPS: u64 = 30;
const MAX_RETURNS_PER_STEP: usize = 4;
const MAX_ATTACHED_WAIT_STEPS: u64 = 60;
const OVERLOAD_RELEASE_STEPS: u64 = 10;
const SPRENGPLATZ_BACKLOG_RELEASE_STEPS: u64 = 32;
const LARGE_STRUCTURE_CELLS: usize = 20_000;
const STEP_TARGET_MS: f64 = 1000.0 / 60.0;
const PHYSICS_MARGIN_MS: f64 = 2.0;
const ACTIVE_SPRENGPLATZ_MARGIN_MS: f64 = 5.0;
const ACTIVE_SPRENGPLATZ_RESERVE_MS: f64 = 8.0;
const PHYSICS_RESERVE_DECAY_MS: f64 = 0.55;
const COLLIDER_BLOCK_RESERVE_MS: f64 = 0.25;
const MAX_ESCAPED_DEBRIS_PER_STEP: usize = 4;
const DEFAULT_WORK_BUDGET_MS: f64 = 6.0;
const DEFAULT_PARTICLE_THRESHOLD: usize = 8;
const SPRENGPLATZ_BODY_LIMIT: usize = 150;
const MAX_PENDING_IMPACTS: usize = 96;
const FIRST_RELEASE_BODY_LIMIT: usize = 2;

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

#[derive(Clone, Copy, Debug)]
pub enum TerrainKind {
    Sprengplatz,
    Haufen,
    Halle,
    Turm,
}

pub struct WorldConfig {
    pub terrain: TerrainKind,
    pub seed: u64,
    pub haufen_count: usize,
}

#[derive(Clone, Copy, Debug)]
pub enum Edit {
    StructureBlast,
    Impact {
        cell: [i32; 3],
        force_n: f32,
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
    pub formation_ms: f64,
    pub rapier_transfer_ms: f64,
    pub physics_ms: f64,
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
    pub connectivity_pending: usize,
    pub generation_pending: usize,
    pub active_bodies: usize,
    pub body_count: usize,
    pub particles: usize,
    pub returned_bodies: usize,
    pub return_transfer: Option<Transfer>,
    pub return_transfers: Vec<Transfer>,
    pub return_stats: Stats,
    pub release_ms: f64,
    pub release_collider_ms: f64,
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

#[derive(Debug, PartialEq, Eq)]
pub struct NewBody {
    pub id: u32,
    pub origin: [i32; 3],
    pub cells: Vec<[i32; 3]>,
}

#[derive(Default)]
pub struct WorldChanges {
    pub blocks: Vec<BlockChange>,
    pub new_bodies: Vec<NewBody>,
    pub removed_ids: Vec<u32>,
    pub particles: Vec<Particle>,
}

pub struct Particle {
    pub position: [f32; 3],
    pub velocity: [f32; 3],
    pub cell_count: u32,
}

pub(crate) const MAX_SPHERE_RADIUS: u32 = 16;

#[derive(Clone, Copy)]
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
                TerrainKind::Halle | TerrainKind::Turm => 240,
            },
        }
    }
}

struct FragmentBody {
    id: u32,
    handle: RigidBodyHandle,
    origin: Cell,
    members: Vec<Voxel>,
    mass_kg: f64,
    sleeping_since: Option<u64>,
    return_attempts: u32,
    size: Vector,
    previous_pose: Pose,
    escaped: bool,
}

#[derive(Default)]
struct DamageWork {
    plans: VecDeque<sprengplatz::FracturePlan>,
    applied: AppliedChanges,
    seeds: Vec<Cell>,
    search: Option<ConnectivitySearch>,
    waiting_since: HashMap<Cell, u64>,
    oldest_waiting_since: Option<u64>,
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

struct QueuedFragment {
    members: Vec<Voxel>,
    detached_step: u64,
    distance_squared: i32,
}

struct BodyImpactPlan {
    body_id: u32,
    chips: Vec<Voxel>,
    fragments: Vec<Vec<Voxel>>,
}

#[derive(Default)]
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
        }
    }
}

pub struct World {
    config: WorldConfig,
    terrain: Terrain,
    physics: PhysicsWorld,
    terrain_colliders: HashMap<Cell, ColliderHandle>,
    bodies: Vec<FragmentBody>,
    step: u64,
    pending_edits: Vec<Edit>,
    dirty_blocks: BTreeSet<Cell>,
    new_bodies: Vec<NewBody>,
    particles: Vec<Particle>,
    removed_ids: Vec<u32>,
    next_body_id: u32,
    damage: DamageWork,
    release_queue: VecDeque<QueuedFragment>,
    queued_blocks: BTreeSet<Cell>,
    release_wait: ReleaseWait,
    return_stats: Stats,
    first_release_pending: bool,
    impulses: Vec<SphereImpulse>,
    structure_launch: Option<einsturz::Blast>,
    edit_centers: Vec<Cell>,
    limits: WorkLimits,
    haufen: Option<Haufen>,
    physics_reserve_ms: f64,
    initial_stock: Stock,
    unspawned_stock: Stock,
    direct_removed: Stock,
    particle_stock: Stock,
    impacts: VecDeque<PendingImpact>,
    structure_yields_to_body: bool,
    prepared_body_impact: Option<BodyImpactPlan>,
}

impl World {
    pub fn new(config: WorldConfig) -> Self {
        let haufen = matches!(config.terrain, TerrainKind::Haufen)
            .then(|| Haufen::new(config.seed, config.haufen_count));
        let terrain = match config.terrain {
            TerrainKind::Sprengplatz => sprengplatz::terrain(),
            TerrainKind::Haufen => haufen.as_ref().unwrap().basin.terrain(),
            TerrainKind::Halle => einsturz::hall(),
            TerrainKind::Turm => einsturz::tower(),
        };
        Self::from_terrain(config, terrain, haufen)
    }

    pub fn lagoon(seed: u64, heights: &[u8]) -> Result<Self, &'static str> {
        let terrain = Terrain::lagoon(heights)?;
        // The lagoon uses the same destruction, release and load rules as the Sprengplatz.
        let config = WorldConfig {
            terrain: TerrainKind::Sprengplatz,
            seed,
            haufen_count: 0,
        };
        Ok(Self::from_terrain(config, terrain, None))
    }

    fn from_terrain(config: WorldConfig, terrain: Terrain, haufen: Option<Haufen>) -> Self {
        let mut limits = WorkLimits::for_terrain(config.terrain);
        if let Some(haufen) = &haufen {
            limits.active_limit = haufen.stock.len();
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
        Self {
            config,
            terrain,
            physics,
            terrain_colliders,
            bodies: Vec::new(),
            step: 0,
            pending_edits: Vec::new(),
            dirty_blocks: keys.into_iter().collect(),
            new_bodies: Vec::new(),
            particles: Vec::new(),
            removed_ids: Vec::new(),
            next_body_id: 1,
            damage: DamageWork::default(),
            release_queue: VecDeque::new(),
            queued_blocks: BTreeSet::new(),
            release_wait: ReleaseWait::default(),
            return_stats: Stats::default(),
            first_release_pending: false,
            impulses: Vec::new(),
            structure_launch: None,
            edit_centers: Vec::new(),
            limits,
            haufen,
            physics_reserve_ms: 0.0,
            initial_stock,
            unspawned_stock,
            direct_removed: Stock::default(),
            particle_stock: Stock::default(),
            impacts: VecDeque::new(),
            structure_yields_to_body: false,
            prepared_body_impact: None,
        }
    }

    pub fn submit(&mut self, edit: Edit) {
        self.pending_edits.push(edit);
    }

    pub fn configure_work(&mut self, limits: WorkLimits) -> bool {
        if self.step != 0
            || !limits.work_budget_ms.is_finite()
            || !(0.25..=12.0).contains(&limits.work_budget_ms)
            || !(1..=501).contains(&limits.particle_threshold)
            || !(1..=haufen::MAX_POPULATION).contains(&limits.active_limit)
        {
            return false;
        }
        self.limits = limits;
        true
    }

    pub fn step(&mut self) -> StepReport {
        let start = now_ms();
        self.step += 1;
        let mut report = StepReport {
            step: self.step,
            physics_reserve_ms: self.physics_reserve_ms,
            ..StepReport::default()
        };
        self.enqueue_terrain_impact();
        let had_direct_changes = self.apply_direct_edits(&mut report);
        if self.haufen.is_none() {
            self.retire_escaped_debris(&mut report);
        }
        let structure = self.is_structure_scene();
        let physics_margin = if self.sprengplatz_under_physics_pressure() {
            ACTIVE_SPRENGPLATZ_MARGIN_MS
        } else {
            PHYSICS_MARGIN_MS
        };
        let headroom = STEP_TARGET_MS - self.physics_reserve_ms - physics_margin;
        let deadline = start + headroom.clamp(0.25, self.limits.work_budget_ms);
        let physics_deadline = start + headroom;
        let damage_deadline = if structure { f64::INFINITY } else { deadline };
        self.advance_damage(damage_deadline, &mut report);
        let expires_now = self
            .release_queue
            .front()
            .is_some_and(|fragment| self.step - fragment.detached_step >= MAX_ATTACHED_WAIT_STEPS);
        if !had_direct_changes
            && !self.release_queue.is_empty()
            && (expires_now || now_ms() < damage_deadline)
        {
            if !structure
                && !expires_now
                && self.haufen.is_none()
                && self.awake_bodies() >= self.limits.active_limit
            {
                self.return_debris(deadline, physics_deadline, &mut report);
            }
            if report.returned_bodies == 0 && (expires_now || now_ms() < damage_deadline) {
                self.release_fragments(damage_deadline, physics_deadline, &mut report);
            }
        }
        if !had_direct_changes && now_ms() < damage_deadline {
            if let Some(haufen) = &self.haufen {
                if report.released_bodies == 0 {
                    for before in 0..haufen.spawn_per_step {
                        self.spawn_haufen_body(&mut report);
                        if report.released_bodies == before || now_ms() >= deadline {
                            break;
                        }
                    }
                }
            } else if report.released_bodies == 0
                && self.damage.applied.removed.is_empty()
                && self.release_queue.is_empty()
            {
                if structure {
                    if self.impacts.is_empty() && self.awake_bodies() == 0 && now_ms() < deadline {
                        self.return_debris(deadline, physics_deadline, &mut report);
                    } else if !self.impacts.is_empty() {
                        self.apply_body_impact(&mut report);
                    }
                } else if report.returned_bodies == 0 {
                    self.return_debris(deadline, physics_deadline, &mut report);
                    if report.returned_bodies == 0 && now_ms() < deadline {
                        self.apply_body_impact(&mut report);
                    }
                }
            }
        }
        let previous_motion = self.impact_motion();
        let before_physics = now_ms();
        self.physics.step();
        report.physics_ms = now_ms() - before_physics;
        self.physics_reserve_ms = report
            .physics_ms
            .min(STEP_TARGET_MS)
            .max(self.physics_reserve_ms - PHYSICS_RESERVE_DECAY_MS);
        self.observe_impacts(&previous_motion);
        if structure {
            self.prepare_large_body_impact(&mut report);
        }
        for body in &mut self.bodies {
            let rigid = &self.physics.bodies[body.handle];
            if rigid.is_sleeping() {
                body.sleeping_since.get_or_insert(self.step);
            } else {
                body.sleeping_since = None;
                report.active_bodies += 1;
                if rigid.linvel().length() > 0.05 || rigid.angvel().length() > 0.1 {
                    report.moving_bodies += 1;
                }
            }
        }
        self.observe_haufen_exits(&mut report);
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
        report.generation_pending = usize::from(!self.damage.plans.is_empty());
        report.connectivity_pending = usize::from(!self.damage.applied.removed.is_empty());
        report.impact_pending = self.impacts.len();
        self.report_balance(&mut report);
        report.total_ms = now_ms() - start;
        report
    }

    fn is_structure_scene(&self) -> bool {
        matches!(self.config.terrain, TerrainKind::Halle | TerrainKind::Turm)
    }

    fn sprengplatz_under_physics_pressure(&self) -> bool {
        matches!(self.config.terrain, TerrainKind::Sprengplatz)
            && self.physics_reserve_ms >= ACTIVE_SPRENGPLATZ_RESERVE_MS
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
    }

    fn apply_direct_edits(&mut self, report: &mut StepReport) -> bool {
        let mut removed_now = Vec::new();
        for edit in std::mem::take(&mut self.pending_edits) {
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
            self.edit_centers.push(Cell(match edit {
                Edit::Cut { cell } | Edit::Grenade { cell } | Edit::Impact { cell, .. } => cell,
                Edit::Sphere { center, .. } => center,
                Edit::StructureBlast => unreachable!(),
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
            self.damage.plans.push_back(plan);
            report.apply_ms += now_ms() - start;
        }
        if removed_now.is_empty() {
            return false;
        }
        // Queued fragments still belong to terrain. Restart the search for
        // the changed terrain and retain a surviving seed from each queue entry.
        self.damage.search = None;
        self.queued_blocks.clear();
        for fragment in self.release_queue.drain(..) {
            let mut seeded = false;
            for voxel in fragment.members {
                if !self.terrain.contains(voxel.cell) {
                    continue;
                }
                self.damage
                    .waiting_since
                    .insert(voxel.cell, fragment.detached_step);
                if !seeded {
                    self.damage.seeds.push(voxel.cell);
                    self.damage.oldest_waiting_since = Some(
                        self.damage
                            .oldest_waiting_since
                            .map_or(fragment.detached_step, |oldest| {
                                oldest.min(fragment.detached_step)
                            }),
                    );
                    seeded = true;
                }
            }
        }
        self.damage.applied.removed.extend(&removed_now);
        report.removed_cells = removed_now.len() - report.impact_terrain_cells;
        let start = now_ms();
        self.refresh_terrain_colliders(removed_now.into_iter());
        report.rapier_transfer_ms += now_ms() - start;
        true
    }

    fn advance_damage(&mut self, deadline: f64, report: &mut StepReport) {
        while let Some(plan) = self.damage.plans.front_mut() {
            let start = now_ms();
            let faces = plan.advance(&self.terrain, deadline);
            report.generate_ms += now_ms() - start;
            let Some(released_faces) = faces else { return };
            self.damage.plans.pop_front();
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
        if self.damage.applied.removed.is_empty() || now_ms() >= deadline {
            return;
        }
        let start = now_ms();
        let search = self.damage.search.get_or_insert_with(|| {
            ConnectivitySearch::new(&self.damage.applied, self.damage.seeds.clone())
        });
        let result = search.advance(&mut self.terrain, deadline);
        report.connectivity_ms += now_ms() - start;
        let Some(result) = result else { return };
        assert_ne!(result.status, Status::UnknownBoundary);
        let mut queued: Vec<_> = result
            .fragments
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
        self.first_release_pending = !self.release_queue.is_empty();
        self.damage = DamageWork::default();
        if self.release_queue.is_empty() {
            self.impulses.clear();
            self.edit_centers.clear();
        }
    }

    fn release_fragments(&mut self, deadline: f64, physics_deadline: f64, report: &mut StepReport) {
        let start = now_ms();
        let mut budget_charge = 0.0;
        let mut batch = Vec::new();
        let awake_at_start = self.awake_bodies();
        let mut admitted_bodies = 0;
        let mut rebuild = BTreeSet::new();
        while let Some(first) = self.release_queue.front() {
            let at_limit = awake_at_start + admitted_bodies >= self.limits.active_limit;
            let expired = self.step - first.detached_step >= MAX_ATTACHED_WAIT_STEPS;
            let fallback = if expired {
                self.overload_candidate(MAX_ATTACHED_WAIT_STEPS, false)
            } else if at_limit && self.step - first.detached_step >= OVERLOAD_RELEASE_STEPS {
                self.overload_candidate(OVERLOAD_RELEASE_STEPS, true)
            } else if matches!(self.config.terrain, TerrainKind::Sprengplatz)
                && self.step - first.detached_step >= SPRENGPLATZ_BACKLOG_RELEASE_STEPS
            {
                self.overload_candidate(SPRENGPLATZ_BACKLOG_RELEASE_STEPS, true)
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
            let large_structure = makes_body
                && batch.is_empty()
                && self.structure_launch.is_some()
                && fragment.members.len() >= LARGE_STRUCTURE_CELLS;
            // The first contact update has no measurement for this group yet.
            if makes_body
                && self.first_release_pending
                && admitted_bodies >= FIRST_RELEASE_BODY_LIMIT
            {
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
            let light_load = matches!(self.config.terrain, TerrainKind::Sprengplatz)
                && awake < 72
                && self.physics_reserve_ms < 9.0;
            let block_charge = if light_load {
                0.17
            } else {
                COLLIDER_BLOCK_RESERVE_MS
            };
            let charge = if !makes_body {
                0.06 + fragment.members.len() as f64 * 0.00025
            } else if light_load {
                0.18 + awake as f64 * 0.004 + fragment.members.len() as f64 * 0.00045
            } else {
                0.35 + awake as f64 * 0.006 + fragment.members.len() as f64 * 0.0015
            } + additional_blocks as f64 * block_charge;
            let now = now_ms();
            let can_exceed_work_budget = batch.is_empty()
                && self.physics_reserve_ms <= 9.0
                && now + charge <= physics_deadline;
            if !expired
                && (now >= deadline
                    || (now + budget_charge + charge > deadline
                        && !can_exceed_work_budget
                        && !large_structure))
            {
                break;
            }
            rebuild.append(&mut fragment_blocks);
            budget_charge += charge;
            admitted_bodies += usize::from(makes_body);
            let members = self.release_queue.remove(index).unwrap().members;
            let velocity = fragment_velocity(&members, &self.impulses);
            let body = makes_body.then(|| PreparedFragment::new(&members));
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
        self.rebuild_terrain_colliders(rebuild);
        report.release_collider_ms += now_ms() - collider_started;
        for release in batch {
            self.release_wait.record(release.waited_steps);
            report.overload_particle_fragments += usize::from(release.overload_particle);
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
                let center = fragment_center(&release.members);
                self.publish_particle(&release.members, center, release.velocity, report);
            }
        }
        if self.release_queue.is_empty() {
            self.queued_blocks.clear();
            self.impulses.clear();
            self.edit_centers.clear();
            self.structure_launch = None;
        }
        report.rapier_transfer_ms += now_ms() - after_prepare;
        report.release_ms = now_ms() - start;
    }

    fn overload_candidate(&self, wait_steps: u64, bodies_only: bool) -> Option<usize> {
        self.release_queue
            .iter()
            .enumerate()
            .filter(|(_, fragment)| {
                self.step - fragment.detached_step >= wait_steps
                    && (!bodies_only || fragment.members.len() >= self.limits.particle_threshold)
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
            let rigid = &self.physics.bodies[body.handle];
            let center = rigid.center_of_mass();
            let velocity = rigid.linvel();
            self.remove_fragment(body.id, body.handle);
            self.publish_particle(&body.members, center, velocity, report);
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
        self.particles.push(Particle {
            position: center.to_array(),
            velocity: velocity.to_array(),
            cell_count: members.len() as u32,
        });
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
                    },
                ))
            })
            .collect()
    }

    fn observe_impacts(&mut self, motion: &HashMap<RigidBodyHandle, Motion>) {
        for load in impact::sample(&self.physics, motion) {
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
                if !impact::breaks(material, force_n) {
                    continue;
                }
                (Target::Body { id: body.id, cell }, force_n)
            } else {
                let Some((cell, material)) =
                    surface_voxel(surface, |cell| self.terrain.material_at(cell))
                else {
                    continue;
                };
                if !impact::breaks(material, load.force_n) {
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
                self.impacts.push_back(PendingImpact { target, force_n });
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
        if !self.pending_edits.is_empty()
            || !self.release_queue.is_empty()
            || !self.damage.applied.removed.is_empty()
            || (yield_to_body && body_waiting)
        {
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
            });
        }
    }

    fn prepare_body_impact(
        &self,
        body: &FragmentBody,
        cell: Cell,
        force_n: f32,
    ) -> Option<BodyImpactPlan> {
        // Lift the temporary raster above the static-anchor plane. Its
        // connectivity uses exactly the same faces as a terrain impact.
        let mut local = Terrain::default();
        for &voxel in &body.members {
            local.insert(Voxel {
                cell: voxel.cell.offset(1, 1),
                ..voxel
            });
        }
        let edit = Edit::Impact {
            cell: cell.offset(1, 1).0,
            force_n,
        };
        let mut plan = sprengplatz::plan(&local, self.config.seed, edit)?;
        let released_faces = plan.advance(&local, f64::INFINITY).unwrap();
        let chips: Vec<_> = plan
            .removed
            .iter()
            .filter_map(|&cell| {
                local.material_at(cell).map(|material_id| Voxel {
                    cell: cell.offset(1, -1),
                    material_id,
                })
            })
            .collect();
        let applied = local.apply(&Changes {
            removed: plan.removed,
            released_faces,
        });
        let mut result = ConnectivitySearch::new(&applied, Vec::new())
            .advance(&mut local, f64::INFINITY)
            .unwrap();
        assert_eq!(
            body.members.len(),
            chips.len() + result.fragments.iter().map(Vec::len).sum::<usize>(),
            "body fracture must preserve every source cell"
        );
        for voxel in result.fragments.iter_mut().flatten() {
            voxel.cell = voxel.cell.offset(1, -1);
        }
        Some(BodyImpactPlan {
            body_id: body.id,
            chips,
            fragments: result.fragments,
        })
    }

    fn prepare_large_body_impact(&mut self, report: &mut StepReport) {
        if self.prepared_body_impact.is_some() {
            return;
        }
        let Some((id, cell, force_n)) =
            self.impacts.iter().find_map(|impact| match impact.target {
                Target::Body { id, cell } => Some((id, cell, impact.force_n)),
                _ => None,
            })
        else {
            return;
        };
        let Some(body) = self
            .bodies
            .iter()
            .find(|body| body.id == id && body.members.len() >= LARGE_STRUCTURE_CELLS)
        else {
            return;
        };
        // Analyze on the contact step. The parent keeps its cells until
        // the scheduled transfer, so the extra work does not shift contact order.
        let start = now_ms();
        self.prepared_body_impact = self.prepare_body_impact(body, cell, force_n);
        report.impact_body_planning_ms += now_ms() - start;
    }

    fn apply_body_impact(&mut self, report: &mut StepReport) {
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
        let prepared = if self
            .prepared_body_impact
            .as_ref()
            .is_some_and(|work| work.body_id == id)
        {
            self.prepared_body_impact.take()
        } else {
            let start = now_ms();
            let prepared = self.prepare_body_impact(body, cell, impact.force_n);
            report.impact_body_planning_ms += now_ms() - start;
            prepared
        };
        let Some(prepared) = prepared else {
            self.impacts.remove(index);
            return;
        };
        let child_count = prepared
            .fragments
            .iter()
            .filter(|cells| cells.len() >= self.limits.particle_threshold)
            .count();
        let rigid = &self.physics.bodies[body.handle];
        let replaced_awake = usize::from(!rigid.is_sleeping());
        if child_count > 0
            && self.awake_bodies() - replaced_awake + child_count > self.limits.active_limit
        {
            self.impacts.remove(index);
            self.impacts.push_back(impact);
            if self.prepared_body_impact.is_none()
                && self.is_structure_scene()
                && body.members.len() >= LARGE_STRUCTURE_CELLS
            {
                self.prepared_body_impact = Some(prepared);
            }
            return;
        }
        let start = now_ms();
        let BodyImpactPlan {
            chips, fragments, ..
        } = prepared;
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
        report.impact_body_cells += chips.len();
        if child_count > 1 {
            report.impact_body_fragments += child_count;
        }
        let chip_center = world_point(fragment_center(&chips));
        self.publish_particle(&chips, chip_center, velocity_at(chip_center), report);
        for members in fragments {
            let center = world_point(fragment_center(&members));
            let velocity = velocity_at(center);
            if members.len() < self.limits.particle_threshold {
                self.publish_particle(&members, center, velocity, report);
            } else {
                let fragment = PreparedFragment::new(&members);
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
            .prepared_body_impact
            .as_ref()
            .is_some_and(|impact| impact.body_id == body_id)
        {
            self.prepared_body_impact = None;
        }
        self.physics.remove_body(handle);
        self.new_bodies.retain(|entry| entry.id != body_id);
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

    fn return_debris(&mut self, deadline: f64, physics_deadline: f64, report: &mut StepReport) {
        if self.sprengplatz_under_physics_pressure() {
            return;
        }
        let start = now_ms();
        let mut candidates: Vec<_> = self
            .bodies
            .iter()
            .enumerate()
            .filter_map(|(index, body)| {
                let rigid = &self.physics.bodies[body.handle];
                (rigid.is_sleeping()
                    && body
                        .sleeping_since
                        .is_some_and(|step| self.step - step >= RETURN_AFTER_STEPS))
                .then(|| {
                    let (min, max) = box_envelope(*rigid.position(), body.size);
                    self.away_from_queued_terrain(min, max)
                        .then_some((index, min.y, body.id))
                })
                .flatten()
            })
            .collect();
        candidates.sort_unstable_by(|a, b| a.1.total_cmp(&b.1).then_with(|| a.2.cmp(&b.2)));
        let mut rebuild = BTreeSet::new();
        let mut charged_ms = 0.0;
        for (index, _, _) in candidates {
            let charge = return_charge(self.bodies[index].members.len());
            let now = now_ms();
            if now >= deadline || report.returned_bodies >= MAX_RETURNS_PER_STEP {
                break;
            }
            if charge > STEP_TARGET_MS - PHYSICS_MARGIN_MS {
                continue;
            }
            let limit = if report.returned_bodies == 0 && self.physics_reserve_ms <= 9.0 {
                deadline.max(physics_deadline)
            } else {
                deadline
            };
            let placement_deadline = limit - charged_ms - charge;
            if now >= placement_deadline {
                continue;
            }
            // Slots stay stable until the whole batch is committed.
            let body = &self.bodies[index];
            if !self.physics.bodies[body.handle].is_sleeping() {
                continue;
            }
            self.bodies[index].return_attempts += 1;
            if self.rests_on_body(index) {
                continue;
            }
            let Some(placement) = self.plan_retirement(index, placement_deadline) else {
                break;
            };
            let mut body_blocks = BTreeSet::new();
            for voxel in &placement.terrain {
                self.collect_collider_blocks(voxel.cell, &mut body_blocks);
            }
            let charge = charge
                + body_blocks.difference(&rebuild).count() as f64 * COLLIDER_BLOCK_RESERVE_MS;
            if now_ms() + charged_ms + charge > limit {
                continue;
            }
            rebuild.append(&mut body_blocks);
            self.return_body(index, placement, report);
            charged_ms += charge;
        }
        if report.returned_bodies > 0 {
            self.bodies
                .retain(|body| self.physics.bodies.contains(body.handle));
            let collider_started = now_ms();
            self.rebuild_terrain_colliders(rebuild);
            report.return_collider_ms += now_ms() - collider_started;
        }
        report.return_ms = now_ms() - start;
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
        if !placement.particles.is_empty() {
            self.publish_particle(&placement.particles, center, Vector::ZERO, report);
        }
        let transfer = self.return_stats.record(
            body_id,
            before,
            Stock::from_voxels(&placement.terrain),
            Stock::from_voxels(&placement.particles),
        );
        report.return_transfer = Some(transfer);
        report.return_transfers.push(transfer);
        report.returned_bodies += 1;
    }

    fn rests_on_body(&self, index: usize) -> bool {
        let rigid = &self.physics.bodies[self.bodies[index].handle];
        let collider = rigid.colliders()[0];
        let mut body_support = false;
        for pair in self.physics.contact_pairs_with(collider) {
            let (other, sign) = if pair.collider1 == collider {
                (pair.collider2, -1.0)
            } else {
                (pair.collider1, 1.0)
            };
            if pair.has_any_active_contact()
                && pair
                    .solver_manifolds()
                    .iter()
                    .any(|manifold| sign * manifold.data.normal.y > 0.25)
            {
                if self
                    .physics
                    .colliders
                    .get(other)
                    .is_some_and(|other| other.parent().is_none())
                {
                    return false;
                }
                body_support = true;
            }
        }
        body_support
    }

    fn plan_retirement(&self, index: usize, deadline: f64) -> Option<Placement> {
        let body = &self.bodies[index];
        let pose = *self.physics.bodies[body.handle].position();
        let (min, max) = box_envelope(pose, body.size);
        let margin = Vector::splat(retirement::PLACEMENT_MARGIN);
        let blockers: Vec<_> = self
            .bodies
            .iter()
            .enumerate()
            .filter(|(other_index, _)| *other_index != index)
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
            .collect();
        retirement::rasterize(
            &body.members,
            body.origin,
            pose,
            &self.terrain,
            &blockers,
            deadline,
        )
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
                let placement = self.plan_retirement(index, f64::INFINITY).unwrap();
                let supporting_body = self.rests_on_body(index);
                let status = if !sleeping {
                    "awake"
                } else if sleeping_steps < RETURN_AFTER_STEPS {
                    "sleepTime"
                } else if return_charge(body.members.len()) > STEP_TARGET_MS - PHYSICS_MARGIN_MS {
                    "retainedLargeBody"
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
                    placement_terrain_cells: placement.terrain.len(),
                    placement_no_room_cells: placement.no_room_cells,
                    placement_unsupported_cells: placement.particles.len()
                        - placement.no_room_cells,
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
            .map(|key| BlockChange {
                key: key.0,
                bits: self.terrain.block_bits(key),
            })
            .collect();
        WorldChanges {
            blocks,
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
        for &key in &rebuild {
            match (
                self.terrain_colliders.get(&key).copied(),
                terrain_shape(&self.terrain, key),
            ) {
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
            let volume_m3 = cells.len() as f32 * CELL_SIZE.powi(3);
            body = body
                .linear_damping(0.35)
                .angular_damping(4.0 / volume_m3.cbrt().max(1.0));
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
            mass_kg: fragment.mass.total_mass_kg,
            sleeping_since: None,
            return_attempts: 0,
            size: fragment.size,
            previous_pose: pose,
            escaped: false,
        });
        handle
    }
}

fn return_charge(cells: usize) -> f64 {
    0.2 + cells as f64 * 0.0015
}

fn surface_voxel(position: Vector, material_at: impl Fn(Cell) -> Option<u8>) -> Option<(Cell, u8)> {
    let cell = Cell((position / CELL_SIZE).floor().to_array().map(|v| v as i32));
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
    let origin = key.origin();
    let grid: Vec<_> = terrain
        .block_cells(key)
        .map(|cell| grid_offset(cell, origin))
        .collect();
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
mod tests {
    use super::*;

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
            assert_eq!(fragment.origin, [35, 36, 35]);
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
    fn structural_impact_order_survives_a_shift_in_edit_step_and_wall_budget() {
        for (terrain, expected) in [(TerrainKind::Halle, 45), (TerrainKind::Turm, 103)] {
            let impact_events = |idle_steps, pressured| {
                let mut world = World::new(WorldConfig {
                    terrain,
                    seed: sprengplatz::DEFAULT_SEED,
                    haufen_count: 200,
                });
                world.take_changes();
                for _ in 0..idle_steps {
                    world.step();
                }
                world.submit(Edit::StructureBlast);
                let mut events = Vec::new();
                for step in 1..=245 {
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
            let reference = impact_events(0, false);
            let pressured = impact_events(1, true);
            assert!(
                reference.iter().any(|event| event[3] > 1),
                "{terrain:?} never split"
            );
            assert_eq!(
                reference, pressured,
                "{terrain:?} impact order depends on the start frame or wall budget"
            );
            assert_eq!(
                reference.iter().map(|event| event[3]).sum::<usize>(),
                expected
            );
            println!(
                "{terrain:?}: {} impact events and {} new bodies from splits in 245 steps",
                reference.len(),
                reference.iter().map(|event| event[3]).sum::<usize>()
            );
        }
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
        world.return_debris(f64::INFINITY, f64::INFINITY, &mut report);
        assert_eq!(
            report.returned_bodies, 0,
            "an oversized body must stay in Rapier"
        );
        assert_eq!(world.bodies[0].return_attempts, 0);
        assert_eq!(world.bodies[0].members.len(), 72 * 4 * 72);
        assert_eq!(world.terrain.stock().cells, before.cells);
    }

    #[test]
    fn actual_contact_damages_both_materials_only_above_their_strength() {
        for (side, must_break) in [(2, false), (8, true)] {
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
            let pose = Pose::from_translation(Vector::new(0.5, 0.6, 0.5));
            world.insert_fragment(prepared, block, pose, Vector::Y * -3.0);
            let mut terrain_damage = 0;
            let mut body_damage = 0;
            for _ in 0..45 {
                let report = world.step();
                terrain_damage += report.impact_terrain_cells;
                body_damage += report.impact_body_cells;
            }
            assert_eq!(
                terrain_damage > 0,
                must_break,
                "terrain, test block side {side}"
            );
            assert_eq!(body_damage > 0, must_break, "body, test block side {side}");
        }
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
        for _ in 0..90 {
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
            if report.connectivity_pending == 0 && report.release_queue_length == 0 {
                break;
            }
        }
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
                    transfer.terrain_cells + transfer.particle_cells
                );
                assert_eq!(
                    transfer.before_mass_kg,
                    transfer.terrain_mass_kg + transfer.particle_mass_kg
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
        assert!(
            (OVERLOAD_RELEASE_STEPS..=MAX_ATTACHED_WAIT_STEPS)
                .contains(&last_report.release_wait_max_steps)
        );
        assert!(placed_rotated_cells, "rotated sleepers must rejoin terrain");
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
        assert_eq!(changes.particles[0].cell_count, 8);
        assert_eq!(
            report.initial_cells,
            report.terrain_cells + report.body_cells + report.particle_cells
        );
        assert_eq!(
            report.initial_mass_kg,
            report.terrain_mass_kg + report.body_mass_kg + report.particle_mass_kg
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
    fn sprengplatz_releases_old_fragments_as_particles_before_the_body_limit() {
        let mut world = World::new(WorldConfig {
            terrain: TerrainKind::Sprengplatz,
            seed: sprengplatz::DEFAULT_SEED,
            haufen_count: 200,
        });
        let mut report = StepReport::default();
        world.step = 32;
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

        world.release_fragments(0.0, 0.0, &mut report);
        assert_eq!(
            world.release_queue.len(),
            2,
            "early fallback must respect the budget"
        );

        world.release_fragments(f64::INFINITY, f64::INFINITY, &mut report);
        let particles = world.take_changes().particles;
        assert_eq!(
            report.overload_particle_fragments, 1,
            "old fragment should leave the terrain as particles"
        );
        assert_eq!(particles[0].cell_count, 12);
        assert_eq!(
            report.released_bodies, 1,
            "younger fragment should be a body"
        );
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
        world.release_fragments(0.0, 0.0, &mut report);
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
