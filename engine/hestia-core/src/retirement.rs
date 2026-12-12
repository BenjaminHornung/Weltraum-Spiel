use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::ops::Bound::{Excluded, Included, Unbounded};

use rapier3d::math::{Pose, Vector};
use rapier3d::parry::bounding_volume::Aabb;
use rapier3d::parry::query::details::intersection_test_cuboid_cuboid;
use rapier3d::parry::shape::{Cuboid, Voxels};
use serde::Serialize;

use crate::material::Stock;
use crate::physics::local_meters;
use crate::rubble::ground::Ground;
use crate::sprengplatz::SIZE_CELLS;
use crate::structure::{CELL_METERS, Cell, Face, Terrain, Voxel, neighbors};
use crate::work::WorkBudget;

#[cfg(test)]
mod rubble_tests;

const CELL_SIZE: f32 = CELL_METERS as f32;
const PLACEMENT_RADIUS: i32 = 2;
pub(crate) const PLACEMENT_MARGIN: f32 = (PLACEMENT_RADIUS + 1) as f32 * CELL_SIZE;

#[derive(Default)]
struct ReadMap<T> {
    by_block: BTreeMap<Cell, BTreeMap<Cell, T>>,
}

impl<T: Copy> ReadMap<T> {
    fn insert_if_absent(&mut self, cell: Cell, value: T) -> bool {
        use std::collections::btree_map::Entry;
        match self.by_block.entry(cell.block()).or_default().entry(cell) {
            Entry::Vacant(entry) => {
                entry.insert(value);
                true
            }
            Entry::Occupied(_) => false,
        }
    }

    fn get(&self, cell: &Cell) -> Option<&T> {
        self.by_block.get(&cell.block())?.get(cell)
    }

    fn contains_key(&self, cell: &Cell) -> bool {
        self.get(cell).is_some()
    }

    fn contains_block(&self, block: Cell) -> bool {
        self.by_block.contains_key(&block)
    }

    fn next_in_block(&self, block: Cell, after: Option<Cell>) -> Option<(Cell, &T)> {
        let cells = self.by_block.get(&block)?;
        let next = match after {
            Some(cell) => cells.range((Excluded(cell), Unbounded)).next(),
            None => cells.first_key_value(),
        }?;
        Some((*next.0, next.1))
    }

    fn next_in_block_range(
        &self,
        block: Cell,
        after: Option<Cell>,
        range: Option<(Cell, Cell)>,
    ) -> Option<(Cell, &T)> {
        let Some((min_c, max_c)) = range else {
            return self.next_in_block(block, after);
        };
        if min_c > max_c {
            return None;
        }
        let cells = self.by_block.get(&block)?;
        let lower = match after {
            Some(cell) if cell >= max_c => return None,
            Some(cell) if cell >= min_c => Excluded(cell),
            _ => Included(min_c),
        };
        cells
            .range((lower, Included(max_c)))
            .find(|&(&cell, _)| in_cell_box(cell, min_c, max_c))
            .map(|(&cell, value)| (cell, value))
    }

    #[cfg(test)]
    fn iter(&self) -> impl Iterator<Item = (Cell, &T)> {
        self.by_block
            .values()
            .flat_map(|cells| cells.iter().map(|(&cell, value)| (cell, value)))
    }
}

#[derive(Default, serde::Serialize)]
pub(crate) struct CellDependencies {
    #[serde(skip)]
    terrain_reads: ReadMap<bool>,
    #[serde(skip)]
    rubble_reads: ReadMap<Option<u8>>,
    #[serde(skip)]
    landing_reads: ReadMap<bool>,
    #[serde(skip)]
    passage_reads: ReadMap<bool>,
    #[serde(skip)]
    body_reads: ReadMap<bool>,
    #[serde(skip)]
    writes: BTreeSet<Cell>,
    #[serde(skip)]
    reservation_delta: Vec<Cell>,
    #[serde(serialize_with = "serialize_map_entries")]
    terrain_revisions: BTreeMap<Cell, u64>,
    #[serde(serialize_with = "serialize_map_entries")]
    rubble_revisions: BTreeMap<Cell, u64>,
    #[serde(serialize_with = "serialize_map_entries")]
    landing_revisions: BTreeMap<Cell, u64>,
    #[serde(serialize_with = "serialize_map_entries")]
    body_revisions: BTreeMap<Cell, u64>,
    body_read_bounds: Option<(Cell, Cell)>,
    landing_read_bounds: Option<(Cell, Cell)>,
    body_read_context: Option<((u32, u32), usize)>,
    #[serde(serialize_with = "serialize_map_entries")]
    pending_cells: BTreeMap<(ReadKind, Cell), PendingReadCheck>,
    read_count: usize,
    read_digest: u64,
    write_count: usize,
    write_digest: u64,
}

impl CellDependencies {
    fn read_terrain(&mut self, cell: Cell, occupied: bool) {
        self.read_terrain_at(cell, occupied, 0);
    }

    fn read_terrain_at(&mut self, cell: Cell, occupied: bool, revision: u64) {
        let is_new = self.terrain_reads.insert_if_absent(cell, occupied);
        if is_new {
            self.note_read(0, cell, u64::from(occupied));
            self.terrain_revisions.entry(cell.block()).or_insert(revision);
        }
        self.reservation_delta.push(cell);
    }

    fn read_rubble(&mut self, cell: Cell, material: Option<u8>) {
        self.read_rubble_at(cell, material, 0);
    }

    fn read_rubble_at(&mut self, cell: Cell, material: Option<u8>, revision: u64) {
        let is_new = self.rubble_reads.insert_if_absent(cell, material);
        if is_new {
            self.note_read(1, cell, material.map_or(0, |id| u64::from(id) + 1));
            self.rubble_revisions.entry(cell.block()).or_insert(revision);
        }
        self.reservation_delta.push(cell);
    }

    fn read_landing_at(&mut self, cell: Cell, present: bool, revision: u64) {
        let is_new = self.landing_reads.insert_if_absent(cell, present);
        if is_new {
            self.note_read(2, cell, u64::from(present));
            self.landing_revisions.entry(cell.block()).or_insert(revision);
            extend_bounds(&mut self.landing_read_bounds, cell);
        }
        self.reservation_delta.push(cell);
    }

    fn read_passage(&mut self, cell: Cell, protected: bool, landing_revision: u64) {
        let is_new = self.passage_reads.insert_if_absent(cell, protected);
        if is_new {
            self.note_read(3, cell, u64::from(protected));
            // A new local landing column can protect this passage even when
            // there were no columns to query when the raster read it.
            self.landing_revisions.entry(cell.block()).or_insert(landing_revision);
            extend_bounds(&mut self.landing_read_bounds, cell);
        }
        self.reservation_delta.push(cell);
    }

    #[cfg(test)]
    pub(crate) fn read_terrain_cell(&mut self, cell: Cell, occupied: bool) {
        self.read_terrain(cell, occupied);
    }

    pub(crate) fn read_terrain_cell_at(&mut self, cell: Cell, occupied: bool, revision: u64) {
        self.read_terrain_at(cell, occupied, revision);
    }

    pub(crate) fn read_rubble_cell_at(&mut self, cell: Cell, material: Option<u8>, revision: u64) {
        self.read_rubble_at(cell, material, revision);
    }

    pub(crate) fn read_body_cell_at(&mut self, cell: Cell, occupied: bool, revision: u64) {
        let is_new = self.body_reads.insert_if_absent(cell, occupied);
        if is_new {
            self.note_read(4, cell, u64::from(occupied));
            self.body_revisions.entry(cell.block()).or_insert(revision);
            extend_bounds(&mut self.body_read_bounds, cell);
        }
        self.reservation_delta.push(cell);
    }

