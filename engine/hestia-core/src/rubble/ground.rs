use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque};

use serde::Serialize;

use crate::{checksum::Checksum, structure::{Cell, Terrain, WIDTH}};

const DIRECTIONS: [[i32; 2]; 8] = [
    [-1, -1], [0, -1], [1, -1], [1, 0],
    [1, 1], [0, 1], [-1, 1], [-1, 0],
];
const SEARCH_CHANGES: usize = 8192;
const EDIT_CHECKS_PER_UNIT: usize = 8;
const SLIDE_PROBES_PER_UNIT: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GroundChange {
    Moved { from: Cell, to: Cell, material_id: u8 },
    Falling { cell: Cell, material_id: u8 },
}

#[derive(Serialize)]
struct Slide {
    source: Cell,
    run: i32,
    direction: usize,
    probe: Option<Cell>,
    best: Option<(u128, Cell)>,
}

#[derive(Default)]
pub(crate) struct Ground {
    cells: HashMap<Cell, u8>,
    block_index: HashMap<Cell, LooseBlock>,
    material_counts: [usize; crate::material::COUNT],
    active: VecDeque<(u64, Cell)>,
    queued: HashSet<Cell>,
    next_ticket: u64,
    slide: Option<Slide>,
    search_changes: VecDeque<Cell>,
    search_changes_end: u64,
    search_changes_digest: u64,
    cells_digest: u64,
    active_digest: u64,
    removed_terrain: VecDeque<BTreeMap<Cell, Vec<Cell>>>,
    opened_block: Option<Cell>,
    landing_columns: BTreeSet<(i32, i32, i32)>,
    landing_revision: u64,
    landing_block_revisions: BTreeMap<Cell, u64>,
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
    seen: HashSet<Cell>,
    frontier_digest: u64,
    seen_digest: u64,
    observed_changes_end: Option<u64>,
}

pub(crate) enum DepositResult {
    Pending,
    Enclosed,
    Found(Cell),
}

impl DepositSearch {
    pub(crate) fn new(origin: Cell) -> Self {
        Self {
            origin,
            frontier: BinaryHeap::new(),
            seen: HashSet::new(),
            frontier_digest: 0,
            seen_digest: 0,
            observed_changes_end: None,
        }
    }

    fn visit(&mut self, cell: Cell, distance: usize) {
        if self.seen.insert(cell) {
            self.seen_digest ^= fingerprint(cell, 0);
            self.frontier_digest ^= fingerprint(cell, distance as u64);
            self.frontier.push(Reverse((distance, cell.0[1], cell)));
        }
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
        while *budget > 0 {
            let Some(Reverse((distance, _, cell))) = self.frontier.pop() else {
                return DepositResult::Enclosed;
            };
            *budget -= 1;
            self.frontier_digest ^= fingerprint(cell, distance as u64);
            let fixed = solid(cell);
            if fixed && distance != 0 {
                continue;
            }
            for (axis, sign) in [(0, -1), (0, 1), (1, -1), (1, 1), (2, -1), (2, 1)] {
                let Some(next) = cell.0[axis].checked_add(sign) else { continue };
                if axis != 1 || next >= floor_y {
                    self.visit(cell.offset(axis, sign), distance + 1);
                }
            }
            if !fixed && !unavailable(cell) {
                return DepositResult::Found(cell);
            }
        }
        DepositResult::Pending
    }

    pub(crate) fn hash_into(&self, hash: &mut Checksum) {
        hash.value(&(
            self.origin,
            self.observed_changes_end,
            self.frontier.len(),
            self.frontier_digest,
            self.seen.len(),
            self.seen_digest,
        ));
    }
}

impl Ground {
    pub(super) fn reserve_landing_column(&mut self, Cell([x, y, z]): Cell) {
        if self.landing_columns.insert((x, z, y)) {
            self.landing_revision += 1;
            let Cell([min_x, min_y, min_z]) = Cell([x.saturating_sub(1), y, z.saturating_sub(1)]).block();
            let Cell([max_x, max_y, max_z]) = Cell([
                x.saturating_add(1), y.saturating_add(WIDTH), z.saturating_add(1),
            ]).block();
            // A new local passage can change a pending raster in at most eight blocks.
            for bx in min_x..=max_x {
                for by in min_y..=max_y {
                    for bz in min_z..=max_z {
                        self.landing_block_revisions.insert(Cell([bx, by, bz]), self.landing_revision);
                    }
                }
            }
        }
    }

