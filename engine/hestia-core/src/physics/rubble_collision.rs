use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};

use super::{CELL_SIZE, ColliderBuilder, ColliderHandle, PhysicsWorld, Pose, QueryFilter, RigidBodyHandle,
    SharedShape, Vector, WORLD_ORIGIN, box_envelope, grid_cell_at, grid_offset, local_meters};
use crate::checksum::Checksum;
use crate::rubble::{
    ground::Ground, COLLIDER_TILE_SIZE as TILE, COLLIDER_TILES_PER_GROUND_UNIT,
};
use crate::structure::{Cell, WIDTH, cells};
use crate::work::WorkBudget;
use rapier3d::parry::shape::Cuboid;

const BODY_CHECKS_PER_UNIT: usize = 8;

#[derive(Default)]
pub(crate) struct LooseCollision {
    colliders: HashMap<Cell, ColliderHandle>,
    observed: HashMap<RigidBodyHandle, Observed>,
    changed_bodies: VecDeque<ChangedBody>,
    observed_digest: u64,
    changed_digest: u64,
    next_ticket: u64,
    slide_invalidated: bool,
    step_wake_metrics: StepWakeMetrics,
    awake_timer_candidates: BTreeMap<(u32, u32), (RigidBodyHandle, f32)>,
    #[cfg(test)]
    measurements: TestMeasurements,
}

#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct StepWakeMetrics {
    pub(crate) collider_tile_changes: usize,
    pub(crate) sleeping_bodies_woken: usize,
    pub(crate) awake_sleep_timers_reset: usize,
}

#[cfg(test)]
#[derive(Default)]
struct TestMeasurements {
    projected_tiles: usize,
    project_ms: f64,
    peak_project_ms: f64,
    shape_queries: usize,
    geometry_notifications: usize,
}

#[derive(Default)]
struct Observed {
    cells: BTreeSet<Cell>,
    digest: u64,
}

struct ChangedBody {
    handle: RigidBodyHandle,
    observed: Observed,
    ticket: u64,
}

impl ChangedBody {
    fn fingerprint(&self) -> u64 {
        mix(self.observed.digest ^ mix(self.ticket))
    }
}

impl LooseCollision {
    // Four units cover a 64-cell read, a single local voxel shape and its
    // insertion, replacement or removal in Rapier's normal broadphase.
    pub(crate) const PROJECT_TILE_UNITS: usize = 4;
    pub(crate) const MAX_PROJECT_TILES_PER_TERRAIN_BLOCK: usize = ((WIDTH / TILE) as usize).pow(3);

    #[cfg(test)]
    pub(crate) fn projected_tiles(&self) -> usize {
        self.measurements.projected_tiles
    }

    pub(crate) fn begin_step(&mut self) {
        self.step_wake_metrics = StepWakeMetrics::default();
        self.awake_timer_candidates.clear();
    }

    pub(crate) fn take_step_wake_metrics(&mut self) -> StepWakeMetrics {
        self.awake_timer_candidates.clear();
        std::mem::take(&mut self.step_wake_metrics)
    }

    pub(crate) fn observe_wake_effects(&mut self, physics: &PhysicsWorld, dt: f32) {
        for (_, (handle, time_before)) in std::mem::take(&mut self.awake_timer_candidates) {
            let Some(body) = physics.bodies.get(handle) else { continue };
            let time_after = body.activation().time_since_can_sleep;
            if !body.is_sleeping() && time_before > 0.0 && time_after <= dt + 1.0e-5 {
                self.step_wake_metrics.awake_sleep_timers_reset += 1;
            }
        }
    }