    pub(crate) fn set_body_read_context(&mut self, owner: (u32, u32), staged_prefix: usize) {
        let context = (owner, staged_prefix);
        if let Some(existing) = self.body_read_context {
            debug_assert_eq!(existing, context);
        } else {
            self.body_read_context = Some(context);
        }
    }

    pub(crate) fn body_read_context(&self) -> Option<((u32, u32), usize)> {
        self.body_read_context
    }

    pub(crate) fn write(&mut self, cell: Cell) {
        if self.writes.insert(cell) {
            self.write_count += 1;
            self.write_digest ^= dependency_fingerprint(0, cell, 0);
        }
        self.reservation_delta.push(cell);
    }

    fn note_read(&mut self, kind: u8, cell: Cell, value: u64) {
        self.read_count += 1;
        self.read_digest ^= dependency_fingerprint(kind, cell, value);
    }

    pub(crate) fn tracks_block(&self, kind: ReadKind, block: Cell) -> bool {
        match kind {
            ReadKind::Terrain => self.terrain_revisions.contains_key(&block),
            ReadKind::Rubble => self.rubble_revisions.contains_key(&block),
            ReadKind::Landing | ReadKind::Passage => self.landing_revisions.contains_key(&block),
            ReadKind::Body => self.body_revisions.contains_key(&block),
        }
    }

    pub(crate) fn next_body_read_block(
        &self,
        min: Cell,
        max: Cell,
        after: Option<Cell>,
    ) -> Option<Cell> {
        let next = match after {
            Some(after) => self.body_revisions.range((Excluded(after), Included(max))).next(),
            None => self.body_revisions.range(min..=max).next(),
        }?;
        Some(*next.0)
    }

    pub(crate) fn tracks_body_range(&self, min: Cell, max: Cell) -> bool {
        self.body_revisions.range(min..=max).next().is_some()
    }

    pub(crate) fn tracks_rubble_cell(&self, cell: Cell) -> bool {
        self.rubble_reads.contains_key(&cell)
    }

    pub(crate) fn tracks_body_cells(&self, min_cell: Cell, max_cell: Cell) -> bool {
        self.body_read_bounds.is_some_and(|bounds| boxes_overlap(bounds, (min_cell, max_cell)))
            && self.tracks_body_range(min_cell.block(), max_cell.block())
    }

    pub(crate) fn tracks_landing_cells(&self, block: Cell, min_cell: Cell, max_cell: Cell) -> bool {
        self.landing_revisions.contains_key(&block)
            && self.landing_read_bounds.is_some_and(|bounds| boxes_overlap(bounds, (min_cell, max_cell)))
    }

    #[cfg(test)]
    pub(crate) fn mark_changed_block(
        &mut self,
        kind: ReadKind,
        block: Cell,
        changed_revision: u64,
        current_revision: u64,
    ) {
        self.mark_changed_block_cells(kind, block, changed_revision, current_revision, None);
    }

    pub(crate) fn mark_changed_block_cells(
        &mut self,
        kind: ReadKind,
        block: Cell,
        changed_revision: u64,
        current_revision: u64,
        cell_range: Option<(Cell, Cell)>,
    ) {
        let snapshot = match kind {
            ReadKind::Terrain => self.terrain_revisions.get(&block),
            ReadKind::Rubble => self.rubble_revisions.get(&block),
            ReadKind::Landing | ReadKind::Passage => self.landing_revisions.get(&block),
            ReadKind::Body => self.body_revisions.get(&block),
        };
        if snapshot.is_none_or(|&snapshot| changed_revision <= snapshot) {
            return;
        }
        if let Some((min_c, max_c)) = cell_range {
            match kind {
                ReadKind::Body if !self.body_read_bounds.is_some_and(|b| boxes_overlap(b, (min_c, max_c))) => {
                    return;
                }
                ReadKind::Landing if !self.landing_read_bounds.is_some_and(|b| boxes_overlap(b, (min_c, max_c))) => {
                    return;
                }
                ReadKind::Rubble if min_c == max_c && !self.rubble_reads.contains_key(&min_c) => {
                    return;
                }
                _ => {}
            }
        }
        self.queue_block_check_range(kind, block, current_revision, cell_range);
        if kind == ReadKind::Landing && self.passage_reads.contains_block(block) {
            self.queue_block_check_range(ReadKind::Passage, block, current_revision, cell_range);
        }
    }

    fn queue_block_check_range(
        &mut self,
        kind: ReadKind,
        block: Cell,
        revision: u64,
        cell_range: Option<(Cell, Cell)>,
    ) {
        self.pending_cells
            .entry((kind, block))
            .and_modify(|pending| {
                let old_revision = pending.revision;
                let old_range = pending.cell_range;
                pending.cell_range = merge_cell_range(pending.cell_range, cell_range);
                pending.revision = pending.revision.max(revision);
                let reset_after = match (pending.after, cell_range) {
                    (None, _) => false,
                    (Some(_), None) => old_revision != pending.revision || old_range.is_some(),
                    (Some(after), Some((min_c, _))) => min_c <= after,
                };
                if reset_after {
                    pending.after = None;
                }
            })
            .or_insert(PendingReadCheck { revision, after: None, cell_range });
    }

    pub(crate) fn validate_slice(
        &mut self,
        terrain: &Terrain,
        loose: &Ground,
        mut body_occupied: impl FnMut(Cell) -> bool,
        revisions: DependencyRevisionSources<'_>,
        work: &mut WorkBudget,
    ) -> DependencyValidation {
        while let Some((&(kind, block), check)) = self.pending_cells.first_key_value() {
            let mut pending = *check;
            let current_revision = match kind {
                ReadKind::Terrain => (revisions.terrain)(block),
                ReadKind::Rubble => (revisions.rubble)(block),
                ReadKind::Landing | ReadKind::Passage => loose.landing_block_revision(block),
                ReadKind::Body => revisions.body_global,
            };
            if kind != ReadKind::Body && current_revision != pending.revision {
                pending.revision = current_revision;
                if pending.cell_range.is_none() {
                    pending.after = None;
                }
            }
            let Some((cell, expected)) =
                self.next_read_in_range(kind, block, pending.after, pending.cell_range)
            else {
                self.set_revision(kind, block, pending.revision);
                self.pending_cells.remove(&(kind, block));
                continue;
            };
            if !work.try_charge(1) {
                self.pending_cells.insert((kind, block), pending);
                return DependencyValidation::Pending;
            }
            if !self.matches_read(kind, cell, expected, terrain, loose, &mut body_occupied) {
                return DependencyValidation::Stale(kind);
            }
            pending.after = Some(cell);
            self.pending_cells.insert((kind, block), pending);
        }

        DependencyValidation::Valid
    }

    fn next_read_in_range(
        &self,
        kind: ReadKind,
        block: Cell,
        after: Option<Cell>,
        cell_range: Option<(Cell, Cell)>,
    ) -> Option<(Cell, ExpectedRead)> {
        fn next<T: Copy>(
            reads: &ReadMap<T>,
            block: Cell,
            after: Option<Cell>,
            cell_range: Option<(Cell, Cell)>,
        ) -> Option<(Cell, T)> {
            let next = reads.next_in_block_range(block, after, cell_range)?;
            Some((next.0, *next.1))
        }

        match kind {
            ReadKind::Terrain => next(&self.terrain_reads, block, after, cell_range)
                .map(|(cell, value)| (cell, ExpectedRead::Bool(value))),
            ReadKind::Rubble => next(&self.rubble_reads, block, after, cell_range)
                .map(|(cell, value)| (cell, ExpectedRead::Rubble(value))),
            ReadKind::Landing => next(&self.landing_reads, block, after, cell_range)
                .map(|(cell, value)| (cell, ExpectedRead::Bool(value))),
            ReadKind::Passage => next(&self.passage_reads, block, after, cell_range)
                .map(|(cell, value)| (cell, ExpectedRead::Bool(value))),
            ReadKind::Body => next(&self.body_reads, block, after, cell_range)
                .map(|(cell, value)| (cell, ExpectedRead::Bool(value))),
        }
    }

