use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque};
use std::ops::Bound::{Excluded, Unbounded};

use crate::{checksum::Checksum, structure::{Cell, Terrain, WIDTH}};

mod runout;
use runout::{Runout, RunoutResult};
#[path = "ground/columns.rs"]
mod columns;

const DIRECTIONS: [[i32; 2]; 8] = [
    [-1, -1], [0, -1], [1, -1], [1, 0],
    [1, 1], [0, 1], [-1, 1], [-1, 0],
];
pub(crate) const SLIDE_PROBES_PER_UNIT: usize = 16;
const RUNOUT_CACHE_CAPACITY: usize = 4096;
const RUNOUT_COLUMN_CAPACITY: usize = RUNOUT_CACHE_CAPACITY * 25;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct RunoutCacheKey {
    cursor: Cell,
    material_id: u8,
    slope_squared_ppm: u32,
}

struct CachedRunout {
    target: Option<Cell>,
    route: Vec<Cell>,
    column_revision: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GroundChange {
    Moved { from: Cell, to: Cell, material_id: u8 },
    Falling { cell: Cell, material_id: u8, cell_count: u32 },
}

#[derive(Default)]
pub(crate) struct Ground {
    // Borrowed from the current retirement preparation only during a rubble slice.
    pub(crate) retirement_cells: Option<std::sync::Arc<crate::structure::BlockCellSet>>,
    pub(crate) track_landing_changes: bool,
    // World enables collider accounting only while it advances rubble. Native ground
    // operations have no collider projection to reserve.
    pub(crate) project_colliders: bool,
    // Production rubble calls provide the immutable initial floor-column mask.
    // Direct Ground probes keep the historical unbounded floor semantics.
    pub(super) finite_floor_support: bool,
    cells: HashMap<Cell, u8>,
    block_index: HashMap<Cell, LooseBlock>,
    material_counts: [usize; crate::material::COUNT],
    active: VecDeque<(u64, Cell)>,
    active_blocks: BTreeMap<Cell, usize>,
    queued: HashSet<Cell>,
    next_ticket: u64,
    slide: Option<Runout>,
    runout_cache_active: bool,
    runout_cache: HashMap<RunoutCacheKey, CachedRunout>,
    runout_cache_order: VecDeque<RunoutCacheKey>,
    runout_column_revisions: HashMap<(i32, i32), u64>,
    column_work: Option<columns::ColumnWork>,
    search_changes: VecDeque<(u64, Cell)>,
    search_changes_end: u64,
    search_changes_base_revision: u64,
    search_changes_digest: u64,
    cell_change_revisions: HashMap<Cell, u64>,
    fixed_added_batches: VecDeque<(u64, crate::structure::BlockCellSet)>,
    fixed_added_base_revision: u64,
    fixed_added_revision: u64,
    cells_digest: u64,
    active_digest: u64,
    removed_terrain: VecDeque<BTreeMap<Cell, Vec<Cell>>>,
    opened_block: Option<Cell>,
    landing_columns: BTreeSet<(i32, i32, i32)>,
    landing_revision: u64,
    landing_block_revisions: BTreeMap<Cell, u64>,
    landing_revision_changes: VecDeque<(Cell, Cell, Cell, u64)>,
}

struct LooseBlock {
    bits: [u8; 512],
    len: usize,
    material_digest: u64,
}

impl Default for LooseBlock {
    fn default() -> Self {
        Self { bits: [0; 512], len: 0, material_digest: 0 }
    }
}

pub(crate) struct DepositSearch {
    origin: Cell,
    frontier: BinaryHeap<Reverse<(usize, i32, Cell)>>,
    seen: HashMap<Cell, u32>,
    frontier_digest: u64,
    seen_digest: u64,
    observed_changes_end: Option<u64>,
    target: Option<Cell>,
    path: BTreeSet<Cell>,
    path_digest: u64,
    support_target: Option<Cell>,
    landing_cursor: Option<Cell>,
    landing_path: BTreeSet<Cell>,
    landing_path_digest: u64,
    bfs_candidate: Option<Cell>,
    runout: Option<Runout>,
    runout_done: bool,
    emergency: bool,
    emergency_target: Option<Cell>,
    emergency_distance: u64,
    emergency_dy: i64,
    emergency_dx: i64,
    emergency_z_side: u8,
    emergency_started: bool,
    emergency_phase: u8,
    fixed_revision: u64,
    fixed_initialized: bool,
    fixed_check: Option<FixedCheck>,
    change_check: Option<FixedCheck>,
    runout_change_check: Option<FixedCheck>,
    search_started: bool,
    search_units: u64,
    work_starts: u64,
    work_discards: u64,
    discarded_units: u64,
}

pub(crate) struct DepositPlacement {
    pub(crate) cell: Cell,
    pub(crate) fallback: bool,
    pub(crate) hops: u64,
}

pub(crate) enum DepositResult {
    Pending,
    Enclosed,
    Found(Cell),
}

enum LandingScan {
    Pending,
    Unsupported,
    Found(Cell),
}

#[derive(serde::Serialize)]
struct FixedCheck {
    revision: u64,
    phase: u8,
    after: Option<Cell>,
}

impl DepositSearch {
    pub(crate) fn new(origin: Cell) -> Self {
        Self {
            origin,
            frontier: BinaryHeap::new(),
            seen: HashMap::new(),
            frontier_digest: 0,
            seen_digest: 0,
            observed_changes_end: None,
            target: None,
            path: BTreeSet::new(),
            path_digest: 0,
            support_target: None,
            landing_cursor: None,
            landing_path: BTreeSet::new(),
            landing_path_digest: 0,
            bfs_candidate: None,
            runout: None,
            runout_done: false,
            emergency: false,
            emergency_target: None,
            emergency_distance: 0,
            emergency_dy: 0,
            emergency_dx: 0,
            emergency_z_side: 0,
            emergency_started: false,
            emergency_phase: 0,
            fixed_revision: 0,
            fixed_initialized: false,
            fixed_check: None,
            change_check: None,
            runout_change_check: None,
            search_started: false,
            search_units: 0,
            work_starts: 0,
            work_discards: 0,
            discarded_units: 0,
        }
    }

    fn visit(&mut self, cell: Cell, distance: usize) {
        if let std::collections::hash_map::Entry::Vacant(slot) = self.seen.entry(cell) {
            slot.insert(distance.min(u32::MAX as usize) as u32);
            self.seen_digest ^= fingerprint(cell, distance as u64);
            self.frontier_digest = self.frontier_digest.wrapping_add(fingerprint(cell, distance as u64));
            self.frontier.push(Reverse((distance, cell.0[1], cell)));
        }
    }

    fn set_target(&mut self, target: Option<Cell>) {
        self.target = target;
        self.support_target = None;
        self.path.clear();
        self.path_digest = 0;
        let Some(mut cell) = target else { return };
        loop {
            if self.path.insert(cell) {
                self.path_digest ^= fingerprint(cell, 0x7061_7468);
            }
            let Some(&distance) = self.seen.get(&cell) else { break };
            if distance == 0 {
                break;
            }
            let next_distance = distance - 1;
            let predecessor = (0..3)
                .flat_map(|axis| [-1, 1].map(move |sign| (axis, sign)))
                .filter_map(|(axis, sign)| cell.0[axis].checked_add(sign).map(|coord| {
                    let mut position = cell.0;
                    position[axis] = coord;
                    Cell(position)
                }))
                .filter(|neighbor| self.seen.get(neighbor) == Some(&next_distance))
                .min();
            let Some(predecessor) = predecessor else { break };
            cell = predecessor;
        }
    }