    pub(crate) fn project(
        &mut self,
        physics: &mut PhysicsWorld,
        ground: &Ground,
        changed_cells: impl IntoIterator<Item = Cell>,
        work: &mut WorkBudget,
    ) {
        let changed_cells: BTreeSet<_> = changed_cells.into_iter().collect();
        let dirty: BTreeSet<_> = changed_cells
            .iter()
            .copied()
            .map(|Cell(p)| Cell(p.map(|coord| coord.div_euclid(TILE) * TILE)))
            .collect();
        work.charge(dirty.len() * Self::PROJECT_TILE_UNITS);
        let mut removed_by_tile: BTreeMap<Cell, Vec<Cell>> = BTreeMap::new();
        for &cell in &changed_cells {
            if ground.material(cell).is_none() {
                let origin = Cell(cell.0.map(|coord| coord.div_euclid(TILE) * TILE));
                removed_by_tile.entry(origin).or_default().push(cell);
            }
        }
        let mut changed_bodies: BTreeMap<(u32, u32), RigidBodyHandle> = BTreeMap::new();
        if !removed_by_tile.is_empty() && !physics.bodies.is_empty() {
            let support_tolerance =
                physics.integration_parameters.allowed_linear_error().max(0.002) + 0.003;
            let probe = self.body_probe(physics);
            for (&origin, removed_in_tile) in &removed_by_tile {
                let Some(&tile_handle) = self.colliders.get(&origin) else {
                    continue;
                };
                let mut support_planes: HashMap<RigidBodyHandle, Vec<(Vector, Vector)>> =
                    HashMap::new();
                for pair in physics.contact_pairs_with(tile_handle) {
                    if !pair.has_any_active_contact() {
                        continue;
                    }
                    let tile_is_1 = pair.collider1 == tile_handle;
                    let (other_collider, sign) = if tile_is_1 {
                        (pair.collider2, 1.0)
                    } else {
                        (pair.collider1, -1.0)
                    };
                    let Some(body_handle) = physics
                        .colliders
                        .get(other_collider)
                        .and_then(|collider| collider.parent())
                    else {
                        continue;
                    };
                    if !physics
                        .bodies
                        .get(body_handle)
                        .is_some_and(|body| body.is_dynamic())
                    {
                        continue;
                    }
                    for manifold in pair.solver_manifolds() {
                        let upward = manifold.data.normal * sign;
                        if manifold.data.solver_contacts.is_empty() || upward.y <= 0.05 {
                            continue;
                        }
                        let planes = support_planes.entry(body_handle).or_default();
                        for contact in &manifold.data.solver_contacts {
                            let (a, b) = manifold
                                .data
                                .solver_contact_world_points(contact, &physics.bodies);
                            let tile_point = if tile_is_1 { a } else { b };
                            planes.push((tile_point, upward));
                        }
                    }
                }
                if support_planes.is_empty() {
                    continue;
                }
                for &cell in removed_in_tile {
                    let cell_center =
                        local_meters(cell, WORLD_ORIGIN) + Vector::splat(CELL_SIZE * 0.5);
                    for handle in probe.bodies_touching(cell) {
                        if support_planes.get(&handle).is_some_and(|planes| {
                            planes
                                .iter()
                                .any(|&(point, upward)| {
                                    (cell_center - point).dot(upward) <= support_tolerance
                                })
                        }) {
                            changed_bodies.insert(handle.into_raw_parts(), handle);
                        }
                    }
                }
            }
            self.record(probe.finish(), work);
        }
        #[cfg(test)]
        let started = std::time::Instant::now();
        #[cfg(test)]
        let dirty_count = dirty.len();
        for origin in dirty {
            let grid: Vec<_> = cells(origin, Cell([TILE; 3]))
                .filter(|&cell| ground.material(cell).is_some())
                .map(|cell| grid_offset(cell, origin))
                .collect();
            if grid.is_empty() {
                if let Some(handle) = self.colliders.remove(&origin) {
                    physics.narrow_phase.delegate_collider_change_wake(handle);
                    physics.remove_collider(handle);
                    self.step_wake_metrics.collider_tile_changes += 1;
                }
                continue;
            }
            let shape = SharedShape::voxels(Vector::splat(CELL_SIZE), &grid);
            if let Some(&handle) = self.colliders.get(&origin) {
                physics.narrow_phase.delegate_collider_change_wake(handle);
                physics.colliders[handle].set_shape(shape);
                self.step_wake_metrics.collider_tile_changes += 1;
            } else {
                let collider = ColliderBuilder::new(shape)
                    .translation(local_meters(origin, WORLD_ORIGIN))
                    .friction(0.8);
                let handle = physics.colliders.insert(collider);
                physics.narrow_phase.delegate_collider_change_wake(handle);
                self.colliders.insert(origin, handle);
                self.step_wake_metrics.collider_tile_changes += 1;
            }
        }
        for handle in changed_bodies.into_values() {
            let (sleeping, timer) = {
                let body = &physics.bodies[handle];
                (body.is_sleeping(), body.activation().time_since_can_sleep)
            };
            if sleeping {
                physics.wake_up(handle, true);
                if !physics.bodies[handle].is_sleeping() {
                    self.step_wake_metrics.sleeping_bodies_woken += 1;
                }
            } else if timer > 0.0 {
                self.awake_timer_candidates
                    .entry(handle.into_raw_parts())
                    .or_insert((handle, timer));
            }
        }
        #[cfg(test)]
        if dirty_count > 0 {
            let elapsed = started.elapsed().as_secs_f64() * 1000.0;
            self.measurements.projected_tiles += dirty_count;
            self.measurements.project_ms += elapsed;
            self.measurements.peak_project_ms = self.measurements.peak_project_ms.max(elapsed);
        }
    }