    fn matches_read(
        &self,
        kind: ReadKind,
        cell: Cell,
        expected: ExpectedRead,
        terrain: &Terrain,
        loose: &Ground,
        body_occupied: &mut impl FnMut(Cell) -> bool,
    ) -> bool {
        match kind {
            ReadKind::Terrain => terrain.contains(cell) == expected.bool(),
            ReadKind::Rubble => loose.material(cell) == expected.rubble(),
            ReadKind::Landing => loose.has_landing_anchor(cell) == expected.bool(),
            ReadKind::Passage => loose.protects_landing_passage(cell, terrain) == expected.bool(),
            ReadKind::Body => body_occupied(cell) == expected.bool(),
        }
    }

    fn set_revision(&mut self, kind: ReadKind, block: Cell, revision: u64) {
        match kind {
            ReadKind::Terrain => self.terrain_revisions.insert(block, revision),
            ReadKind::Rubble => self.rubble_revisions.insert(block, revision),
            ReadKind::Landing | ReadKind::Passage => self.landing_revisions.insert(block, revision),
            ReadKind::Body => self.body_revisions.insert(block, revision),
        };
    }

    pub(crate) fn take_reservation_delta(&mut self) -> Vec<Cell> {
        std::mem::take(&mut self.reservation_delta)
    }

    #[cfg(test)]
    pub(crate) fn matches(
        &self,
        terrain: &Terrain,
        loose: &Ground,
        mut body_occupied: impl FnMut(Cell) -> bool,
    ) -> bool {
        self.terrain_reads.iter().all(|(cell, expected)| terrain.contains(cell) == *expected)
            && self.rubble_reads.iter().all(|(cell, expected)| loose.material(cell) == *expected)
            && self.landing_reads.iter().all(|(cell, expected)| loose.has_landing_anchor(cell) == *expected)
            && self.passage_reads.iter().all(|(cell, expected)| {
                loose.protects_landing_passage(cell, terrain) == *expected
            })
            && self.body_reads.iter().all(|(cell, expected)| body_occupied(cell) == *expected)
    }

    #[cfg(test)]
    pub(crate) fn body_read(&self, cell: Cell) -> Option<bool> {
        self.body_reads.get(&cell).copied()
    }
}

#[derive(Clone, Copy)]
pub(crate) struct DependencyRevisionSources<'a> {
    pub terrain: &'a dyn Fn(Cell) -> u64,
    pub rubble: &'a dyn Fn(Cell) -> u64,
    pub body_global: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DependencyValidation {
    Valid,
    Stale(ReadKind),
    Pending,
}

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq, PartialOrd, Ord, serde::Serialize)]
pub(crate) enum ReadKind {
    Terrain,
    Rubble,
    Landing,
    Passage,
    Body,
}

#[derive(Clone, Copy, Debug, serde::Serialize)]
pub(crate) struct RevisionChange {
    pub kind: ReadKind,
    pub block: Cell,
    pub min_block: Cell,
    pub max_block: Cell,
    pub cell_range: Option<(Cell, Cell)>,
    pub body_id: Option<u32>,
    pub revision: u64,
}

#[derive(Clone, Copy, Hash, PartialEq, Eq)]
enum RevisionChangeKey {
    Block(ReadKind, Cell),
    Body(u32),
}

#[derive(Default, serde::Serialize)]
pub(crate) struct RevisionChangeJournal {
    #[serde(serialize_with = "serialize_map_entries")]
    entries: BTreeMap<u64, RevisionChange>,
    #[serde(skip)]
    pending_by_key: HashMap<RevisionChangeKey, u64>,
    next_sequence: u64,
}

#[derive(Default, serde::Serialize)]
pub(crate) struct RevisionChangeCursor {
    pending: Option<RevisionChange>,
    after: Option<Cell>,
}

impl RevisionChangeCursor {
    pub(crate) fn next(
        &mut self,
        journal: &mut RevisionChangeJournal,
        work: &mut WorkBudget,
        mut next_body_block: impl FnMut(RevisionChange, Option<Cell>) -> Option<Cell>,
    ) -> Result<Option<(RevisionChange, Cell)>, ()> {
        loop {
            if self.pending.is_none() {
                self.pending = journal.take_next(work)?;
                self.after = None;
                if self.pending.is_none() {
                    return Ok(None);
                }
            }
            let change = self.pending.unwrap();
            if change.kind != ReadKind::Body {
                self.pending = None;
                self.after = None;
                return Ok(Some((change, change.block)));
            }
            let Some(block) = next_body_block(change, self.after) else {
                self.pending = None;
                self.after = None;
                continue;
            };
            if !work.try_charge(1) {
                return Err(());
            }
            self.after = Some(block);
            return Ok(Some((change, block)));
        }
    }
}

impl RevisionChangeJournal {
    #[cfg(test)]
    pub(crate) fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub(crate) fn record(&mut self, kind: ReadKind, block: Cell, revision: u64) {
        let key = RevisionChangeKey::Block(kind, block);
        if let Some(&sequence) = self.pending_by_key.get(&key) {
            if let Some(change) = self.entries.get_mut(&sequence) {
                change.cell_range = None;
                change.revision = change.revision.max(revision);
                return;
            }
        }
        let sequence = self.next_sequence;
        self.next_sequence = self.next_sequence.checked_add(1).expect("retirement revision journal sequence");
        self.entries.insert(sequence, RevisionChange {
            kind, block, min_block: block, max_block: block, cell_range: None, body_id: None, revision,
        });
        self.pending_by_key.insert(key, sequence);
    }

    pub(crate) fn record_cell_range(
        &mut self,
        kind: ReadKind,
        block: Cell,
        min_cell: Cell,
        max_cell: Cell,
        revision: u64,
    ) {
        let range = Some((min_cell, max_cell));
        let key = RevisionChangeKey::Block(kind, block);
        if let Some(&sequence) = self.pending_by_key.get(&key) {
            if let Some(change) = self.entries.get_mut(&sequence) {
                change.cell_range = merge_cell_range(change.cell_range, range);
                change.revision = change.revision.max(revision);
                return;
            }
        }
        let sequence = self.next_sequence;
        self.next_sequence = self.next_sequence.checked_add(1).expect("retirement revision journal sequence");
        self.entries.insert(sequence, RevisionChange {
            kind,
            block,
            min_block: block,
            max_block: block,
            cell_range: range,
            body_id: None,
            revision,
        });
        self.pending_by_key.insert(key, sequence);
    }

    #[cfg(test)]
    pub(crate) fn record_body(
        &mut self,
        body_id: u32,
        min_block: Cell,
        max_block: Cell,
        revision: u64,
    ) {
        let key = RevisionChangeKey::Body(body_id);
        if let Some(&sequence) = self.pending_by_key.get(&key) {
            if let Some(change) = self.entries.get_mut(&sequence) {
                change.min_block = Cell(std::array::from_fn(|axis| change.min_block.0[axis].min(min_block.0[axis])));
                change.max_block = Cell(std::array::from_fn(|axis| change.max_block.0[axis].max(max_block.0[axis])));
                change.cell_range = None;
                change.revision = change.revision.max(revision);
                return;
            }
        }
        let sequence = self.next_sequence;
        self.next_sequence = self.next_sequence.checked_add(1).expect("retirement revision journal sequence");
        self.entries.insert(sequence, RevisionChange {
            kind: ReadKind::Body,
            block: min_block,
            min_block,
            max_block,
            cell_range: None,
            body_id: Some(body_id),
            revision,
        });
        self.pending_by_key.insert(key, sequence);
    }