    pub(super) fn release_landing_column(&mut self, Cell([x, y, z]): Cell) {
        self.landing_columns.remove(&(x, z, y));
    }

    pub(crate) fn has_landing_columns(&self) -> bool {
        !self.landing_columns.is_empty()
    }

    pub(crate) fn has_landing_anchor(&self, Cell([x, y, z]): Cell) -> bool {
        self.landing_columns.contains(&(x, z, y))
    }

    pub(crate) fn landing_revision(&self) -> u64 {
        self.landing_revision
    }

    pub(crate) fn landing_block_revision(&self, block: Cell) -> u64 {
        self.landing_block_revisions.get(&block).copied().unwrap_or(0)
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

    pub(crate) fn active_len(&self) -> usize {
        self.active.len() + usize::from(self.slide.is_some())
    }

    pub(crate) fn has_pending_slide(&self) -> bool {
        self.slide.is_some()
    }

    pub(crate) fn pending_slide_intersects(&self, min: Cell, max: Cell) -> bool {
        self.slide.as_ref().is_some_and(|slide| {
            let [x, y, z] = slide.source.0;
            let low_y = slide.probe.into_iter()
                .chain(slide.best.map(|(_, cell)| cell))
                .map(|cell| cell.0[1])
                .min()
                .unwrap_or(y);
            min.0[0] <= x.saturating_add(2) && max.0[0] >= x.saturating_sub(2)
                && min.0[1] <= y && max.0[1] >= low_y
                && min.0[2] <= z.saturating_add(2) && max.0[2] >= z.saturating_sub(2)
        })
    }

    pub(crate) fn restart_pending_slide(&mut self) {
        if let Some(slide) = self.slide.take() {
            self.enqueue(slide.source);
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
            self.search_changes.len(),
            self.search_changes_digest,
            &self.slide,
            self.opened_block,
        ));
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
    }

    pub(crate) fn insert(&mut self, cell: Cell, material_id: u8) {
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
        self.enqueue(cell);
    }

    pub(crate) fn remove(&mut self, cell: Cell) -> Option<u8> {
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
        self.opened(cell);
        Some(material_id)
    }

    pub(crate) fn terrain_changed(&mut self, cell: Cell) {
        self.record_search_change(cell);
        self.opened(cell);
    }

    pub(crate) fn fixed_added_batch(&mut self) {
        // A newly fixed cell can disconnect even a distant cached frontier.
        self.invalidate_searches();
    }

    pub(crate) fn terrain_removed_blocks(&mut self, blocks: BTreeMap<Cell, Vec<Cell>>) {
        self.invalidate_searches();
        if !self.cells.is_empty() && !blocks.is_empty() {
            self.removed_terrain.push_back(blocks);
        }
    }

    pub(crate) fn advance_terrain_removals(&mut self, left: &mut usize) {
        while *left > 0 && let Some(batch) = self.removed_terrain.front_mut() {
            let mut first = batch.first_entry().expect("nonempty terrain removal batch");
            let key = *first.key();
            if self.opened_block != Some(key) {
                *left -= 1;
                let [x, y, z] = key.0;
                // Openings can wake loose cells up to two columns away and three layers above.
                let near_loose = (x - 1..=x + 1).any(|x| (z - 1..=z + 1).any(|z| {
                    self.block_index.contains_key(&Cell([x, y, z]))
                        || self.block_index.contains_key(&Cell([x, y + 1, z]))
                }));
                if !near_loose {
                    first.remove();
                    if batch.is_empty() {
                        self.removed_terrain.pop_front();
                    }
                    continue;
                }
                self.opened_block = Some(key);
                if *left == 0 {
                    break;
                }
            }
            let cell = first.get_mut().pop().expect("nonempty terrain removal block");
            if first.get().is_empty() {
                first.remove();
                self.opened_block = None;
            }
            if batch.is_empty() {
                self.removed_terrain.pop_front();
            }
            *left -= 1;
            self.opened(cell);
        }
    }

    fn invalidate_searches(&mut self) {
        self.search_changes.clear();
        self.search_changes_digest = 0;
        self.search_changes_end += 1;
        if let Some(interrupted) = self.slide.take() {
            self.enqueue(interrupted.source);
        }
    }

    fn record_search_change(&mut self, cell: Cell) {
        // A lagging search restarts if this bounded edit history no longer covers its observations.
        if self.search_changes.len() == SEARCH_CHANGES {
            let oldest = self.search_changes.pop_front().unwrap();
            self.search_changes_digest ^= fingerprint(oldest, self.search_changes_end - SEARCH_CHANGES as u64);
        }
        self.search_changes_digest ^= fingerprint(cell, self.search_changes_end);
        self.search_changes.push_back(cell);
        self.search_changes_end += 1;
    }