    fn next_emergency_cell(&mut self, start: Cell, floor_y: i32) -> Option<Cell> {
        const LOCAL_MANHATTAN_MAX: u64 = 2;
        const VERTICAL_ESCAPE_MAX_DY: i64 = 256;

        if !self.emergency_started {
            self.emergency_started = true;
            self.emergency_phase = 0;
            self.emergency_distance = 0;
            self.emergency_dy = 0;
            self.emergency_dx = 0;
            self.emergency_z_side = 0;
        }
        let [origin_x, origin_y, origin_z] = start.0.map(i64::from);
        let floor_y = i64::from(floor_y);
        let vertical_space = origin_y.saturating_sub(floor_y).max(0);
        loop {
            if self.emergency_phase == 1 {
                if self.emergency_dy <= VERTICAL_ESCAPE_MAX_DY {
                    let dy = self.emergency_dy;
                    self.emergency_dy += 1;
                    if let Some(y) = origin_y.checked_add(dy)
                        && y >= floor_y
                        && [origin_x, y, origin_z]
                            .into_iter()
                            .all(|coordinate| i32::try_from(coordinate).is_ok())
                    {
                        return Some(Cell([origin_x as i32, y as i32, origin_z as i32]));
                    }
                    continue;
                }
                self.emergency_phase = 2;
                self.emergency_distance = LOCAL_MANHATTAN_MAX + 1;
                let next_distance = i64::try_from(self.emergency_distance).ok()?;
                self.emergency_dy = -next_distance.min(vertical_space);
                self.emergency_dx = -(next_distance - self.emergency_dy.abs());
                self.emergency_z_side = 0;
                continue;
            }
            let distance = i64::try_from(self.emergency_distance).ok()?;
            let min_dy = -distance.min(vertical_space);
            if self.emergency_dy < min_dy || self.emergency_dy > distance {
                if self.emergency_dy > distance {
                    if self.emergency_phase == 0 && self.emergency_distance >= LOCAL_MANHATTAN_MAX {
                        self.emergency_phase = 1;
                        self.emergency_dy = (LOCAL_MANHATTAN_MAX + 1) as i64;
                        continue;
                    }
                    self.emergency_distance = self.emergency_distance.checked_add(1)?;
                    let next_distance = i64::try_from(self.emergency_distance).ok()?;
                    self.emergency_dy = -next_distance.min(vertical_space);
                    self.emergency_dx = -(next_distance - self.emergency_dy.abs());
                    self.emergency_z_side = 0;
                    continue;
                }
                let dy = self.emergency_dy;
                self.emergency_dx = -(distance - dy.abs());
                self.emergency_z_side = 0;
            }
            let dy = self.emergency_dy;
            let horizontal = distance - dy.abs();
            if self.emergency_dx > horizontal {
                self.emergency_dy += 1;
                self.emergency_dx = -(distance - self.emergency_dy.abs());
                self.emergency_z_side = 0;
                continue;
            }
            let x_offset = self.emergency_dx;
            let z_distance = horizontal - x_offset.abs();
            let z_offset = if z_distance == 0 || self.emergency_z_side == 0 {
                -z_distance
            } else {
                z_distance
            };
            if z_distance > 0 && self.emergency_z_side == 0 {
                self.emergency_z_side = 1;
            } else {
                self.emergency_z_side = 0;
                self.emergency_dx += 1;
            }
            if self.emergency_phase == 2
                && x_offset == 0
                && z_offset == 0
                && dy >= (LOCAL_MANHATTAN_MAX + 1) as i64
                && dy <= VERTICAL_ESCAPE_MAX_DY
            {
                continue;
            }
            let candidate = [origin_x + x_offset, origin_y + dy, origin_z + z_offset];
            if candidate[1] >= floor_y
                && candidate.iter().all(|coordinate| i32::try_from(*coordinate).is_ok())
            {
                return Some(Cell(candidate.map(|coordinate| coordinate as i32)));
            }
        }
    }

    fn reset_emergency_scan(&mut self) {
        self.emergency_distance = 0;
        self.emergency_dy = 0;
        self.emergency_dx = 0;
        self.emergency_z_side = 0;
        self.emergency_started = false;
        self.emergency_phase = 0;
    }

    pub(crate) fn preview(origin: Cell, floor_y: i32) -> Self {
        let mut search = Self::new(origin);
        let Cell([x, y, z]) = origin;
        search.visit(Cell([x, y.max(floor_y), z]), 0);
        search
    }

    pub(crate) fn find(
        &mut self,
        floor_y: i32,
        solid: impl Fn(Cell) -> bool,
        unavailable: impl Fn(Cell) -> bool,
        budget: &mut usize,
    ) -> DepositResult {
        self.find_with_solids(floor_y, solid, unavailable, false, budget)
    }

    fn find_with_solids(
        &mut self,
        floor_y: i32,
        solid: impl Fn(Cell) -> bool,
        unavailable: impl Fn(Cell) -> bool,
        through_solids: bool,
        budget: &mut usize,
    ) -> DepositResult {
        let mut blocked_target = None;
        while *budget > 0 {
            let Some(Reverse((distance, _, cell))) = self.frontier.pop() else {
                if blocked_target.is_some() {
                    self.set_target(blocked_target);
                }
                return DepositResult::Enclosed;
            };
            *budget -= 1;
            self.frontier_digest = self.frontier_digest.wrapping_sub(fingerprint(cell, distance as u64));
            let fixed = !through_solids && solid(cell);
            if fixed && distance != 0 {
                blocked_target.get_or_insert(cell);
                continue;
            }
            for (axis, sign) in [(0, -1), (0, 1), (1, -1), (1, 1), (2, -1), (2, 1)] {
                let Some(next) = cell.0[axis].checked_add(sign) else { continue };
                if axis != 1 || next >= floor_y {
                    self.visit(cell.offset(axis, sign), distance + 1);
                }
            }
            let unavailable = unavailable(cell);
            if !fixed && !unavailable {
                self.set_target(Some(cell));
                return DepositResult::Found(cell);
            }
            if distance != 0 {
                blocked_target.get_or_insert(cell);
            }
        }
        let pending_target = blocked_target
            .or_else(|| self.frontier.peek().map(|Reverse((_, _, cell))| *cell))
            .or(self.target);
        self.set_target(pending_target);
        DepositResult::Pending
    }

    fn begin_work(&mut self) {
        if !self.search_started {
            self.search_started = true;
            self.work_starts += 1;
        }
    }

    fn discard(&mut self) {
        if self.search_started && self.search_units != 0 {
            self.work_discards += 1;
            self.discarded_units += self.search_units;
        }
        self.search_started = false;
        self.search_units = 0;
    }

    fn reset_frontier(&mut self, start: Cell, changes_end: u64) {
        self.frontier.clear();
        self.seen.clear();
        self.frontier_digest = 0;
        self.seen_digest = 0;
        self.target = None;
        self.path.clear();
        self.path_digest = 0;
        self.support_target = None;
        self.observed_changes_end = Some(changes_end);
        self.visit(start, 0);
    }

    fn clear_frontier(&mut self) {
        self.frontier = BinaryHeap::new();
        self.seen = HashMap::new();
        self.frontier_digest = 0;
        self.seen_digest = 0;
        self.target = None;
        self.path.clear();
        self.path_digest = 0;
        self.support_target = None;
    }

    pub(crate) fn take_search_work(&mut self) -> (u64, u64, u64) {
        let work = (self.work_starts, self.work_discards, self.discarded_units);
        self.work_starts = 0;
        self.work_discards = 0;
        self.discarded_units = 0;
        work
    }

    pub(crate) fn observed_changes_revision(&self) -> Option<u64> {
        match (
            self.observed_changes_end,
            self.runout.as_ref().and_then(Runout::observed_changes_end),
        ) {
            (Some(search), Some(runout)) => Some(search.min(runout)),
            (search, runout) => search.or(runout),
        }
    }

    pub(crate) fn hash_into(&self, hash: &mut Checksum) {
        hash.value(&(
            self.origin,
            self.observed_changes_end,
            self.frontier.len(),
            self.frontier_digest,
            self.seen.len(),
            self.seen_digest,
            self.change_check.is_some(),
            self.target,
            self.path.len(),
            self.path_digest,
            self.support_target,
        ));
        hash.value(&(
            self.landing_cursor,
            self.landing_path.len(),
            self.landing_path_digest,
            self.bfs_candidate,
            self.emergency,
            self.emergency_target,
            self.emergency_distance,
            self.emergency_dy,
            self.emergency_dx,
            self.emergency_z_side,
            self.emergency_started,
            self.emergency_phase,
        ));
        hash.value(&(
            self.search_started,
            self.search_units,
            self.work_starts,
            self.work_discards,
            self.discarded_units,
            self.fixed_revision,
            self.fixed_initialized,
        ));
        hash.value(&self.fixed_check.is_some());
        if let Some(check) = &self.fixed_check {
            hash.value(&(check.revision, check.phase, check.after));
        }
        hash.value(&self.runout_change_check.is_some());
        if let Some(check) = &self.runout_change_check {
            hash.value(&(check.revision, check.phase, check.after));
        }
        if let Some(check) = &self.change_check {
            hash.value(&(check.revision, check.phase, check.after));
        }
        hash.value(&self.runout.is_some());
        if let Some(runout) = &self.runout {
            runout.hash_into(hash);
        }
    }
}

impl Ground {
    pub(crate) fn write_reserved(&self, cell: Cell) -> bool {
        self.retirement_cells.as_ref().is_some_and(|reserved| reserved.contains(cell))
    }