    pub(crate) fn record_body_cells(
        &mut self,
        body_id: u32,
        min_cell: Cell,
        max_cell: Cell,
        revision: u64,
    ) {
        let min_block = min_cell.block();
        let max_block = max_cell.block();
        let range = Some((min_cell, max_cell));
        let key = RevisionChangeKey::Body(body_id);
        if let Some(&sequence) = self.pending_by_key.get(&key) {
            if let Some(change) = self.entries.get_mut(&sequence) {
                change.min_block = Cell(std::array::from_fn(|axis| change.min_block.0[axis].min(min_block.0[axis])));
                change.max_block = Cell(std::array::from_fn(|axis| change.max_block.0[axis].max(max_block.0[axis])));
                change.cell_range = merge_cell_range(change.cell_range, range);
                change.revision = change.revision.max(revision);
                return;
            }
        }
        let sequence = self.next_sequence;
        self.next_sequence = self.next_sequence.checked_add(1).expect("retirement revision journal sequence");
        self.entries.insert(sequence, RevisionChange {
            kind: ReadKind::Body,
            block: min_block,
            min_block,
            max_block,
            cell_range: range,
            body_id: Some(body_id),
            revision,
        });
        self.pending_by_key.insert(key, sequence);
    }

    pub(crate) fn take_next(&mut self, work: &mut WorkBudget) -> Result<Option<RevisionChange>, ()> {
        let Some((&sequence, _)) = self.entries.first_key_value() else { return Ok(None) };
        if !work.try_charge(1) {
            return Err(());
        }
        let change = self.entries.pop_first().expect("front revision change exists").1;
        let key = change.body_id.map_or_else(
            || RevisionChangeKey::Block(change.kind, change.block),
            RevisionChangeKey::Body,
        );
        self.pending_by_key.remove(&key);
        debug_assert_eq!(sequence < self.next_sequence, true);
        Ok(Some(change))
    }
}

#[derive(Clone, Copy, serde::Serialize)]
struct PendingReadCheck {
    revision: u64,
    after: Option<Cell>,
    cell_range: Option<(Cell, Cell)>,
}

fn in_cell_box(cell: Cell, min: Cell, max: Cell) -> bool {
    (0..3).all(|axis| min.0[axis] <= cell.0[axis] && cell.0[axis] <= max.0[axis])
}

fn boxes_overlap(a: (Cell, Cell), b: (Cell, Cell)) -> bool {
    (0..3).all(|axis| a.0.0[axis] <= b.1.0[axis] && b.0.0[axis] <= a.1.0[axis])
}

fn extend_bounds(bounds: &mut Option<(Cell, Cell)>, cell: Cell) {
    match bounds {
        Some((min, max)) => {
            for axis in 0..3 {
                min.0[axis] = min.0[axis].min(cell.0[axis]);
                max.0[axis] = max.0[axis].max(cell.0[axis]);
            }
        }
        None => *bounds = Some((cell, cell)),
    }
}

fn merge_cell_range(a: Option<(Cell, Cell)>, b: Option<(Cell, Cell)>) -> Option<(Cell, Cell)> {
    match (a, b) {
        (None, _) | (_, None) => None,
        (Some((min_a, max_a)), Some((min_b, max_b))) => Some((
            Cell(std::array::from_fn(|axis| min_a.0[axis].min(min_b.0[axis]))),
            Cell(std::array::from_fn(|axis| max_a.0[axis].max(max_b.0[axis]))),
        )),
    }
}

#[derive(Clone, Copy)]
enum ExpectedRead {
    Bool(bool),
    Rubble(Option<u8>),
}

impl ExpectedRead {
    fn bool(self) -> bool { matches!(self, Self::Bool(true)) }
    fn rubble(self) -> Option<u8> { if let Self::Rubble(value) = self { value } else { None } }
}

fn dependency_fingerprint(kind: u8, cell: Cell, value: u64) -> u64 {
    let coordinates = cell.0.into_iter().fold(0x9e37_79b9_7f4a_7c15, |state, coordinate| {
        (state ^ coordinate as u32 as u64).wrapping_mul(0xbf58_476d_1ce4_e5b9)
    });
    (coordinates ^ value ^ u64::from(kind)).wrapping_mul(0x94d0_49bb_1331_11eb)
}

fn serialize_map_entries<K: Serialize, V: Serialize, S: serde::Serializer>(
    map: &BTreeMap<K, V>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    map.iter().collect::<Vec<_>>().serialize(serializer)
}

pub(crate) struct Blocker<'a> {
    pub world_bounds: Aabb,
    pub world_to_local: Pose,
    pub voxels: &'a Voxels,
    pub tolerance: f32,
}

impl Blocker<'_> {
    pub(crate) fn overlaps(&self, cell: Cell) -> bool {
        let min = local_meters(cell, Cell([0; 3]));
        let max = min + Vector::splat(CELL_SIZE);
        if !(0..3).all(|axis| {
            min[axis] + self.tolerance < self.world_bounds.maxs[axis]
                && self.world_bounds.mins[axis] + self.tolerance < max[axis]
        }) {
            return false;
        }
        // The enclosing box is only a search bound. Empty space in a jagged
        // fragment must stay available for a neighbor's returned cells.
        let local_bounds = Aabb::new(min, max).transform_by(&self.world_to_local);
        let mut candidate = self.world_to_local * Pose::from_translation((min + max) * 0.5);
        let center = candidate.translation;
        let placed = Cuboid::new(Vector::splat(CELL_SIZE * 0.5 - self.tolerance));
        let occupied = Cuboid::new(Vector::splat(CELL_SIZE * 0.5));
        self.voxels
            .voxels_intersecting_local_aabb(&local_bounds)
            .any(|voxel| {
                candidate.translation = center - voxel.center;
                intersection_test_cuboid_cuboid(&candidate, &occupied, &placed)
            })
    }
}

#[derive(serde::Serialize)]
pub(crate) struct Placement {
    pub terrain: Vec<Voxel>,
    pub released_faces: Vec<Face>,
    pub particles: Vec<Voxel>,
    pub no_room_cells: usize,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub rubble: Vec<RubbleReturn>,
}

#[derive(Clone, Copy, Serialize)]
pub(crate) enum RubbleReturn {
    // The free cell retains its transformed center before its first flight step.
    Fall { material_id: u8, position_m: [f32; 3] },
    // The occupied target is the origin of the normal resumable deposit search.
    Deposit(Voxel),
}

