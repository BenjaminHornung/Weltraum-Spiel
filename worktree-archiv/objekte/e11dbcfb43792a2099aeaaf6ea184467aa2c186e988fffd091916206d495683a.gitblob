use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};

use rapier3d::math::{IVector, Matrix, Pose, Rotation, Vector};
use rapier3d::na::Matrix3;
use rapier3d::prelude::*;
use serde::Serialize;

use crate::fragment::{BoxCells, Mass, bounds, exact_boxes, mass_from_cells};
use crate::scenes::{
    EditDescription, Falling, FragmentEvidence, PileCase, PileSource, Scene, fixture,
};
use crate::structure::{CELL_METERS, Cell, ConnectivityWork, Status, Terrain, Voxel};

const Q: f32 = CELL_METERS as f32;
const REST_LINEAR: f32 = 0.05;
const REST_ANGULAR: f32 = 0.1;
pub const PRELUDE_STEPS: usize = 60;
pub const MIN_EDIT_STEPS: usize = PRELUDE_STEPS + 1 + 300;
pub const REST_CONFIRM_STEPS: usize = 30;

#[cfg(not(target_arch = "wasm32"))]
pub fn now_ms() -> f64 {
    static CLOCK: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    CLOCK
        .get_or_init(std::time::Instant::now)
        .elapsed()
        .as_secs_f64()
        * 1000.0
}

#[cfg(target_arch = "wasm32")]
pub(crate) use crate::worker::now_ms;

#[derive(Clone, Copy, Debug, Serialize)]
pub enum Variant {
    Voxels,
    Compound,
}