    fn record_landing_column_change(&mut self, Cell([x, y, z]): Cell) {
        self.landing_revision += 1;
        let min_cell = Cell([x.saturating_sub(1), y, z.saturating_sub(1)]);
        let max_cell = Cell([
            x.saturating_add(1), y.saturating_add(WIDTH), z.saturating_add(1),
        ]);
        let Cell([min_x, min_y, min_z]) = min_cell.block();
        let Cell([max_x, max_y, max_z]) = max_cell.block();
        // A new local passage can change a pending raster in at most eight blocks.
        for bx in min_x..=max_x {
            for by in min_y..=max_y {
                for bz in min_z..=max_z {
                    let block = Cell([bx, by, bz]);
                    self.landing_block_revisions.insert(block, self.landing_revision);
                    if self.track_landing_changes {
                        self.landing_revision_changes.push_back((
                            block, min_cell, max_cell, self.landing_revision,
                        ));
                    }
                }
            }
        }
    }

    pub(super) fn reserve_landing_column(&mut self, cell: Cell) {
        let Cell([x, y, z]) = cell;
        if self.landing_columns.insert((x, z, y)) {
            self.record_landing_column_change(cell);
        }
    }

    pub(super) fn release_landing_column(&mut self, cell: Cell) {
        let Cell([x, y, z]) = cell;
        if self.landing_columns.remove(&(x, z, y)) {
            self.record_landing_column_change(cell);
        }
    }

    pub(crate) fn has_landing_columns(&self) -> bool {
        !self.landing_columns.is_empty()
    }

    pub(crate) fn has_landing_anchor(&self, Cell([x, y, z]): Cell) -> bool {
        self.landing_columns.contains(&(x, z, y))
    }

    pub(crate) fn landing_block_revision(&self, block: Cell) -> u64 {
        self.landing_block_revisions.get(&block).copied().unwrap_or(0)
    }

    pub(crate) fn has_pending_landing_revision_changes(&self) -> bool {
        !self.landing_revision_changes.is_empty()
    }

    #[cfg(test)]
    pub(crate) fn pop_landing_revision_change(&mut self) -> Option<(Cell, u64)> {
        self.landing_revision_changes
            .pop_front()
            .map(|(block, _, _, revision)| (block, revision))
    }

    pub(crate) fn pop_landing_revision_change_cells(&mut self) -> Option<(Cell, Cell, Cell, u64)> {
        self.landing_revision_changes.pop_front()
    }

    pub(crate) fn clear_landing_revision_changes(&mut self) {
        self.landing_revision_changes.clear();
    }

    pub(crate) fn protects_landing_passage(&self, Cell([x, y, z]): Cell, terrain: &Terrain) -> bool {
        if !self.has_landing_columns() {
            return false;
        }
        // Preserve the local upward passage. Only a fixed layer above it
        // requires a sideways exit at the top of that passage.
        [(0, 0), (-1, 0), (1, 0), (0, -1), (0, 1)].into_iter().any(|(dx, dz)| {
            let (Some(ax), Some(az)) = (x.checked_add(dx), z.checked_add(dz)) else { return false; };
            if (dx != 0 || dz != 0)
                && !y.checked_add(1).is_some_and(|top| terrain.contains(Cell([ax, top, az])))
            {
                return false;
            }
            let from = y.saturating_sub(WIDTH);
            self.landing_columns.range((ax, az, from)..=(ax, az, y)).next_back().is_some_and(|&(_, _, anchor)| {
                (anchor..y).all(|level| !terrain.contains(Cell([ax, level + 1, az])))
            })
        })
    }

    pub(crate) fn len(&self) -> usize {
        self.cells.len()
    }

    pub(crate) fn begin_runout_cache_slice(&mut self) {
        self.runout_cache.clear();
        self.runout_cache_order.clear();
        self.runout_column_revisions.clear();
        self.runout_cache_active = true;
    }

    pub(crate) fn end_runout_cache_slice(&mut self) {
        self.runout_cache_active = false;
        self.runout_cache.clear();
        self.runout_cache_order.clear();
        self.runout_column_revisions.clear();
    }

    fn runout_column_revision(&self, cell: Cell) -> u64 {
        self.runout_column_revisions.get(&(cell.0[0], cell.0[2])).copied().unwrap_or(0)
    }

    fn bump_runout_columns(&mut self, Cell([x, _, z]): Cell) {
        if !self.runout_cache_active {
            return;
        }
        if self.runout_column_revisions.len().saturating_add(25) > RUNOUT_COLUMN_CAPACITY {
            self.runout_cache.clear();
            self.runout_cache_order.clear();
            self.runout_column_revisions.clear();
        }
        for dx in -2..=2 {
            for dz in -2..=2 {
                let (Some(cx), Some(cz)) = (x.checked_add(dx), z.checked_add(dz)) else { continue };
                let key = (cx, cz);
                let previous = self.runout_column_revisions.get(&key).copied().unwrap_or(0);
                let revision = previous.wrapping_add(1);
                self.runout_column_revisions.insert(key, revision);
            }
        }
    }

    fn cached_runout(&mut self, key: RunoutCacheKey) -> Option<CachedRunout> {
        if !self.runout_cache_active {
            return None;
        }
        let current_revision = self.runout_column_revision(key.cursor);
        if self.runout_cache.get(&key).is_some_and(|entry| entry.column_revision != current_revision) {
            return None;
        }
        self.runout_cache.get(&key).map(|entry| CachedRunout {
            target: entry.target,
            route: entry.route.clone(),
            column_revision: entry.column_revision,
        })
    }

    fn cache_runout(&mut self, key: RunoutCacheKey, target: Option<Cell>, route: Vec<Cell>) {
        if !self.runout_cache_active || (target.is_some() && route.len() > 32) {
            return;
        }
        if !self.runout_cache.contains_key(&key) {
            self.runout_cache_order.push_back(key);
        }
        self.runout_cache.insert(key, CachedRunout {
            target,
            route,
            column_revision: self.runout_column_revision(key.cursor),
        });
        while self.runout_cache_order.len() > RUNOUT_CACHE_CAPACITY {
            let oldest = self.runout_cache_order.pop_front().expect("overfull runout cache has an oldest key");
            self.runout_cache.remove(&oldest);
        }
    }

    pub(crate) fn has_active_in_box(&self, min: Cell, max: Cell) -> bool {
        if self.active_len() == 0 {
            return false;
        }
        if self.slide.as_ref().is_some_and(|slide| slide.intersects(min, max)) {
            return true;
        }
        if self.column_work.as_ref().is_some_and(|work| work.intersects_box(min, max)) {
            return true;
        }
        let min_block = min.block().0;
        let max_block = max.block().0;
        self.active_blocks
            .range(
                Cell([min_block[0], i32::MIN, i32::MIN])
                    ..=Cell([max_block[0], i32::MAX, i32::MAX]),
            )
            .any(|(&block, &count)| {
                count > 0
                    && (1..3).all(|axis| (min_block[axis]..=max_block[axis]).contains(&block.0[axis]))
            })
    }

    pub(crate) fn active_len(&self) -> usize {
        self.active.len() + usize::from(self.slide.is_some()) + usize::from(self.column_work.is_some())
    }

    pub(crate) fn has_pending_slide(&self) -> bool {
        self.slide.is_some()
    }

    pub(crate) fn pending_slide_intersects(&self, min: Cell, max: Cell) -> bool {
        self.slide.as_ref().is_some_and(|slide| slide.intersects(min, max))
    }

    pub(crate) fn restart_pending_slide(&mut self) {
        if let Some(slide) = self.slide.take() {
            self.enqueue(slide.origin());
        }
    }

    pub(crate) fn has_pending_removals(&self) -> bool {
        !self.removed_terrain.is_empty()
    }

    pub(crate) fn material(&self, cell: Cell) -> Option<u8> {
        self.cells.get(&cell).copied()
    }

    pub(crate) fn block_materials(&self, key: Cell) -> impl Iterator<Item = (Cell, u8)> + '_ {
        self.block_index.get(&key).into_iter().flat_map(move |block| {
            block.bits.iter().enumerate().filter(|&(_, &bits)| bits != 0).flat_map(move |(byte, &bits)| {
                (0..8).filter_map(move |bit| {
                    if bits & (1 << bit) == 0 {
                        return None;
                    }
                    let cell = Cell::from_index(byte * 8 + bit, key.origin());
                    Some((cell, self.cells[&cell]))
                })
            })
        })
    }

    pub(crate) fn block_bits(&self, key: Cell) -> [u8; 512] {
        self.block_index.get(&key).map_or([0; 512], |block| block.bits)
    }

    pub(crate) fn block_material_digest(&self, key: Cell) -> u64 {
        self.block_index.get(&key).map_or(0, |block| block.material_digest)
    }

    pub(crate) fn material_counts(&self) -> &[usize; crate::material::COUNT] {
        &self.material_counts
    }