pub(crate) fn rasterize(
    source: &[Voxel],
    released_faces: &BTreeSet<Face>,
    source_origin: Cell,
    pose: Pose,
    terrain: &Terrain,
    blockers: &[Blocker<'_>],
) -> Placement {
    Rasterization::default()
        .advance(
            source,
            released_faces,
            source_origin,
            pose,
            terrain,
            &HashSet::new(),
            blockers,
            &mut WorkBudget::new(usize::MAX),
        )
        .unwrap()
}

#[derive(serde::Serialize, Default)]
pub(crate) struct Rasterization {
    #[serde(serialize_with = "crate::checksum::sorted_map")]
    source_at: HashMap<Cell, Cell>,
    released_faces: Vec<Face>,
    proposed: Vec<Voxel>,
    rejected: Vec<Voxel>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    rubble: Vec<RubbleReturn>,
    placed: Vec<Voxel>,
    #[serde(serialize_with = "crate::checksum::sorted_set")]
    supported: HashSet<Cell>,
    stack: Vec<Cell>,
    processed: usize,
    support_seed: usize,
    checked: usize,
    no_room: usize,
    shaft_exit: ShaftExit,
    #[serde(skip_serializing_if = "Option::is_none")]
    pending_floor_fall: Option<UnderfloorFall>,
    dependencies: CellDependencies,
}

#[derive(Clone, Copy, serde::Serialize)]
struct UnderfloorFall {
    material_id: u8,
    position_m: [f32; 3],
    x: i32,
    z: i32,
    next_y: i32,
}

#[derive(Default, serde::Serialize)]
struct ShaftExit {
    charged_voxel: bool,
    side: usize,
    next_y: Option<i32>,
}

impl ShaftExit {
    fn advance(
        &mut self,
        Cell([x, y, z]): Cell,
        queries: &mut CellQueries<'_>,
        budget: &mut WorkBudget,
    ) -> Option<bool> {
        const SIDES: [(i32, i32); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];
        while let Some(&(dx, dz)) = SIDES.get(self.side) {
            let (ax, az) = (x + dx, z + dz);
            let anchor = Cell([ax, y, az]);
            if self.next_y.is_none() {
                if !queries.landing_anchor(anchor) {
                    self.side += 1;
                    continue;
                }
                if !budget.try_charge(1) {
                    return None;
                }
                let wall = |(sx, sz), queries: &mut CellQueries<'_>| {
                    (sx, sz) == (-dx, -dz) || queries.fixed(Cell([ax + sx, y, az + sz]))
                };
                if queries.fixed(anchor)
                    || (y > 0 && !queries.fixed(anchor.offset(1, -1)))
                    || !SIDES.into_iter().all(|side| wall(side, queries))
                {
                    self.side += 1;
                    continue;
                }
                self.next_y = Some(y + 1);
            }
            while let Some(level) = self.next_y {
                if level >= SIZE_CELLS[1] {
                    break;
                }
                if !budget.try_charge(1) {
                    return None;
                }
                if queries.fixed(Cell([ax, level, az])) {
                    return Some(true);
                }
                if SIDES.into_iter().any(|(sx, sz)| !queries.fixed(Cell([ax + sx, level, az + sz]))) {
                    break;
                }
                self.next_y = Some(level + 1);
            }
            self.next_y = None;
            self.side += 1;
        }
        Some(false)
    }
}

struct CellQueries<'a> {
    terrain: &'a Terrain,
    staged: &'a HashSet<Cell>,
    loose: Option<&'a Ground>,
    dependencies: &'a mut CellDependencies,
    revisions: Option<DependencyRevisionSources<'a>>,
}

impl CellQueries<'_> {
    fn body_occupied(&mut self, cell: Cell, blockers: &[Blocker<'_>]) -> bool {
        let occupied = blockers.iter().any(|blocker| blocker.overlaps(cell));
        let revision = self.revisions.map_or(0, |revisions| revisions.body_global);
        self.dependencies.read_body_cell_at(cell, occupied, revision);
        occupied
    }

    fn fixed(&mut self, cell: Cell) -> bool {
        let occupied = self.terrain.contains(cell);
        if let Some(revisions) = self.revisions {
            self.dependencies.read_terrain_at(cell, occupied, (revisions.terrain)(cell.block()));
        } else {
            self.dependencies.read_terrain(cell, occupied);
        }
        occupied || self.staged.contains(&cell)
    }

    fn rubble_material(&mut self, cell: Cell) -> Option<u8> {
        let material = self.loose.and_then(|ground| ground.material(cell));
        if self.loose.is_some() {
            if let Some(revisions) = self.revisions {
                self.dependencies.read_rubble_at(cell, material, (revisions.rubble)(cell.block()));
            } else {
                self.dependencies.read_rubble(cell, material);
            }
        }
        material
    }

    fn landing_anchor(&mut self, cell: Cell) -> bool {
        let present = self.loose.is_some_and(|ground| ground.has_landing_anchor(cell));
        if self.loose.is_some() {
            self.dependencies.read_landing_at(
                cell,
                present,
                self.loose.map_or(0, |ground| ground.landing_block_revision(cell.block())),
            );
        }
        present
    }

    fn protects_landing_passage(&mut self, cell: Cell) -> bool {
        let Some(ground) = self.loose else { return false };
        let Cell([x, y, z]) = cell;
        let mut protected = false;
        if ground.has_landing_columns() {
            'columns: for (dx, dz) in [(0, 0), (-1, 0), (1, 0), (0, -1), (0, 1)] {
                let (Some(ax), Some(az)) = (x.checked_add(dx), z.checked_add(dz)) else { continue };
                if dx != 0 || dz != 0 {
                    let Some(top_y) = y.checked_add(1) else { continue };
                    let top = Cell([ax, top_y, az]);
                    let occupied = self.terrain.contains(top);
                    self.dependencies.read_terrain_at(
                        top,
                        occupied,
                        self.revisions.map_or(0, |revisions| (revisions.terrain)(top.block())),
                    );
                    if !occupied {
                        continue;
                    }
                }
                let mut anchor = None;
                for level in (y.saturating_sub(crate::structure::WIDTH)..=y).rev() {
                    let anchor_cell = Cell([ax, level, az]);
                    let present = ground.has_landing_anchor(anchor_cell);
                    self.dependencies.read_landing_at(
                        anchor_cell,
                        present,
                        ground.landing_block_revision(anchor_cell.block()),
                    );
                    if present {
                        anchor = Some(level);
                        break;
                    }
                }
                let Some(anchor) = anchor else { continue };
                for level in anchor..y {
                    let above = Cell([ax, level + 1, az]);
                    let occupied = self.terrain.contains(above);
                    self.dependencies.read_terrain_at(
                        above,
                        occupied,
                        self.revisions.map_or(0, |revisions| (revisions.terrain)(above.block())),
                    );
                    if occupied {
                        continue 'columns;
                    }
                }
                protected = true;
                break;
            }
        }
        self.dependencies.read_passage(
            cell,
            protected,
            ground.landing_block_revision(cell.block()),
        );
        protected
    }
}

