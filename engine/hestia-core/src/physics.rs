use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};

use rapier3d::math::{IVector, Matrix, Pose, Rotation, Vector};
use rapier3d::na::Matrix3;
use rapier3d::prelude::*;
use serde::Serialize;

use crate::fragment::{BoxCells, Mass, bounds, exact_boxes, mass_from_cells};
use crate::haufen::{self, Exit, Haufen};
use crate::sprengplatz;
use crate::structure::{
    AppliedChanges, CELL_METERS, Cell, Changes, ConnectivitySearch, Status, Terrain, Voxel, WIDTH,
};

const CELL_SIZE: f32 = CELL_METERS as f32;
const WORLD_ORIGIN: Cell = Cell([0; 3]);
const RETURN_AFTER_STEPS: u64 = 120;
const RETRY_RETURN_AFTER_STEPS: u64 = 30;
const STEP_TARGET_MS: f64 = 1000.0 / 60.0;
const PHYSICS_MARGIN_MS: f64 = 2.0;
const DEFAULT_WORK_BUDGET_MS: f64 = 3.5;
const DEFAULT_PARTICLE_THRESHOLD: usize = 8;
const SPRENGPLATZ_BODY_LIMIT: usize = 96;
const BODIES_PER_STEP: usize = 1;
const PARTICLES_PER_STEP: usize = 4;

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
}

#[derive(Clone, Copy, Debug, Default, Serialize)]
pub enum FragmentShape {
    Compound,
    #[default]
    Voxels,
}

pub struct WorldConfig {
    pub terrain: TerrainKind,
    pub seed: u64,
    pub fragment_shape: FragmentShape,
}

#[derive(Clone, Copy, Debug)]
pub enum Edit {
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
    pub removed_cells: usize,
    pub new_bodies: usize,
    pub moving_bodies: usize,
    pub released_bodies: usize,
    pub release_queue_length: usize,
    pub connectivity_pending: usize,
    pub generation_pending: usize,
    pub active_bodies: usize,
    pub particles: usize,
    pub returned_bodies: usize,
    pub release_ms: f64,
    pub return_ms: f64,
    pub spawned_haufen_bodies: usize,
    pub escaped_over_wall: usize,
    pub escaped_through_wall: usize,
    pub escaped_through_floor: usize,
    pub haufen_height_m: f32,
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
            },
        }
    }
}

struct FragmentBody {
    id: u32,
    handle: RigidBodyHandle,
    origin: Cell,
    members: Vec<Voxel>,
    sleeping_since: Option<u64>,
    next_return_step: u64,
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
}

struct SphereImpulse {
    center: Vector,
    reach: f32,
    speed: f32,
}

struct PreparedFragment {
    origin: Cell,
    size: Vector,
    mass: Mass,
    collider: ColliderBuilder,
}

impl PreparedFragment {
    fn new(cells: &[Voxel], shape: FragmentShape) -> Self {
        let bounds = bounds(cells);
        let origin = bounds.min;
        let collider = match shape {
            FragmentShape::Voxels => ColliderBuilder::voxels(
                Vector::splat(CELL_SIZE),
                &cells
                    .iter()
                    .map(|voxel| grid_offset(voxel.cell, origin))
                    .collect::<Vec<_>>(),
            ),
            FragmentShape::Compound => ColliderBuilder::compound(
                exact_boxes(cells)
                    .into_iter()
                    .map(|BoxCells { min, max }| {
                        let min = local_meters(min, origin);
                        let max = local_meters(max, origin);
                        let half = (max - min) * 0.5;
                        (
                            Pose::from_translation((min + max) * 0.5),
                            SharedShape::cuboid(half.x, half.y, half.z),
                        )
                    })
                    .collect(),
            ),
        };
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
    release_queue: VecDeque<Vec<Voxel>>,
    impulses: Vec<SphereImpulse>,
    limits: WorkLimits,
    haufen: Option<Haufen>,
    previous_physics_ms: f64,
}

impl World {
    pub fn new(config: WorldConfig) -> Self {
        let terrain = match config.terrain {
            TerrainKind::Sprengplatz => sprengplatz::terrain(),
            TerrainKind::Haufen => haufen::terrain(),
        };
        let haufen =
            matches!(config.terrain, TerrainKind::Haufen).then(|| Haufen::new(config.seed));
        let limits = WorkLimits::for_terrain(config.terrain);
        let keys = terrain.block_keys();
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
            impulses: Vec::new(),
            limits,
            haufen,
            previous_physics_ms: 0.0,
        }
    }

    pub fn submit(&mut self, edit: Edit) {
        self.pending_edits.push(edit);
    }