    pub(crate) fn hash_into(&self, hash: &mut Checksum) {
        hash.value(&(
            self.len(),
            self.cells_digest,
            self.active.len(),
            self.active_digest,
            self.next_ticket,
            self.search_changes_end,
            self.search_changes_base_revision,
            self.search_changes.len(),
            self.cell_change_revisions.len(),
            self.search_changes_digest,
            self.fixed_added_base_revision,
            self.fixed_added_revision,
            self.fixed_added_batches.len(),
            &self.slide,
            &self.column_work,
            self.opened_block,
        ));
        for (revision, cells) in &self.fixed_added_batches {
            hash.value(&(revision, cells));
        }
        hash.value(&self.removed_terrain.len());
        for batch in &self.removed_terrain {
            hash.value(&batch.len());
            for block in batch {
                hash.value(&block);
            }
        }
        hash.value(&self.landing_revision);
        hash.value(&self.landing_block_revisions.len());
        for (block, revision) in &self.landing_block_revisions {
            hash.value(&(block, revision));
        }
        hash.value(&self.landing_revision_changes);
    }

    pub(crate) fn insert(&mut self, cell: Cell, material_id: u8) {
        columns::interrupt_work(self, cell);
        self.insert_raw(cell, material_id);
        self.record_search_change(cell);
        columns::wake_insert(self, cell);
    }

    pub(crate) fn insert_settled(&mut self, cell: Cell, material_id: u8) {
        columns::interrupt_work(self, cell);
        self.insert_raw(cell, material_id);
        self.record_search_change(cell);
    }

    pub(super) fn insert_raw(&mut self, cell: Cell, material_id: u8) {
        use std::collections::hash_map::Entry;
        let Entry::Vacant(slot) = self.cells.entry(cell) else {
            panic!("loose cell already occupied: {cell:?}");
        };
        slot.insert(material_id);
        let [x, y, z] = cell.local().0;
        let slot = (x + (y + z * 16) * 16) as usize;
        let block = self.block_index.entry(cell.block()).or_default();
        block.bits[slot / 8] |= 1 << (slot % 8);
        block.len += 1;
        block.material_digest ^= crate::structure::material_slot_digest(slot, material_id);
        self.material_counts[usize::from(material_id)] += 1;
        self.cells_digest ^= fingerprint(cell, u64::from(material_id));
        self.interrupt_slide(cell);
    }

    pub(crate) fn remove(&mut self, cell: Cell) -> Option<u8> {
        let material_id = self.remove_raw(cell)?;
        self.opened(cell);
        columns::wake_removed_below(self, cell);
        Some(material_id)
    }

    pub(super) fn remove_raw(&mut self, cell: Cell) -> Option<u8> {
        let material_id = self.cells.remove(&cell)?;
        let [x, y, z] = cell.local().0;
        let slot = (x + (y + z * 16) * 16) as usize;
        let key = cell.block();
        let block = self.block_index.get_mut(&key).expect("occupied loose block");
        block.bits[slot / 8] &= !(1 << (slot % 8));
        block.len -= 1;
        block.material_digest ^= crate::structure::material_slot_digest(slot, material_id);
        if block.len == 0 {
            self.block_index.remove(&key);
        }
        self.material_counts[usize::from(material_id)] -= 1;
        self.cells_digest ^= fingerprint(cell, u64::from(material_id));
        self.record_search_change(cell);
        Some(material_id)
    }

    pub(crate) fn terrain_changed(&mut self, cell: Cell) {
        self.record_search_change(cell);
        self.opened(cell);
    }

    pub(crate) fn queue_fixed_added(&mut self, cells: crate::structure::BlockCellSet) {
        if cells.block_count() == 0 {
            return;
        }
        self.runout_cache.clear();
        self.runout_cache_order.clear();
        self.fixed_added_revision += 1;
        self.fixed_added_batches.push_back((self.fixed_added_revision, cells));
    }

    pub(crate) fn has_pending_fixed_changes(&self) -> bool {
        !self.fixed_added_batches.is_empty()
    }

    pub(crate) fn prune_fixed_added_before(&mut self, revision: u64) {
        let revision = self.slide.as_ref().map_or(revision, |slide| revision.min(slide.fixed_revision()));
        while self.fixed_added_batches.front().is_some_and(|(batch, _)| *batch <= revision) {
            let (batch, _) = self.fixed_added_batches.pop_front().unwrap();
            self.fixed_added_base_revision = batch;
        }
    }

    pub(crate) fn fixed_added_revision(&self) -> u64 {
        self.fixed_added_revision
    }

    pub(crate) fn fixed_search_revision(&self, search: &DepositSearch) -> Option<u64> {
        search.fixed_initialized.then_some(search.fixed_revision)
    }

    pub(crate) fn current_search_revision(&self) -> u64 {
        self.search_changes_end
    }

    pub(crate) fn cell_revision(&self, cell: Cell) -> u64 {
        self.cell_change_revisions.get(&cell).copied().unwrap_or(0)
    }

    pub(crate) fn has_prunable_search_changes(&self, oldest: u64) -> bool {
        let oldest = self.slide.as_ref().and_then(|slide| slide.observed_changes_end())
            .map_or(oldest, |revision| oldest.min(revision));
        self.search_changes.front().is_some_and(|(revision, _)| *revision <= oldest)
    }

    pub(crate) fn prune_search_changes_before(&mut self, oldest: u64, budget: &mut usize) {
        let oldest = self.slide.as_ref().and_then(|slide| slide.observed_changes_end())
            .map_or(oldest, |revision| oldest.min(revision));
        while *budget > 0 && self.search_changes.front().is_some_and(|(revision, _)| *revision <= oldest) {
            let (revision, cell) = self.search_changes.pop_front().unwrap();
            *budget -= 1;
            if self.cell_change_revisions.get(&cell) == Some(&revision) {
                self.cell_change_revisions.remove(&cell);
                self.search_changes_digest ^= fingerprint(cell, revision);
            }
            self.search_changes_base_revision = revision;
        }
    }

    pub(crate) fn terrain_removed_blocks(&mut self, blocks: BTreeMap<Cell, Vec<Cell>>) {
        if !self.cells.is_empty() && !blocks.is_empty() {
            self.removed_terrain.push_back(blocks);
        }
    }

    pub(crate) fn advance_terrain_removals(&mut self, left: &mut usize) {
        while *left > 0 {
            let Some(key) = self.removed_terrain.front().and_then(|batch| batch.first_key_value().map(|(key, _)| *key)) else {
                break;
            };
            if self.opened_block != Some(key) {
                *left -= 1;
                let [x, y, z] = key.0;
                // Openings can wake loose cells up to two columns away and three layers above.
                let near_loose = (x - 1..=x + 1).any(|x| (z - 1..=z + 1).any(|z| {
                    self.block_index.contains_key(&Cell([x, y, z]))
                        || self.block_index.contains_key(&Cell([x, y + 1, z]))
                }));
                if !near_loose {
                    let empty = {
                        let batch = self.removed_terrain.front_mut().unwrap();
                        batch.remove(&key);
                        batch.is_empty()
                    };
                    if empty {
                        self.removed_terrain.pop_front();
                    }
                    continue;
                }
                self.opened_block = Some(key);
                if *left == 0 {
                    break;
                }
            }
            let (cell, batch_empty) = {
                let batch = self.removed_terrain.front_mut().unwrap();
                let cells = batch.get_mut(&key).expect("active terrain removal block");
                let cell = cells.pop().expect("nonempty terrain removal block");
                if cells.is_empty() {
                    batch.remove(&key);
                    self.opened_block = None;
                }
                (cell, batch.is_empty())
            };
            if batch_empty {
                self.removed_terrain.pop_front();
            }
            *left -= 1;
            self.record_search_change(cell);
            self.opened(cell);
        }
    }

    fn record_search_change(&mut self, cell: Cell) {
        self.bump_runout_columns(cell);
        self.search_changes_end += 1;
        let revision = self.search_changes_end;
        if let Some(previous) = self.cell_change_revisions.insert(cell, revision) {
            self.search_changes_digest ^= fingerprint(cell, previous);
        }
        self.search_changes_digest ^= fingerprint(cell, revision);
        self.search_changes.push_back((revision, cell));
    }

    fn occupied(&self, cell: Cell, solid: &impl Fn(Cell) -> bool) -> bool {
        self.cells.contains_key(&cell) || solid(cell)
    }

    fn floor_supported(
        &self,
        x: i32,
        z: i32,
        floor_y: i32,
        solid: &impl Fn(Cell) -> bool,
        body_occupied: &impl Fn(Cell) -> bool,
    ) -> bool {
        if !self.finite_floor_support {
            return true;
        }
        let Some(support_y) = floor_y.checked_sub(1) else { return false };
        let support = Cell([x, support_y, z]);
        self.occupied(support, solid) || body_occupied(support)
    }

