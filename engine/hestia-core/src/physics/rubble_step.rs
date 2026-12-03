use super::*;
use crate::rubble::{RubbleChange, fixed_acceleration};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
struct LooseCellChanges {
    material_cells: BTreeSet<Cell>,
    occupancy_delta: BTreeMap<Cell, i32>,
}

impl LooseCellChanges {
    fn deposited(&mut self, cell: Cell) {
        self.material_cells.insert(cell);
        *self.occupancy_delta.entry(cell).or_default() += 1;
    }

    fn removed(&mut self, cell: Cell) {
        self.material_cells.insert(cell);
        *self.occupancy_delta.entry(cell).or_default() -= 1;
    }

    fn moved(&mut self, from: Cell, to: Cell) {
        self.removed(from);
        self.deposited(to);
    }

    fn occupied_cells(&self) -> impl Iterator<Item = Cell> + '_ {
        self.occupancy_delta
            .iter()
            .filter_map(|(&cell, &delta)| (delta != 0).then_some(cell))
    }
}

impl World {
    pub(super) fn note_loose_change(&mut self, cell: Cell) {
        let key = cell.block();
        self.dirty_blocks.insert(key);
        self.loose_revision += 1;
        self.loose_block_revisions.insert(key, self.loose_revision);
        self.record_retirement_revision_change(
            retirement::ReadKind::Rubble,
            key,
            self.loose_revision,
        );
    }

    pub(super) fn rubble_block_revision(&self, key: Cell) -> u64 {
        self.loose_block_revisions.get(&key).copied().unwrap_or(0)
    }

    pub(super) fn advance_rubble(&mut self, work: &mut WorkBudget, report: &mut StepReport) {
        if self.loose_collision.has_pending_reactivation() {
            work.with_allowance(work.remaining().div_ceil(4), |slice| {
                self.loose_collision.reactivate(&mut self.rubble.ground, slice);
            });
        }
        if self.rubble.packet_count() == 0 && self.rubble.ground.active_len() == 0
            && !self.rubble.ground.has_pending_removals() && !self.rubble.has_pending_history() {
            return;
        }

        // The allowance reserves the worst case for collider changes and body
        // queries. Reuse an unspent reservation while eligible work remains.
        loop {
            let allowance = LooseCollision::body_probe_allowance(&self.physics, work);
            if allowance == 0 || self.advance_rubble_slice(work, report, allowance) < allowance {
                break;
            }
        }
    }