    pub fn configure_work(&mut self, limits: WorkLimits) -> bool {
        if self.step != 0
            || !limits.work_budget_ms.is_finite()
            || !(0.25..=8.0).contains(&limits.work_budget_ms)
            || !(1..=501).contains(&limits.particle_threshold)
            || !(1..=haufen::POPULATION).contains(&limits.active_limit)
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
            ..StepReport::default()
        };
        let had_direct_changes = self.apply_direct_edits(&mut report);
        let available = (STEP_TARGET_MS - self.previous_physics_ms - PHYSICS_MARGIN_MS)
            .clamp(0.25, self.limits.work_budget_ms);
        let deadline = start + available;
        let ready_at_start = !self.release_queue.is_empty();
        self.advance_damage(deadline, &mut report);
        if !had_direct_changes && ready_at_start && now_ms() < deadline {
            self.release_fragments(deadline, &mut report);
        }
        if !had_direct_changes && now_ms() < deadline {
            if self.haufen.is_some() {
                self.spawn_haufen_body(&mut report);
            } else if report.released_bodies == 0 && self.damage.applied.removed.is_empty() {
                self.return_debris(&mut report);
            }
        }
        let before_physics = now_ms();
        self.physics.step();
        report.physics_ms = now_ms() - before_physics;
        self.previous_physics_ms = report.physics_ms;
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
        report.release_queue_length = self.release_queue.len();
        report.generation_pending = usize::from(!self.damage.plans.is_empty());
        report.connectivity_pending = usize::from(!self.damage.applied.removed.is_empty());
        report.total_ms = now_ms() - start;
        report
    }

    fn apply_direct_edits(&mut self, report: &mut StepReport) -> bool {
        let mut removed_now = Vec::new();
        for edit in std::mem::take(&mut self.pending_edits) {
            let start = now_ms();
            let plan = sprengplatz::plan(&self.terrain, self.config.seed, edit);
            report.generate_ms += now_ms() - start;
            let Some(plan) = plan else { continue };
            let start = now_ms();
            for &cell in &plan.removed {
                if self.terrain.remove(cell) {
                    removed_now.push(cell);
                }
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
        self.damage
            .seeds
            .extend(self.release_queue.drain(..).filter_map(|fragment| {
                fragment
                    .into_iter()
                    .find(|voxel| self.terrain.contains(voxel.cell))
                    .map(|voxel| voxel.cell)
            }));
        self.damage.applied.removed.extend(&removed_now);
        report.removed_cells = removed_now.len();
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
        self.release_queue.extend(result.fragments);
        self.damage = DamageWork::default();
        if self.release_queue.is_empty() {
            self.impulses.clear();
        }
    }

    fn release_fragments(&mut self, deadline: f64, report: &mut StepReport) {
        let start = now_ms();
        let mut particle_limit = PARTICLES_PER_STEP;
        while let Some(fragment) = self.release_queue.front() {
            if now_ms() >= deadline {
                break;
            }
            let is_particle = fragment.len() < self.limits.particle_threshold;
            if (is_particle && particle_limit == 0)
                || (!is_particle
                    && (report.released_bodies >= BODIES_PER_STEP
                        || self.bodies.len() >= self.limits.active_limit))
            {
                break;
            }
            let fragment = self.release_queue.pop_front().unwrap();
            let phase_start = now_ms();
            let velocity = fragment_velocity(&fragment, &self.impulses);
            let prepared = (!is_particle)
                .then(|| PreparedFragment::new(&fragment, self.config.fragment_shape));
            report.formation_ms += now_ms() - phase_start;
            let phase_start = now_ms();
            for voxel in &fragment {
                assert!(self.terrain.remove(voxel.cell));
            }
            self.refresh_terrain_colliders(fragment.iter().map(|voxel| voxel.cell));
            if let Some(prepared) = prepared {
                let pose = Pose::from_translation(local_meters(prepared.origin, WORLD_ORIGIN));
                self.insert_fragment(prepared, fragment, pose, velocity);
                report.new_bodies += 1;
                report.released_bodies += 1;
            } else {
                self.particles.push(Particle {
                    position: fragment_center(&fragment).to_array(),
                    velocity: velocity.to_array(),
                    cell_count: fragment.len() as u32,
                });
                particle_limit -= 1;
                report.particles += 1;
            }
            report.rapier_transfer_ms += now_ms() - phase_start;
        }
        if self.release_queue.is_empty() {
            self.impulses.clear();
        }
        report.release_ms = now_ms() - start;
    }

    fn spawn_haufen_body(&mut self, report: &mut StepReport) {
        if self.bodies.len() >= self.limits.active_limit
            || report.released_bodies >= BODIES_PER_STEP
        {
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
        let prepared = PreparedFragment::new(&cells, self.config.fragment_shape);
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
            if haufen::outside_aabb(min, max) {
                let mut exit = None;
                for voxel in &body.members {
                    let local = local_meters(voxel.cell, body.origin);
                    match haufen::cell_exit(local, body.previous_pose, current) {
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

    fn return_debris(&mut self, report: &mut StepReport) {
        let Some(index) = self.bodies.iter().position(|body| {
            body.sleeping_since
                .is_some_and(|start| self.step - start >= RETURN_AFTER_STEPS)
                && self.step >= body.next_return_step
        }) else {
            return;
        };
        let start = now_ms();
        if let Some(cells) = self.static_cells(index) {
            let body = self.bodies.swap_remove(index);
            self.physics.remove_body(body.handle);
            self.new_bodies.retain(|entry| entry.id != body.id);
            self.removed_ids.push(body.id);
            for &voxel in &cells {
                self.terrain.weld_insert(voxel);
            }
            self.refresh_terrain_colliders(cells.into_iter().map(|voxel| voxel.cell));
            report.returned_bodies += 1;
        } else {
            self.bodies[index].next_return_step = self.step + RETRY_RETURN_AFTER_STEPS;
        }
        report.return_ms = now_ms() - start;
    }

    fn static_cells(&self, index: usize) -> Option<Vec<Voxel>> {
        let body = &self.bodies[index];
        let pose = self.physics.bodies[body.handle].position();
        let mut occupied = HashSet::with_capacity(body.members.len());
        let mut cells = Vec::with_capacity(body.members.len());
        for voxel in &body.members {
            let local_center =
                local_meters(voxel.cell, body.origin) + Vector::splat(0.5 * CELL_SIZE);
            let center = *pose * local_center;
            let cell = Cell((center / CELL_SIZE).floor().to_array().map(|v| v as i32));
            if !center.is_finite()
                || cell
                    .0
                    .into_iter()
                    .zip(sprengplatz::SIZE_CELLS)
                    .any(|(coordinate, size)| !(0..size).contains(&coordinate))
                || self.terrain.contains(cell)
                || !occupied.insert(cell)
            {
                return None;
            }
            cells.push(Voxel {
                cell,
                material_id: voxel.material_id,
            });
        }
        // Do not turn a suspended piece into permanent floating terrain.
        if !cells
            .iter()
            .any(|voxel| voxel.cell.0[1] == 0 || self.terrain.contains(voxel.cell.offset(1, -1)))
        {
            return None;
        }
        let bounds = bounds(&cells);
        let min = local_meters(bounds.min, WORLD_ORIGIN);
        let max = local_meters(bounds.max, WORLD_ORIGIN);
        for (other_index, other) in self.bodies.iter().enumerate() {
            if other_index == index {
                continue;
            }
            let (other_min, other_max) =
                box_envelope(*self.physics.bodies[other.handle].position(), other.size);
            const TOLERANCE: f32 = 0.0001;
            if (0..3).all(|axis| {
                min[axis] + TOLERANCE < other_max[axis] && other_min[axis] + TOLERANCE < max[axis]
            }) {
                return None;
            }
        }
        Some(cells)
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
            let key = cell.block();
            self.dirty_blocks.insert(key);
            rebuild.insert(key);
            for (axis, value) in cell.local().0.into_iter().enumerate() {
                let neighbor = match value {
                    0 => key.offset(axis, -1),
                    v if v == WIDTH - 1 => key.offset(axis, 1),
                    _ => continue,
                };
                if self.terrain_colliders.contains_key(&neighbor) {
                    rebuild.insert(neighbor);
                }
            }
        }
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
                    join_terrain_colliders(
                        &mut self.physics,
                        &self.terrain_colliders,
                        key,
                        neighbor,
                    );
                }
            }
        }
    }

    fn insert_fragment(
        &mut self,
        fragment: PreparedFragment,
        cells: Vec<Voxel>,
        pose: Pose,
        velocity: Vector,
    ) {
        let mass = precise_inertia(fragment.mass);
        let body = RigidBodyBuilder::dynamic()
            .pose(pose)
            .linvel(velocity)
            .ccd_enabled(self.haufen.is_some())
            .gyroscopic_forces_enabled(false)
            .additional_mass_properties(mass);
        let (handle, _) = self.physics.insert(body, fragment.collider);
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
            sleeping_since: None,
            next_return_step: 0,
            size: fragment.size,
            previous_pose: pose,
            escaped: false,
        });
    }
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
    let shift = grid_offset(neighbor.origin(), key.origin());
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

fn local_meters(cell: Cell, origin: Cell) -> Vector {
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
        for fragment_shape in [FragmentShape::Compound, FragmentShape::Voxels] {
            let mut world = World::new(WorldConfig {
                terrain: TerrainKind::Sprengplatz,
                seed: sprengplatz::DEFAULT_SEED,
                fragment_shape,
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
            assert_eq!(fragment.origin, [35, 16, 35]);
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
            assert!(world.bodies()[0].position[1] < 1.75);
            for _ in 15..90 {
                if world.bodies()[0].sleeping {
                    break;
                }
                world.step();
            }
            let settled = &world.bodies()[0];
            assert!(settled.sleeping);
            assert!((1.47..=1.53).contains(&settled.position[1]));
            let returned = (0..190).any(|_| world.step().returned_bodies == 1);
            assert!(returned, "the sleeping overhang must return to terrain");
            assert!(world.bodies().is_empty());
            assert_eq!(world.terrain.occupied(), initial_cells - 64);
            let returned = world.take_changes();
            assert_eq!(returned.removed_ids, [id]);
            assert!(!returned.blocks.is_empty());
        }
    }
}