    fn enqueue(&mut self, cell: Cell) {
        if self.cells.contains_key(&cell) && self.queued.insert(cell) {
            self.active.push_back((self.next_ticket, cell));
            *self.active_blocks.entry(cell.block()).or_default() += 1;
            self.active_digest ^= fingerprint(cell, self.next_ticket);
            self.next_ticket += 1;
        }
    }

    fn interrupt_slide(&mut self, cell: Cell) {
        if self.slide.as_ref().is_some_and(|slide| slide.interrupted_by(cell)) {
            self.restart_pending_slide();
        }
    }

    fn opened(&mut self, cell: Cell) {
        self.interrupt_slide(cell);
        columns::wake_support_change(self, cell);
    }

    fn try_place_supported(
        &mut self,
        runout: &mut Runout,
        floor_y: i32,
        solid: &impl Fn(Cell) -> bool,
        body_occupied: &impl Fn(Cell) -> bool,
        slope_squared_ppm: &impl Fn(u8) -> u32,
        budget: &mut usize,
    ) -> RunoutResult {
        if *budget == 0 {
            return RunoutResult::Pending;
        }

        if !self.review_runout_route(runout, budget) {
            return RunoutResult::Pending;
        }

        if !runout.validated {
            if *budget == 0 {
                return RunoutResult::Pending;
            }
            *budget -= 1;
            let origin = runout.origin();
            runout.observe(origin);
            if origin.0[1] < floor_y || self.occupied(origin, solid) || body_occupied(origin) {
                return RunoutResult::Unsupported;
            }
            if origin.0[1] == floor_y {
                if !self.floor_supported(origin.0[0], origin.0[2], floor_y, solid, body_occupied) {
                    return RunoutResult::Unsupported;
                }
            } else if origin.0[1] > floor_y {
                let below = origin.offset(1, -1);
                runout.observe(below);
                if !self.occupied(below, solid) && !body_occupied(below) {
                    return RunoutResult::Unsupported;
                }
            }
            runout.validated = true;
            runout.set_observed_changes_end(self.search_changes_end);
        }

        let result = self.advance_runout(runout, floor_y, solid, body_occupied, slope_squared_ppm, budget);
        if let RunoutResult::Placed { cell, .. } = result {
            if self.write_reserved(cell) {
                return RunoutResult::Pending;
            }
            if !self.can_place_at(cell, floor_y, solid, body_occupied) {
                runout.reset_route(self.current_search_revision());
                return RunoutResult::Pending;
            }
        }
        result
    }

    fn can_place_at(
        &self,
        cell: Cell,
        floor_y: i32,
        solid: &impl Fn(Cell) -> bool,
        body_occupied: &impl Fn(Cell) -> bool,
    ) -> bool {
        if cell.0[1] < floor_y || self.occupied(cell, solid) || body_occupied(cell) {
            return false;
        }
        if cell.0[1] == floor_y {
            return self.floor_supported(cell.0[0], cell.0[2], floor_y, solid, body_occupied);
        }
        let below = cell.offset(1, -1);
        self.occupied(below, solid) || body_occupied(below)
    }

    fn review_runout_route(&self, runout: &mut Runout, budget: &mut usize) -> bool {
        let current = self.search_changes_end;
        let mut observed = runout.observed_changes_end().unwrap_or(current);
        if observed < self.search_changes_base_revision {
            runout.reset_route(current);
            observed = current;
        }
        loop {
            if runout.route_change_check.is_none() {
                if observed >= current {
                    runout.set_observed_changes_end(current);
                    return true;
                }
                runout.route_change_check = Some(FixedCheck { revision: current, phase: 0, after: None });
            }
            let mut check = runout.route_change_check.take().expect("route check was initialized");
            let Some(cell) = next_cell_after(runout.route_cells(), check.after) else {
                observed = check.revision;
                runout.set_observed_changes_end(observed);
                if observed >= current {
                    return true;
                }
                continue;
            };
            if *budget == 0 {
                runout.route_change_check = Some(check);
                return false;
            }
            *budget -= 1;
            check.after = Some(cell);
            if self.cell_revision(cell) > observed {
                runout.reset_route(current);
                return true;
            }
            runout.route_change_check = Some(check);
        }
    }

    fn review_slide_fixed(&self, slide: &mut Runout, budget: &mut usize) -> bool {
        if slide.fixed_revision < self.fixed_added_base_revision {
            slide.reset_route(self.current_search_revision());
            slide.fixed_revision = self.fixed_added_revision;
            return true;
        }
        loop {
            if slide.fixed_check.is_none() {
                let revision = slide.fixed_revision.saturating_add(1);
                if revision > self.fixed_added_revision {
                    return true;
                }
                slide.fixed_check = Some(FixedCheck { revision, phase: 0, after: None });
            }
            let mut check = slide.fixed_check.take().expect("slide fixed check was initialized");
            let index = check.revision.saturating_sub(self.fixed_added_base_revision + 1) as usize;
            let Some((revision, cells)) = self.fixed_added_batches.get(index) else {
                slide.reset_route(self.current_search_revision());
                slide.fixed_revision = self.fixed_added_revision;
                return true;
            };
            if *revision != check.revision {
                slide.reset_route(self.current_search_revision());
                slide.fixed_revision = self.fixed_added_revision;
                return true;
            }
            let Some(cell) = next_cell_after(slide.route_cells(), check.after) else {
                slide.fixed_revision = check.revision;
                slide.fixed_check = None;
                continue;
            };
            if *budget == 0 {
                slide.fixed_check = Some(check);
                return false;
            }
            *budget -= 1;
            check.after = Some(cell);
            if cells.contains(cell) {
                slide.reset_route(self.current_search_revision());
                slide.fixed_revision = check.revision;
                continue;
            }
            slide.fixed_check = Some(check);
        }
    }

    fn advance_runout(
        &mut self,
        runout: &mut Runout,
        floor_y: i32,
        solid: &impl Fn(Cell) -> bool,
        body_occupied: &impl Fn(Cell) -> bool,
        slope_squared_ppm: &impl Fn(u8) -> u32,
        budget: &mut usize,
    ) -> RunoutResult {
        if runout.complete {
            return RunoutResult::Placed { cell: runout.cursor, hops: runout.hops };
        }
        if runout.cursor.0[1] < floor_y {
            if self.finite_floor_support {
                return RunoutResult::Unsupported;
            }
            runout.complete = true;
            return RunoutResult::Placed { cell: runout.cursor, hops: runout.hops };
        }
        if runout.cursor.0[1] == floor_y {
            if !self.floor_supported(
                runout.cursor.0[0], runout.cursor.0[2], floor_y, solid, body_occupied,
            ) {
                return RunoutResult::Unsupported;
            }
            runout.complete = true;
            return RunoutResult::Placed { cell: runout.cursor, hops: runout.hops };
        }
        let slope = slope_squared_ppm(runout.material_id);
        let mut probes = 0;
        while *budget > 0 || probes > 0 {
            if !runout.cache_checked && runout.run == 1 && runout.direction == 0
                && runout.probe.is_none() && runout.best.is_none()
            {
                runout.cache_checked = true;
                let key = RunoutCacheKey {
                    cursor: runout.cursor,
                    material_id: runout.material_id,
                    slope_squared_ppm: slope,
                };
                if let Some(cached) = self.cached_runout(key) {
                    if probes == 0 {
                        *budget -= 1;
                        probes = SLIDE_PROBES_PER_UNIT;
                    }
                    probes -= 1;
                    if let Some(target) = cached.target {
                        for cell in cached.route {
                            runout.add_route_cell(cell);
                        }
                        runout.cursor = target;
                        runout.steps.push(target);
                        runout.hops += 1;
                        runout.run = 1;
                        runout.direction = 0;
                        runout.probe = None;
                        runout.best = None;
                        runout.best_route.clear();
                        runout.cache_checked = false;
                        continue;
                    }
                    runout.complete = true;
                    return RunoutResult::Placed { cell: runout.cursor, hops: runout.hops };
                }
            }
            if runout.direction == DIRECTIONS.len() {
                runout.run += 1;
                if runout.best.is_some() || runout.run > 2 {
                    if let Some((_, target)) = runout.best.take() {
                        let source = runout.cursor;
                        let route = std::mem::take(&mut runout.best_route);
                        if route.len() <= 32 {
                            self.cache_runout(
                                RunoutCacheKey { cursor: source, material_id: runout.material_id, slope_squared_ppm: slope },
                                Some(target),
                                route.clone(),
                            );
                        }
                        runout.cursor = target;
                        for cell in route {
                            runout.add_route_cell(cell);
                        }
                        runout.steps.push(target);
                        runout.hops += 1;
                        runout.run = 1;
                        runout.direction = 0;
                        runout.probe = None;
                        runout.cache_checked = false;
                        continue;
                    }
                    self.cache_runout(
                        RunoutCacheKey { cursor: runout.cursor, material_id: runout.material_id, slope_squared_ppm: slope },
                        None,
                        Vec::new(),
                    );
                    runout.complete = true;
                    return RunoutResult::Placed { cell: runout.cursor, hops: runout.hops };
                }
                runout.direction = 0;
            }
            if probes == 0 {
                *budget -= 1;
                probes = SLIDE_PROBES_PER_UNIT;
            }
            probes -= 1;
            let cursor = runout.cursor;
            let order = fingerprint(cursor, 0);
            let offset = order as usize & 7;
            let stride = if order & 8 == 0 { 1 } else { 7 };
            let [dx, dz] = DIRECTIONS[(offset + stride * runout.direction) & 7];
            let Cell([x, y, z]) = cursor;
            let (Some(nx), Some(nz)) = (x.checked_add(dx * runout.run), z.checked_add(dz * runout.run)) else {
                runout.direction += 1;
                continue;
            };
            let neighbor = Cell([nx, y, nz]);
            let mut probe = runout.probe.unwrap_or(neighbor);
            runout.observe(probe);
            if probe == neighbor && (self.occupied(probe, solid)
                || (runout.run == 2 && !self.intermediate_open_for_runout(
                    runout, cursor, dx, dz, solid, body_occupied,
                )))
                || body_occupied(probe)
            {
                runout.probe = None;
                runout.direction += 1;
                continue;
            }
            if probe.0[1] > floor_y {
                let below = probe.offset(1, -1);
                runout.observe(below);
                if !self.occupied(below, solid) && !body_occupied(below) {
                    probe = below;
                    runout.probe = Some(probe);
                    continue;
                }
            }
            if probe.0[1] <= floor_y
                && !self.floor_supported(probe.0[0], probe.0[2], floor_y, solid, body_occupied)
            {
                runout.probe = None;
                runout.direction += 1;
                continue;
            }
            if probe.0[1] < y {
                let rise = (i64::from(y) - i64::from(probe.0[1]) + 1) as u64;
                let distance_sq = (dx * dx + dz * dz) as u64;
                let rank = u128::from(rise).pow(2) * u128::from(2 / distance_sq);
                let improves = runout.best.is_none_or(|(best, _)| rank > best);
                if improves && exceeds_rounded_slope(
                    cursor, probe, rise, runout.run as u64, distance_sq, slope,
                ) {
                    runout.best = Some((rank, probe));
                    runout.best_route = selected_hop_cells(cursor, dx, dz, runout.run, probe);
                }
            }
            runout.probe = None;
            runout.direction += 1;
        }
        RunoutResult::Pending
    }