    pub(crate) fn body_probe<'a>(&self, physics: &'a PhysicsWorld) -> BodyProbe<'a> {
        BodyProbe {
            physics,
            observations: RefCell::default(),
            touching: RefCell::default(),
        }
    }

    pub(crate) fn record(&mut self, observations: BodyObservations, work: &mut WorkBudget) {
        work.charge(observations.cells.div_ceil(BODY_CHECKS_PER_UNIT));
        #[cfg(test)]
        {
            self.measurements.shape_queries += observations.cells;
        }
        for (cell, owner) in observations.occupied {
            if let Some(owner) = owner {
                let observed = self.observed.entry(owner).or_default();
                if observed.cells.insert(cell) {
                    let hash = fingerprint(owner, cell);
                    observed.digest ^= hash;
                    self.observed_digest ^= hash;
                }
            }
        }
        for (cell, owners) in observations.touching {
            for owner in owners {
                let observed = self.observed.entry(owner).or_default();
                if observed.cells.insert(cell) {
                    let hash = fingerprint(owner, cell);
                    observed.digest ^= hash;
                    self.observed_digest ^= hash;
                }
            }
        }
    }

    pub(crate) fn body_probe_allowance(physics: &PhysicsWorld, work: &WorkBudget) -> usize {
        // One paid ground unit runs a fixed number of direction probes. Each can
        // test up to five intermediate cells plus the start and end of a
        // vertical sample. The fixed margin pays for final validation; a
        // changed cell also needs one exact query unit to limit collider wakes.
        let body_units = if physics.bodies.is_empty() { 0 } else {
            (7 * crate::rubble::ground::SLIDE_PROBES_PER_UNIT).div_ceil(BODY_CHECKS_PER_UNIT) + 2
        };
        let wake_probe_units = usize::from(!physics.bodies.is_empty());
        work.remaining() / (1 + body_units + wake_probe_units
            + COLLIDER_TILES_PER_GROUND_UNIT * Self::PROJECT_TILE_UNITS)
    }

    pub(crate) fn body_changed(&mut self, handle: RigidBodyHandle) {
        if let Some(observed) = self.observed.remove(&handle) {
            self.observed_digest ^= observed.digest;
            let changed = ChangedBody { handle, observed, ticket: self.next_ticket };
            self.next_ticket += 1;
            self.changed_digest ^= changed.fingerprint();
            self.changed_bodies.push_back(changed);
        }
    }

    pub(crate) fn body_bounds_changed(&mut self, ground: &Ground, pose: Pose, size: Vector) {
        if ground.has_pending_slide() && !self.slide_invalidated {
            let (min, max) = box_envelope(pose, size);
            self.slide_invalidated = ground.pending_slide_intersects(grid_cell_at(min), grid_cell_at(max));
        }
    }

    pub(crate) fn reactivate(&mut self, ground: &mut Ground, work: &mut WorkBudget) {
        if self.slide_invalidated {
            if !work.try_charge(1) {
                return;
            }
            self.slide_invalidated = false;
            ground.restart_pending_slide();
        }
        while let Some(changed) = self.changed_bodies.front_mut() {
            if !work.try_charge(1) {
                break;
            }
            self.changed_digest ^= changed.fingerprint();
            let cell = changed.observed.cells.pop_first().expect("nonempty changed body");
            changed.observed.digest ^= fingerprint(changed.handle, cell);
            ground.terrain_changed(cell);
            #[cfg(test)]
            {
                self.measurements.geometry_notifications += 1;
            }
            if changed.observed.cells.is_empty() {
                self.changed_bodies.pop_front();
            } else {
                self.changed_digest ^= changed.fingerprint();
            }
        }
    }

    pub(crate) fn has_pending_reactivation(&self) -> bool {
        self.slide_invalidated || !self.changed_bodies.is_empty()
    }

    pub(crate) fn hash_into(&self, hash: &mut Checksum) {
        hash.value(&(
            self.observed.len(),
            self.observed_digest,
            self.changed_bodies.len(),
            self.changed_digest,
            self.next_ticket,
            self.slide_invalidated,
        ));
    }
}

fn fingerprint(handle: RigidBodyHandle, Cell([x, y, z]): Cell) -> u64 {
    let (index, generation) = handle.into_raw_parts();
    mix((x as u64).wrapping_mul(0x9e3779b97f4a7c15)
        ^ (y as u64).wrapping_mul(0x243f6a8885a308d3)
        ^ (z as u64).wrapping_mul(0xe7037ed1a0b428db)
        ^ mix((u64::from(generation) << 32) | u64::from(index)))
}