impl Rasterization {
    pub(crate) fn advance(
        &mut self,
        source: &[Voxel],
        source_faces: &BTreeSet<Face>,
        origin: Cell,
        pose: Pose,
        terrain: &Terrain,
        staged: &HashSet<Cell>,
        blockers: &[Blocker<'_>],
        budget: &mut WorkBudget,
    ) -> Option<Placement> {
        let mut dependencies = std::mem::take(&mut self.dependencies);
        let result = self.advance_inner(
            source, source_faces, origin, pose, terrain, staged, None, blockers, None, None, budget, &mut dependencies,
        );
        self.dependencies = dependencies;
        result
    }

    #[cfg(test)]
    pub(crate) fn advance_with_rubble(
        &mut self,
        source: &[Voxel],
        source_faces: &BTreeSet<Face>,
        origin: Cell,
        pose: Pose,
        terrain: &Terrain,
        staged: &HashSet<Cell>,
        loose: &Ground,
        blockers: &[Blocker<'_>],
        budget: &mut WorkBudget,
    ) -> Option<Placement> {
        self.advance_with_rubble_and_floor(
            source, source_faces, origin, pose, terrain, staged, loose, blockers,
            |_| true, budget,
        )
    }

    pub(crate) fn advance_with_rubble_and_floor(
        &mut self,
        source: &[Voxel],
        source_faces: &BTreeSet<Face>,
        origin: Cell,
        pose: Pose,
        terrain: &Terrain,
        staged: &HashSet<Cell>,
        loose: &Ground,
        blockers: &[Blocker<'_>],
        floor_column: impl Fn(Cell) -> bool,
        budget: &mut WorkBudget,
    ) -> Option<Placement> {
        let mut dependencies = std::mem::take(&mut self.dependencies);
        let result = self.advance_inner(
            source, source_faces, origin, pose, terrain, staged, Some(loose), blockers,
            None, Some(&floor_column), budget, &mut dependencies,
        );
        self.dependencies = dependencies;
        result
    }

    #[cfg(test)]
    pub(crate) fn advance_with_rubble_revisions(
        &mut self,
        source: &[Voxel],
        source_faces: &BTreeSet<Face>,
        origin: Cell,
        pose: Pose,
        terrain: &Terrain,
        staged: &HashSet<Cell>,
        loose: &Ground,
        blockers: &[Blocker<'_>],
        revisions: DependencyRevisionSources<'_>,
        budget: &mut WorkBudget,
    ) -> Option<Placement> {
        self.advance_with_rubble_revisions_and_floor(
            source, source_faces, origin, pose, terrain, staged, loose, blockers,
            revisions, |_| true, budget,
        )
    }

    pub(crate) fn advance_with_rubble_revisions_and_floor(
        &mut self,
        source: &[Voxel],
        source_faces: &BTreeSet<Face>,
        origin: Cell,
        pose: Pose,
        terrain: &Terrain,
        staged: &HashSet<Cell>,
        loose: &Ground,
        blockers: &[Blocker<'_>],
        revisions: DependencyRevisionSources<'_>,
        floor_column: impl Fn(Cell) -> bool,
        budget: &mut WorkBudget,
    ) -> Option<Placement> {
        let mut dependencies = std::mem::take(&mut self.dependencies);
        let result = self.advance_inner(
            source, source_faces, origin, pose, terrain, staged, Some(loose), blockers,
            Some(revisions), Some(&floor_column), budget, &mut dependencies,
        );
        self.dependencies = dependencies;
        result
    }

    pub(crate) fn take_dependencies(&mut self) -> CellDependencies {
        std::mem::take(&mut self.dependencies)
    }

    pub(crate) fn dependencies_mut(&mut self) -> &mut CellDependencies {
        &mut self.dependencies
    }

    pub(crate) fn set_body_read_context(&mut self, owner: (u32, u32), staged_prefix: usize) {
        self.dependencies.set_body_read_context(owner, staged_prefix);
    }

    pub(crate) fn dependencies(&self) -> &CellDependencies {
        &self.dependencies
    }

    pub(crate) fn take_reservation_delta(&mut self) -> Vec<Cell> {
        self.dependencies.take_reservation_delta()
    }

    fn advance_inner(
        &mut self,
        source: &[Voxel],
        source_faces: &BTreeSet<Face>,
        origin: Cell,
        pose: Pose,
        terrain: &Terrain,
        staged: &HashSet<Cell>,
        loose: Option<&Ground>,
        blockers: &[Blocker<'_>],
        revisions: Option<DependencyRevisionSources<'_>>,
        floor_column: Option<&dyn Fn(Cell) -> bool>,
        budget: &mut WorkBudget,
        dependencies: &mut CellDependencies,
    ) -> Option<Placement> {
        let mut queries = CellQueries { terrain, staged, loose, dependencies, revisions };
        let world_center = |cell| pose * (local_meters(cell, origin) + Vector::splat(0.5 * CELL_SIZE));
        if self.pending_floor_fall.is_some() {
            let remnant = self.advance_pending_floor_fall(&mut queries, budget)?;
            self.rubble.push(remnant);
        }
        while let Some(&voxel) = source.get(self.processed) {
            let passage_check = usize::from(
                self.processed.is_multiple_of(4) && loose.is_some_and(Ground::has_landing_columns),
            );
            if !self.shaft_exit.charged_voxel && !budget.try_charge(2 + blockers.len().min(6).div_ceil(3) + passage_check) {
                return None;
            }
            self.shaft_exit.charged_voxel = true;
            let center = world_center(voxel.cell);
            let keep_shaft_exit = match (loose, preferred_cell(center)) {
                (Some(ground), Some(cell)) if ground.has_landing_columns() && inside_terrain(cell) => {
                    let fixed = queries.fixed(cell);
                    let material = queries.rubble_material(cell);
                    if !fixed && !self.source_at.contains_key(&cell) && material.is_none() {
                        self.shaft_exit.advance(cell, &mut queries, budget)?
                    } else {
                        false
                    }
                }
                _ => false,
            };
            self.shaft_exit = ShaftExit::default();
            self.processed += 1;
            let cell = if loose.is_some() {
                let Some(cell) = preferred_cell(center) else {
                    self.rejected.push(voxel);
                    self.no_room += 1;
                    continue;
                };
                let occupied = queries.fixed(cell);
                let loose_material = queries.rubble_material(cell);
                let protects_passage = queries.protects_landing_passage(cell);
                if occupied || loose_material.is_some() || keep_shaft_exit || protects_passage
                    || self.source_at.contains_key(&cell)
                {
                    self.rubble.push(RubbleReturn::Deposit(Voxel { cell, ..voxel }));
                    self.no_room += 1;
                    continue;
                }
                if queries.body_occupied(cell, blockers) {
                    self.rubble.push(RubbleReturn::Deposit(Voxel { cell, ..voxel }));
                    self.no_room += 1;
                    continue;
                }
                if !inside_terrain(cell) {
                    let remnant = self.queue_floor_fall(voxel.material_id, center, &mut queries, budget)?;
                    self.rubble.push(remnant);
                    continue;
                }
                cell
            } else {
                let Some(cell) = nearest_free(center, |cell| queries.fixed(cell), &self.source_at, blockers) else {
                    self.rejected.push(voxel);
                    self.no_room += 1;
                    continue;
                };
                cell
            };
            self.source_at.insert(cell, voxel.cell);
            self.proposed.push(Voxel { cell, ..voxel });
        }
        // Trace the load path into terrain or a lower, already rasterized
        // member of the same batch before publishing any part of the batch.
        while let Some(voxel) = self.proposed.get(self.support_seed) {
            if !budget.try_charge(1) {
                return None;
            }
            self.support_seed += 1;
            let cell = voxel.cell;
            if (cell.0[1] == 0 && floor_column.is_none_or(|contains| contains(cell)))
                || neighbors(cell).any(|(neighbor, _)| queries.fixed(neighbor))
            {
                self.supported.insert(cell);
                self.stack.push(cell);
            }
        }
        // Once all proposals are supported, the unused frontier is immaterial.
        while self.supported.len() < self.proposed.len() {
            let Some(&cell) = self.stack.last() else { break };
            if !budget.try_charge(1) {
                return None;
            }
            self.stack.pop();
            for (neighbor, _) in neighbors(cell) {
                if self.source_at.contains_key(&neighbor) && self.supported.insert(neighbor) {
                    self.stack.push(neighbor);
                }
            }
        }
        self.stack.clear();
        while let Some(&voxel) = self.proposed.get(self.checked) {
            if !budget.try_charge(3) {
                return None;
            }
            self.checked += 1;
            if self.supported.contains(&voxel.cell) {
                self.placed.push(voxel);
                queries.dependencies.write(voxel.cell);
                let source = self.source_at[&voxel.cell];
                for (neighbor, face) in neighbors(voxel.cell) {
                    let release = if queries.fixed(neighbor) {
                        // Contact with an older body or the ground transmits no tensile bond.
                        true
                    } else if face.lower == voxel.cell && self.supported.contains(&neighbor) {
                        let old_face = Face::between(source, self.source_at[&neighbor]);
                        old_face.is_none_or(|old| source_faces.contains(&old))
                    } else {
                        false
                    };
                    if release {
                        self.released_faces.push(face);
                        queries.dependencies.write(face.lower);
                        queries.dependencies.write(face.upper());
                    }
                }
            } else if loose.is_some() {
                let remnant = self.queue_floor_fall(
                    voxel.material_id,
                    world_center(self.source_at[&voxel.cell]),
                    &mut queries,
                    budget,
                )?;
                self.rubble.push(remnant);
            } else {
                self.rejected.push(Voxel {
                    cell: self.source_at[&voxel.cell],
                    ..voxel
                });
            }
        }
        Some(Placement {
            terrain: std::mem::take(&mut self.placed),
            released_faces: std::mem::take(&mut self.released_faces),
            particles: std::mem::take(&mut self.rejected),
            no_room_cells: self.no_room,
            rubble: std::mem::take(&mut self.rubble),
        })
    }

    fn queue_floor_fall(
        &mut self,
        material_id: u8,
        position: Vector,
        queries: &mut CellQueries<'_>,
        budget: &mut WorkBudget,
    ) -> Option<RubbleReturn> {
        let Some(cell) = preferred_cell(position).filter(|cell| cell.0[1] < 0) else {
            return Some(RubbleReturn::Fall { material_id, position_m: position.to_array() });
        };
        self.pending_floor_fall = Some(UnderfloorFall {
            material_id,
            position_m: position.to_array(),
            x: cell.0[0],
            z: cell.0[2],
            next_y: 0,
        });
        self.advance_pending_floor_fall(queries, budget)
    }

    fn advance_pending_floor_fall(
        &mut self,
        queries: &mut CellQueries<'_>,
        budget: &mut WorkBudget,
    ) -> Option<RubbleReturn> {
        loop {
            let scan = *self.pending_floor_fall.as_ref()?;
            if scan.next_y >= SIZE_CELLS[1] {
                self.pending_floor_fall = None;
                return Some(RubbleReturn::Deposit(Voxel {
                    cell: Cell([scan.x, SIZE_CELLS[1], scan.z]),
                    material_id: scan.material_id,
                }));
            }
            if !budget.try_charge(1) {
                return None;
            }
            let cell = Cell([scan.x, scan.next_y, scan.z]);
            if queries.fixed(cell) {
                self.pending_floor_fall.as_mut().unwrap().next_y += 1;
                continue;
            }
            self.pending_floor_fall = None;
            return Some(if scan.next_y == 0 {
                RubbleReturn::Fall { material_id: scan.material_id, position_m: scan.position_m }
            } else {
                RubbleReturn::Deposit(Voxel { cell, material_id: scan.material_id })
            });
        }
    }
}

fn preferred_cell(position: Vector) -> Option<Cell> {
    position.is_finite().then(|| Cell(
        (position / CELL_SIZE).floor().to_array().map(|value| value as i32),
    ))
}

fn inside_terrain(cell: Cell) -> bool {
    cell.0.into_iter().zip(SIZE_CELLS).all(|(value, size)| (0..size).contains(&value))
}

fn nearest_free(
    position: Vector,
    mut fixed: impl FnMut(Cell) -> bool,
    occupied: &HashMap<Cell, Cell>,
    blockers: &[Blocker<'_>],
) -> Option<Cell> {
    let preferred = preferred_cell(position)?;
    if preferred
        .0
        .into_iter()
        .zip(SIZE_CELLS)
        .any(|(value, size)| !(-PLACEMENT_RADIUS..size + PLACEMENT_RADIUS).contains(&value))
    {
        return None;
    }
    let mut has_room = |cell: Cell| {
        inside_terrain(cell) && !fixed(cell)
            && !occupied.contains_key(&cell)
    };
    let clear_of_bodies = |cell| !blockers.iter().any(|blocker| blocker.overlaps(cell));
    if has_room(preferred) && clear_of_bodies(preferred) {
        return Some(preferred);
    }
    let [x, y, z] = preferred.0;
    let mut best: Option<(Cell, f32)> = None;
    for dz in -PLACEMENT_RADIUS..=PLACEMENT_RADIUS {
        let radius_y = PLACEMENT_RADIUS - dz.abs();
        for dy in -radius_y..=radius_y {
            let radius_x = radius_y - dy.abs();
            for dx in -radius_x..=radius_x {
                let cell = Cell([x + dx, y + dy, z + dz]);
                if cell == preferred || !has_room(cell) {
                    continue;
                }
                let center = local_meters(cell, Cell([0; 3])) + Vector::splat(0.5 * CELL_SIZE);
                let distance = (center - position).length_squared();
                // Only a candidate that can win needs the exact voxel overlap test.
                if best.is_none_or(|(old, old_distance)| {
                    distance.total_cmp(&old_distance)
                        .then_with(|| cell.order_zyx().cmp(&old.order_zyx()))
                        .is_lt()
                }) && clear_of_bodies(cell) {
                    best = Some((cell, distance));
                }
            }
        }
    }
    best.map(|(cell, _)| cell)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::structure::cells;
    use rapier3d::math::{IVector, Rotation};

    #[test]
    fn a_single_anchor_proves_the_connected_raster_without_revisiting_all_seeds() {
        let anchor = Cell([4, 0, 4]);
        let mut terrain = Terrain::default();
        terrain.insert(Voxel { cell: anchor, material_id: 1 });
        let supported: Vec<_> = (4..68)
            .map(|x| Voxel { cell: Cell([x, 1, 4]), material_id: 1 })
            .collect();
        let floating = Voxel { cell: Cell([120, 2, 4]), material_id: 1 };
        let rasterize_sliced = |members: &[Voxel]| {
            let mut raster = Rasterization::default();
            let mut spent = 0;
            for _ in 0..members.len() * 7 {
                let mut work = WorkBudget::new(7);
                let result = raster.advance(
                    members, &BTreeSet::new(), Cell([0; 3]), Pose::IDENTITY, &terrain,
                    &HashSet::new(), &[], &mut work,
                );
                spent += work.used();
                if let Some(result) = result {
                    return (result, spent);
                }
            }
            panic!("raster failed to finish in bounded slices");
        };
        let (placement, spent) = rasterize_sliced(&supported);
        assert_eq!(placement.terrain, supported);
        assert!(placement.particles.is_empty());
        assert_eq!(placement.released_faces, [Face { lower: anchor, axis: 1 }]);
        assert!(spent < supported.len() * 7, "the exhaustive seed/flood passes cost seven units per cell");

        let mut mixed = supported.clone();
        mixed.push(floating);
        let (placement, _) = rasterize_sliced(&mixed);
        assert_eq!(placement.terrain, supported);
        assert_eq!(placement.particles, [floating]);
    }

    fn exhaustive_nearest(
        position: Vector,
        fixed: impl Fn(Cell) -> bool,
        occupied: &HashMap<Cell, Cell>,
        blockers: &[Blocker<'_>],
    ) -> Option<Cell> {
        let preferred = Cell((position / CELL_SIZE).floor().to_array().map(|value| value as i32));
        let available = |cell: Cell| {
            cell.0.into_iter().zip(SIZE_CELLS).all(|(value, size)| (0..size).contains(&value))
                && !fixed(cell)
                && !occupied.contains_key(&cell)
                && !blockers.iter().any(|blocker| blocker.overlaps(cell))
        };
        if available(preferred) {
            return Some(preferred);
        }
        let distance = |cell| {
            let center = local_meters(cell, Cell([0; 3])) + Vector::splat(0.5 * CELL_SIZE);
            (center - position).length_squared()
        };
        cells(
            Cell(preferred.0.map(|axis| axis - PLACEMENT_RADIUS)),
            Cell([PLACEMENT_RADIUS * 2 + 1; 3]),
        )
        .filter(|cell| {
            cell.0.into_iter().zip(preferred.0).map(|(a, b)| (a - b).abs()).sum::<i32>()
                <= PLACEMENT_RADIUS
        })
        .filter(|&cell| available(cell))
        .min_by(|&a, &b| distance(a).total_cmp(&distance(b)).then_with(|| a.order_zyx().cmp(&b.order_zyx())))
    }

    #[test]
    fn nearest_candidate_matches_exhaustive_search_with_ties_and_rotated_blockers() {
        let position = |cell, offset: Vector| local_meters(cell, Cell([0; 3])) + offset * CELL_SIZE;
        let preferred = Cell([8, 1, 8]);
        let center = position(preferred, Vector::splat(0.5));
        let occupied = HashMap::from([(Cell([9, 1, 8]), preferred), (Cell([8, 1, 9]), preferred)]);
        assert_eq!(
            nearest_free(center, |cell| cell == preferred, &occupied, &[]),
            Some(Cell([8, 1, 7])),
            "equal distances use z/y/x ordering",
        );
        assert_eq!(nearest_free(center, |_| true, &occupied, &[]), None);

        let shape = Voxels::new(
            Vector::splat(CELL_SIZE),
            &[IVector::ZERO, IVector::X, IVector::Z, IVector::Y + IVector::Z],
        );
        for radians in [0.0, 0.41, -0.89] {
            let pose = Pose::from_parts(
                position(preferred, Vector::new(0.08, 0.1, 0.13)),
                Rotation::from_rotation_y(radians) * Rotation::from_rotation_x(0.22),
            );
            let blockers = [Blocker {
                world_bounds: Aabb::new(Vector::ZERO, Vector::splat(2.0 * CELL_SIZE)).transform_by(&pose),
                world_to_local: pose.inverse(),
                voxels: &shape,
                tolerance: 0.001,
            }];
            assert!(blockers[0].overlaps(preferred));
            let fixed = |cell: Cell| cell.0[1] == 0 || cell == Cell([7, 1, 8]);
            for cell in cells(Cell([6, 0, 6]), Cell([6, 4, 6])).chain([
                Cell([-1, 1, 0]),
                Cell([SIZE_CELLS[0] - 1, 1, SIZE_CELLS[2]]),
            ]) {
                for offset in [Vector::splat(0.5), Vector::new(0.1, 0.7, 0.3)] {
                    let center = position(cell, offset);
                    assert_eq!(
                        nearest_free(center, fixed, &occupied, &blockers),
                        exhaustive_nearest(center, fixed, &occupied, &blockers),
                        "cell={cell:?} offset={offset:?} rotation={radians}",
                    );
                }
            }
        }
    }

    #[test]
    fn retirement_dependencies_restart_only_when_a_raster_read_changes() {
        let target = Cell([8, 1, 8]);
        let support = target.offset(1, -1);
        let mut terrain = Terrain::default();
        terrain.insert(Voxel { cell: support, material_id: 1 });
        let loose = Ground::default();
        let source = [Voxel { cell: target, material_id: 7 }];
        let mut raster = Rasterization::default();
        let placement = raster.advance_with_rubble(
            &source, &BTreeSet::new(), Cell([0; 3]), Pose::IDENTITY,
            &terrain, &HashSet::new(), &loose, &[], &mut WorkBudget::new(100),
        ).unwrap();
        assert_eq!(placement.terrain, source);

        let dependencies = raster.take_dependencies();
        assert!(dependencies.terrain_reads.contains_key(&target));
        assert!(dependencies.terrain_reads.contains_key(&support));
        assert!(!dependencies.terrain_reads.contains_key(&Cell([100, 100, 100])));
        assert!(dependencies.writes.contains(&target));
        assert!(dependencies.matches(&terrain, &loose, |_| false));

        terrain.insert(Voxel { cell: Cell([100, 100, 100]), material_id: 1 });
        assert!(dependencies.matches(&terrain, &loose, |_| false), "unread terrain must not restart this batch");
        terrain.insert(Voxel { cell: target, material_id: 1 });
        assert!(!dependencies.matches(&terrain, &loose, |_| false), "a read/write target change invalidates the batch");
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BodyRetirementStatus {
    pub body_id: u32,
    pub cells: usize,
    pub center_meters: [f32; 3],
    pub outside_terrain: bool,
    pub sleeping: bool,
    pub sleeping_steps: u64,
    pub eligible_seconds: f32,
    pub speed_mps: f32,
    pub rotation_speed_radps: f32,
    pub return_attempts: u32,
    pub supporting_body: bool,
    pub status: &'static str,
    pub placement_terrain_cells: usize,
    pub placement_no_room_cells: usize,
    pub placement_unsupported_cells: usize,
}

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Transfer {
    pub body_id: u32,
    pub before_cells: usize,
    pub terrain_cells: usize,
    pub particle_cells: usize,
    pub removed_cells: usize,
    pub before_mass_kg: f64,
    pub terrain_mass_kg: f64,
    pub particle_mass_kg: f64,
    pub removed_mass_kg: f64,
}

#[derive(Clone, Copy, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Stats {
    pub bodies: usize,
    pub terrain_bodies: usize,
    pub before_cells: usize,
    pub terrain_cells: usize,
    pub particle_cells: usize,
    pub removed_cells: usize,
    pub lost_cells: usize,
    pub gained_cells: usize,
    pub before_mass_kg: f64,
    pub terrain_mass_kg: f64,
    pub particle_mass_kg: f64,
    pub removed_mass_kg: f64,
    pub lost_mass_kg: f64,
    pub gained_mass_kg: f64,
    pub max_cell_deviation: usize,
    pub mean_cell_deviation: f64,
    pub max_mass_deviation_kg: f64,
    pub mean_mass_deviation_kg: f64,
}

impl Stats {
    pub(crate) fn record(
        &mut self,
        body_id: u32,
        before: Stock,
        terrain: Stock,
        particles: Stock,
        removed: Stock,
    ) -> Transfer {
        self.bodies += 1;
        self.terrain_bodies += usize::from(terrain.cells > 0);
        self.before_cells += before.cells;
        self.terrain_cells += terrain.cells;
        self.particle_cells += particles.cells;
        self.removed_cells += removed.cells;
        self.before_mass_kg += before.mass_kg;
        self.terrain_mass_kg += terrain.mass_kg;
        self.particle_mass_kg += particles.mass_kg;
        self.removed_mass_kg += removed.mass_kg;
        let cell_delta =
            before.cells as i64 - (terrain.cells + particles.cells + removed.cells) as i64;
        let mass_delta = before.mass_kg - terrain.mass_kg - particles.mass_kg - removed.mass_kg;
        self.lost_cells += cell_delta.max(0) as usize;
        self.gained_cells += (-cell_delta).max(0) as usize;
        self.lost_mass_kg += mass_delta.max(0.0);
        self.gained_mass_kg += (-mass_delta).max(0.0);
        self.max_cell_deviation = self
            .max_cell_deviation
            .max(before.cells.abs_diff(terrain.cells));
        self.max_mass_deviation_kg = self
            .max_mass_deviation_kg
            .max((before.mass_kg - terrain.mass_kg).abs());
        self.mean_cell_deviation =
            self.before_cells.abs_diff(self.terrain_cells) as f64 / self.bodies as f64;
        self.mean_mass_deviation_kg =
            (self.before_mass_kg - self.terrain_mass_kg).abs() / self.bodies as f64;
        Transfer {
            body_id,
            before_cells: before.cells,
            terrain_cells: terrain.cells,
            particle_cells: particles.cells,
            removed_cells: removed.cells,
            before_mass_kg: before.mass_kg,
            terrain_mass_kg: terrain.mass_kg,
            particle_mass_kg: particles.mass_kg,
            removed_mass_kg: removed.mass_kg,
        }
    }
}