    fn intermediate_open_for_runout(
        &self,
        runout: &mut Runout,
        Cell([x, y, z]): Cell,
        dx: i32,
        dz: i32,
        solid: &impl Fn(Cell) -> bool,
        body_occupied: &impl Fn(Cell) -> bool,
    ) -> bool {
        runout.observe(Cell([x + dx, y, z + dz]));
        if dx != 0 && dz != 0 {
            for cell in [
                Cell([x + dx, y, z]),
                Cell([x, y, z + dz]),
                Cell([x + dx * 2, y, z + dz]),
                Cell([x + dx, y, z + dz * 2]),
            ] {
                runout.observe(cell);
            }
        }
        self.intermediate_open(Cell([x, y, z]), dx, dz, solid, body_occupied)
    }

    fn advance_landing_scan(
        &self,
        search: &mut DepositSearch,
        start: Cell,
        floor_y: i32,
        solid: &impl Fn(Cell) -> bool,
        body_occupied: &impl Fn(Cell) -> bool,
        budget: &mut usize,
    ) -> LandingScan {
        if search.landing_cursor.is_none() {
            search.landing_cursor = Some(start);
        }
        while *budget > 0 {
            let cell = search.landing_cursor.expect("active landing scan has a cursor");
            *budget -= 1;
            if search.landing_path.insert(cell) {
                search.landing_path_digest ^= fingerprint(cell, 0x6c61_6e64);
            }
            if solid(cell) {
                search.landing_cursor = None;
                return LandingScan::Unsupported;
            }
            if self.material(cell).is_some() || body_occupied(cell) {
                let Some(next_y) = cell.0[1].checked_add(1) else {
                    search.landing_cursor = None;
                    return LandingScan::Unsupported;
                };
                search.landing_cursor = Some(Cell([cell.0[0], next_y, cell.0[2]]));
                continue;
            }
            if cell.0[1] <= floor_y {
                let supported = cell.0[1] == floor_y
                    && self.floor_supported(cell.0[0], cell.0[2], floor_y, solid, body_occupied);
                search.landing_cursor = None;
                return if supported { LandingScan::Found(cell) } else { LandingScan::Unsupported };
            }
            let below = Cell([cell.0[0], cell.0[1] - 1, cell.0[2]]);
            if self.material(below).is_some() || solid(below) || body_occupied(below) {
                search.landing_cursor = None;
                return LandingScan::Found(cell);
            }
            search.landing_cursor = Some(below);
        }
        LandingScan::Pending
    }

    fn advance_emergency_deposit(
        &mut self,
        search: &mut DepositSearch,
        start: Cell,
        material_id: u8,
        floor_y: i32,
        solid: &impl Fn(Cell) -> bool,
        body_occupied: &impl Fn(Cell) -> bool,
        budget: &mut usize,
    ) -> Option<DepositPlacement> {
        if let Some(cell) = search.emergency_target {
            if *budget == 0 {
                return None;
            }
            *budget -= 1;
            if self.write_reserved(cell) {
                return None;
            }
            if self.occupied(cell, solid) || body_occupied(cell) {
                search.emergency_target = None;
                search.discard();
                search.reset_emergency_scan();
                search.begin_work();
            } else {
                self.insert(cell, material_id);
                search.emergency_target = None;
                search.search_started = false;
                search.search_units = 0;
                return Some(DepositPlacement { cell, fallback: true, hops: 0 });
            }
        }
        while *budget > 0 {
            let Some(cell) = search.next_emergency_cell(start, floor_y) else { return None };
            *budget -= 1;
            if self.occupied(cell, solid) || body_occupied(cell) {
                continue;
            }
            search.emergency_target = Some(cell);
            if self.write_reserved(cell) {
                return None;
            }
            self.insert(cell, material_id);
            search.emergency_target = None;
            search.search_started = false;
            search.search_units = 0;
            return Some(DepositPlacement { cell, fallback: true, hops: 0 });
        }
        None
    }