fn mix(mut value: u64) -> u64 {
    value = (value ^ (value >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    value = (value ^ (value >> 27)).wrapping_mul(0x94d049bb133111eb);
    value ^ (value >> 31)
}

pub(crate) struct BodyObservations {
    cells: usize,
    occupied: BTreeMap<Cell, Option<RigidBodyHandle>>,
    touching: BTreeMap<Cell, Vec<RigidBodyHandle>>,
}

pub(crate) struct BodyProbe<'a> {
    physics: &'a PhysicsWorld,
    observations: RefCell<BTreeMap<Cell, Option<RigidBodyHandle>>>,
    touching: RefCell<BTreeMap<Cell, Vec<RigidBodyHandle>>>,
}

impl BodyProbe<'_> {
    pub(crate) fn occupied(&self, cell: Cell) -> bool {
        if self.physics.bodies.is_empty() {
            return false;
        }
        if let Some(owner) = self.observations.borrow().get(&cell) {
            return owner.is_some();
        }
        let owner = self.body_at(cell, QueryFilter::only_dynamic());
        self.observations.borrow_mut().insert(cell, owner);
        owner.is_some()
    }

    pub(crate) fn occupied_excluding(&self, cell: Cell, excluding: impl Fn(RigidBodyHandle) -> bool) -> bool {
        let predicate = |_: ColliderHandle, collider: &rapier3d::geometry::Collider| {
            collider.parent().is_some_and(|handle| !excluding(handle))
        };
        self.body_at(cell, QueryFilter::only_dynamic().predicate(&predicate)).is_some()
    }

    pub(crate) fn bodies_touching(&self, cell: Cell) -> Vec<RigidBodyHandle> {
        if self.physics.bodies.is_empty() {
            return Vec::new();
        }
        if let Some(owners) = self.touching.borrow().get(&cell) {
            return owners.clone();
        }
        let half = Vector::splat(CELL_SIZE * 0.5);
        let pose = Pose::from_translation(local_meters(cell, WORLD_ORIGIN) + half);
        let tolerance = self.physics.integration_parameters.allowed_linear_error().max(0.0)
            .min(CELL_SIZE * 0.25);
        let cell_contact = Cuboid::new(half + Vector::splat(tolerance));
        let mut owners: Vec<_> = self.physics.query_pipeline_with_filter(QueryFilter::only_dynamic())
            .intersect_shape(pose, &cell_contact)
            .filter_map(|(_, collider)| collider.parent())
            .collect();
        owners.sort_unstable_by_key(|handle| handle.into_raw_parts());
        owners.dedup();
        self.touching.borrow_mut().insert(cell, owners.clone());
        owners
    }

    fn body_at(&self, cell: Cell, filter: QueryFilter<'_>) -> Option<RigidBodyHandle> {
        let half = Vector::splat(CELL_SIZE * 0.5);
        let pose = Pose::from_translation(local_meters(cell, WORLD_ORIGIN) + half);
        let tolerance = self.physics.integration_parameters.allowed_linear_error();
        let cell_interior = Cuboid::new(half - Vector::splat(tolerance.min(CELL_SIZE * 0.25)));
        // Rapier traverses its existing broadphase and runs Parry's exact
        // shape test on intersecting leaves. Empty voxels remain empty.
        let pipeline = self.physics.query_pipeline_with_filter(filter);
        pipeline.intersect_shape(pose, &cell_interior)
            .filter_map(|(_, collider)| collider.parent())
            .min_by_key(|handle| handle.into_raw_parts())
    }

    pub(crate) fn finish(self) -> BodyObservations {
        let occupied = self.observations.into_inner();
        let touching = self.touching.into_inner();
        let cells = occupied.len()
            + touching.keys().filter(|cell| !occupied.contains_key(cell)).count();
        BodyObservations { cells, occupied, touching }
    }
}

#[cfg(any(test, target_arch = "wasm32"))]
mod fixture {
    use super::*;
    use crate::material::{SAND, STONE, Stock};
    use crate::physics::{Edit, PreparedFragment, StepReport, World, now_ms};
    use crate::structure::{Terrain, Voxel};

    pub(super) fn world_on_floor() -> World {
        world_with_floor(false)
    }

    fn world_with_floor(removal_hole: bool) -> World {
        let mut terrain = Terrain::default();
        for cell in cells(Cell([-20, 0, -20]), Cell([80, 1, 80])) {
            let [x, _, z] = cell.0;
            if removal_hole && (x - 14).pow(2) + (z - 14).pow(2) <= 17 * 17 {
                continue;
            }
            terrain.insert_ground(Voxel { cell, material_id: STONE });
        }
        World::landscape_loader(1, terrain, false, now_ms()).complete().unwrap()
    }

    pub(super) fn body(world: &mut World, y: i32) -> RigidBodyHandle {
        let voxels: Vec<_> = cells(Cell([0; 3]), Cell([20, 5, 20]))
            .map(|cell| Voxel { cell, material_id: STONE })
            .collect();
        assert_eq!(voxels.len(), 2_000);
        world.initial_stock.add(Stock::from_voxels(&voxels));
        let handle = world.insert_fragment(
            PreparedFragment::new(&voxels), voxels,
            Pose::from_translation(local_meters(Cell([5, y, 5]), WORLD_ORIGIN)),
            Vector::ZERO,
        );
        world.physics.bodies[handle].sleep();
        handle
    }

    fn offer_placements(world: &mut World) {
        let top = cells(Cell([5, 6, 5]), Cell([20, 1, 20]));
        let beside = cells(Cell([-20, 1, -20]), Cell([80, 1, 80]))
            .filter(|Cell([x, _, z])| !(5..25).contains(x) || !(5..25).contains(z))
            .take(4_600);
        for cell in top.chain(beside) {
            world.initial_stock.record(Voxel { cell, material_id: SAND });
            world.rubble.queue_deposit(SAND, 1, cell, world.step);
        }
        assert_eq!(world.rubble.particle_cells(), 5_000);
    }

    fn install_mound(world: &mut World) {
        let mound: Vec<_> = cells(Cell([5, 0, 5]), Cell([20, 1, 20])).collect();
        for &cell in &mound {
            world.initial_stock.record(Voxel { cell, material_id: SAND });
            world.rubble.ground.insert(cell, SAND);
        }
        world.loose_collision.project(
            &mut world.physics, &world.rubble.ground, mound, &mut WorkBudget::new(6_000),
        );
    }

    impl World {
        pub(crate) fn new_rubble_contact_probe(landing: bool) -> Self {
            let mut world = world_with_floor(!landing);
            if !landing {
                install_mound(&mut world);
            }
            let handle = body(&mut world, 1);
            world.step();
            world.physics.bodies[handle].sleep();
            if landing {
                offer_placements(&mut world);
            } else {
                world.submit(Edit::Sphere { center: [14, 0, 14], radius: 16, impulse: 0.0 });
            }
            world
        }