    fn advance_rubble_slice(&mut self, work: &mut WorkBudget, report: &mut StepReport, allowance: usize) -> usize {
        let step = self.step;
        let solids = &self.terrain;
        let floor_columns = &self.floor_columns;
        let probe = self.loose_collision.body_probe(&self.physics);
        let gravity = fixed_acceleration(self.physics.gravity.to_array(), self.physics.integration_parameters.dt);
        let mut changes = Vec::new();
        self.rubble.ground.retirement_cells =
            retirement_rubble_reservations(self.retirement_batch.as_ref(), step).cloned();
        self.rubble.ground.project_colliders = true;
        let used = self.rubble.advance_with_floor_columns(step, 0, gravity,
            |cell| solids.contains(cell), |cell| probe.occupied(cell),
            |cell| floor_columns.contains(cell),
            |id| crate::material::material(id).repose_slope_squared_ppm().expect("material of loose voxel"),
            allowance, |change| changes.push(change));
        self.rubble.ground.project_colliders = false;
        self.rubble.ground.retirement_cells = None;
        work.charge(used);
        self.loose_collision.record(probe.finish(), work);
        let mut changed = LooseCellChanges::default();
        for change in changes {
            match change {
                RubbleChange::Deposited { cell, .. } => changed.deposited(cell),
                RubbleChange::Falling { cell, .. } => changed.removed(cell),
                RubbleChange::Moved { from, to, .. } => changed.moved(from, to),
                RubbleChange::EmergencyDeposit { cell, material_id } => {
                    report.emergency_deposits.push(EmergencyDeposit { cell: cell.0, material_id, cell_count: 1 });
                }
                RubbleChange::BelowFloor { material_id, cell_count, position_m } => {
                    self.record_implicit_groups(0,
                        std::iter::once((material_id, cell_count, Vector::from_array(position_m))),
                        self.implicit_loss_reason(Vector::from_array(position_m)), report);
                }
            }
        }
        for &cell in &changed.material_cells {
            self.note_loose_change(cell);
        }
        self.loose_collision.project(
            &mut self.physics,
            &self.rubble.ground,
            changed.occupied_cells(),
            work,
        );
        used
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::{SAND, STONE};
    use crate::physics::PhysicsWorld;
    use crate::rubble::{COLLIDER_TILE_SIZE, ground::Ground};

    #[test]
    fn high_mixed_column_sag_projects_only_the_two_changed_end_faces() {
        let x = 3;
        let z = 3;
        let bottom = 4;
        let top = 1_003;
        let mut changed = LooseCellChanges::default();
        let mut ground = Ground::default();
        for y in bottom..=top {
            let material_id = if y % 2 == 0 { SAND } else { STONE };
            ground.insert_settled(Cell([x, y - 1, z]), material_id);
            changed.moved(Cell([x, y, z]), Cell([x, y - 1, z]));
        }

        let material_cells: Vec<_> = changed.material_cells.iter().copied().collect();
        let occupancy_cells: Vec<_> = changed.occupied_cells().collect();
        assert_eq!(material_cells.len(), (top - bottom + 2) as usize);
        assert_eq!(occupancy_cells, [Cell([x, bottom - 1, z]), Cell([x, top, z])]);
        assert_ne!(
            ground.material(Cell([x, bottom, z])),
            ground.material(Cell([x, bottom + 1, z])),
            "material changes inside the occupied column still remain render-dirty",
        );

        let tile_origins: BTreeSet<_> = occupancy_cells
            .iter()
            .map(|Cell([x, y, z])| Cell([
                x.div_euclid(COLLIDER_TILE_SIZE) * COLLIDER_TILE_SIZE,
                y.div_euclid(COLLIDER_TILE_SIZE) * COLLIDER_TILE_SIZE,
                z.div_euclid(COLLIDER_TILE_SIZE) * COLLIDER_TILE_SIZE,
            ]))
            .collect();
        assert_eq!(tile_origins.len(), 2, "the two end faces cross distinct 4³ tiles");

        let mut collision = LooseCollision::default();
        let mut physics = PhysicsWorld::new();
        let mut work = WorkBudget::new(LooseCollision::PROJECT_TILE_UNITS * 2);
        collision.project(&mut physics, &ground, occupancy_cells, &mut work);
        assert_eq!(work.used(), LooseCollision::PROJECT_TILE_UNITS * 2);
        assert_eq!(collision.projected_tiles(), 2);
    }

    fn floor_world(missing: &[(i32, i32)]) -> World {
        let mut terrain = Terrain::default();
        for x in 8..16 {
            for z in 8..16 {
                if missing.contains(&(x, z)) {
                    continue;
                }
                terrain.insert_ground(Voxel { cell: Cell([x, 0, z]), material_id: STONE });
            }
        }
        World::from_terrain(
            WorldConfig { terrain: TerrainKind::Sprengplatz, seed: 1, haufen_count: 0 },
            terrain,
            None,
        ).unwrap()
    }

    fn insert_test_body(world: &mut World, cells: Vec<Voxel>, y_m: f32, velocity_y: f32) -> RigidBodyHandle {
        let origin = cells.iter().map(|voxel| voxel.cell).min_by_key(|cell| cell.order_zyx()).unwrap();
        world.initial_stock.add(Stock::from_voxels(&cells));
        world.insert_fragment(
            PreparedFragment::new(&cells),
            cells,
            Pose::from_translation(Vector::new(
                origin.0[0] as f32 * CELL_SIZE,
                y_m,
                origin.0[2] as f32 * CELL_SIZE,
            )),
            Vector::new(0.0, velocity_y, 0.0),
        )
    }

    #[test]
    fn immutable_floor_quads_support_bodies_but_leave_holes_and_positive_edges_open() {
        let open_hole: Vec<_> = (10..13).flat_map(|x| (10..13).map(move |z| (x, z))).collect();
        let mut world = floor_world(&open_hole);
        assert!(world.floor_columns.contains(Cell([8, 0, 8])));
        assert!(!world.floor_columns.contains(Cell([10, 0, 10])));
        assert!(!world.floor_columns.contains(Cell([16, 0, 9])));
        assert!(!world.floor_columns.contains(Cell([9, 0, 16])));

        let terrain_blocks = world.terrain.block_keys();
        let cells: Vec<_> = terrain_blocks.iter()
            .flat_map(|&key| world.terrain.block_cells(key))
            .collect();
        for cell in cells {
            assert!(world.terrain.remove(cell));
        }
        world.install_terrain_colliders(terrain_blocks.into_iter().map(|key| (key, None)).collect());

        let insert = |world: &mut World, x, z| {
            let member = Voxel { cell: Cell([x, 1, z]), material_id: STONE };
            insert_test_body(world, vec![member], CELL_SIZE, -10.0)
        };
        let supported = insert(&mut world, 8, 8);
        let hole = insert(&mut world, 11, 11);
        let positive_x_edge = insert(&mut world, 18, 9);
        let positive_z_edge = insert(&mut world, 9, 18);
        for _ in 0..10 {
            world.physics.step();
            world.physics.narrow_phase.finish_collider_change_wakes();
        }

        let (_, supported_max) = box_envelope(*world.physics.bodies[supported].position(), world.bodies[0].size);
        assert!(supported_max.y > -0.5,
            "initial y0 footprint must arrest the body below its old floor; max y={}", supported_max.y);
        for (name, handle) in [
            ("inner hole", hole),
            ("positive X edge", positive_x_edge),
            ("positive Z edge", positive_z_edge),
        ] {
            let (_, max) = box_envelope(*world.physics.bodies[handle].position(), world.bodies[1].size);
            assert!(max.y < -1.0, "unbacked {name} must stay open; max y={}", max.y);
        }
    }

    #[test]
    fn packets_use_the_same_floor_mask_and_report_only_unbacked_columns_as_side_loss() {
        let mut world = floor_world(&[(10, 10)]);
        world.initial_stock.add(Stock::from_material(STONE, 4));
        let mut report = StepReport::default();
        for position in [
            [1.0625, -0.0625, 1.0625], // supported column
            [1.3125, -0.0625, 1.3125], // inner hole
            [2.0625, -0.0625, 1.1875], // positive X edge, inside world bounds
            [1.1875, -0.0625, 2.0625], // positive Z edge, inside world bounds
        ] {
            world.record_particle(STONE, 1, Vector::from_array(position), Vector::ZERO, &mut report);
        }
        world.step = 1;
        world.advance_rubble(&mut WorkBudget::new(6_000), &mut report);
        world.report_balance(&mut report);

        assert_eq!(world.rubble.ground.material_counts()[STONE as usize], 1);
        assert_eq!(report.implicit_losses.len(), 3);
        assert!(report.implicit_losses.iter().all(|loss| loss.reason == ImplicitLossReason::OutsideWorldSide));
        assert_eq!(report.implicit_lost_cells_total, 3);
        material_balance::assert_conserved(&report);
    }

    #[test]
    fn escaped_body_loss_splits_cells_by_original_support_even_when_centroid_is_inside() {
        let mut world = floor_world(&[]);
        let members: Vec<_> = (14..=16)
            .map(|x| Voxel { cell: Cell([x, 1, 10]), material_id: STONE })
            .collect();
        insert_test_body(&mut world, members, -2.0, -1.0);
        assert_eq!(world.awake_bodies(), 1);

        // This is a classifier probe: it deliberately injects an impossible
        // below-floor body under two supported columns and one unsupported one.
        let mut report = StepReport::default();
        world.retire_escaped_debris(&mut WorkBudget::new(100), &mut report);
        world.report_balance(&mut report);

        assert_eq!(world.bodies.len(), 0);
        assert_eq!(report.implicit_losses.len(), 2);
        assert_eq!(report.implicit_losses[0].reason, ImplicitLossReason::BelowFloor);
        assert_eq!(report.implicit_losses[0].cell_count, 2);
        assert_eq!(report.implicit_losses[1].reason, ImplicitLossReason::OutsideWorldSide);
        assert_eq!(report.implicit_losses[1].cell_count, 1);
        assert_eq!(report.implicit_losses[1].position_m[0], 16.5 * CELL_SIZE);
        assert_eq!(report.implicit_lost_cells_total, 3);
        material_balance::assert_conserved(&report);
    }
}