    pub(crate) fn deposit(
        &mut self,
        search: &mut DepositSearch,
        material_id: u8,
        floor_y: i32,
        solid: impl Fn(Cell) -> bool,
        body_occupied: impl Fn(Cell) -> bool,
        wait_steps: u64,
        slope_squared_ppm: u32,
        budget: &mut usize,
    ) -> Option<DepositPlacement> {
        if *budget == 0 {
            return None;
        }
        let Cell([x, y, z]) = search.origin;
        let start = Cell([x, y.max(floor_y), z]);
        let before = *budget;
        let outcome = (|| {
            search.begin_work();

            if !search.fixed_initialized {
                search.fixed_revision = self.fixed_added_revision;
                search.fixed_initialized = true;
            }
            if search.emergency_target.is_none_or(|cell| !self.write_reserved(cell))
                && !Self::review_fixed_added(search, self, start, budget)
            {
                return None;
            }

            if search.emergency {
                return self.advance_emergency_deposit(
                    search, start, material_id, floor_y, &solid, &body_occupied, budget,
                );
            }

            if !Self::review_deposit_search(search, self, start, budget) {
                return None;
            }
            if search.observed_changes_end.is_none() {
                search.observed_changes_end = Some(self.search_changes_end);
            }

            if search.bfs_candidate.is_none() && !search.runout_done && search.runout.is_none() {
                match self.advance_landing_scan(search, start, floor_y, &solid, &body_occupied, budget) {
                    LandingScan::Pending => return None,
                    LandingScan::Unsupported => search.runout_done = true,
                    LandingScan::Found(cell) => {
                        search.support_target = (cell.0[1] > floor_y).then(|| cell.offset(1, -1));
                        search.runout = Some(Runout::new(cell, material_id));
                    }
                }
            }

            if wait_steps >= 120
                && !search.emergency
                && search.runout_done
                && search.runout.is_none()
                && search.bfs_candidate.is_none()
            {
                search.discard();
                search.emergency = true;
                search.landing_cursor = None;
                search.landing_path.clear();
                search.landing_path_digest = 0;
                search.emergency_target = None;
                search.clear_frontier();
                search.reset_emergency_scan();
                search.fixed_revision = self.fixed_added_revision;
                search.fixed_initialized = true;
                search.fixed_check = None;
                search.begin_work();
                return self.advance_emergency_deposit(
                    search, start, material_id, floor_y, &solid, &body_occupied, budget,
                );
            }

            if search.runout.is_some() {
                if !Self::review_runout(search, self, budget) {
                    return None;
                }
                if *budget == 0 {
                    return None;
                }
                let runout = search.runout.as_mut().expect("runout candidate was prepared");
                let result = self.try_place_supported(
                    runout, floor_y, &solid, &body_occupied, &|_| slope_squared_ppm, budget,
                );
                match result {
                    RunoutResult::Pending => return None,
                    RunoutResult::Unsupported => {
                        search.runout = None;
                        if search.bfs_candidate.is_some() {
                            search.discard();
                            search.reset_frontier(start, self.search_changes_end);
                            search.begin_work();
                            search.bfs_candidate = None;
                        } else {
                            search.runout_done = true;
                        }
                    }
                    RunoutResult::Placed { cell, hops } => {
                        self.insert_settled(cell, material_id);
                        search.runout = None;
                        search.runout_done = false;
                        search.landing_cursor = None;
                        search.landing_path.clear();
                        search.landing_path_digest = 0;
                        search.support_target = None;
                        search.bfs_candidate = None;
                        search.search_started = false;
                        search.search_units = 0;
                        return Some(DepositPlacement { cell, fallback: false, hops });
                    }
                }
            }

            if *budget == 0 {
                return None;
            }
            if search.frontier.is_empty() && search.seen.is_empty() {
                search.visit(start, 0);
            }
            let result = search.find(
                floor_y,
                |cell| solid(cell),
                |cell| {
                    if self.material(cell).is_some() || body_occupied(cell) || solid(cell) {
                        return true;
                    }
                    if cell.0[1] < floor_y {
                        return false;
                    }
                    if cell.0[1] == floor_y {
                        return !self.floor_supported(cell.0[0], cell.0[2], floor_y, &solid, &body_occupied);
                    }
                    let below = cell.offset(1, -1);
                    !self.occupied(below, &solid) && !body_occupied(below)
                },
                budget,
            );
            if let DepositResult::Found(cell) = result {
                search.bfs_candidate = Some(cell);
                search.runout = Some(Runout::new(cell, material_id));
                search.runout_done = true;
                if cell.0[1] > floor_y {
                    let support = cell.offset(1, -1);
                    search.support_target = Some(support);
                }
                if *budget == 0 {
                    return None;
                }
                let runout = search.runout.as_mut().expect("BFS destination has a runout");
                match self.try_place_supported(
                    runout, floor_y, &solid, &body_occupied, &|_| slope_squared_ppm, budget,
                ) {
                    RunoutResult::Pending => None,
                    RunoutResult::Unsupported => {
                        search.runout = None;
                        search.bfs_candidate = None;
                        search.discard();
                        search.reset_frontier(start, self.search_changes_end);
                        search.runout_done = true;
                        search.begin_work();
                        None
                    }
                    RunoutResult::Placed { cell, hops } => {
                        self.insert_settled(cell, material_id);
                        search.runout = None;
                        search.bfs_candidate = None;
                        search.runout_done = false;
                        search.landing_cursor = None;
                        search.landing_path.clear();
                        search.landing_path_digest = 0;
                        search.support_target = None;
                        search.search_started = false;
                        search.search_units = 0;
                        Some(DepositPlacement { cell, fallback: false, hops })
                    }
                }
            } else {
                None
            }
        })();
        if outcome.is_some() {
            search.search_started = false;
            search.search_units = 0;
        } else {
            search.search_units += (before - *budget) as u64;
        }
        outcome
    }

    fn review_runout(search: &mut DepositSearch, ground: &Self, budget: &mut usize) -> bool {
        let Some(mut runout) = search.runout.take() else { return true };
        let current = ground.search_changes_end;
        let observed = runout.observed_changes_end().unwrap_or(current);
        if runout.observed_changes_end().is_none() {
            runout.set_observed_changes_end(current);
        }
        if observed >= current {
            search.runout_change_check = None;
            search.runout = Some(runout);
            return true;
        }
        if observed < ground.search_changes_base_revision {
            search.discard();
            runout.reset_route(current);
            search.begin_work();
            search.runout_change_check = None;
            search.runout = Some(runout);
            return true;
        }
        loop {
            let mut check = search.runout_change_check.take().unwrap_or(FixedCheck {
                revision: current, phase: 0, after: None,
            });
            let Some(cell) = next_cell_after(runout.route_cells(), check.after) else {
                runout.set_observed_changes_end(check.revision);
                if check.revision >= ground.search_changes_end { break; }
                continue;
            };
            if *budget == 0 {
                search.runout_change_check = Some(check);
                search.runout = Some(runout);
                return false;
            }
            *budget -= 1;
            check.after = Some(cell);
            if ground.cell_revision(cell) > observed {
                search.discard();
                runout.reset_route(current);
                search.begin_work();
                search.runout_change_check = None;
                search.runout = Some(runout);
                return true;
            }
            search.runout_change_check = Some(check);
        }
        search.runout_change_check = None;
        search.runout = Some(runout);
        true
    }

    fn review_deposit_search(
        search: &mut DepositSearch,
        ground: &Self,
        start: Cell,
        budget: &mut usize,
    ) -> bool {
        let current = ground.search_changes_end;
        let observed = search.observed_changes_end.unwrap_or(current);
        if search.observed_changes_end.is_none() {
            search.observed_changes_end = Some(current);
        }
        if observed < ground.search_changes_base_revision {
            search.discard();
            search.reset_frontier(start, current);
            search.runout = None;
            search.bfs_candidate = None;
            search.runout_done = false;
            search.landing_cursor = None;
            search.landing_path.clear();
            search.landing_path_digest = 0;
            search.change_check = None;
            search.begin_work();
            return true;
        }
        loop {
            if search.change_check.is_none() {
                if observed >= current {
                    search.observed_changes_end = Some(current);
                    return true;
                }
                search.change_check = Some(FixedCheck { revision: current, phase: 0, after: None });
            }
            let mut check = search.change_check.take().unwrap();
            let next = match check.phase {
                0 => next_cell_after(&search.landing_path, check.after),
                1 => next_cell_after(&search.path, check.after),
                2 => search.support_target.filter(|cell| check.after.is_none_or(|after| *cell > after)),
                _ => None,
            };
            if let Some(cell) = next {
                if *budget == 0 {
                    search.change_check = Some(check);
                    return false;
                }
                *budget -= 1;
                check.after = Some(cell);
                if ground.cell_revision(cell) > observed {
                    let landing_changed = check.phase == 0 || check.phase == 2;
                    search.discard();
                    search.reset_frontier(start, current);
                    if landing_changed {
                        search.runout = None;
                        search.landing_cursor = None;
                        search.landing_path.clear();
                        search.landing_path_digest = 0;
                        search.bfs_candidate = None;
                        search.runout_done = false;
                    } else if search.bfs_candidate.is_some() {
                        search.runout = None;
                        search.bfs_candidate = None;
                        search.runout_done = true;
                    }
                    search.change_check = None;
                    search.begin_work();
                    return true;
                }
                search.change_check = Some(check);
                continue;
            }
            if check.phase < 2 {
                check.phase += 1;
                check.after = None;
                search.change_check = Some(check);
                continue;
            }
            search.observed_changes_end = Some(check.revision);
            search.change_check = None;
            if check.revision >= ground.search_changes_end {
                return true;
            }
        }
    }

