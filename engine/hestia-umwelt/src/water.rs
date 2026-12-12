//! Deterministic, integer-only water inventory for a square column grid.
//!
//! Each column contains zero or more disjoint open vertical intervals. Water
//! occupies each interval from its lower end upward. Lateral flow equalizes
//! integer hydraulic heads through overlapping openings; this is a compact
//! conservative relaxation, not the damped physical pipe model in the source
//! prototype.

use super::CELL;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

const SAVE_MAGIC: &[u8; 4] = b"WTR2";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Span {
    lo: u16,
    hi: u16,
    amount: u64,
    ocean: u32,
}

impl Span {
    fn capacity(self) -> u64 {
        (u64::from(self.hi) - u64::from(self.lo)) * u64::from(CELL)
    }

    fn head(self) -> u64 {
        u64::from(self.lo) * u64::from(CELL) + self.amount
    }

    fn amount_in(self, lo: u16, hi: u16) -> u64 {
        let start = lo.max(self.lo);
        let end = hi.min(self.hi);
        if start >= end {
            return 0;
        }
        let before = (u64::from(start) - u64::from(self.lo)) * u64::from(CELL);
        let width = (u64::from(end) - u64::from(start)) * u64::from(CELL);
        self.amount.saturating_sub(before).min(width)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Column {
    spans: Vec<Span>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Spill {
    origin: usize,
    lo: u16,
    hi: u16,
    amount: u64,
    sleeping: bool,
}

/// Integer water state for a square world grid.
///
/// `pending()` counts queued simulation work. A conserved displacement spill
/// with no currently open receiving interval sleeps outside that count and is
/// woken by nearby water or geometry changes.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Water {
    size: u16,
    sea: u16,
    filled: bool,
    generation: u32,
    border_cursor: u32,
    columns: Vec<Column>,
    total: u64,
    boundary: i64,
    queue: VecDeque<u64>,
    queued: Vec<bool>,
    cursors: Vec<u32>,
    spills: Vec<Spill>,
    dirty: Vec<u32>,
    marked: Vec<bool>,
    sleepers: BTreeMap<usize, Vec<usize>>,
}

impl Water {
    /// Create an initially dry square grid. `size` must be nonzero.
    pub fn new(size: u16, sea: u16) -> Self {
        assert!(size > 0, "water grid size must be nonzero");
        let count = usize::from(size) * usize::from(size);
        assert!(count <= u32::MAX as usize, "water grid indices exceed u32");
        Self {
            size,
            sea,
            filled: false,
            generation: 1,
            border_cursor: 0,
            columns: (0..count).map(|_| Column { spans: Vec::new() }).collect(),
            total: 0,
            boundary: 0,
            queue: VecDeque::new(),
            queued: vec![false; 3 * count],
            cursors: vec![0; 3 * count],
            spills: Vec::new(),
            dirty: vec![],
            marked: vec![false; count],
            sleepers: BTreeMap::new(),
        }
    }

    /// Return the grid width and configured sea level.
    pub fn dimensions(&self) -> (u16, u16) {
        (self.size, self.sea)
    }

    /// Set a column's free half-open vertical intervals, sorted bottom-up.
    ///
    /// Invalid or overlapping intervals panic. Water in unchanged elevations
    /// is retained exactly; water removed by a terrain edit becomes a
    /// conserved spill that can move only through an overlapping opening.
    pub fn set_column(&mut self, x: u16, z: u16, floors: &[(u16, u16)]) {
        let index = self.index(x, z);
        let mut next = Vec::with_capacity(floors.len());
        let mut prior_hi = 0;
        for (i, &(lo, hi)) in floors.iter().enumerate() {
            assert!(lo < hi, "free intervals must be nonempty");
            assert!(
                i == 0 || lo >= prior_hi,
                "free intervals must be sorted and disjoint"
            );
            prior_hi = hi;
            next.push(Span {
                lo,
                hi,
                amount: 0,
                ocean: 0,
            });
        }

        let old = &self.columns[index].spans;
        if old.len() == next.len()
            && old
                .iter()
                .zip(&next)
                .all(|(a, b)| a.lo == b.lo && a.hi == b.hi)
        {
            return;
        }

        let mut displaced = Vec::new();
        for old_span in old.iter().copied() {
            // A new obstruction can isolate an entire bay. Discard its former
            // connection proof immediately and re-seed from the four borders.
            if old_span.ocean == self.generation
                && !next
                    .iter()
                    .any(|s| s.lo <= old_span.lo && s.hi >= old_span.hi.min(self.sea))
            {
                self.generation = self
                    .generation
                    .checked_add(1)
                    .expect("ocean generation exhausted");
                self.border_cursor = 4 * u32::from(self.size);
            }
            let mut retained = 0_u64;
            for new_span in &mut next {
                let amount = old_span.amount_in(new_span.lo, new_span.hi);
                if amount != 0 {
                    new_span.amount = new_span
                        .amount
                        .checked_add(amount)
                        .expect("water amount overflow");
                    retained = retained.checked_add(amount).expect("water amount overflow");
                }
            }
            let remainder = old_span.amount - retained;
            if remainder != 0 {
                displaced.push(Spill {
                    origin: index,
                    lo: old_span.lo,
                    hi: old_span.hi,
                    amount: remainder,
                    sleeping: false,
                });
            }
        }

        self.columns[index].spans = next;
        if !self.filled && self.total == 0 {
            return;
        }
        for spill in displaced {
            self.push_spill(spill);
        }
        self.mark_dirty(index);
        self.schedule_neighborhood(index);
        self.wake_spills_near(index);
    }

    /// Fill every open interval connected to the grid edge up to sea level.
    /// This operation is intentionally one-shot; later boundary exchange is
    /// driven by queued boundary work.
    pub fn fill_sea(&mut self) {
        if self.filled {
            return;
        }
        self.filled = true;
        let mut seen = BTreeSet::<(usize, usize)>::new();
        let mut todo = VecDeque::<(usize, usize)>::new();
        for index in 0..self.columns.len() {
            if self.is_boundary(index) {
                for (span_index, span) in self.columns[index].spans.iter().enumerate() {
                    if span.lo < self.sea && seen.insert((index, span_index)) {
                        todo.push_back((index, span_index));
                    }
                }
            }
        }

        let mut influx = 0_u64;
        while let Some((index, span_index)) = todo.pop_front() {
            self.columns[index].spans[span_index].ocean = self.generation;
            let span = self.columns[index].spans[span_index];
            let target = sea_target(span, self.sea);
            if target > span.amount {
                let delta = target - span.amount;
                self.columns[index].spans[span_index].amount = target;
                influx = influx.checked_add(delta).expect("sea influx overflow");
                self.mark_dirty(index);
            }
            for neighbor in self.neighbors(index) {
                for (other_index, other) in self.columns[neighbor].spans.iter().enumerate() {
                    if connected_below_sea(span, *other, self.sea)
                        && seen.insert((neighbor, other_index))
                    {
                        todo.push_back((neighbor, other_index));
                    }
                }
            }
        }
        if influx != 0 {
            self.total = self
                .total
                .checked_add(influx)
                .expect("water amount overflow");
            self.add_boundary_delta(influx as i128);
        }
    }

    /// Advance at most `budget` deterministic work units and return the count.
    pub fn advance(&mut self, budget: u32) -> u32 {
        let mut used = 0;
        while self.border_cursor > 0 && used < budget.div_ceil(4) {
            self.border_cursor -= 1;
            let size = u32::from(self.size);
            let k = self.border_cursor % size;
            let index = match self.border_cursor / size {
                0 => k,
                1 => k + size * (size - 1),
                2 => k * size,
                _ => k * size + size - 1,
            };
            self.enqueue(2 * self.column_count() + u64::from(index));
            used += 1;
        }
        while used < budget {
            let Some(job) = self.queue.pop_front() else {
                break;
            };
            self.queued[job as usize] = false;
            used += 1;

            if job < self.edge_count() {
                self.advance_edge(job);
            } else if job < 3 * self.column_count() {
                self.advance_boundary((job - 2 * self.column_count()) as usize);
            } else {
                self.advance_spill((job - 3 * self.column_count()) as usize);
            }
        }
        used
    }

    /// Highest wet elevation rounded up to cells, or zero when dry.
    pub fn surface(&self, x: u16, z: u16) -> u16 {
        self.columns[self.index(x, z)]
            .spans
            .iter()
            .filter(|s| s.amount != 0)
            .map(|s| {
                let wet_cells = div_ceil(s.amount, u64::from(CELL));
                (u64::from(s.lo) + wet_cells).min(u64::from(s.hi)) as u16
            })
            .max()
            .unwrap_or(0)
    }

    /// Round the visible surface to the nearest voxel. Sub-voxel inventory
    /// stays in the span, including the last indivisible unit at a sill.
    pub fn wet_mask(&self, x: u16, z: u16) -> u128 {
        let mut mask = 0_u128;
        for span in self.columns[self.index(x, z)].spans.iter().copied() {
            if span.amount == 0 || span.lo >= 128 {
                continue;
            }
            let cells = (span.amount + u64::from(CELL) / 2) / u64::from(CELL);
            if cells == 0 {
                continue;
            }
            let end = (u64::from(span.lo) + cells)
                .min(u64::from(span.hi))
                .min(128);
            mask |= (u128::MAX >> (128 - end)) & (u128::MAX << span.lo);
        }
        mask
    }

    /// Inject water into the free interval containing y. Excess is conserved
    /// as a movable displacement spill. Panics when (x,z,y) is not open.
    pub(crate) fn rain(&mut self, x: u16, z: u16, y: u16, amount: u64) {
        // A film thinner than 0.125 mm stays in the receiving span. Subsequent
        // arrivals wake it at the threshold, as do edits and neighbouring flow.
        // It is already part of total and still below the first visible voxel.
        let index = self.index(x, z);
        let threshold = u64::from(CELL) / 1000;
        if amount < threshold {
            if let Some(span) = self.columns[index]
                .spans
                .iter_mut()
                .find(|s| s.lo <= y && y < s.hi)
            {
                if span.amount + amount < threshold && span.ocean != self.generation {
                    span.amount += amount;
                    self.total += amount;
                    return;
                }
            }
        }
        // A proven, full constant-head pipe already reaches the sea. Apply
        // its small incoming flux and equal discharge without waking neighbours.
        if amount <= u64::from(CELL) / 4
            && self.columns[self.index(x, z)].spans.iter().any(|s| {
                s.lo <= y
                    && y < s.hi
                    && s.ocean == self.generation
                    && s.amount == sea_target(*s, self.sea)
            })
        {
            self.add_boundary_delta(-i128::from(amount));
        } else {
            self.add(x, z, y, amount);
        }
    }
    pub fn add(&mut self, x: u16, z: u16, y: u16, amount: u64) {
        if amount == 0 {
            return;
        }
        let index = self.index(x, z);
        let span_index = self.columns[index]
            .spans
            .iter()
            .position(|span| span.lo <= y && y < span.hi)
            .expect("water injection requires an open interval at y");
        let span = &mut self.columns[index].spans[span_index];
        let room = span.capacity() - span.amount;
        let placed = amount.min(room);
        span.amount += placed;
        let excess = amount - placed;
        self.total = self
            .total
            .checked_add(amount)
            .expect("water amount overflow");
        if placed != 0 {
            self.mark_dirty(index);
            self.schedule_neighborhood(index);
        }
        if excess != 0 {
            let source = self.columns[index].spans[span_index];
            self.push_spill(Spill {
                origin: index,
                lo: source.lo,
                hi: source.hi,
                amount: excess,
                sleeping: false,
            });
            self.schedule_neighborhood(index);
        }
        self.wake_spills_near(index);
    }

    /// Current exact water inventory, including conserved displaced spills.
    pub fn volume(&self) -> u64 {
        self.total
    }

    /// Signed net water exchange with the sea boundary.
    pub fn boundary(&self) -> i64 {
        self.boundary
    }

    /// Number of queued work units/jobs. Sleeping blocked spills are preserved
    /// but do not prevent an otherwise idle simulation from sleeping.
    pub fn pending(&self) -> usize {
        self.queue.len() + self.border_cursor as usize
    }

    /// Drain sorted changed column indices, with each index present at most once.
    pub fn drain_dirty(&mut self) -> Vec<u32> {
        let mut dirty = std::mem::take(&mut self.dirty);
        for &index in &dirty {
            self.marked[index as usize] = false;
        }
        dirty.sort_unstable();
        dirty
    }

    // Hash the authoritative words in place. The pending presentation upload
    // is deliberately excluded. Polling surfaces cannot change the world.
    pub(crate) fn fingerprint(&self) -> u64 {
        let mut h = 0xcbf29ce484222325u64;
        let mut take = |v: u64| {
            h = (h ^ v).wrapping_mul(0x100000001b3).rotate_left(17);
        };
        take(u64::from(self.size) << 16 | u64::from(self.sea));
        take(self.filled as u64);
        take(u64::from(self.generation) << 32 | u64::from(self.border_cursor));
        take(self.total);
        take(self.boundary as u64);
        for column in &self.columns {
            take(column.spans.len() as u64);
            for s in &column.spans {
                take(u64::from(s.ocean) << 32 | u64::from(s.lo) << 16 | u64::from(s.hi));
                take(s.amount);
            }
        }
        take(self.spills.len() as u64);
        for s in &self.spills {
            take(s.origin as u64);
            take(u64::from(s.sleeping) << 32 | u64::from(s.lo) << 16 | u64::from(s.hi));
            take(s.amount);
        }
        take(self.queue.len() as u64);
        for &job in &self.queue {
            take(job);
            take(u64::from(
                self.cursors.get(job as usize).copied().unwrap_or(0),
            ));
        }
        h
    }

    /// Encode full state, including active cursors, queue order and dirty data.
    pub fn save(&self) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(SAVE_MAGIC);
        put_u16(&mut out, self.size);
        put_u16(&mut out, self.sea);
        out.push(u8::from(self.filled));
        put_u32(&mut out, self.generation);
        put_u32(&mut out, self.border_cursor);
        put_u64(&mut out, self.total);
        put_i64(&mut out, self.boundary);
        put_u32(&mut out, self.columns.len() as u32);
        for column in &self.columns {
            put_u32(&mut out, column.spans.len() as u32);
            for span in &column.spans {
                put_u16(&mut out, span.lo);
                put_u16(&mut out, span.hi);
                put_u64(&mut out, span.amount);
                put_u32(&mut out, span.ocean);
            }
        }
        put_u32(&mut out, self.spills.len() as u32);
        for spill in &self.spills {
            put_u64(&mut out, spill.origin as u64);
            put_u16(&mut out, spill.lo);
            put_u16(&mut out, spill.hi);
            put_u64(&mut out, spill.amount);
            out.push(u8::from(spill.sleeping));
        }
        put_u32(&mut out, self.queue.len() as u32);
        for &job in &self.queue {
            put_u64(&mut out, job);
        }
        let active = self
            .queue
            .iter()
            .copied()
            .filter(|&j| self.cursors.get(j as usize).copied().unwrap_or(0) != 0);
        put_u32(&mut out, active.clone().count() as u32);
        for job in active {
            put_u64(&mut out, job);
            put_u64(&mut out, u64::from(self.cursors[job as usize]));
        }
        put_u32(&mut out, self.dirty.len() as u32);
        for &index in &self.dirty {
            put_u32(&mut out, index);
        }
        out
    }

    /// Decode and validate a save created by [`Water::save`].
    pub fn load(bytes: &[u8]) -> Result<Self, String> {
        let mut input = Reader { bytes, at: 0 };
        if input.take(4)? != SAVE_MAGIC {
            return Err("invalid water save magic".into());
        }
        let size = input.u16()?;
        let sea = input.u16()?;
        if size == 0 {
            return Err("water grid size is zero".into());
        }
        let count = usize::from(size) * usize::from(size);
        if count > u32::MAX as usize {
            return Err("water grid indices exceed u32".into());
        }
        let filled = input.bool()?;
        let generation = input.u32()?;
        let border_cursor = input.u32()?;
        if generation == 0 || border_cursor > 4 * u32::from(size) || count > bytes.len() / 4 {
            return Err("invalid water extent".into());
        }
        let total = input.u64()?;
        let boundary = input.i64()?;
        if input.u32()? as usize != count {
            return Err("water column count does not match dimensions".into());
        }
        let mut columns = Vec::with_capacity(count);
        let mut computed_total = 0_u64;
        for _ in 0..count {
            let spans_count = input.u32()? as usize;
            if spans_count > usize::from(u16::MAX) || spans_count > bytes.len() / 16 {
                return Err("invalid span count".into());
            }
            let mut spans = Vec::with_capacity(spans_count);
            let mut prior_hi = 0;
            for i in 0..spans_count {
                let lo = input.u16()?;
                let hi = input.u16()?;
                let amount = input.u64()?;
                if lo >= hi || (i != 0 && lo < prior_hi) {
                    return Err("invalid or unsorted free interval".into());
                }
                let ocean = input.u32()?;
                if ocean > generation {
                    return Err("invalid sea generation".into());
                }
                let span = Span {
                    lo,
                    hi,
                    amount,
                    ocean,
                };
                if amount > span.capacity() {
                    return Err("water exceeds interval capacity".into());
                }
                computed_total = computed_total
                    .checked_add(amount)
                    .ok_or("water total overflow")?;
                prior_hi = hi;
                spans.push(span);
            }
            columns.push(Column { spans });
        }
        let spills_count = input.u32()? as usize;
        if spills_count > bytes.len() / 21 {
            return Err("invalid spill count".into());
        }
        let mut spills = Vec::with_capacity(spills_count);
        for _ in 0..spills_count {
            let origin = usize::try_from(input.u64()?).map_err(|_| "spill origin overflow")?;
            let lo = input.u16()?;
            let hi = input.u16()?;
            let amount = input.u64()?;
            let sleeping = input.bool()?;
            if origin >= count || lo >= hi {
                return Err("invalid displacement spill".into());
            }
            computed_total = computed_total
                .checked_add(amount)
                .ok_or("water total overflow")?;
            spills.push(Spill {
                origin,
                lo,
                hi,
                amount,
                sleeping,
            });
        }
        if computed_total != total {
            return Err("stored water total does not match inventories".into());
        }
        let queue_count = input.u32()? as usize;
        if queue_count > bytes.len() / 8 {
            return Err("invalid job count".into());
        }
        let mut queue = VecDeque::with_capacity(queue_count);
        let mut queued = vec![false; 3 * count + spills.len()];
        for _ in 0..queue_count {
            let job = input.u64()?;
            if !valid_job(job, count, spills.len(), size)
                || std::mem::replace(&mut queued[job as usize], true)
            {
                return Err("invalid or duplicate queued water job".into());
            }
            queue.push_back(job);
        }
        let cursor_count = input.u32()? as usize;
        let mut cursors = vec![0; 3 * count];
        for _ in 0..cursor_count {
            let job = input.u64()?;
            let cursor = input.u64()?;
            if job >= 3 * count as u64
                || !queued[job as usize]
                || cursor == 0
                || cursor > u64::from(u32::MAX)
                || cursors[job as usize] != 0
            {
                return Err("invalid water work cursor".into());
            }
            cursors[job as usize] = cursor as u32;
        }
        let dirty_count = input.u32()? as usize;
        let mut dirty = Vec::new();
        let mut marked = vec![false; count];
        for _ in 0..dirty_count {
            let index = input.u32()?;
            if index as usize >= count || std::mem::replace(&mut marked[index as usize], true) {
                return Err("invalid or duplicate dirty water index".into());
            }
            dirty.push(index);
        }
        if input.at != bytes.len() {
            return Err("trailing bytes in water save".into());
        }
        Ok(Self {
            size,
            sea,
            filled,
            generation,
            border_cursor,
            columns,
            total,
            boundary,
            queue,
            queued,
            cursors,
            marked,
            sleepers: spills.iter().enumerate().filter(|(_, s)| s.sleeping).fold(
                BTreeMap::new(),
                |mut map, (i, s)| {
                    map.entry(s.origin).or_insert_with(Vec::new).push(i);
                    map
                },
            ),
            spills,
            dirty,
        })
    }

    fn index(&self, x: u16, z: u16) -> usize {
        assert!(
            x < self.size && z < self.size,
            "water column is outside grid"
        );
        usize::from(x) + usize::from(self.size) * usize::from(z)
    }

    fn column_count(&self) -> u64 {
        self.columns.len() as u64
    }

    fn edge_count(&self) -> u64 {
        2 * self.column_count()
    }

    fn is_boundary(&self, index: usize) -> bool {
        let x = index % usize::from(self.size);
        let z = index / usize::from(self.size);
        x == 0 || z == 0 || x + 1 == usize::from(self.size) || z + 1 == usize::from(self.size)
    }

    fn neighbors(&self, index: usize) -> Vec<usize> {
        let size = usize::from(self.size);
        let x = index % size;
        let z = index / size;
        let mut out = Vec::with_capacity(4);
        if x > 0 {
            out.push(index - 1);
        }
        if x + 1 < size {
            out.push(index + 1);
        }
        if z > 0 {
            out.push(index - size);
        }
        if z + 1 < size {
            out.push(index + size);
        }
        out
    }

    fn mark_dirty(&mut self, index: usize) {
        if !self.marked[index] {
            self.dirty.push(index as u32);
            self.marked[index] = true;
        }
    }

    fn enqueue(&mut self, job: u64) {
        if !self.queued[job as usize] {
            self.queued[job as usize] = true;
            self.queue.push_back(job);
        }
    }

    fn schedule_neighborhood(&mut self, index: usize) {
        let n = self.column_count();
        let size = usize::from(self.size);
        let x = index % size;
        let z = index / size;
        let mut schedule = |job: u64| {
            self.cursors[job as usize] = 0;
            self.enqueue(job);
        };
        if x > 0 {
            schedule(index as u64 - 1);
        }
        if x + 1 < size {
            schedule(index as u64);
        }
        if z > 0 {
            schedule(n + (index - size) as u64);
        }
        if z + 1 < size {
            schedule(n + index as u64);
        }
        if x == 0 || z == 0 || x + 1 == size || z + 1 == size {
            schedule(2 * n + index as u64);
        }
    }

    fn wake_spills_near(&mut self, index: usize) {
        if self.sleepers.is_empty() {
            return;
        }
        let n = self.column_count();
        for origin in std::iter::once(index).chain(self.neighbors(index)) {
            if let Some(mut jobs) = self.sleepers.remove(&origin) {
                jobs.sort_unstable();
                for k in jobs {
                    self.spills[k].sleeping = false;
                    self.enqueue(3 * n + k as u64);
                }
            }
        }
    }

    fn push_spill(&mut self, spill: Spill) {
        if spill.amount == 0 {
            return;
        }
        self.spills.push(spill);
        let job = 3 * self.column_count() + self.spills.len() as u64 - 1;
        // Complete displacement before equalizing the new, smaller interval.
        self.queued.push(true);
        self.queue.push_front(job);
    }

    fn advance_edge(&mut self, job: u64) {
        let n = self.column_count();
        let (a, b) = if job < n {
            let a = job as usize;
            if a % usize::from(self.size) + 1 >= usize::from(self.size) {
                self.cursors[job as usize] = 0;
                return;
            }
            (a, a + 1)
        } else {
            let a = (job - n) as usize;
            if a / usize::from(self.size) + 1 >= usize::from(self.size) {
                self.cursors[job as usize] = 0;
                return;
            }
            (a, a + usize::from(self.size))
        };
        let pair_count =
            (self.columns[a].spans.len() as u64).saturating_mul(self.columns[b].spans.len() as u64);
        let cursor = u64::from(self.cursors[job as usize]);
        if cursor >= pair_count {
            self.cursors[job as usize] = 0;
            return;
        }
        let b_len = self.columns[b].spans.len() as u64;
        let ai = (cursor / b_len) as usize;
        let bi = (cursor % b_len) as usize;
        let sa = self.columns[a].spans[ai];
        let sb = self.columns[b].spans[bi];
        if connected_below_sea(sa, sb, self.sea) {
            let a_sea = sa.ocean == self.generation;
            let b_sea = sb.ocean == self.generation;
            if a_sea || b_sea {
                let advanced = if a_sea && (!b_sea || sa.amount == sea_target(sa, self.sea)) {
                    self.pipe(b, bi)
                } else {
                    self.pipe(a, ai)
                };
                if advanced {
                    return;
                }
                // Equal heads in a submerged tunnel can have different ceiling heights.
                if cursor + 1 < pair_count {
                    self.cursors[job as usize] = (cursor + 1) as u32;
                    self.enqueue(job);
                } else {
                    self.cursors[job as usize] = 0;
                }
                return;
            }
        }
        let (donor_a, transfer) = if sa.lo.max(sb.lo) < sa.hi.min(sb.hi) {
            lateral_transfer(sa, sb)
        } else {
            (true, 0)
        };
        if transfer != 0 {
            if donor_a {
                self.columns[a].spans[ai].amount -= transfer;
                self.columns[b].spans[bi].amount += transfer;
            } else {
                self.columns[b].spans[bi].amount -= transfer;
                self.columns[a].spans[ai].amount += transfer;
            }
            self.mark_dirty(a);
            self.mark_dirty(b);
            self.cursors[job as usize] = 0;
            self.schedule_neighborhood(a);
            self.schedule_neighborhood(b);
            self.wake_spills_near(a);
            self.wake_spills_near(b);
        } else if cursor + 1 < pair_count {
            self.cursors[job as usize] = (cursor + 1) as u32;
            self.enqueue(job);
        } else {
            self.cursors[job as usize] = 0;
        }
    }

    // Contract an already flooded path to a constant-head pipe. The saturated
    // intermediates receive exactly what they pass on. Only a full span can
    // become the source of the next pipe. Charge the actual transfer to the rim.
    fn pipe(&mut self, index: usize, level: usize) -> bool {
        let span = &mut self.columns[index].spans[level];
        let target = sea_target(*span, self.sea);
        if target == 0 || (target == span.amount && span.ocean == self.generation) {
            return false;
        }
        let difference = i128::from(target) - i128::from(span.amount);
        let limit = i128::from(CELL) / 4;
        let flux = difference.clamp(-limit, limit);
        span.amount = (i128::from(span.amount) + flux) as u64;
        // Excess water above a flooded sill cannot sever an existing path.
        // Keep propagating the proof while the excess drains to the rim.
        if span.amount >= target {
            span.ocean = self.generation;
        }
        if flux != 0 {
            self.total = (i128::from(self.total) + flux) as u64;
            self.add_boundary_delta(flux);
            self.mark_dirty(index);
            if flux < 0 {
                self.wake_spills_near(index);
            }
        }
        self.schedule_neighborhood(index);
        true
    }

    fn advance_boundary(&mut self, index: usize) {
        if index >= self.columns.len() || !self.is_boundary(index) {
            return;
        }
        let job = 2 * self.column_count() + index as u64;
        let cursor = u64::from(self.cursors[job as usize]) as usize;
        if cursor >= self.columns[index].spans.len() {
            self.cursors[job as usize] = 0;
            return;
        }
        let span = self.columns[index].spans[cursor];
        if self.filled && span.lo < self.sea && self.pipe(index, cursor) {
            return;
        }
        let target = sea_target(span, self.sea);
        if target != span.amount {
            let delta = target as i128 - span.amount as i128;
            self.columns[index].spans[cursor].amount = target;
            if delta > 0 {
                self.total = self
                    .total
                    .checked_add(delta as u64)
                    .expect("water amount overflow");
            } else {
                self.total -= (-delta) as u64;
            }
            self.add_boundary_delta(delta);
            self.mark_dirty(index);
            self.cursors[job as usize] = 0;
            self.schedule_neighborhood(index);
            self.wake_spills_near(index);
        } else if cursor + 1 < self.columns[index].spans.len() {
            self.cursors[job as usize] = (cursor + 1) as u32;
            self.enqueue(job);
        } else {
            self.cursors[job as usize] = 0;
        }
    }

    fn advance_spill(&mut self, spill_index: usize) {
        if spill_index >= self.spills.len() || self.spills[spill_index].amount == 0 {
            return;
        }
        let spill = self.spills[spill_index];
        let mut candidates = Vec::with_capacity(5);
        candidates.push(spill.origin);
        candidates.extend(self.neighbors(spill.origin));
        for candidate in candidates {
            for span_index in 0..self.columns[candidate].spans.len() {
                let span = self.columns[candidate].spans[span_index];
                if span.lo.max(spill.lo) >= span.hi.min(spill.hi) {
                    continue;
                }
                let room = span.capacity() - span.amount;
                if room == 0 {
                    continue;
                }
                let moved = room.min(spill.amount);
                self.columns[candidate].spans[span_index].amount += moved;
                self.spills[spill_index].amount -= moved;
                self.spills[spill_index].sleeping = false;
                self.mark_dirty(candidate);
                self.schedule_neighborhood(candidate);
                if self.spills[spill_index].amount != 0 {
                    let job = 3 * self.column_count() + spill_index as u64;
                    self.enqueue(job);
                }
                self.wake_spills_near(candidate);
                return;
            }
        }
        self.spills[spill_index].sleeping = true;
        self.sleepers
            .entry(spill.origin)
            .or_default()
            .push(spill_index);
    }

    fn add_boundary_delta(&mut self, delta: i128) {
        let next = i128::from(self.boundary) + delta;
        self.boundary = i64::try_from(next).expect("boundary ledger exceeds i64");
    }
}

fn sea_target(span: Span, sea: u16) -> u64 {
    if span.lo >= sea {
        0
    } else {
        (u64::from(span.hi.min(sea)) - u64::from(span.lo)) * u64::from(CELL)
    }
}

fn connected_below_sea(a: Span, b: Span, sea: u16) -> bool {
    a.lo.max(b.lo) < a.hi.min(b.hi).min(sea)
}

fn lateral_transfer(a: Span, b: Span) -> (bool, u64) {
    // At less than 1/16320 of a voxel of head, sleep until local input
    // changes. All parts stay in their spans, including the final odd part.
    if a.head().abs_diff(b.head()) < 1024 {
        return (true, 0);
    }
    let sill = u64::from(a.lo.max(b.lo)) * u64::from(CELL);
    if a.head() > b.head() {
        let donor_above_sill = a
            .amount
            .saturating_sub(sill - u64::from(a.lo) * u64::from(CELL));
        (
            true,
            ((a.head() - b.head()) / 2)
                .min(donor_above_sill)
                .min(b.capacity() - b.amount),
        )
    } else if b.head() > a.head() {
        let donor_above_sill = b
            .amount
            .saturating_sub(sill - u64::from(b.lo) * u64::from(CELL));
        (
            false,
            ((b.head() - a.head()) / 2)
                .min(donor_above_sill)
                .min(a.capacity() - a.amount),
        )
    } else {
        (true, 0)
    }
}

fn div_ceil(n: u64, d: u64) -> u64 {
    n / d + u64::from(n % d != 0)
}

fn valid_job(job: u64, columns: usize, spills: usize, _size: u16) -> bool {
    let n = columns as u64;
    job < 2 * n || (job >= 2 * n && job < 3 * n) || (job >= 3 * n && job - 3 * n < spills as u64)
}

fn put_u16(out: &mut Vec<u8>, value: u16) {
    out.extend_from_slice(&value.to_le_bytes());
}
fn put_u32(out: &mut Vec<u8>, value: u32) {
    out.extend_from_slice(&value.to_le_bytes());
}
fn put_u64(out: &mut Vec<u8>, value: u64) {
    out.extend_from_slice(&value.to_le_bytes());
}
fn put_i64(out: &mut Vec<u8>, value: i64) {
    out.extend_from_slice(&value.to_le_bytes());
}

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn take(&mut self, count: usize) -> Result<&[u8], String> {
        let end = self
            .at
            .checked_add(count)
            .ok_or("water save offset overflow")?;
        let value = self.bytes.get(self.at..end).ok_or("truncated water save")?;
        self.at = end;
        Ok(value)
    }
    fn u16(&mut self) -> Result<u16, String> {
        Ok(u16::from_le_bytes(self.take(2)?.try_into().unwrap()))
    }
    fn u32(&mut self) -> Result<u32, String> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }
    fn u64(&mut self) -> Result<u64, String> {
        Ok(u64::from_le_bytes(self.take(8)?.try_into().unwrap()))
    }
    fn i64(&mut self) -> Result<i64, String> {
        Ok(i64::from_le_bytes(self.take(8)?.try_into().unwrap()))
    }
    fn bool(&mut self) -> Result<bool, String> {
        match self.take(1)?[0] {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err("invalid water save boolean".into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settle(water: &mut Water, limit: usize) {
        for _ in 0..limit {
            if water.pending() == 0 {
                return;
            }
            assert!(water.advance(1) <= 1);
        }
        panic!("water work did not settle within {limit} steps");
    }

    #[test]
    fn rain_film_accumulates_then_wakes_its_actual_span() {
        let mut w = Water::new(4, 0);
        for x in 1..=2 {
            w.set_column(x, 1, &[(0, 1), (3, 7)]);
        }
        w.fill_sea();
        settle(&mut w, 200);
        let threshold = u64::from(CELL) / 1000;
        w.rain(1, 1, 5, threshold - 1);
        assert_eq!((w.volume(), w.pending()), (threshold - 1, 0));
        w.rain(1, 1, 5, 1);
        assert!(w.pending() > 0);
        settle(&mut w, 200);
        assert_eq!(w.volume(), threshold);
        assert_eq!(w.surface(2, 1), 4);
    }

    #[test]
    fn closing_a_channel_removes_its_ocean_connection() {
        let mut w = Water::new(8, 4);
        for x in 0..5 {
            w.set_column(x, 3, &[(0, 8)]);
        }
        w.fill_sea();
        w.set_column(2, 3, &[]);
        settle(&mut w, 500);
        let blocked = w.boundary();
        w.set_column(5, 3, &[(0, 8)]);
        settle(&mut w, 3000);
        assert_eq!(blocked, w.boundary());
        assert!(w.surface(5, 3) > 0);
        w.set_column(2, 3, &[(0, 8)]);
        settle(&mut w, 3000);
        assert_eq!(w.volume(), 24 * u64::from(CELL));
        assert_eq!(w.surface(5, 3), 4);
    }

    #[test]
    fn sea_fills_crater_once_from_edge() {
        let mut water = Water::new(3, 4);
        for z in 0..3 {
            for x in 0..3 {
                water.set_column(x, z, &[(0, 8)]);
            }
        }
        water.drain_dirty();
        water.fill_sea();
        let expected = 4 * u64::from(CELL);
        assert_eq!(water.volume(), 9 * expected);
        assert_eq!(water.boundary(), (9 * expected) as i64);
        assert_eq!(water.surface(1, 1), 4);
        assert_eq!(water.dimensions(), (3, 4));
        assert_eq!(water.wet_mask(1, 1), 0b1111);
        let before = water.save();
        water.fill_sea();
        assert_eq!(water.save(), before);
    }

    #[test]
    fn basin_flows_to_hole_conservatively_and_sleeps() {
        let mut water = Water::new(5, 0);
        water.set_column(2, 2, &[(0, 4)]);
        water.set_column(3, 2, &[(0, 4)]);
        water.add(2, 2, 0, 3 * u64::from(CELL));
        let total = water.volume();
        settle(&mut water, 200);
        assert_eq!(water.volume(), total);
        assert_eq!(water.boundary(), 0);
        assert_eq!(water.surface(2, 2), 2);
        assert_eq!(water.surface(3, 2), 2);
        assert_eq!(water.advance(1), 0);
    }

    #[test]
    fn separated_caves_do_not_exchange_water() {
        let mut water = Water::new(4, 0);
        water.set_column(1, 1, &[(0, 2), (5, 7)]);
        water.set_column(2, 1, &[(2, 5)]);
        water.add(1, 1, 0, 2 * u64::from(CELL));
        settle(&mut water, 100);
        assert_eq!(water.surface(1, 1), 2);
        assert_eq!(water.surface(2, 1), 0);
        assert_eq!(water.volume(), 2 * u64::from(CELL));
    }

    #[test]
    fn multiple_caves_flow_only_through_the_matching_height() {
        let mut water = Water::new(4, 0);
        water.set_column(1, 1, &[(0, 2), (5, 8)]);
        water.set_column(2, 1, &[(0, 2), (5, 8)]);
        water.add(1, 1, 5, 2 * u64::from(CELL));
        settle(&mut water, 100);
        assert_eq!(water.wet_mask(1, 1) & (1 << 5), 1 << 5);
        assert_eq!(water.wet_mask(2, 1) & (1 << 5), 1 << 5);
        assert_eq!(water.wet_mask(1, 1) & 0b11, 0);
        assert_eq!(water.wet_mask(2, 1) & 0b11, 0);
        assert_eq!(water.volume(), 2 * u64::from(CELL));
    }

    #[test]
    fn removed_water_is_displaced_without_losing_volume() {
        let mut water = Water::new(4, 0);
        water.set_column(1, 1, &[(0, 4)]);
        water.set_column(2, 1, &[(0, 4)]);
        water.add(1, 1, 0, 3 * u64::from(CELL));
        water.set_column(1, 1, &[(0, 1)]);
        assert_eq!(water.volume(), 3 * u64::from(CELL));
        settle(&mut water, 100);
        assert_eq!(water.volume(), 3 * u64::from(CELL));
        assert!(water.surface(2, 1) > 0);
    }

    #[test]
    fn boundary_exchange_is_signed_and_balanced() {
        let mut water = Water::new(3, 2);
        water.set_column(0, 1, &[(0, 5)]);
        water.fill_sea();
        let ocean = water.boundary();
        water.add(0, 1, 0, 3 * u64::from(CELL));
        settle(&mut water, 100);
        assert_eq!(water.boundary(), ocean - i64::from(3 * CELL));
        assert_eq!(
            water.volume() as i128,
            i128::from(water.boundary()) + (3 * i64::from(CELL)) as i128
        );
    }

    #[test]
    fn save_restart_preserves_in_progress_work_and_dirty_set() {
        let mut water = Water::new(3, 0);
        for x in 0..3 {
            water.set_column(x, 1, &[(0, 4)]);
        }
        water.add(0, 1, 0, 3 * u64::from(CELL));
        water.advance(1);
        let bytes = water.save();
        let mut restarted = Water::load(&bytes).unwrap();
        assert_eq!(restarted.save(), bytes);
        settle(&mut water, 300);
        settle(&mut restarted, 300);
        assert_eq!(water.save(), restarted.save());
        let dirty = restarted.drain_dirty();
        assert!(dirty.windows(2).all(|w| w[0] < w[1]));
        assert!(restarted.drain_dirty().is_empty());
    }

    #[test]
    fn load_rejects_truncation_and_trailing_bytes() {
        let water = Water::new(1, 0);
        let mut bytes = water.save();
        assert!(Water::load(&bytes[..bytes.len() - 1]).is_err());
        bytes.push(0);
        assert!(Water::load(&bytes).is_err());
    }

    #[test]
    fn blocked_displacement_sleeps_until_geometry_opens() {
        let mut water = Water::new(3, 0);
        water.set_column(1, 1, &[(0, 3)]);
        water.add(1, 1, 0, 2 * u64::from(CELL));
        water.set_column(1, 1, &[(0, 1)]);
        settle(&mut water, 20);
        let saved_volume = water.volume();
        water = Water::load(&water.save()).unwrap();
        assert_eq!(water.pending(), 0);
        assert_eq!(water.advance(3), 0);
        water.set_column(1, 1, &[(0, 3)]);
        settle(&mut water, 20);
        assert_eq!(water.volume(), saved_volume);
        assert_eq!(water.surface(1, 1), 2);
    }
}
