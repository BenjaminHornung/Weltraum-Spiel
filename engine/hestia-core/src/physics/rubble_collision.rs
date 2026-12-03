use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};

use super::{CELL_SIZE, ColliderBuilder, ColliderHandle, PhysicsWorld, Pose, QueryFilter, RigidBodyHandle,
    SharedShape, Vector, WORLD_ORIGIN, box_envelope, grid_cell_at, grid_offset, local_meters};
use crate::checksum::Checksum;
use crate::rubble::{ground::Ground, COLLIDER_TILE_SIZE as TILE, COLLIDER_TILES_PER_GROUND_UNIT};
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
    #[cfg(test)]
    measurements: TestMeasurements,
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

    pub(crate) fn project(
        &mut self,
        physics: &mut PhysicsWorld,
        ground: &Ground,
        changed_cells: impl IntoIterator<Item = Cell>,
        work: &mut WorkBudget,
    ) {
        let dirty: BTreeSet<_> = changed_cells
            .into_iter()
            .map(|Cell(p)| Cell(p.map(|coord| coord.div_euclid(TILE) * TILE)))
            .collect();
        work.charge(dirty.len() * Self::PROJECT_TILE_UNITS);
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
                    physics.remove_collider(handle);
                }
                continue;
            }
            let shape = SharedShape::voxels(Vector::splat(CELL_SIZE), &grid);
            if let Some(&handle) = self.colliders.get(&origin) {
                physics.colliders[handle].set_shape(shape);
            } else {
                let collider = ColliderBuilder::new(shape)
                    .translation(local_meters(origin, WORLD_ORIGIN))
                    .friction(0.8);
                self.colliders.insert(origin, physics.colliders.insert(collider));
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
        BodyProbe { physics, observations: RefCell::default() }
    }

    pub(crate) fn record(&mut self, observations: BodyObservations, work: &mut WorkBudget) {
        work.charge(observations.0.len().div_ceil(BODY_CHECKS_PER_UNIT));
        #[cfg(test)]
        {
            self.measurements.shape_queries += observations.0.len();
        }
        for (cell, owner) in observations.0 {
            if let Some(owner) = owner {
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
        // One paid ground unit runs at most four direction probes. Each can
        // test up to five intermediate cells plus the start and end of a
        // vertical sample. The fixed margin also pays for final validation.
        let body_units = if physics.bodies.is_empty() { 0 } else { (7 * crate::rubble::ground::SLIDE_PROBES_PER_UNIT).div_ceil(BODY_CHECKS_PER_UNIT) + 2 };
        work.remaining() / (1 + body_units + COLLIDER_TILES_PER_GROUND_UNIT * Self::PROJECT_TILE_UNITS)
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

pub(crate) struct BodyObservations(BTreeMap<Cell, Option<RigidBodyHandle>>);

pub(crate) struct BodyProbe<'a> {
    physics: &'a PhysicsWorld,
    observations: RefCell<BTreeMap<Cell, Option<RigidBodyHandle>>>,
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
        BodyObservations(self.observations.into_inner())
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
        let handle = world.bodies[0].handle;
        let (initial_y, _, sleeping) = world.rubble_contact_probe_body().unwrap();
        assert!(sleeping);
        let setup_units = world.loose_collision.measurements.projected_tiles * LooseCollision::PROJECT_TILE_UNITS;
        let setup_ms = world.loose_collision.measurements.project_ms;
        let mut wake_step = None;
        let mut lowest = initial_y;
        let mut peak_work = 0;
        for _ in 0..35 {
            let report = world.step_rubble_contact_probe(false);
            peak_work = peak_work.max(report.work_units);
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
        let stats = &world.loose_collision.measurements;
        println!("H removal: initial_y={initial_y:.4} lowest_y={lowest:.4} wake_step={wake_step:?} project_setup_units={} project_setup_ms={setup_ms:.3} project_total_ms={:.3} peak_world_units={peak_work}",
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