    fn review_fixed_added(
        search: &mut DepositSearch,
        ground: &Self,
        start: Cell,
        budget: &mut usize,
    ) -> bool {
        if !search.fixed_initialized {
            search.fixed_revision = ground.fixed_added_revision;
            search.fixed_initialized = true;
            return true;
        }
        if search.fixed_revision < ground.fixed_added_base_revision {
            let emergency = search.emergency;
            search.discard();
            if emergency {
                search.clear_frontier();
            } else {
                search.reset_frontier(start, ground.search_changes_end);
            }
            search.runout = None;
            search.runout_done = false;
            search.bfs_candidate = None;
            search.landing_cursor = None;
            search.landing_path.clear();
            search.landing_path_digest = 0;
            search.emergency_target = None;
            search.reset_emergency_scan();
            search.fixed_revision = ground.fixed_added_revision;
            search.fixed_check = None;
            search.begin_work();
            return true;
        }

        loop {
            if search.fixed_check.is_none() {
                let revision = search.fixed_revision.saturating_add(1);
                if revision > ground.fixed_added_revision {
                    return true;
                }
                let has_route = !search.landing_path.is_empty()
                    || !search.path.is_empty()
                    || search.runout.as_ref().is_some_and(|runout| !runout.route_cells().is_empty())
                    || search.emergency_target.is_some();
                if !has_route {
                    search.fixed_revision = ground.fixed_added_revision;
                    return true;
                }
                search.fixed_check = Some(FixedCheck { revision, phase: 0, after: None });
            }
            let mut check = search.fixed_check.take().expect("fixed route check was initialized");
            let batch_index = check.revision.saturating_sub(ground.fixed_added_base_revision + 1) as usize;
            let batch = ground.fixed_added_batches.get(batch_index)
                .filter(|(revision, _)| *revision == check.revision)
                .map(|(_, cells)| cells);
            let Some(batch) = batch else {
                let emergency = search.emergency;
                search.discard();
                if emergency {
                    search.clear_frontier();
                } else {
                    search.reset_frontier(start, ground.search_changes_end);
                }
                search.runout = None;
                search.runout_done = false;
                search.bfs_candidate = None;
                search.landing_cursor = None;
                search.landing_path.clear();
                search.landing_path_digest = 0;
                search.fixed_revision = ground.fixed_added_revision;
                search.fixed_check = None;
                search.begin_work();
                return true;
            };
            let next = match check.phase {
                0 => next_cell_after(&search.landing_path, check.after),
                1 => next_cell_after(&search.path, check.after),
                2 => search.runout.as_ref().and_then(|runout| next_cell_after(runout.route_cells(), check.after)),
                3 => search.emergency_target.filter(|cell| check.after.is_none_or(|after| *cell > after)),
                4 => search.support_target.filter(|cell| check.after.is_none_or(|after| *cell > after)),
                _ => None,
            };
            if let Some(cell) = next {
                if *budget == 0 {
                    search.fixed_check = Some(check);
                    return false;
                }
                *budget -= 1;
                check.after = Some(cell);
                if batch.contains(cell) {
                    let emergency = search.emergency;
                    search.discard();
                    if emergency {
                        search.clear_frontier();
                    } else {
                        search.reset_frontier(start, ground.search_changes_end);
                    }
                    search.runout = None;
                    search.runout_done = false;
                    search.bfs_candidate = None;
                    search.landing_cursor = None;
                    search.landing_path.clear();
                    search.landing_path_digest = 0;
                    search.emergency_target = None;
                    if emergency {
                        search.reset_emergency_scan();
                    }
                    search.fixed_revision = check.revision;
                    search.fixed_check = None;
                    search.begin_work();
                    return true;
                }
                search.fixed_check = Some(check);
                continue;
            }
            if check.phase < 4 {
                check.phase += 1;
                check.after = None;
                search.fixed_check = Some(check);
                continue;
            }
            search.fixed_revision = check.revision;
            search.fixed_check = None;
        }
    }

    pub(crate) fn advance(
        &mut self,
        floor_y: i32,
        solid: impl Fn(Cell) -> bool,
        body_occupied: impl Fn(Cell) -> bool,
        slope_squared_ppm: impl Fn(u8) -> u32,
        budget: &mut usize,
        mut emit: impl FnMut(GroundChange),
    ) {
        while *budget > 0 {
            if self.column_work.is_some() {
                if columns::advance_work(self, floor_y, &solid, &body_occupied, budget, &mut emit) {
                    continue;
                }
                return;
            }
            let mut slide = if let Some(slide) = self.slide.take() {
                slide
            } else {
                let Some((ticket, source)) = self.active.pop_front() else { return };
                let block = source.block();
                if let Some(count) = self.active_blocks.get_mut(&block) {
                    *count -= 1;
                    if *count == 0 {
                        self.active_blocks.remove(&block);
                    }
                }
                self.active_digest ^= fingerprint(source, ticket);
                self.queued.remove(&source);
                *budget -= 1;
                let Some(material_id) = self.material(source) else { continue };
                if !columns::is_top(self, source) {
                    continue;
                }
                if columns::start_if_unsupported(self, source, floor_y, &solid, &body_occupied) {
                    continue;
                }
                if source.0[1] <= floor_y {
                    continue;
                }
                Runout::existing(
                    source,
                    material_id,
                    self.current_search_revision(),
                    self.fixed_added_revision,
                )
            };
            if !columns::is_top(self, slide.origin()) {
                continue;
            }
            if !self.review_slide_fixed(&mut slide, budget) {
                self.slide = Some(slide);
                return;
            }
            if !self.review_runout_route(&mut slide, budget) {
                self.slide = Some(slide);
                return;
            }
            let result = self.advance_runout(
                &mut slide, floor_y, &solid, &body_occupied, &slope_squared_ppm, budget,
            );
            match result {
                RunoutResult::Pending => {
                    self.slide = Some(slide);
                    return;
                }
                RunoutResult::Unsupported => continue,
                RunoutResult::Placed { cell, .. } if cell == slide.origin() => continue,
                RunoutResult::Placed { cell, .. } => {
                    let from = slide.origin();
                    if self.write_reserved(from) || self.write_reserved(cell) {
                        self.slide = Some(slide);
                        return;
                    }
                    let material_id = slide.material_id();
                    if self.material(from) != Some(material_id)
                        || !self.can_place_at(cell, floor_y, &solid, &body_occupied)
                    {
                        slide.reset_route(self.current_search_revision());
                        self.slide = Some(slide);
                        return;
                    }
                    self.remove(from);
                    self.insert(cell, material_id);
                    emit(GroundChange::Moved { from, to: cell, material_id });
                }
            }
        }
    }

    fn intermediate_open(
        &self,
        Cell([x, y, z]): Cell,
        dx: i32,
        dz: i32,
        solid: &impl Fn(Cell) -> bool,
        body_occupied: &impl Fn(Cell) -> bool,
    ) -> bool {
        let open = |cell| !self.occupied(cell, solid) && !body_occupied(cell);
        open(Cell([x + dx, y, z + dz]))
            && (dx == 0 || dz == 0
                || [Cell([x + dx, y, z]), Cell([x, y, z + dz]),
                    Cell([x + dx * 2, y, z + dz]), Cell([x + dx, y, z + dz * 2])]
                    .into_iter().all(open))
    }
}

fn exceeds_rounded_slope(source: Cell, target: Cell, rise: u64, run: u64, distance_sq: u64, slope: u32) -> bool {
    let limit_mm = (u64::from(slope) * distance_sq * run * run).isqrt();
    let whole = limit_mm / 1000;
    if rise != whole + 1 {
        return rise > whole;
    }
    // Keep an upward-rounded threshold on a deterministic fraction of edges.
    // Two-column paths add another edge sample. The calibrated midpoint sample
    // is limited to the lower two thirds, where it avoids excessively flat staircases.
    let lower = source.min(target);
    let upper = source.max(target);
    let edge = fingerprint(lower, fingerprint(upper, 0));
    let fraction = limit_mm % 1000;
    (run == 1 || fraction * 3 >= 2000 || fingerprint(upper, edge.wrapping_add(2)) % 1000 >= fraction)
        && edge % 1000 >= fraction
        && (run == 1 || fingerprint(lower, edge.wrapping_add(1)) % 1000 >= fraction)
}

fn selected_hop_cells(Cell([x, y, z]): Cell, dx: i32, dz: i32, run: i32, target: Cell) -> Vec<Cell> {
    let mut cells = Vec::new();
    if run == 2 {
        cells.push(Cell([x + dx, y, z + dz]));
        if dx != 0 && dz != 0 {
            cells.extend([
                Cell([x + dx, y, z]),
                Cell([x, y, z + dz]),
                Cell([x + dx * 2, y, z + dz]),
                Cell([x + dx, y, z + dz * 2]),
            ]);
        }
    }
    let end_x = x + dx * run;
    let end_z = z + dz * run;
    cells.push(Cell([end_x, y, end_z]));
    let mut level = y;
    while level > target.0[1] {
        level -= 1;
        cells.push(Cell([end_x, level, end_z]));
    }
    if let Some(support_y) = target.0[1].checked_sub(1) {
        cells.push(Cell([end_x, support_y, end_z]));
    }
    cells
}

fn next_cell_after(cells: &BTreeSet<Cell>, after: Option<Cell>) -> Option<Cell> {
    match after {
        Some(cell) => cells.range((Excluded(cell), Unbounded)).next().copied(),
        None => cells.first().copied(),
    }
}

fn fingerprint(Cell([x, y, z]): Cell, label: u64) -> u64 {
    fn mix(mut v: u64) -> u64 {
        v = (v ^ (v >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        v = (v ^ (v >> 27)).wrapping_mul(0x94d049bb133111eb);
        v ^ (v >> 31)
    }
    mix((x as u64).wrapping_mul(0x9e3779b97f4a7c15)
        ^ (y as u64).wrapping_mul(0x243f6a8885a308d3)
        ^ (z as u64).wrapping_mul(0xe7037ed1a0b428db)
        ^ mix(label))
}

#[cfg(any(test, target_arch = "wasm32"))]
#[path = "ground_tests.rs"]
pub(crate) mod tests;