    fn occupied(&self, cell: Cell, solid: &impl Fn(Cell) -> bool) -> bool {
        self.cells.contains_key(&cell) || solid(cell)
    }

    fn enqueue(&mut self, cell: Cell) {
        if self.cells.contains_key(&cell) && self.queued.insert(cell) {
            self.active.push_back((self.next_ticket, cell));
            self.active_digest ^= fingerprint(cell, self.next_ticket);
            self.next_ticket += 1;
        }
    }

    fn interrupt_slide(&mut self, cell: Cell) {
        let Cell([x, y, z]) = cell;
        if self.slide.as_ref().is_some_and(|s| {
            let Cell([sx, sy, sz]) = s.source;
            sx.abs_diff(x) <= 2 && sz.abs_diff(z) <= 2 && y <= sy
        }) {
            self.restart_pending_slide();
        }
    }

    fn opened(&mut self, cell: Cell) {
        if self.cells.is_empty() {
            return;
        }
        self.interrupt_slide(cell);
        let Cell([x, y, z]) = cell;
        if y < i32::MAX {
            self.enqueue(cell.offset(1, 1));
        }
        for [dx, dz] in DIRECTIONS {
            let (Some(nx), Some(nz)) = (x.checked_add(dx), z.checked_add(dz)) else { continue };
            let diagonal = i32::from(dx != 0 && dz != 0);
            for run in 1..=2 {
                let (Some(kx), Some(kz)) = (x.checked_add(dx * run), z.checked_add(dz * run)) else { continue };
                // The catalog's angles are at most 45°. Diagonal rounding can
                // keep one additional height layer stable until a blocker opens.
                for dy in 0..=run + diagonal {
                    if let Some(ny) = y.checked_add(dy) {
                        self.enqueue(Cell([kx, ny, kz]));
                    }
                }
            }
            if dx != 0 && dz != 0 {
                if let Some(kx) = nx.checked_add(dx) {
                    self.enqueue(Cell([kx, y, nz]));
                }
                if let Some(kz) = nz.checked_add(dz) {
                    self.enqueue(Cell([nx, y, kz]));
                }
            }
        }
    }

    pub(super) fn try_place_supported(
        &mut self,
        cell: Cell,
        material_id: u8,
        floor_y: i32,
        solid: &impl Fn(Cell) -> bool,
        body_occupied: &impl Fn(Cell) -> bool,
        budget: &mut usize,
    ) -> bool {
        if *budget == 0 {
            return false;
        }
        *budget -= 1;
        if cell.0[1] < floor_y || self.occupied(cell, solid) || body_occupied(cell) {
            return false;
        }
        if cell.0[1] > floor_y {
            let below = cell.offset(1, -1);
            if !self.occupied(below, solid) && !body_occupied(below) {
                return false;
            }
        }
        self.insert(cell, material_id);
        true
    }

