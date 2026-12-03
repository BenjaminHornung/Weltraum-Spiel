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
    }

    pub(super) fn rubble_revision(&self) -> u64 { self.loose_revision }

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
        let probe = self.loose_collision.body_probe(&self.physics);
        let gravity = fixed_acceleration(self.physics.gravity.to_array(), self.physics.integration_parameters.dt);
        let mut changes = Vec::new();
        self.rubble.ground.project_colliders = true;
        let used = self.rubble.advance_with_body_occupancy(step, 0, gravity,
            |cell| solids.contains(cell), |cell| probe.occupied(cell),
            |id| crate::material::material(id).repose_slope_squared_ppm().expect("material of loose voxel"),
            allowance, |change| changes.push(change));
        self.rubble.ground.project_colliders = false;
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
                        ImplicitLossReason::BelowFloor, report);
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
}
