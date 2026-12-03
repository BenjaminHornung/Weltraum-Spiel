use std::collections::BTreeSet;

use serde::Serialize;

use crate::{checksum::Checksum, structure::Cell};

use super::fingerprint;
use super::FixedCheck;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum RunoutResult {
    Pending,
    Unsupported,
    Placed { cell: Cell, hops: u64 },
}

#[derive(Serialize)]
pub(super) struct Runout {
    pub(super) origin: Cell,
    pub(super) material_id: u8,
    pub(super) cursor: Cell,
    pub(super) run: i32,
    pub(super) direction: usize,
    pub(super) probe: Option<Cell>,
    pub(super) best: Option<(u128, Cell)>,
    pub(super) best_route: Vec<Cell>,
    pub(super) hops: u64,
    pub(super) read_cells: BTreeSet<Cell>,
    pub(super) read_digest: u64,
    pub(super) route_cells: BTreeSet<Cell>,
    pub(super) route_digest: u64,
    pub(super) steps: Vec<Cell>,
    pub(super) observed_changes_end: Option<u64>,
    pub(super) route_change_check: Option<FixedCheck>,
    pub(super) fixed_revision: u64,
    pub(super) fixed_check: Option<FixedCheck>,
    pub(super) existing_source: bool,
    pub(super) validated: bool,
    pub(super) cache_checked: bool,
    pub(super) complete: bool,
}

impl Runout {
    pub(super) fn new(origin: Cell, material_id: u8) -> Self {
        Self::with_source(origin, material_id, false, None, 0)
    }

    pub(super) fn existing(origin: Cell, material_id: u8, changes_end: u64, fixed_revision: u64) -> Self {
        Self::with_source(origin, material_id, true, Some(changes_end), fixed_revision)
    }

    fn with_source(
        origin: Cell,
        material_id: u8,
        existing_source: bool,
        observed_changes_end: Option<u64>,
        fixed_revision: u64,
    ) -> Self {
        let mut route_cells = BTreeSet::new();
        route_cells.insert(origin);
        Self {
            origin,
            material_id,
            cursor: origin,
            run: 1,
            direction: 0,
            probe: None,
            best: None,
            best_route: Vec::new(),
            hops: 0,
            read_cells: BTreeSet::new(),
            read_digest: 0,
            route_cells,
            route_digest: fingerprint(origin, 0x726f_7574),
            steps: vec![origin],
            observed_changes_end,
            route_change_check: None,
            fixed_revision,
            fixed_check: None,
            existing_source,
            validated: existing_source,
            cache_checked: false,
            complete: false,
        }
    }

    pub(super) fn origin(&self) -> Cell {
        self.origin
    }

    pub(super) fn material_id(&self) -> u8 {
        self.material_id
    }

    pub(super) fn fixed_revision(&self) -> u64 {
        self.fixed_revision
    }

    pub(super) fn route_cells(&self) -> &BTreeSet<Cell> {
        &self.route_cells
    }

    pub(super) fn add_route_cell(&mut self, cell: Cell) {
        if self.route_cells.insert(cell) {
            self.route_digest ^= fingerprint(cell, 0x726f_7574);
        }
    }

    pub(super) fn observed_changes_end(&self) -> Option<u64> {
        self.observed_changes_end
    }

    pub(super) fn set_observed_changes_end(&mut self, end: u64) {
        self.observed_changes_end = Some(end);
    }

    pub(super) fn observes(&self, cell: Cell) -> bool {
        self.read_cells.contains(&cell)
    }

    pub(super) fn observe(&mut self, cell: Cell) {
        if self.read_cells.insert(cell) {
            self.read_digest ^= fingerprint(cell, 0);
        }
    }

    pub(super) fn reset_route(&mut self, changes_end: u64) {
        self.cursor = self.origin;
        self.run = 1;
        self.direction = 0;
        self.probe = None;
        self.best = None;
        self.best_route.clear();
        self.hops = 0;
        self.read_cells.clear();
        self.read_digest = 0;
        self.route_cells.clear();
        self.route_digest = 0;
        self.add_route_cell(self.origin);
        self.steps.clear();
        self.steps.push(self.origin);
        self.fixed_check = None;
        self.route_change_check = None;
        self.observed_changes_end = Some(changes_end);
        self.validated = self.existing_source;
        self.cache_checked = false;
        self.complete = false;
    }

    pub(super) fn interrupted_by(&self, cell: Cell) -> bool {
        if self.observes(cell) || self.route_cells.contains(&cell) {
            return true;
        }
        let [x, y, z] = self.cursor.0;
        let [cx, cy, cz] = cell.0;
        cx.abs_diff(x) <= 2 && cz.abs_diff(z) <= 2 && cy <= y
    }

    pub(super) fn intersects(&self, min: Cell, max: Cell) -> bool {
        self.route_cells.iter().chain(&self.read_cells).any(|cell| {
            (0..3).all(|axis| min.0[axis] <= cell.0[axis] && cell.0[axis] <= max.0[axis])
        }) || {
            let [x, y, z] = self.cursor.0;
            min.0[0] <= x.saturating_add(2) && max.0[0] >= x.saturating_sub(2)
                && min.0[1] <= y
                && min.0[2] <= z.saturating_add(2) && max.0[2] >= z.saturating_sub(2)
        }
    }

    pub(super) fn hash_into(&self, hash: &mut Checksum) {
        hash.value(&(
            self.origin,
            self.material_id,
            self.cursor,
            self.run,
            self.direction,
            self.probe,
            self.best,
            &self.best_route,
            self.hops,
            self.read_cells.len(),
            self.read_digest,
            self.route_cells.len(),
            self.route_digest,
            &self.steps,
            self.observed_changes_end,
            &self.route_change_check,
        ));
        hash.value(&(
            self.fixed_revision,
            &self.fixed_check,
            self.existing_source,
            self.validated,
            self.cache_checked,
            self.complete,
        ));
    }
}
