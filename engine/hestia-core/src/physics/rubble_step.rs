use super::*;
use crate::rubble::{RubbleChange, fixed_acceleration};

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
        if self.rubble.packet_count() == 0 && self.rubble.ground.active_len() == 0 && !self.rubble.ground.has_pending_removals() {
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
        let used = self.rubble.advance_with_body_occupancy(step, 0, gravity,
            |cell| solids.contains(cell), |cell| probe.occupied(cell),
            |id| crate::material::material(id).repose_slope_squared_ppm().expect("material of loose voxel"),
            allowance, |change| changes.push(change));
        work.charge(used);
        self.loose_collision.record(probe.finish(), work);
        let mut changed_cells = Vec::new();
        for change in changes {
            match change {
                RubbleChange::Deposited { cell, .. } | RubbleChange::Falling { cell, .. } => {
                    changed_cells.push(cell);
                }
                RubbleChange::Moved { from, to, .. } => {
                    changed_cells.extend([from, to]);
                }
                RubbleChange::BelowFloor { material_id, cell_count, position_m } => {
                    self.record_implicit_groups(0,
                        std::iter::once((material_id, cell_count, Vector::from_array(position_m))),
                        ImplicitLossReason::BelowFloor, report);
                }
            }
        }
        for &cell in &changed_cells {
            self.note_loose_change(cell);
        }
        self.loose_collision.project(&mut self.physics, &self.rubble.ground, changed_cells, work);
        used
    }
}