        pub(crate) fn step_rubble_contact_probe(&mut self, landing: bool) -> StepReport {
            if landing && let Some(body) = self.bodies.first_mut() {
                // Retain the fixture body to observe the entire contact load
                // before testing retirement in its own fixture.
                body.raster_rejected_at = Some(self.terrain_revision);
            }
            self.step()
        }

        pub(crate) fn rubble_contact_probe_body(&self) -> Option<(f32, f32, bool)> {
            let body = &self.physics.bodies[self.bodies.first()?.handle];
            Some((body.translation().y, body.linvel().length(), body.is_sleeping()))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::fixture::{body, world_on_floor};
    use crate::material::{SAND, STONE};
    use crate::physics::World;
    use crate::structure::Voxel;

    fn one_cell_body(world: &mut World, cell: Cell) -> RigidBodyHandle {
        let voxels = vec![Voxel { cell: Cell([0; 3]), material_id: STONE }];
        world.initial_stock.add(crate::material::Stock::from_voxels(&voxels));
        world.insert_fragment(
            crate::physics::PreparedFragment::new(&voxels),
            voxels,
            Pose::from_translation(local_meters(cell, WORLD_ORIGIN)),
            Vector::ZERO,
        )
    }

    fn tile_pair_activity(world: &World, tile: Cell, body: RigidBodyHandle) -> Option<bool> {
        let collider = *world.loose_collision.colliders.get(&tile)?;
        world.physics.contact_pairs_with(collider).find_map(|pair| {
            let other = if pair.collider1 == collider { pair.collider2 } else { pair.collider1 };
            (world.physics.colliders.get(other).and_then(|collider| collider.parent()) == Some(body))
                .then_some(pair.has_any_active_contact())
        })
    }

    #[test]
    fn world_lands_five_thousand_cells_on_and_beside_sleeping_fragment() {
        let mut world = World::new_rubble_contact_probe(true);
        let handle = world.bodies[0].handle;
        assert!(world.rubble_contact_probe_body().unwrap().2);
        let mut max_speed = 0.0_f32;
        let mut max_work = 0;
        let mut loose_ms = 0.0;
        let mut peak_loose_ms = 0.0_f64;
        let mut settled = false;
        for _ in 0..250 {
            let report = world.step_rubble_contact_probe(true);
            max_work = max_work.max(report.work_units);
            assert!(report.work_units <= report.work_budget_units);
            loose_ms += report.work_by_kind.loose.ms;
            peak_loose_ms = peak_loose_ms.max(report.work_by_kind.loose.ms);
            let rigid = &world.physics.bodies[handle];
            assert!(rigid.position().translation.is_finite() && rigid.angvel().is_finite());
            let speed = rigid.linvel().length();
            assert!(speed.is_finite());
            max_speed = max_speed.max(speed);
            if world.rubble.particle_cells() == 0 && world.rubble.ground.active_len() == 0 {
                settled = true;
                break;
            }
        }
        assert!(settled, "the landed fixture did not settle");
        assert_eq!(world.rubble.ground.len(), 5_000);
        assert!(world.rubble.ground.material(Cell([14, 6, 14])).is_some());
        assert!(max_speed <= 1.0, "body reached {max_speed} m/s");
        let stats = &world.loose_collision.measurements;
        println!("H load: cells=5000 rigid_cells=2000 steps={} speed_mps={max_speed:.6} work_peak={max_work} loose_ms={loose_ms:.3} loose_peak_ms={peak_loose_ms:.3} projected_tiles={} project_ms={:.3} peak_project_batch_ms={:.3} body_shape_queries={} geometry_notifications={}",
            world.step, stats.projected_tiles, stats.project_ms, stats.peak_project_ms, stats.shape_queries,
            stats.geometry_notifications);
    }

    #[test]
    fn world_sphere_wakes_fragment_by_removing_its_loose_support() {
        let mut world = World::new_rubble_contact_probe(false);
        assert_eq!(world.rubble.ground.len(), 400,
            "H2 requires a resting mound before the sphere edit; the initial footprint has a hole under it");
        let handle = world.bodies[0].handle;
        let (initial_y, _, sleeping) = world.rubble_contact_probe_body().unwrap();
        assert!(sleeping);
        let setup_units = world.loose_collision.measurements.projected_tiles * LooseCollision::PROJECT_TILE_UNITS;
        let setup_ms = world.loose_collision.measurements.project_ms;
        let mut wake_step = None;
        let mut lowest = initial_y;
        let mut peak_work = 0;
        let mut tile_changes = 0;
        let mut sleeping_bodies_woken = 0;
        let mut awake_sleep_timers_reset = 0;
        for _ in 0..35 {
            let report = world.step_rubble_contact_probe(false);
            peak_work = peak_work.max(report.work_units);
            tile_changes += report.loose_collider_tile_changes;
            sleeping_bodies_woken += report.loose_sleeping_bodies_woken;
            awake_sleep_timers_reset += report.loose_awake_sleep_timers_reset;
            assert!(report.work_units <= report.work_budget_units);
            let rigid = &world.physics.bodies[handle];
            assert!(rigid.translation().is_finite());
            if !rigid.is_sleeping() {
                wake_step.get_or_insert(report.step);
            }
            lowest = lowest.min(rigid.translation().y);
            if initial_y - lowest > 0.04 && world.rubble.ground.len() == 0 {
                break;
            }
        }
        assert_eq!(world.rubble.ground.len(), 0);
        assert_eq!(world.direct_removed.material_counts[STONE as usize], 0);
        assert_eq!(world.direct_removed.material_counts[SAND as usize], 400);
        assert!(wake_step.is_some(), "fragment slept after losing its loose support");
        assert!(initial_y - lowest > 0.04, "fragment did not descend");
        assert!(tile_changes > 0, "H2 support removal did not change a loose collider tile");
        assert!(sleeping_bodies_woken > 0, "H2 did not count the supported sleeper wake");
        assert_eq!(awake_sleep_timers_reset, 0,
            "H2 reset an already-awake body's sleep timer through a loose collider update");
        let stats = &world.loose_collision.measurements;
        println!("H2 removal: initial_y={initial_y:.4} lowest_y={lowest:.4} wake_step={wake_step:?} tile_changes={tile_changes} direct_sleepers_woken={sleeping_bodies_woken} awake_timer_resets={awake_sleep_timers_reset} project_setup_units={} project_setup_ms={setup_ms:.3} project_total_ms={:.3} peak_world_units={peak_work}",
            setup_units, stats.project_ms);
    }

    #[test]
    fn world_rechecks_loose_support_after_body_moves() {
        let mut world = world_on_floor();
        let handle = body(&mut world, 1);
        world.step();
        world.physics.bodies[handle].sleep();
        let cell = Cell([14, 6, 14]);
        world.initial_stock.record(Voxel { cell, material_id: SAND });
        world.rubble.queue_deposit(SAND, 1, cell, world.step);
        world.step();
        assert_eq!(world.rubble.ground.material(cell), Some(SAND));
        assert_eq!(world.rubble.ground.active_len(), 0);
        let support = cell.offset(1, -1);
        assert!(world.loose_collision.observed.get(&handle)
            .is_some_and(|observed| observed.cells.contains(&support))
            || world.loose_collision.changed_bodies.iter()
                .any(|pending| pending.handle == handle && pending.observed.cells.contains(&support)));

        let body = &mut world.physics.bodies[handle];
        body.set_translation(body.translation() + Vector::X * 4.0, true);
        let mut saw_packet = false;
        for _ in 0..5 {
            world.step();
            saw_packet |= world.rubble.particle_cells() != 0;
            if world.rubble.ground.material(cell).is_none() {
                break;
            }
        }
        assert_eq!(world.rubble.ground.material(cell), None);
        assert!(!saw_packet, "the short drop after support removal must sag without flight");
        assert_eq!(world.rubble.ground.material_counts()[SAND as usize], 1);
        assert!((0..cell.0[1]).any(|y| world.rubble.ground.material(Cell([14, y, 14])) == Some(SAND)),
            "the unsupported column must drop onto the floor");
    }

    #[test]
    fn body_probe_ignores_holes_even_with_many_overlapping_body_bounds() {
        let mut physics = PhysicsWorld::new();
        physics.gravity = Vector::ZERO;
        for i in 0..12 {
            let body = physics.bodies.insert(super::super::RigidBodyBuilder::dynamic().sleeping(true));
            let shape = ColliderBuilder::voxels(
                Vector::splat(CELL_SIZE),
                &[super::super::IVector::new(i + 2, 0, 0), super::super::IVector::new(-i - 2, 0, 0)],
            );
            physics.colliders.insert_with_parent(shape, body, &mut physics.bodies);
        }
        physics.step();
        let bounds = rapier3d::parry::bounding_volume::Aabb::new(
            Vector::ZERO, Vector::splat(CELL_SIZE),
        );
        let candidates = physics.query_pipeline_with_filter(QueryFilter::only_dynamic())
            .intersect_aabb_conservative(bounds).count();
        assert!(candidates > 8, "fixture only exercised {candidates} broadphase leaves");
        let collision = LooseCollision::default();
        let probe = collision.body_probe(&physics);
        assert!(!probe.occupied(Cell([0; 3])));
        assert!(probe.occupied(Cell([2, 0, 0])));
        println!("H geometry: overlapping_aabbs={candidates} first_cell=hole second_cell=occupied");
    }

    #[test]
    fn block_projection_follows_negative_cell_coordinates_and_tile_crossings() {
        let mut ground = Ground::default();
        let from = Cell([-1, 0, 0]);
        let to = Cell([0, 0, 0]);
        ground.insert(from, SAND);
        assert_eq!(ground.block_bits(from.block())[1], 0b1000_0000);
        assert_eq!(ground.block_materials(from.block()).collect::<Vec<_>>(), [(from, SAND)]);

        let mut collision = LooseCollision::default();
        let mut physics = PhysicsWorld::new();
        let mut work = WorkBudget::new(LooseCollision::PROJECT_TILE_UNITS * 3);
        collision.project(&mut physics, &ground, [from], &mut work);
        assert_eq!(physics.colliders.len(), 1);
        assert_eq!(ground.remove(from), Some(SAND));
        ground.insert(to, SAND);
        collision.project(&mut physics, &ground, [from, to, to], &mut work);
        assert_eq!(work.remaining(), 0);
        assert_eq!(physics.colliders.len(), 1);
        assert!(!collision.colliders.contains_key(&Cell([-4, 0, 0])));
        assert!(collision.colliders.contains_key(&to));
        assert_eq!(ground.block_bits(from.block()), [0; 512]);
        assert_eq!(ground.block_materials(to.block()).collect::<Vec<_>>(), [(to, SAND)]);
    }

    #[test]
    fn new_tile_insertion_above_sleeper_creates_contact_without_waking_body() {
        let mut world = world_on_floor();
        let touched = one_cell_body(&mut world, Cell([8, 1, 8]));
        let unrelated = one_cell_body(&mut world, Cell([10, 1, 10]));
        world.step();
        world.physics.bodies[touched].sleep();
        world.physics.bodies[unrelated].sleep();

        let changed = Cell([8, 2, 8]);
        world.rubble.ground.insert(changed, SAND);
        world.loose_collision.begin_step();
        world.loose_collision.project(
            &mut world.physics,
            &world.rubble.ground,
            [changed],
            &mut WorkBudget::new(8),
        );
        assert!(world.physics.bodies[touched].is_sleeping(),
            "adding loose rubble on top of a sleeping body must not wake it");
        assert!(world.physics.bodies[unrelated].is_sleeping(),
            "inserting a collider tile woke an unrelated same-tile body");

        let dt = world.physics.integration_parameters.dt;
        world.physics.step();
        world.loose_collision.observe_wake_effects(&world.physics, dt);
        world.physics.narrow_phase.finish_collider_change_wakes();
        assert_eq!(tile_pair_activity(&world, Cell([8, 0, 8]), touched), Some(true),
            "the changed cell did not create its real contact pair");
        assert_eq!(tile_pair_activity(&world, Cell([8, 0, 8]), unrelated), Some(false),
            "the fixture must expose the same-chunk broadphase pair without actual contact");
        assert!(world.physics.bodies[touched].is_sleeping(),
            "a new top contact kept or woke the touched sleeper");
        assert!(world.physics.bodies[unrelated].is_sleeping(),
            "the new tile's broadphase pair woke a body that does not touch the changed cell");
        let metrics = world.loose_collision.take_step_wake_metrics();
        assert_eq!(metrics.collider_tile_changes, 1);
        assert_eq!(metrics.sleeping_bodies_woken, 0);
        assert_eq!(metrics.awake_sleep_timers_reset, 0);
    }

    #[test]
    fn rubble_shape_change_wakes_only_on_lost_support_under_body() {
        let mut world = world_on_floor();
        let under = Cell([8, 1, 8]);
        let unrelated_cell = Cell([11, 3, 11]);
        world.rubble.ground.insert(under, SAND);
        world.loose_collision.project(
            &mut world.physics,
            &world.rubble.ground,
            [under],
            &mut WorkBudget::new(8),
        );

        let supported = one_cell_body(&mut world, Cell([8, 2, 8]));
        let unrelated = one_cell_body(&mut world, Cell([10, 1, 10]));
        world.step();
        world.physics.bodies[supported].sleep();
        world.physics.bodies[unrelated].sleep();
        assert_eq!(tile_pair_activity(&world, Cell([8, 0, 8]), supported), Some(true),
            "the fixture must establish active support contact on the loose tile");
        assert_eq!(tile_pair_activity(&world, Cell([8, 0, 8]), unrelated), Some(false),
            "the fixture must expose a broadphase-only same-tile neighbor");

        world.physics.bodies[unrelated].wake_up(true);
        world.physics.bodies[unrelated].activation_mut().time_since_can_sleep = 0.2;
        let top = Cell([8, 3, 8]);
        let beside = Cell([9, 2, 8]);
        world.rubble.ground.insert(top, SAND);
        world.rubble.ground.insert(beside, SAND);
        world.rubble.ground.insert(unrelated_cell, SAND);
        world.loose_collision.begin_step();
        world.loose_collision.project(
            &mut world.physics,
            &world.rubble.ground,
            [top, beside, unrelated_cell],
            &mut WorkBudget::new(24),
        );
        let dt = world.physics.integration_parameters.dt;
        world.physics.step();
        world.loose_collision.observe_wake_effects(&world.physics, dt);
        world.physics.narrow_phase.finish_collider_change_wakes();
        assert!(world.physics.bodies[supported].is_sleeping(),
            "adding loose rubble on top of or beside a sleeper woke it");
        assert!(!world.physics.bodies[unrelated].is_sleeping());
        assert!(world.physics.bodies[unrelated].activation().time_since_can_sleep > dt,
            "adding loose rubble reset an awake body's sleep timer");
        let metrics = world.loose_collision.take_step_wake_metrics();
        assert_eq!(metrics.collider_tile_changes, 1);
        assert_eq!(metrics.sleeping_bodies_woken, 0);
        assert_eq!(metrics.awake_sleep_timers_reset, 0);

        // Removing a loose cell on top of or beside the sleeper must keep it asleep.
        world.physics.bodies[unrelated].sleep();
        world.loose_collision.begin_step();
        world.rubble.ground.remove(top);
        world.rubble.ground.remove(beside);
        world.rubble.ground.remove(unrelated_cell);
        world.loose_collision.project(
            &mut world.physics,
            &world.rubble.ground,
            [top, beside, unrelated_cell],
            &mut WorkBudget::new(24),
        );
        world.physics.step();
        world.loose_collision.observe_wake_effects(&world.physics, dt);
        world.physics.narrow_phase.finish_collider_change_wakes();
        assert!(world.physics.bodies[supported].is_sleeping(),
            "removing a top loose cell woke the sleeper beneath it");
        assert!(world.physics.bodies[unrelated].is_sleeping(),
            "removing an unrelated loose cell woke a same-tile sleeper");
        let metrics = world.loose_collision.take_step_wake_metrics();
        assert_eq!(metrics.collider_tile_changes, 1);
        assert_eq!(metrics.sleeping_bodies_woken, 0);
        assert_eq!(metrics.awake_sleep_timers_reset, 0);

        // Removing the loose cell actually supporting the sleeper from below must wake only it.
        world.loose_collision.begin_step();
        world.rubble.ground.remove(under);
        world.loose_collision.project(
            &mut world.physics,
            &world.rubble.ground,
            [under],
            &mut WorkBudget::new(16),
        );
        assert!(!world.physics.bodies[supported].is_sleeping(),
            "removing the supporting loose cell below a sleeper did not wake it");
        assert!(world.physics.bodies[unrelated].is_sleeping(),
            "removing support under one body woke an unrelated same-tile sleeper");
        world.physics.step();
        world.loose_collision.observe_wake_effects(&world.physics, dt);
        world.physics.narrow_phase.finish_collider_change_wakes();
        let metrics = world.loose_collision.take_step_wake_metrics();
        assert_eq!(metrics.collider_tile_changes, 1);
        assert_eq!(metrics.sleeping_bodies_woken, 1);
        assert_eq!(metrics.awake_sleep_timers_reset, 0);
    }

    #[test]
    fn removing_supported_rubble_wakes_and_drops_the_sleeping_body_in_the_world() {
        let mut world = world_on_floor();
        // Clear the original stone first so the measured edit changes only loose support.
        // The original footprint still provides a surface for the pile on y=0.
        world.submit(crate::physics::Edit::Sphere { center: [14, 0, 14], radius: 16, impulse: 0.0 });
        for _ in 0..120 {
            let report = world.step();
            world.take_changes();
            if report.edits_waiting + report.edits_in_progress == 0 { break; }
        }
        let mound: Vec<_> = cells(Cell([5, 0, 5]), Cell([20, 1, 20])).collect();
        for &cell in &mound {
            assert!(world.floor_columns.contains(cell) && !world.terrain.contains(cell));
            world.initial_stock.record(Voxel { cell, material_id: SAND });
            world.rubble.ground.insert(cell, SAND);
        }
        world.loose_collision.project(&mut world.physics, &world.rubble.ground, mound,
            &mut WorkBudget::new(6_000));
        let handle = body(&mut world, 1);
        world.step();
        world.take_changes();
        world.physics.bodies[handle].sleep();
        let start_y = world.physics.bodies[handle].translation().y;
        assert_eq!(world.rubble.ground.len(), 400);
        world.submit(crate::physics::Edit::Sphere { center: [14, 0, 14], radius: 16, impulse: 0.0 });
        let mut first_wake = None;
        for _ in 0..35 {
            let report = world.step();
            crate::physics::material_balance::assert_conserved(&report);
            assert!(report.work_units <= report.work_available_units);
            if report.loose_sleeping_bodies_woken > 0 {
                first_wake.get_or_insert(report.step);
            }
            let rigid = &world.physics.bodies[handle];
            let fall = start_y - rigid.translation().y;
            world.take_changes();
            if fall > 0.04 && report.material_balance[SAND as usize].loose.cells == 0 {
                assert!(first_wake.is_some());
                assert_eq!(report.material_balance[SAND as usize].direct_removed.cells, 400);
                println!("H2 supported mound: wake={first_wake:?}, fall={fall:.4} m at step {}", report.step);
                return;
            }
        }
        panic!("supported mound: start={start_y}, end={}, wake={first_wake:?}, loose={}, directly removed sand={}",
            world.physics.bodies[handle].translation().y, world.rubble.ground.len(),
            world.direct_removed.material_counts[SAND as usize]);
    }

    #[test]
    fn body_appearing_in_an_already_scanned_slide_restarts_only_that_slide() {
        let mut ground = Ground::default();
        let start = Cell([0, 20, 0]);
        ground.insert(start, SAND);
        ground.advance(0, |cell| cell == start.offset(1, -1), |_| false, |_| 490_290, &mut 2, |_| {});
        assert!(ground.has_pending_slide());
        let mut collision = LooseCollision::default();
        let body_at = |cell| Pose::from_translation(local_meters(cell, WORLD_ORIGIN));
        collision.body_bounds_changed(&ground, body_at(Cell([10, 18, 0])), Vector::splat(CELL_SIZE));
        assert!(!collision.has_pending_reactivation());
        collision.body_bounds_changed(&ground, body_at(Cell([0, 18, 0])), Vector::splat(CELL_SIZE));
        let mut work = WorkBudget::new(1);
        collision.reactivate(&mut ground, &mut work);
        assert_eq!(work.used(), 1);
        assert!(!ground.has_pending_slide());
        assert_eq!(ground.active_len(), 1);
        assert!(!collision.has_pending_reactivation());
    }
}