    pub(crate) fn deposit(
        &mut self,
        search: &mut DepositSearch,
        material_id: u8,
        floor_y: i32,
        solid: impl Fn(Cell) -> bool,
        body_occupied: impl Fn(Cell) -> bool,
        budget: &mut usize,
    ) -> Option<Cell> {
        if *budget == 0 {
            return None;
        }
        let Cell([x, y, z]) = search.origin;
        let start = Cell([x, y.max(floor_y), z]);
        if !self.occupied(start, &solid) && !body_occupied(start) {
            *budget -= 1;
            *search = DepositSearch::new(search.origin);
            self.insert(start, material_id);
            return Some(start);
        }
        let oldest = self.search_changes_end - self.search_changes.len() as u64;
        let mut reset = search.observed_changes_end.is_none_or(|observed| observed < oldest);
        if !reset {
            let observed = search.observed_changes_end.as_mut().unwrap();
            while *observed < self.search_changes_end {
                if *budget == 0 {
                    return None;
                }
                *budget -= 1;
                let end = (*observed + EDIT_CHECKS_PER_UNIT as u64).min(self.search_changes_end);
                while *observed < end {
                    let changed = self.search_changes[(*observed - oldest) as usize];
                    *observed += 1;
                    if search.seen.contains(&changed) {
                        reset = true;
                        break;
                    }
                }
                if reset { break; }
            }
        }
        if reset {
            *search = DepositSearch::new(search.origin);
            search.visit(start, 0);
            search.observed_changes_end = Some(self.search_changes_end);
        }
        if let DepositResult::Found(cell) = search.find(
            floor_y, solid, |cell| self.material(cell).is_some() || body_occupied(cell), budget,
        ) {
            self.insert(cell, material_id);
            return Some(cell);
        }
        None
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
            let mut slide = if let Some(slide) = self.slide.take() {
                slide
            } else {
                let Some((ticket, source)) = self.active.pop_front() else { return };
                self.active_digest ^= fingerprint(source, ticket);
                self.queued.remove(&source);
                *budget -= 1;
                let Some(material_id) = self.material(source) else { continue };
                if source.0[1] > floor_y && {
                    let below = source.offset(1, -1);
                    !self.occupied(below, &solid) && !body_occupied(below)
                } {
                    self.remove(source);
                    emit(GroundChange::Falling { cell: source, material_id });
                    continue;
                }
                if source.0[1] <= floor_y {
                    continue;
                }
                Slide { source, run: 1, direction: 0, probe: None, best: None }
            };
            let material_id = self.cells[&slide.source];
            let slope = slope_squared_ppm(material_id);
            let order = fingerprint(slide.source, 0);
            let offset = order as usize & 7;
            let stride = if order & 8 == 0 { 1 } else { 7 };
            let mut probes = 0;
            while slide.run <= 2 && (*budget > 0 || probes > 0) {
                if slide.direction == DIRECTIONS.len() {
                    slide.run += 1;
                    if slide.best.is_some() || slide.run > 2 {
                        break;
                    }
                    slide.direction = 0;
                }
                if probes == 0 {
                    *budget -= 1;
                    probes = SLIDE_PROBES_PER_UNIT;
                }
                probes -= 1;
                let [dx, dz] = DIRECTIONS[(offset + stride * slide.direction) & 7];
                let Cell([x, y, z]) = slide.source;
                let (Some(nx), Some(nz)) = (x.checked_add(dx * slide.run), z.checked_add(dz * slide.run)) else {
                    slide.direction += 1;
                    continue;
                };
                let neighbor = Cell([nx, y, nz]);
                let mut probe = slide.probe.unwrap_or(neighbor);
                if probe == neighbor
                    && (self.occupied(probe, &solid)
                        || (slide.run == 2 && !self.intermediate_open(slide.source, dx, dz, &solid, &body_occupied)))
                    || body_occupied(probe)
                {
                    slide.probe = None;
                    slide.direction += 1;
                    continue;
                }
                if probe.0[1] > floor_y {
                    let below = probe.offset(1, -1);
                    if !self.occupied(below, &solid) && !body_occupied(below) {
                        probe = below;
                        slide.probe = Some(probe);
                        continue;
                    }
                }
                if probe.0[1] < y {
                    // Measure existing surfaces. The separate end-point comparison
                    // ensures the deposited cell's center is strictly lower.
                    let rise = (i64::from(y) - i64::from(probe.0[1]) + 1) as u64;
                    let distance_sq = (dx * dx + dz * dz) as u64;
                    let rank = u128::from(rise).pow(2) * u128::from(2 / distance_sq);
                    if exceeds_rounded_slope(
                        slide.source, probe, rise, slide.run as u64, distance_sq, slope,
                    )
                        && slide.best.is_none_or(|(best, _)| rank > best)
                    {
                        slide.best = Some((rank, probe));
                    }
                }
                slide.probe = None;
                slide.direction += 1;
            }
            if slide.direction < DIRECTIONS.len() && slide.run <= 2 {
                self.slide = Some(slide);
                return;
            }
            if slide.direction == DIRECTIONS.len() && slide.run == 1 && slide.best.is_none() {
                self.slide = Some(slide);
                return;
            }
            if let Some((_, to)) = slide.best {
                let Cell([x,y,z]) = slide.source;
                let dx = to.0[0] - x;
                let dz = to.0[2] - z;
                let route_blocked = body_occupied(to) || body_occupied(Cell([to.0[0], y, to.0[2]]))
                    || (dx.abs() == 2 || dz.abs() == 2)
                        && !self.intermediate_open(slide.source, dx / 2, dz / 2, &solid, &body_occupied);
                if route_blocked {
                    self.enqueue(slide.source);
                    continue;
                }
                self.remove(slide.source);
                self.insert(to, material_id);
                emit(GroundChange::Moved { from: slide.source, to, material_id });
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