impl Variant {
    pub fn from_id(id: u32) -> Self {
        match id {
            0 => Self::Voxels,
            1 => Self::Compound,
            _ => panic!("unknown variant: {id}"),
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StepTimes {
    pub phase: &'static str,
    pub generate_ms: f64,
    pub apply_ms: f64,
    pub connectivity_ms: f64,
    pub formation_ms: f64,
    pub rapier_transfer_ms: f64,
    pub physics_ms: f64,
    pub total_ms: f64,
    pub bodies: usize,
    pub moving_bodies: usize,
    pub quiet_steps: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rapier: Option<RapierStep>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RapierStep {
    elapsed_ms: f64,
    broad_phase_ms: f64,
    final_broad_phase_ms: f64,
    narrow_phase_ms: f64,
    island_ms: f64,
    solver_ms: f64,
    solver_maintenance_ms: f64,
    ccd_toi_ms: f64,
    ccd_substeps: usize,
    user_changes_ms: f64,
    update_ms: f64,
    new_pairs: usize,
    tracked_pairs: usize,
    active_pairs: usize,
    contact_manifolds: usize,
    contact_points: usize,
    solver_manifolds: usize,
    solver_contacts: usize,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct FallSample {
    step: usize,
    min: [f32; 3],
    max: [f32; 3],
    vertical_velocity: f32,
    terrain_contact: bool,
}

#[derive(Serialize)]
struct FloorCrossing {
    fragment: usize,
    before: FallSample,
    after: FallSample,
}

#[derive(Default, Serialize)]
#[serde(rename_all = "camelCase")]
struct FallTrace {
    inserted_terrain_overlaps: usize,
    inserted_fragment_overlaps: usize,
    entered_floor: Vec<FloorCrossing>,
    crossed_floor: Vec<FloorCrossing>,
    left_basin: Vec<FloorCrossing>,
    #[serde(skip)]
    previous: Vec<FallSample>,
}

#[derive(Default, Serialize)]
#[serde(rename_all = "camelCase")]
struct PileSupport {
    resting_on_fragments_only: usize,
    resting_on_ground: usize,
    longest_support_chain: usize,
    height_meters: f32,
}

#[derive(Default, Serialize)]
#[serde(rename_all = "camelCase")]
struct DropEvidence {
    inserted: Vec<DropWitness>,
    initial_overlaps: usize,
    projected_overlaps: usize,
    below_floor_ever: BTreeSet<usize>,
    outside_ever: BTreeSet<usize>,
    first_below_floor_step: Option<usize>,
    first_outside_step: Option<usize>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DropWitness {
    step: usize,
    xz_meters: [f32; 2],
    euler_radians: [f32; 3],
    bottom_meters: f32,
}

#[derive(Clone, Copy)]
struct Envelope {
    min: Vector,
    max: Vector,
}

impl Envelope {
    fn from_pose(pose: &Pose, size: Vector) -> Self {
        let half = size * 0.5;
        let center = *pose * half;
        let r = pose.rotation;
        let radius = (r * Vector::X).abs() * half.x
            + (r * Vector::Y).abs() * half.y
            + (r * Vector::Z).abs() * half.z;
        Self {
            min: center - radius,
            max: center + radius,
        }
    }

    fn shares_footprint(self, other: Self) -> bool {
        self.min.x < other.max.x
            && self.max.x > other.min.x
            && self.min.z < other.max.z
            && self.max.z > other.min.z
    }

    fn overlaps(self, other: Self) -> bool {
        self.shares_footprint(other) && self.min.y < other.max.y && self.max.y > other.min.y
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EditEvidence {
    status: Status,
    removed: usize,
    released_faces: usize,
    face_storage_bytes_after_apply: usize,
    work: ConnectivityWork,
    fragments: FragmentEvidence,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Outcome {
    scene: Scene,
    variant: Variant,
    seed: Option<u32>,
    initial_terrain_blocks: usize,
    final_terrain_colliders: usize,
    edit: Option<EditEvidence>,
    initial_falling: Option<FragmentEvidence>,
    bodies: usize,
    sleeping: usize,
    outside: usize,
    below_floor: usize,
    non_finite: usize,
    above_rest_threshold: usize,
    minimum_occupied_y_meters: Option<f32>,
    max_speed_mps: f32,
    max_spin_radps: f32,
    rest_linear_mps: f32,
    rest_angular_radps: f32,
    mass_failures: usize,
    max_mass_error_kg: f64,
    max_com_error_m: f64,
    max_inertia_error_kg_m2: f64,
    dynamic_contact_pairs: usize,
    vertical_dynamic_contact_pairs: usize,
    pile_case: Option<PileCase>,
    pile_support: Option<PileSupport>,
    pile_source: Option<PileSource>,
    drop_evidence: Option<DropEvidence>,
    peak_moving_bodies: usize,
    fall_trace: Option<FallTrace>,
}

struct PreparedFragment {
    origin: Cell,
    size: Vector,
    mass: Mass,
    collider: ColliderBuilder,
}

impl PreparedFragment {
    fn from_cells(cells: &[Voxel], variant: Variant) -> Self {
        let bounds = bounds(cells);
        let origin = bounds.min;
        let mass = mass_from_cells(cells, origin);
        let shape = match variant {
            Variant::Voxels => ColliderBuilder::voxels(
                Vector::splat(Q),
                &cells
                    .iter()
                    .map(|voxel| grid_offset(voxel.cell, origin))
                    .collect::<Vec<_>>(),
            ),
            Variant::Compound => ColliderBuilder::compound(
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
            mass,
            collider: shape.density(0.0).friction(0.8),
        }
    }
}

struct FragmentBody {
    rigid: RigidBodyHandle,
    origin: Cell,
    members: Vec<Voxel>,
    expected: Mass,
    size: Vector,
}

pub struct Simulation {
    scene: Scene,
    variant: Variant,
    world: PhysicsWorld,
    terrain: Terrain,
    terrain_colliders: HashMap<Cell, ColliderHandle>,
    bodies: Vec<FragmentBody>,
    step_index: usize,
    pending_drops: VecDeque<Falling>,
    pile_case: PileCase,
    fall_trace: Option<FallTrace>,
    pile_source: Option<PileSource>,
    drop_evidence: Option<DropEvidence>,
    floor_top: f32,
    wall_top: f32,
    quiet_steps: usize,
    peak_moving_bodies: usize,
    previous_pairs: HashSet<ColliderPair>,
    basin_width: Option<i32>,
    initial_terrain_blocks: usize,
    initial_falling: Option<FragmentEvidence>,
    edit: Option<EditEvidence>,
    seed: Option<u32>,
}

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
struct ColliderPair {
    first: ColliderHandle,
    second: ColliderHandle,
}

impl ColliderPair {
    fn new(a: ColliderHandle, b: ColliderHandle) -> Self {
        if a.into_raw_parts() <= b.into_raw_parts() {
            Self {
                first: a,
                second: b,
            }
        } else {
            Self {
                first: b,
                second: a,
            }
        }
    }
}

impl Simulation {
    pub fn new(scene: Scene, variant: Variant, pile_case: PileCase) -> Self {
        let fixture = fixture(scene, pile_case);
        let mut world = PhysicsWorld::new();
        world.integration_parameters.dt = 1.0 / 60.0;
        world.physics_pipeline.counters.enable();
        let keys = fixture.terrain.block_keys();
        let mut terrain_colliders = HashMap::new();
        for &key in &keys {
            let origin = key.origin();
            let grid: Vec<_> = fixture
                .terrain
                .block_cells(key)
                .map(|cell| grid_offset(cell, origin))
                .collect();
            let collider = ColliderBuilder::voxels(Vector::splat(Q), &grid)
                .translation(local_meters(origin, Cell([0; 3])))
                .friction(0.8);
            terrain_colliders.insert(key, world.colliders.insert(collider));
        }
        for &key in &keys {
            for axis in 0..3 {
                let neighbor = key.offset(axis, 1);
                let Some(&other) = terrain_colliders.get(&neighbor) else {
                    continue;
                };
                let (a, b) = world.colliders.get_pair_mut(terrain_colliders[&key], other);
                let a = a.unwrap().shape_mut().as_voxels_mut().unwrap();
                let b = b.unwrap().shape_mut().as_voxels_mut().unwrap();
                a.combine_voxel_states(b, grid_offset(neighbor.origin(), key.origin()));
            }
        }
        // Publish fixed terrain before the first timed step.
        world.step();
        let mut terrain = fixture.terrain;
        terrain.warm();
        let mut simulation = Self {
            scene,
            variant,
            world,
            terrain,
            terrain_colliders,
            seed: fixture.seed,
            step_index: 0,
            pending_drops: fixture.falling.into(),
            pile_case,
            fall_trace: None,
            pile_source: fixture.pile_source,
            drop_evidence: (scene == Scene::Pile && pile_case == PileCase::Rubble)
                .then(DropEvidence::default),
            floor_top: fixture.floor_top as f32 * Q,
            wall_top: fixture.wall_top as f32 * Q,
            quiet_steps: 0,
            peak_moving_bodies: 0,
            previous_pairs: HashSet::new(),
            initial_terrain_blocks: keys.len(),
            basin_width: fixture.basin_width,
            bodies: Vec::new(),
            edit: None,
            initial_falling: None,
        };
        if !simulation.pending_drops.is_empty() {
            let inventory: Vec<_> = simulation
                .pending_drops
                .iter()
                .map(|drop| drop.members.clone())
                .collect();
            simulation.initial_falling = Some(FragmentEvidence::from_birth(
                &inventory,
                &[],
                &simulation.terrain,
            ));
        }
        if !fixture.starting_fragments.is_empty() {
            simulation.initial_falling = Some(FragmentEvidence::from_birth(
                &fixture.starting_fragments,
                &[],
                &simulation.terrain,
            ));
            let mut trace = FallTrace::default();
            let mut occupied = HashSet::new();
            for fragment in fixture.starting_fragments {
                for voxel in &fragment {
                    trace.inserted_terrain_overlaps +=
                        usize::from(simulation.terrain.contains(voxel.cell));
                    trace.inserted_fragment_overlaps += usize::from(!occupied.insert(voxel.cell));
                }
                let prepared = PreparedFragment::from_cells(&fragment, variant);
                simulation.insert_fragment(prepared, fragment, None);
            }
            trace.previous = simulation.fall_samples(0);
            simulation.fall_trace = Some(trace);
        }
        simulation
    }

    pub fn step(&mut self, entered_at_ms: f64, description: Option<EditDescription>) -> StepTimes {
        let index = self.step_index;
        self.step_index += 1;
        let phase = if self.scene == Scene::Pile {
            "pile"
        } else if description.is_some() {
            "edit"
        } else if index < PRELUDE_STEPS {
            "prelude"
        } else {
            "afterEdit"
        };
        let mut after_generate = entered_at_ms;
        let mut after_apply = entered_at_ms;
        let mut after_connectivity = entered_at_ms;
        let mut after_formation = entered_at_ms;
        let mut edit = None;
        if let Some(description) = description {
            let changes = description.generate(&self.terrain);
            after_generate = now_ms();
            let applied = self.terrain.apply(&changes);
            let face_storage_bytes = self.terrain.face_storage_bytes();
            after_apply = now_ms();
            let connectivity = self.terrain.connected_fragments(&applied);
            after_connectivity = now_ms();
            let prepared: Vec<_> = connectivity
                .fragments
                .iter()
                .map(|members| PreparedFragment::from_cells(members, self.variant))
                .collect();
            after_formation = now_ms();

            for cell in applied.removed.iter().copied() {
                self.remove_terrain_collider_cell(cell);
            }
            for (fragment, prepared) in connectivity.fragments.into_iter().zip(prepared) {
                for cell in fragment.iter().map(|voxel| voxel.cell) {
                    assert!(self.terrain.remove(cell));
                    self.remove_terrain_collider_cell(cell);
                }
                self.insert_fragment(prepared, fragment, None);
            }
            edit = Some((
                applied,
                connectivity.work,
                connectivity.status,
                face_storage_bytes,
            ));
        }
        self.drop_due_fragments(index);
        let after_transfer = now_ms();
        self.world.step();
        let end = now_ms();
        let moving_bodies = self.sample_motion();
        let rapier =
            if self.scene == Scene::M && (PRELUDE_STEPS..=PRELUDE_STEPS + 1).contains(&index) {
                Some(self.profile_step())
            } else {
                if self.scene == Scene::M && index + 1 == PRELUDE_STEPS {
                    self.previous_pairs = self
                        .world
                        .narrow_phase
                        .contact_pairs()
                        .map(|pair| ColliderPair::new(pair.collider1, pair.collider2))
                        .collect();
                }
                None
            };
        if self.fall_trace.is_some() {
            self.track_floor_crossings();
        }

        if let Some((applied, work, status, face_storage_bytes)) = edit {
            let members: Vec<_> = self
                .bodies
                .iter()
                .map(|body| body.members.clone())
                .collect();
            self.edit = Some(EditEvidence {
                status,
                removed: applied.removed.len(),
                released_faces: applied.released_faces.len(),
                face_storage_bytes_after_apply: face_storage_bytes,
                work,
                fragments: FragmentEvidence::from_birth(
                    &members,
                    &applied.released_faces,
                    &self.terrain,
                ),
            });
        }
        StepTimes {
            phase,
            generate_ms: after_generate - entered_at_ms,
            apply_ms: after_apply - after_generate,
            connectivity_ms: after_connectivity - after_apply,
            formation_ms: after_formation - after_connectivity,
            rapier_transfer_ms: after_transfer - after_formation,
            physics_ms: end - after_transfer,
            total_ms: end - entered_at_ms,
            bodies: self.bodies.len(),
            moving_bodies,
            quiet_steps: self.quiet_steps,
            rapier,
        }
    }

    fn drop_due_fragments(&mut self, step: usize) {
        while self
            .pending_drops
            .front()
            .is_some_and(|drop| drop.step == step)
        {
            let drop = self.pending_drops.pop_front().unwrap();
            let fragment = PreparedFragment::from_cells(&drop.members, self.variant);
            let [x, z] = drop.xz_meters;
            let mut pose = Pose::from_parts(
                Vector::new(x, 0.0, z) - drop.rotation * (fragment.size * 0.5),
                drop.rotation,
            );
            let mut envelope = Envelope::from_pose(&pose, fragment.size);
            pose.translation.y += self.wall_top + Q * 2.0 - envelope.min.y;
            envelope = Envelope::from_pose(&pose, fragment.size);

            // Select the lowest open interval above the rim at this seeded
            // lateral position. Allow projected overlaps, never volume overlaps.
            let nearby: Vec<_> = self
                .bodies
                .iter()
                .map(|body| {
                    Envelope::from_pose(self.world.bodies[body.rigid].position(), body.size)
                })
                .filter(|other| envelope.shares_footprint(*other))
                .collect();
            while let Some(top) = nearby
                .iter()
                .filter(|other| envelope.overlaps(**other))
                .map(|other| other.max.y)
                .reduce(f32::max)
            {
                pose.translation.y += top + Q * 0.25 - envelope.min.y;
                envelope = Envelope::from_pose(&pose, fragment.size);
            }
            let evidence = self.drop_evidence.as_mut().unwrap();
            evidence.initial_overlaps += usize::from(envelope.min.y < self.wall_top)
                + nearby
                    .iter()
                    .filter(|other| envelope.overlaps(**other))
                    .count();
            assert_eq!(evidence.initial_overlaps, 0);
            evidence.projected_overlaps += usize::from(!nearby.is_empty());
            evidence.inserted.push(DropWitness {
                step,
                xz_meters: drop.xz_meters,
                euler_radians: drop.euler_radians,
                bottom_meters: envelope.min.y,
            });
            self.insert_fragment(fragment, drop.members, Some(pose));
        }
    }

    fn sample_motion(&mut self) -> usize {
        let mut moving = 0;
        let basin_limit = self.basin_width.unwrap_or(0) as f32 * Q;
        for (index, body) in self.bodies.iter().enumerate() {
            let rigid = &self.world.bodies[body.rigid];
            moving += usize::from(!is_resting(rigid));
            if let Some(evidence) = self.drop_evidence.as_mut() {
                let envelope = Envelope::from_pose(rigid.position(), body.size);
                let check_floor =
                    envelope.min.y < 0.0 && !evidence.below_floor_ever.contains(&index);
                let check_outside = outside_basin(envelope.min, envelope.max, basin_limit)
                    && !evidence.outside_ever.contains(&index);
                if check_floor || check_outside {
                    let (min, max) = occupied_bounds(body, rigid.position());
                    if check_floor && min.y < 0.0 {
                        evidence.below_floor_ever.insert(index);
                        evidence
                            .first_below_floor_step
                            .get_or_insert(self.step_index - 1);
                    }
                    if check_outside && outside_basin(min, max, basin_limit) {
                        evidence.outside_ever.insert(index);
                        evidence
                            .first_outside_step
                            .get_or_insert(self.step_index - 1);
                    }
                }
            }
        }
        self.peak_moving_bodies = self.peak_moving_bodies.max(moving);
        if moving == 0 && self.pending_drops.is_empty() {
            self.quiet_steps += 1;
        } else {
            self.quiet_steps = 0;
        }
        moving
    }

    fn profile_step(&mut self) -> RapierStep {
        let timers = &self.world.physics_pipeline.counters;
        let mut profile = RapierStep {
            elapsed_ms: timers.step_time_ms(),
            broad_phase_ms: timers.cd.broad_phase_time.time_ms(),
            final_broad_phase_ms: timers.cd.final_broad_phase_time.time_ms(),
            narrow_phase_ms: timers.cd.narrow_phase_time.time_ms(),
            island_ms: timers.stages.island_construction_time.time_ms(),
            solver_ms: timers.stages.solver_time.time_ms(),
            solver_maintenance_ms: timers.stages.island_constraints_collection_time.time_ms(),
            ccd_toi_ms: timers.ccd.toi_computation_time.time_ms(),
            ccd_substeps: timers.ccd.num_substeps,
            user_changes_ms: timers.stages.user_changes.time_ms(),
            update_ms: timers.stages.update_time.time_ms(),
            new_pairs: 0,
            tracked_pairs: 0,
            active_pairs: 0,
            contact_manifolds: 0,
            contact_points: 0,
            solver_manifolds: 0,
            solver_contacts: 0,
        };
        let mut pairs = HashSet::new();
        for pair in self.world.narrow_phase.contact_pairs() {
            let key = ColliderPair::new(pair.collider1, pair.collider2);
            pairs.insert(key);
            profile.new_pairs += usize::from(!self.previous_pairs.contains(&key));
            profile.tracked_pairs += 1;
            profile.active_pairs += usize::from(pair.has_any_active_contact());
            profile.contact_manifolds += pair.manifolds().len();
            for manifold in pair.manifolds() {
                profile.contact_points += manifold.points.len();
            }
            for manifold in pair.solver_manifolds() {
                if !manifold.data.solver_contacts.is_empty() {
                    profile.solver_manifolds += 1;
                    profile.solver_contacts += manifold.data.solver_contacts.len();
                }
            }
        }
        self.previous_pairs = pairs;
        profile
    }

    fn fall_samples(&self, step: usize) -> Vec<FallSample> {
        self.bodies
            .iter()
            .map(|fragment| {
                let body = &self.world.bodies[fragment.rigid];
                let (min, max) = occupied_bounds(fragment, body.position());
                let terrain_contact = body.colliders().iter().any(|&handle| {
                    self.world
                        .narrow_phase
                        .contact_pairs_with(handle)
                        .any(|pair| {
                            let other = if pair.collider1 == handle {
                                pair.collider2
                            } else {
                                pair.collider1
                            };
                            self.world.colliders[other].parent().is_none()
                                && pair.has_any_active_contact()
                        })
                });
                FallSample {
                    step,
                    min: min.to_array(),
                    max: max.to_array(),
                    vertical_velocity: body.linvel().y,
                    terrain_contact,
                }
            })
            .collect()
    }

    fn track_floor_crossings(&mut self) {
        let samples = self.fall_samples(self.step_index);
        let width = self.basin_width.unwrap() as f32 * Q;
        let outside = |sample: &FallSample| {
            sample.min[0] >= width
                || sample.max[0] <= 0.0
                || sample.min[2] >= width
                || sample.max[2] <= 0.0
        };
        let trace = self.fall_trace.as_mut().unwrap();
        for (fragment, (before, after)) in trace.previous.iter().zip(&samples).enumerate() {
            if !outside(before) && outside(after) {
                trace.left_basin.push(FloorCrossing {
                    fragment,
                    before: before.clone(),
                    after: after.clone(),
                });
            }
            if before.min[1] >= 0.0 && after.min[1] < 0.0 {
                trace.entered_floor.push(FloorCrossing {
                    fragment,
                    before: before.clone(),
                    after: after.clone(),
                });
            }
            if before.max[1] >= 0.0 && after.max[1] < 0.0 {
                trace.crossed_floor.push(FloorCrossing {
                    fragment,
                    before: before.clone(),
                    after: after.clone(),
                });
            }
        }
        trace.previous = samples;
    }

    fn remove_terrain_collider_cell(&mut self, cell: Cell) {
        let key = cell.block();
        let handle = self.terrain_colliders[&key];
        let origin = key.origin();
        let local = grid_offset(cell, origin);
        let previous = self.world.colliders[handle]
            .shape_mut()
            .as_voxels_mut()
            .unwrap()
            .set_voxel(local, false);
        assert!(!previous.is_empty());
        for (axis, value) in cell.local().0.into_iter().enumerate() {
            let shift = match value {
                0 => -1,
                15 => 1,
                _ => continue,
            };
            let neighbor = key.offset(axis, shift);
            let Some(&other) = self.terrain_colliders.get(&neighbor) else {
                continue;
            };
            let (a, b) = self.world.colliders.get_pair_mut(handle, other);
            a.unwrap()
                .shape_mut()
                .as_voxels_mut()
                .unwrap()
                .propagate_voxel_change(
                    b.unwrap().shape_mut().as_voxels_mut().unwrap(),
                    local,
                    grid_offset(neighbor.origin(), origin),
                );
        }
        // During a batch the block store may already be empty, but the collider
        // still contains cells from the same batch. Remove only when Rapier is empty.
        if self.world.colliders[handle]
            .shape()
            .as_voxels()
            .unwrap()
            .voxels()
            .next()
            .is_none()
        {
            self.world.remove_collider(handle);
            self.terrain_colliders.remove(&key);
        }
    }

    fn insert_fragment(
        &mut self,
        fragment: PreparedFragment,
        members: Vec<Voxel>,
        spawn_pose: Option<Pose>,
    ) {
        let Mass {
            total_mass_kg,
            center,
            inertia,
        } = fragment.mass;
        let center = Vector::from_array(center.map(|v| v as f32));
        let mass = precise_inertia(center, total_mass_kg as f32, inertia);
        let pose = spawn_pose
            .unwrap_or_else(|| Pose::from_translation(local_meters(fragment.origin, Cell([0; 3]))));
        let body = RigidBodyBuilder::dynamic()
            .pose(pose)
            .gyroscopic_forces_enabled(false)
            .ccd_enabled(self.scene == Scene::Pile && self.pile_case == PileCase::LegacyCcd)
            .additional_mass_properties(mass);
        let (rigid, _) = self.world.insert(body, fragment.collider);
        self.bodies.push(FragmentBody {
            rigid,
            origin: fragment.origin,
            members,
            expected: fragment.mass,
            size: fragment.size,
        });
    }

    pub fn finish(mut self) -> Outcome {
        let mut outcome = Outcome {
            scene: self.scene,
            variant: self.variant,
            seed: self.seed,
            initial_terrain_blocks: self.initial_terrain_blocks,
            final_terrain_colliders: self.terrain_colliders.len(),
            edit: self.edit.take(),
            initial_falling: self.initial_falling.take(),
            bodies: self.bodies.len(),
            sleeping: 0,
            outside: 0,
            below_floor: 0,
            non_finite: 0,
            above_rest_threshold: 0,
            minimum_occupied_y_meters: None,
            max_speed_mps: 0.0,
            max_spin_radps: 0.0,
            rest_linear_mps: REST_LINEAR,
            rest_angular_radps: REST_ANGULAR,
            mass_failures: 0,
            max_mass_error_kg: 0.0,
            max_com_error_m: 0.0,
            max_inertia_error_kg_m2: 0.0,
            dynamic_contact_pairs: 0,
            vertical_dynamic_contact_pairs: 0,
            pile_case: (self.scene == Scene::Pile).then_some(self.pile_case),
            pile_support: None,
            pile_source: self.pile_source.take(),
            drop_evidence: self.drop_evidence.take(),
            peak_moving_bodies: self.peak_moving_bodies,
            fall_trace: self.fall_trace.take(),
        };
        let mut highest = self.floor_top;
        for fragment in &self.bodies {
            let body = &self.world.bodies[fragment.rigid];
            let speed = body.linvel().length();
            let spin = body.angvel().length();
            if !body.translation().is_finite() || !speed.is_finite() || !spin.is_finite() {
                outcome.non_finite += 1;
                continue;
            }
            outcome.sleeping += usize::from(body.is_sleeping());
            outcome.above_rest_threshold += usize::from(!is_resting(body));
            outcome.max_speed_mps = outcome.max_speed_mps.max(speed);
            outcome.max_spin_radps = outcome.max_spin_radps.max(spin);

            let (min, max) = occupied_bounds(fragment, body.position());
            highest = highest.max(max.y);
            outcome.minimum_occupied_y_meters = Some(
                outcome
                    .minimum_occupied_y_meters
                    .unwrap_or(f32::INFINITY)
                    .min(min.y),
            );
            outcome.below_floor += usize::from(min.y < 0.0);
            if let Some(width) = self.basin_width {
                let limit = width as f32 * Q;
                outcome.outside += usize::from(outside_basin(min, max, limit));
            }

            let expected = fragment.expected;
            let measured_com = body.local_center_of_mass().to_array().map(f64::from);
            let mass_error = (f64::from(body.mass()) - expected.total_mass_kg).abs();
            let com_error = (0..3)
                .map(|axis| (measured_com[axis] - expected.center[axis]).powi(2))
                .sum::<f64>()
                .sqrt();
            let matrix = body
                .mass_properties()
                .local_mprops
                .reconstruct_inertia_matrix();
            let (inertia_error, inertia_tolerance) = inertia_error(matrix, expected.inertia);
            outcome.mass_failures += usize::from(
                !mass_error.is_finite()
                    || !com_error.is_finite()
                    || !matrix.is_finite()
                    || mass_error > 1e-5 * expected.total_mass_kg
                    || com_error > 1e-5
                    || inertia_error > inertia_tolerance,
            );
            outcome.max_mass_error_kg = outcome.max_mass_error_kg.max(mass_error);
            outcome.max_com_error_m = outcome.max_com_error_m.max(com_error);
            outcome.max_inertia_error_kg_m2 = outcome.max_inertia_error_kg_m2.max(inertia_error);
        }
        let mut ground = HashSet::new();
        let mut below: HashMap<RigidBodyHandle, Vec<RigidBodyHandle>> = HashMap::new();
        for pair in self.world.narrow_phase.contact_pairs() {
            if !pair.has_any_active_contact() {
                continue;
            }
            let first = self.world.colliders[pair.collider1].parent();
            let second = self.world.colliders[pair.collider2].parent();
            let vertical = pair.solver_manifolds().iter().any(|manifold| {
                !manifold.data.solver_contacts.is_empty() && manifold.data.normal.y.abs() >= 0.5
            });
            match (first, second) {
                (Some(a), Some(b)) => {
                    outcome.dynamic_contact_pairs += 1;
                    if vertical {
                        outcome.vertical_dynamic_contact_pairs += 1;
                        let a_y = self.world.bodies[a].center_of_mass().y;
                        let b_y = self.world.bodies[b].center_of_mass().y;
                        if a_y > b_y {
                            below.entry(a).or_default().push(b);
                        }
                        if b_y > a_y {
                            below.entry(b).or_default().push(a);
                        }
                    }
                }
                (Some(body), None) | (None, Some(body)) if vertical => {
                    ground.insert(body);
                }
                _ => {}
            }
        }
        if self.scene == Scene::Pile {
            let height = |handle: RigidBodyHandle| self.world.bodies[handle].center_of_mass().y;
            let mut order: Vec<_> = self.bodies.iter().map(|body| body.rigid).collect();
            order.sort_by(|a, b| height(*a).total_cmp(&height(*b)));
            let mut levels = HashMap::new();
            let mut support = PileSupport {
                height_meters: highest - self.floor_top,
                ..PileSupport::default()
            };
            for handle in order {
                let body = &self.world.bodies[handle];
                if !is_resting(body) {
                    continue;
                }
                let lower_level = below
                    .get(&handle)
                    .into_iter()
                    .flatten()
                    .filter_map(|lower| levels.get(lower).copied())
                    .max();
                if ground.contains(&handle) {
                    support.resting_on_ground += 1;
                    levels.insert(handle, 1);
                } else if let Some(level) = lower_level {
                    support.resting_on_fragments_only += 1;
                    levels.insert(handle, level + 1);
                }
            }
            support.longest_support_chain = levels.values().copied().max().unwrap_or(0);
            outcome.pile_support = Some(support);
        }
        outcome
    }
}

fn is_resting(body: &RigidBody) -> bool {
    body.is_sleeping()
        || (body.linvel().length_squared() <= REST_LINEAR * REST_LINEAR
            && body.angvel().length_squared() <= REST_ANGULAR * REST_ANGULAR)
}

fn outside_basin(min: Vector, max: Vector, limit: f32) -> bool {
    min.x < 0.0 || min.z < 0.0 || max.x > limit || max.z > limit
}

fn inertia_error(matrix: Matrix, expected: [f64; 6]) -> (f64, f64) {
    let measured = [
        matrix.x_axis.x,
        matrix.y_axis.y,
        matrix.z_axis.z,
        matrix.y_axis.x,
        matrix.z_axis.x,
        matrix.z_axis.y,
    ];
    let error = measured
        .into_iter()
        .zip(expected)
        .map(|(measured, exact)| (f64::from(measured) - exact).abs())
        .fold(0.0, f64::max);
    let tolerance = expected.into_iter().map(f64::abs).fold(0.0, f64::max) * 5e-5;
    (error, tolerance)
}

fn precise_inertia(
    center: Vector,
    mass: f32,
    [xx, yy, zz, xy, xz, yz]: [f64; 6],
) -> MassProperties {
    let mut axes = Matrix3::new(xx, xy, xz, xy, yy, yz, xz, yz, zz).symmetric_eigen();
    if axes.eigenvectors.determinant() < 0.0 {
        axes.eigenvectors.swap_columns(1, 2);
        axes.eigenvalues.swap_rows(1, 2);
    }
    let basis = Matrix::from_cols_array(&std::array::from_fn(|i| {
        axes.eigenvectors.as_slice()[i] as f32
    }));
    let inertia = Vector::new(
        axes.eigenvalues[0] as f32,
        axes.eigenvalues[1] as f32,
        axes.eigenvalues[2] as f32,
    );
    MassProperties::with_principal_inertia_frame(
        center,
        mass,
        inertia,
        Rotation::from_mat3(&basis).normalize(),
    )
}

fn grid_offset(cell: Cell, origin: Cell) -> IVector {
    IVector::from_array(std::array::from_fn(|axis| cell.0[axis] - origin.0[axis]))
}

fn local_meters(cell: Cell, origin: Cell) -> Vector {
    Vector::from_array(grid_offset(cell, origin).to_array().map(|v| v as f32 * Q))
}

fn occupied_bounds(fragment: &FragmentBody, pose: &Pose) -> (Vector, Vector) {
    let half_cell = Q * 0.5;
    let radius = (pose.rotation * Vector::X).abs() * half_cell
        + (pose.rotation * Vector::Y).abs() * half_cell
        + (pose.rotation * Vector::Z).abs() * half_cell;
    let mut min = Vector::splat(f32::INFINITY);
    let mut max = Vector::splat(f32::NEG_INFINITY);
    for voxel in &fragment.members {
        let center = *pose * (local_meters(voxel.cell, fragment.origin) + Vector::splat(half_cell));
        min = min.min(center - radius);
        max = max.max(center + radius);
    }
    (min, max)
}
