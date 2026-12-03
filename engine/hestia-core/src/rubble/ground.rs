use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};

use serde::Serialize;

use crate::{checksum::Checksum, structure::Cell};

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
    active: VecDeque<(u64, Cell)>,
    queued: HashSet<Cell>,
    next_ticket: u64,
    slide: Option<Slide>,
    search_changes: VecDeque<Cell>,
    search_changes_end: u64,
    search_changes_digest: u64,
    cells_digest: u64,
    active_digest: u64,
}

pub(crate) struct DepositSearch {
    origin: Cell,
    frontier: BinaryHeap<Reverse<(usize, i32, Cell)>>,
    seen: HashSet<Cell>,
    frontier_digest: u64,
    seen_digest: u64,
    observed_changes_end: Option<u64>,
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
    pub(crate) fn len(&self) -> usize {
        self.cells.len()
    }

    pub(crate) fn active_len(&self) -> usize {
        self.active.len() + usize::from(self.slide.is_some())
    }

    pub(crate) fn material(&self, cell: Cell) -> Option<u8> {
        self.cells.get(&cell).copied()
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
        ));
    }

    pub(crate) fn insert(&mut self, cell: Cell, material_id: u8) {
        use std::collections::hash_map::Entry;
        let Entry::Vacant(slot) = self.cells.entry(cell) else {
            panic!("loose cell already occupied: {cell:?}");
        };
        slot.insert(material_id);
        self.cells_digest ^= fingerprint(cell, u64::from(material_id));
        self.interrupt_slide(cell);
        self.enqueue(cell);
    }

    pub(crate) fn remove(&mut self, cell: Cell) -> Option<u8> {
        let material_id = self.cells.remove(&cell)?;
        self.cells_digest ^= fingerprint(cell, u64::from(material_id));
        self.record_search_change(cell);
        self.opened(cell);
        Some(material_id)
    }

    pub(crate) fn terrain_changed(&mut self, cell: Cell) {
        self.record_search_change(cell);
        self.opened(cell);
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
            let interrupted = self.slide.take().unwrap();
            self.enqueue(interrupted.source);
        }
    }

    fn opened(&mut self, cell: Cell) {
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
        while *budget > 0 {
            let Reverse((distance, _, cell)) = search.frontier.pop()?;
            *budget -= 1;
            search.frontier_digest ^= fingerprint(cell, distance as u64);
            let fixed = solid(cell);
            if fixed && distance != 0 {
                continue;
            }
            for (axis, sign) in [(0, -1), (0, 1), (1, -1), (1, 1), (2, -1), (2, 1)] {
                let Some(next) = cell.0[axis].checked_add(sign) else { continue };
                if axis != 1 || next >= floor_y {
                    search.visit(cell.offset(axis, sign), distance + 1);
                }
            }
            if !fixed && self.material(cell).is_none() && !body_occupied(cell) {
                self.insert(cell, material_id);
                return Some(cell);
            }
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

#[cfg(test)]
#[path = "ground_tests.rs"]
mod tests;
