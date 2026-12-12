use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};

mod lagoon;
pub mod voxel_scene;

#[cfg(test)]
use serde::Deserialize;

pub const WIDTH: i32 = 16;
pub(crate) const BLOCK_CELLS: usize = 4096;
// Rock provenance and a verified vertical path to bedrock are independent.
// Neither role travels with a detached body.
const ROCK: u8 = 0x80;
const BEDROCK_COLUMN: u8 = 0x40;
const MATERIAL: u8 = !(ROCK | BEDROCK_COLUMN);

pub(crate) fn material_slot_digest(index: usize, material_id: u8) -> u64 {
    if material_id == 0 {
        return 0;
    }
    let mut value = ((index as u64) << 8) | u64::from(material_id);
    value = (value ^ (value >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    value = (value ^ (value >> 27)).wrapping_mul(0x94d049bb133111eb);
    value ^ (value >> 31)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum GroundRole {
    Structure,
    Rock,
    BedrockColumn,
}
pub const CELL_METERS: f64 = 0.125;

#[derive(serde::Serialize, Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[cfg_attr(test, derive(Deserialize))]
#[serde(transparent)]
pub struct Cell(pub [i32; 3]);

impl Cell {
    pub fn offset(mut self, axis: usize, distance: i32) -> Self {
        self.0[axis] += distance;
        self
    }

    pub fn block(self) -> Self {
        Self(self.0.map(|v| v.div_euclid(WIDTH)))
    }

    pub fn origin(self) -> Self {
        Self(self.0.map(|v| v * WIDTH))
    }

    pub fn local(self) -> Self {
        Self(self.0.map(|v| v.rem_euclid(WIDTH)))
    }

    pub fn from_index(index: usize, origin: Self) -> Self {
        let [x, y, z] = origin.0;
        Self([
            x + (index & 15) as i32,
            y + ((index >> 4) & 15) as i32,
            z + (index >> 8) as i32,
        ])
    }

    fn index(self) -> usize {
        let [x, y, z] = self.local().0;
        (x + 16 * y + 256 * z) as usize
    }

    fn in_grid(self, size: Cell) -> bool {
        self.0
            .into_iter()
            .zip(size.0)
            .all(|(v, upper)| v >= 0 && v < upper)
    }

    pub fn order_zyx(self) -> [i32; 3] {
        let [x, y, z] = self.0;
        [z, y, x]
    }
}

pub fn cells(min: Cell, size: Cell) -> impl Iterator<Item = Cell> {
    let [x, y, z] = min.0;
    let [sx, sy, sz] = size.0;
    (z..z + sz)
        .flat_map(move |z| (y..y + sy).flat_map(move |y| (x..x + sx).map(move |x| Cell([x, y, z]))))
}

#[derive(serde::Serialize, Default)]
pub(crate) struct BlockCellSet(
    #[serde(serialize_with = "crate::checksum::sorted_map")] HashMap<Cell, Box<[u16]>>,
);

impl BlockCellSet {
    pub(crate) fn insert(&mut self, cell: Cell) -> bool {
        let [x, y, z] = cell.local().0;
        let column = &mut self.0.entry(cell.block()).or_insert_with(|| vec![0; 256].into_boxed_slice())
            [(x + 16 * z) as usize];
        let added = *column & (1 << y) == 0;
        *column |= 1 << y;
        added
    }

    pub(crate) fn contains(&self, cell: Cell) -> bool {
        let [x, y, z] = cell.local().0;
        self.0.get(&cell.block()).is_some_and(|columns| {
            columns[(x + 16 * z) as usize] & (1 << y) != 0
        })
    }

    pub(crate) fn remove(&mut self, cell: &Cell) -> bool {
        let Some(columns) = self.0.get_mut(&cell.block()) else { return false };
        let [x, y, z] = cell.local().0;
        let column = &mut columns[(x + 16 * z) as usize];
        let occupied = *column & (1 << y) != 0;
        *column &= !(1 << y);
        occupied
    }

    pub(crate) fn extend(&mut self, cells: impl IntoIterator<Item = Cell>) {
        for cell in cells {
            self.insert(cell);
        }
    }

    pub(crate) fn clear(&mut self) {
        self.0.clear();
    }

    pub(crate) fn intersects(&self, other: &Self) -> bool {
        let (small, large) = if self.0.len() <= other.0.len() { (&self.0, &other.0) } else { (&other.0, &self.0) };
        small.iter().any(|(key, changed)| {
            large.get(key).is_some_and(|present| {
                present.iter().zip(changed).any(|(a, b)| a & b != 0)
            })
        })
    }

    pub(crate) fn intersects_box(&self, min_cell: Cell, max_cell: Cell) -> bool {
        if self.0.is_empty()
            || min_cell.0[0] > max_cell.0[0]
            || min_cell.0[1] > max_cell.0[1]
            || min_cell.0[2] > max_cell.0[2]
        {
            return false;
        }
        let min_b = min_cell.block().0;
        let max_b = max_cell.block().0;
        let block_count = i64::from(max_b[0] - min_b[0] + 1)
            * i64::from(max_b[1] - min_b[1] + 1)
            * i64::from(max_b[2] - min_b[2] + 1);
        let check_block = |block: Cell, columns: &[u16]| {
            let origin = block.origin().0;
            let lx0 = (min_cell.0[0] - origin[0]).clamp(0, WIDTH - 1);
            let lx1 = (max_cell.0[0] - origin[0]).clamp(0, WIDTH - 1);
            let ly0 = (min_cell.0[1] - origin[1]).clamp(0, WIDTH - 1);
            let ly1 = (max_cell.0[1] - origin[1]).clamp(0, WIDTH - 1);
            let lz0 = (min_cell.0[2] - origin[2]).clamp(0, WIDTH - 1);
            let lz1 = (max_cell.0[2] - origin[2]).clamp(0, WIDTH - 1);
            let y_mask = (((1u32 << (ly1 - ly0 + 1)) - 1) << ly0) as u16;
            for lz in lz0..=lz1 {
                let row = (lz as usize) * 16;
                for lx in lx0..=lx1 {
                    if columns[row + lx as usize] & y_mask != 0 {
                        return true;
                    }
                }
            }
            false
        };
        if block_count <= self.0.len() as i64 {
            for bx in min_b[0]..=max_b[0] {
                for by in min_b[1]..=max_b[1] {
                    for bz in min_b[2]..=max_b[2] {
                        let block = Cell([bx, by, bz]);
                        if let Some(columns) = self.0.get(&block)
                            && check_block(block, columns)
                        {
                            return true;
                        }
                    }
                }
            }
            false
        } else {
            self.0.iter().any(|(&block, columns)| {
                (0..3).all(|axis| (min_b[axis]..=max_b[axis]).contains(&block.0[axis]))
                    && check_block(block, columns)
            })
        }
    }

    pub(crate) fn block_count(&self) -> usize {
        self.0.len()
    }

    pub(crate) fn remove_block(&mut self, key: Cell) {
        self.0.remove(&key);
    }

    pub(crate) fn blocks(&self) -> impl Iterator<Item = (Cell, &[u16])> {
        self.0.iter().map(|(key, columns)| (*key, columns.as_ref()))
    }

    pub(crate) fn cells(&self) -> impl Iterator<Item = Cell> + '_ {
        self.blocks().flat_map(|(key, columns)| {
            let [x, y, z] = key.origin().0;
            columns.iter().enumerate().flat_map(move |(column, &mask)| {
                (0..16).filter_map(move |dy| {
                    (mask & (1 << dy) != 0)
                        .then_some(Cell([x + (column as i32 & 15), y + dy, z + (column as i32 >> 4)]))
                })
            })
        })
    }
}

/// Many neighboring cuts seed the same lattice sites. Enumerating occupied
/// bits in z/y/x order gives the same cursor sequence as sorting all copies.
#[cfg(test)]
pub(crate) fn sort_unique_seeds(seeds: &mut Vec<Cell>) {
    if seeds.len() >= 2048 {
        let mut min = seeds[0].0;
        let mut max = min;
        for cell in seeds.iter() {
            for axis in 0..3 {
                min[axis] = min[axis].min(cell.0[axis]);
                max[axis] = max[axis].max(cell.0[axis]);
            }
        }
        let span: [u64; 3] =
            std::array::from_fn(|axis| u64::from(max[axis].abs_diff(min[axis])) + 1);
        let row_words = span[0].div_ceil(64);
        // A sparse or unbounded fixture never allocates a world-sized grid.
        if let Some(word_count) = row_words
            .checked_mul(span[1])
            .and_then(|n| n.checked_mul(span[2]))
            && word_count <= seeds.len() as u64
        {
            let row_words = row_words as usize;
            let height = span[1] as usize;
            let mut bits = vec![0_u64; word_count as usize];
            for cell in seeds.iter() {
                let [x, y, z]: [usize; 3] =
                    std::array::from_fn(|axis| cell.0[axis].abs_diff(min[axis]) as usize);
                bits[(z * height + y) * row_words + x / 64] |= 1_u64 << (x % 64);
            }
            seeds.clear();
            for (index, mut word) in bits.into_iter().enumerate() {
                if word == 0 {
                    continue;
                }
                let row = index / row_words;
                let z = (i64::from(min[2]) + (row / height) as i64) as i32;
                let y = (i64::from(min[1]) + (row % height) as i64) as i32;
                let left = i64::from(min[0]) + (index % row_words * 64) as i64;
                while word != 0 {
                    seeds.push(Cell([
                        (left + i64::from(word.trailing_zeros())) as i32,
                        y,
                        z,
                    ]));
                    word &= word - 1;
                }
            }
            return;
        }
    }
    seeds.sort_unstable_by_key(|cell| cell.order_zyx());
    seeds.dedup();
}

#[derive(serde::Serialize, Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Face {
    pub lower: Cell,
    pub axis: usize,
}

impl Face {
    pub(crate) fn between(a: Cell, b: Cell) -> Option<Self> {
        let offset: [i32; 3] = std::array::from_fn(|axis| b.0[axis] - a.0[axis]);
        if offset.iter().map(|n| n.abs()).sum::<i32>() != 1 {
            return None;
        }
        let axis = offset.iter().position(|&n| n != 0).unwrap();
        Some(Self {
            lower: if offset[axis] > 0 { a } else { b },
            axis,
        })
    }

    pub fn upper(self) -> Cell {
        self.lower.offset(self.axis, 1)
    }
}

pub(crate) fn neighbors(cell: Cell) -> impl Iterator<Item = (Cell, Face)> {
    (0..3).flat_map(move |axis| {
        let lower = cell.offset(axis, -1);
        [
            (lower, Face { lower, axis }),
            (cell.offset(axis, 1), Face { lower: cell, axis }),
        ]
    })
}

#[derive(serde::Serialize, Clone, Copy, Debug, Eq, PartialEq)]
#[cfg_attr(test, derive(Deserialize))]
#[serde(rename_all = "camelCase")]
pub struct Voxel {
    pub cell: Cell,
    pub material_id: u8,
}

#[derive(Clone)]
struct Block {
    slots: Box<[u8; BLOCK_CELLS]>,
    occupancy: Box<[u8; BLOCK_CELLS / 8]>,
    // The lower cell owns each positive face, including faces across a block seam.
    released_faces: Option<Box<[u8; BLOCK_CELLS]>>,
    occupied: usize,
    material_digest: u64,
    slot_revision: u64,
}

pub(crate) struct ReleasedBlock {
    key: Cell,
    block: Block,
    removed_materials: [usize; crate::material::COUNT],
}

#[derive(Default)]
pub(crate) struct ReturnedTerrain {
    shadow: Terrain,
    source_revisions: BTreeMap<Cell, Option<u64>>,
    changed: BTreeSet<Cell>,
    labels_dirty: BTreeSet<Cell>,
    next_column_cell: Option<Cell>,
}

impl ReturnedTerrain {
    fn read_block(&mut self, terrain: &Terrain, key: Cell) {
        self.source_revisions.entry(key).or_insert_with(|| {
            terrain.blocks.get(&key).map(|block| {
                self.shadow.blocks.insert(key, block.clone());
                block.slot_revision
            })
        });
    }

    pub(crate) fn stage_voxel(&mut self, terrain: &Terrain, voxel: Voxel) {
        let key = voxel.cell.block();
        self.read_block(terrain, key);
        assert!(!self.shadow.contains(voxel.cell));
        self.changed.insert(key);
        self.labels_dirty.insert(key);
        for (axis, coordinate) in voxel.cell.local().0.into_iter().enumerate() {
            if coordinate == 0 {
                let neighbor = key.offset(axis, -1);
                self.read_block(terrain, neighbor);
                if self.shadow.blocks.get(&neighbor).is_some_and(|block| block.released_faces.is_some()) {
                    self.changed.insert(neighbor);
                    self.labels_dirty.insert(neighbor);
                }
            }
        }
        self.shadow.weld_insert(voxel);
    }

    pub(crate) fn stage_face(&mut self, terrain: &Terrain, face: Face) {
        let key = face.lower.block();
        self.read_block(terrain, key);
        self.read_block(terrain, face.upper().block());
        if self.shadow.release_face_flag(face) {
            self.changed.insert(key);
            self.labels_dirty.insert(key);
            if face.axis == 1 && self.shadow.has_ground_column(face.lower) {
                self.next_column_cell = Some(face.upper());
            }
        }
    }

    pub(crate) fn advance_column(&mut self, terrain: &Terrain, work: &mut crate::work::WorkBudget) -> bool {
        while let Some(cell) = self.next_column_cell {
            if !work.try_charge(1) {
                return false;
            }
            let key = cell.block();
            self.read_block(terrain, key);
            self.next_column_cell = if self.shadow.interrupt_ground_cell(cell) {
                self.changed.insert(key);
                Some(cell.offset(1, 1))
            } else {
                None
            };
        }
        true
    }

    pub(crate) fn is_current(&self, terrain: &Terrain) -> bool {
        self.source_revisions.iter().all(|(key, revision)| {
            terrain.blocks.get(key).map(|block| block.slot_revision) == *revision
        })
    }

    pub(crate) fn commit_units(&self) -> usize {
        self.source_revisions.len() + self.changed.len() + self.labels_dirty.len()
    }

    pub(crate) fn commit(self, terrain: &mut Terrain, dirty: &BTreeSet<Cell>) {
        let Self { mut shadow, changed, labels_dirty, .. } = self;
        for key in changed {
            terrain.blocks.insert(key, shadow.blocks.remove(&key).unwrap());
        }
        for key in labels_dirty {
            terrain.labels.remove(&key);
        }
        for (total, added) in terrain.material_counts.iter_mut().zip(shadow.material_counts) {
            *total += added;
        }
        if let Some(changed) = &mut terrain.changed_material_blocks {
            changed.extend(dirty);
        }
    }

    pub(crate) fn hash(&self, hash: &mut crate::checksum::Checksum) {
        hash.value(&(
            self.source_revisions.iter().collect::<Vec<_>>(),
            &self.changed,
            &self.labels_dirty,
            self.next_column_cell,
        ));
        self.shadow.hash_into(|bytes| hash.bytes(bytes));
    }
}

impl ReleasedBlock {
    pub(crate) fn cells(&self) -> impl Iterator<Item = Cell> + '_ {
        self.cells_in(0..BLOCK_CELLS)
    }

    pub(crate) fn cells_in(
        &self,
        range: std::ops::Range<usize>,
    ) -> impl Iterator<Item = Cell> + '_ {
        let origin = self.key.origin();
        self.block.slots[range.clone()].iter().enumerate()
            .filter(|(_, slot)| **slot != 0)
            .map(move |(index, _)| Cell::from_index(range.start + index, origin))
    }

    pub(crate) fn remove_before(&mut self, removed: &[Cell], end: usize) -> usize {
        // Queued members are in z/y/x order, as are the slots in each block.
        let count = removed.partition_point(|cell| cell.index() < end);
        self.remove_cells(&removed[..count]);
        count
    }

    fn remove_cells(&mut self, removed: &[Cell]) {
        for cell in removed {
            let index = cell.index();
            let slot = &mut self.block.slots[index];
            assert_ne!(*slot, 0);
            assert_eq!(*slot & BEDROCK_COLUMN, 0, "queued debris must be detached");
            self.removed_materials[(*slot & MATERIAL) as usize] += 1;
            self.block.material_digest ^= material_slot_digest(index, *slot & MATERIAL);
            *slot = 0;
            self.block.occupancy[index / 8] &= !(1 << (index % 8));
        }
        self.block.occupied -= removed.len();
    }
}

impl Default for Block {
    fn default() -> Self {
        Self {
            slots: Box::new([0; BLOCK_CELLS]),
            occupancy: Box::new([0; BLOCK_CELLS / 8]),
            released_faces: None,
            occupied: 0,
            material_digest: 0,
            slot_revision: 0,
        }
    }
}

#[derive(serde::Serialize, Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
struct Vertex {
    block: Cell,
    label: u16,
}

#[derive(serde::Serialize, Default)]
struct Component {
    anchored: bool,
    members: Vec<Voxel>,
    boundary: Vec<(Cell, Face)>,
}

#[derive(serde::Serialize)]
struct Labels {
    slots: Vec<u16>,
    components: Vec<Component>,
}

#[derive(serde::Serialize)]
struct LabelBuild {
    key: Cell,
    labels: Labels,
    scan: usize,
    frontier: Vec<usize>,
}

impl LabelBuild {
    fn new(key: Cell) -> Self {
        Self {
            key,
            labels: Labels { slots: vec![0; BLOCK_CELLS], components: Vec::new() },
            scan: 0,
            frontier: Vec::new(),
        }
    }

    fn advance(&mut self, block: &Block, budget: &mut crate::work::WorkBudget) -> bool {
        let origin = self.key.origin();
        let width = WIDTH as usize;
        let strides = [1, width, width * width];
        while self.scan < BLOCK_CELLS || !self.frontier.is_empty() {
            if !budget.try_charge(1) {
                return false;
            }
            if self.frontier.is_empty() {
                let end = (self.scan + 64).min(BLOCK_CELLS);
                while self.scan < end {
                    let index = self.scan;
                    self.scan += 1;
                    if block.slots[index] != 0 && self.labels.slots[index] == 0 {
                        self.labels.components.push(Component::default());
                        self.labels.slots[index] = self.labels.components.len() as u16;
                        self.frontier.push(index);
                        break;
                    }
                }
                continue;
            }
            let component = self.labels.components.last_mut().unwrap();
            let label = self.labels.slots[self.frontier[0]];
            for _ in 0..8 {
                let Some(index) = self.frontier.pop() else { break };
                let cell = Cell::from_index(index, origin);
                component.anchored |= cell.0[1] == 0;
                component.members.push(Voxel { cell, material_id: block.slots[index] & MATERIAL });
                for (axis, stride) in strides.into_iter().enumerate() {
                    let local = (index / stride) % width;
                    for (direction, edge) in [(-1, local == 0), (1, local == width - 1)] {
                        if edge {
                            let neighbor = cell.offset(axis, direction);
                            let lower = if direction == -1 { neighbor } else { cell };
                            component.boundary.push((neighbor, Face { lower, axis }));
                            continue;
                        }
                        let slot = if direction == -1 { index - stride } else { index + stride };
                        if self.labels.slots[slot] != 0 || block.slots[slot] == 0 {
                            continue;
                        }
                        let released = block.released_faces.as_ref()
                            .is_some_and(|flags| flags[index.min(slot)] & (1 << axis) != 0);
                        if !released {
                            self.labels.slots[slot] = label;
                            self.frontier.push(slot);
                        }
                    }
                }
            }
        }
        true
    }
}

#[derive(Default)]
pub struct Changes {
    pub removed: Vec<Cell>,
    pub released_faces: Vec<Face>,
}

#[derive(serde::Serialize, Default)]
pub struct AppliedChanges {
    pub removed: Vec<Cell>,
    pub released_faces: Vec<Face>,
}

#[derive(serde::Serialize, Default)]
pub(crate) struct SearchSeeds {
    #[serde(serialize_with = "serialize_seed_rows")]
    ordered: BTreeMap<[i32; 3], u64>,
    bounds: Option<(Cell, Cell)>,
    removed: usize,
    faces: usize,
    explicit: usize,
    ready: bool,
}

fn serialize_seed_rows<S: serde::Serializer>(
    rows: &BTreeMap<[i32; 3], u64>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.collect_seq(rows)
}

impl SearchSeeds {
    pub(crate) fn prepare(
        &mut self,
        changes: &AppliedChanges,
        explicit: &[Cell],
        budget: &mut crate::work::WorkBudget,
        mut retain: impl FnMut(Cell) -> bool,
    ) -> bool {
        if self.ready {
            return true;
        }
        while let Some(&cell) = changes.removed.get(self.removed) {
            if !budget.try_charge(1) {
                return false;
            }
            self.removed += 1;
            for (neighbor, _) in neighbors(cell) {
                if retain(neighbor) {
                    self.insert(neighbor);
                }
            }
        }
        while let Some(&face) = changes.released_faces.get(self.faces) {
            if !budget.try_charge(1) {
                return false;
            }
            self.faces += 1;
            for cell in [face.lower, face.upper()] {
                if retain(cell) {
                    self.insert(cell);
                }
            }
        }
        while let Some(&cell) = explicit.get(self.explicit) {
            if !budget.try_charge(1) {
                return false;
            }
            self.explicit += 1;
            if retain(cell) {
                self.insert(cell);
            }
        }
        self.ready = true;
        true
    }

    pub(crate) fn insert(&mut self, cell: Cell) {
        let [x, y, z] = cell.0;
        let word = self.ordered.entry([z, y, x.div_euclid(64)]).or_default();
        let bit = 1 << x.rem_euclid(64);
        if *word & bit != 0 {
            return;
        }
        *word |= bit;
        let (min, max) = self.bounds.get_or_insert((cell, cell));
        for axis in 0..3 {
            min.0[axis] = min.0[axis].min(cell.0[axis]);
            max.0[axis] = max.0[axis].max(cell.0[axis]);
        }
    }

    pub(crate) fn first(&self) -> Option<Cell> {
        let (&[z, y, row], &word) = self.ordered.first_key_value()?;
        Some(Cell([row * 64 + word.trailing_zeros() as i32, y, z]))
    }

    pub(crate) fn pop_first(&mut self) {
        let mut row = self.ordered.first_entry().unwrap();
        let word = row.get_mut();
        *word &= *word - 1;
        if *word == 0 {
            row.remove();
        }
    }
}

#[derive(serde::Serialize, Clone, Copy, Debug, Eq, PartialEq)]
#[cfg_attr(test, derive(Deserialize))]
pub enum Status {
    Ready,
    NoChange,
    UnknownBoundary,
}

#[derive(serde::Serialize)]
pub struct Connectivity {
    pub status: Status,
    pub fragments: Vec<Vec<Voxel>>,
    pub detached_cells: usize,
    pub detached_blocks: BTreeSet<Cell>,
    pub(crate) detached_cell_set: BlockCellSet,
    pub(crate) proof_steps: VecDeque<Option<u64>>,
}

#[derive(Default)]
pub struct Terrain {
    blocks: HashMap<Cell, Block>,
    labels: HashMap<Cell, Labels>,
    material_counts: [usize; crate::material::COUNT],
    changed_material_blocks: Option<BTreeSet<Cell>>,
    replaced_material_blocks: BTreeSet<Cell>,
    // Reference fixtures have unknown edges. The Sprengplatz is fully loaded.
    grid_size: Option<Cell>,
}

#[derive(Default)]
pub struct MaterialBlocks {
    pub keys: Vec<i32>,
    pub offsets: Vec<u32>,
    pub values: Vec<u8>,
}

impl MaterialBlocks {
    pub(crate) fn push_block(&mut self, key: Cell, slots: &[u8; BLOCK_CELLS]) {
        if self.offsets.is_empty() {
            self.offsets.push(0);
        }
        self.keys.extend(key.0);
        let first = slots[0];
        if slots.iter().all(|&slot| slot == first) {
            self.values.push(first);
        } else {
            self.values.extend_from_slice(slots);
        }
        self.offsets.push(self.values.len() as u32);
    }
}

impl Terrain {
    pub(crate) fn track_material_changes(&mut self) {
        self.changed_material_blocks = Some(BTreeSet::new());
    }

    pub(crate) fn tracks_material_changes(&self) -> bool {
        self.changed_material_blocks.is_some()
    }

    pub(crate) fn take_material_change_keys(&mut self) -> BTreeSet<Cell> {
        let mut keys = std::mem::take(&mut self.replaced_material_blocks);
        if let Some(changed) = &mut self.changed_material_blocks {
            keys.append(changed);
        }
        keys
    }

    pub(crate) fn block_material_slots(&self, key: Cell) -> [u8; BLOCK_CELLS] {
        self.blocks.get(&key).map_or([0; BLOCK_CELLS], |block| block.slots.map(|slot| slot & MATERIAL))
    }

    pub(crate) fn block_material_digest(&self, key: Cell) -> u64 {
        self.blocks.get(&key).map_or(0, |block| block.material_digest)
    }

    #[cfg(test)]
    pub(crate) fn take_material_blocks(&mut self) -> MaterialBlocks {
        let mut result = MaterialBlocks::default();
        for key in self.take_material_change_keys() {
            result.push_block(key, &self.block_material_slots(key));
        }
        result
    }

    #[cfg(test)]
    pub fn bounded(size: Cell) -> Self {
        Self {
            grid_size: Some(size),
            ..Self::default()
        }
    }

    pub fn insert(&mut self, voxel: Voxel) {
        self.insert_with_role(voxel, voxel.cell.0[1] == 0);
    }

    pub(crate) fn insert_ground(&mut self, voxel: Voxel) {
        self.insert_with_role(voxel, true);
    }

    fn insert_with_role(&mut self, voxel: Voxel, ground: bool) {
        let bedrock_column = ground
            && (voxel.cell.0[1] == 0
                || (self.has_ground_column(voxel.cell.offset(1, -1))
                    && !self.face_released(Face {
                        lower: voxel.cell.offset(1, -1),
                        axis: 1,
                    })));
        let key = voxel.cell.block();
        let block = self.blocks.entry(key).or_default();
        let index = voxel.cell.index();
        let slot = &mut block.slots[index];
        let previous_material = *slot & MATERIAL;
        if previous_material != voxel.material_id {
            block.material_digest ^= material_slot_digest(index, previous_material)
                ^ material_slot_digest(index, voxel.material_id);
        }
        if *slot != 0 && *slot & MATERIAL != voxel.material_id {
            self.replaced_material_blocks.insert(key);
        }
        if let Some(changed) = &mut self.changed_material_blocks
            && *slot & MATERIAL != voxel.material_id
        {
            changed.insert(key);
        }
        if *slot != 0 {
            self.material_counts[(*slot & MATERIAL) as usize] -= 1;
        }
        self.material_counts[voxel.material_id as usize] += 1;
        block.occupied += usize::from(*slot == 0);
        *slot = voxel.material_id
            | if ground { ROCK } else { 0 }
            | if bedrock_column { BEDROCK_COLUMN } else { 0 };
        let bit = 1 << (index % 8);
        block.occupancy[index / 8] = (block.occupancy[index / 8] & !bit)
            | (u8::from(*slot != 0) << (index % 8));
        block.slot_revision += 1;
        self.labels.remove(&key);
    }

    fn has_ground_column(&self, cell: Cell) -> bool {
        self.blocks
            .get(&cell.block())
            .is_some_and(|block| block.slots[cell.index()] & BEDROCK_COLUMN != 0)
    }

    pub(crate) fn structure_cells(&self) -> Vec<Cell> {
        let mut cells = Vec::new();
        for key in self.block_keys() {
            let origin = key.origin();
            for (index, &slot) in self.blocks[&key].slots.iter().enumerate() {
                if slot != 0 && slot & BEDROCK_COLUMN == 0 {
                    cells.push(Cell::from_index(index, origin));
                }
            }
        }
        cells
    }

    pub(crate) fn structure_voxel_at(&self, key: Cell, index: usize) -> Option<Voxel> {
        let slot = self.blocks[&key].slots[index];
        (slot != 0 && slot & BEDROCK_COLUMN == 0).then(|| Voxel {
            cell: Cell::from_index(index, key.origin()),
            material_id: slot & MATERIAL,
        })
    }

    fn interrupt_ground_column(&mut self, mut cell: Cell) {
        while self.interrupt_ground_cell(cell) {
            cell = cell.offset(1, 1);
        }
    }

    fn interrupt_ground_cell(&mut self, cell: Cell) -> bool {
        let Some(block) = self.blocks.get_mut(&cell.block()) else { return false };
        let slot = &mut block.slots[cell.index()];
        if *slot & BEDROCK_COLUMN == 0 {
            return false;
        }
        *slot &= !BEDROCK_COLUMN;
        block.slot_revision += 1;
        true
    }

    pub fn weld_insert(&mut self, voxel: Voxel) {
        self.insert(voxel);
        let key = voxel.cell.block();
        let local = voxel.cell.local();
        if let Some(flags) = self.blocks.get_mut(&key).unwrap().released_faces.as_mut() {
            flags[local.index()] = 0;
            for axis in 0..3 {
                if local.0[axis] > 0 {
                    flags[local.offset(axis, -1).index()] &= !(1 << axis);
                }
            }
        }
        for axis in 0..3 {
            if local.0[axis] != 0 {
                continue;
            }
            let neighbor = key.offset(axis, -1);
            if let Some(block) = self.blocks.get_mut(&neighbor)
                && let Some(flags) = &mut block.released_faces
            {
                let flag = &mut flags[voxel.cell.offset(axis, -1).index()];
                block.slot_revision += u64::from(*flag & (1 << axis) != 0);
                *flag &= !(1 << axis);
                self.labels.remove(&neighbor);
            }
        }
    }

    pub fn block_keys(&self) -> Vec<Cell> {
        let mut keys: Vec<_> = self.blocks.keys().copied().collect();
        keys.sort_unstable_by_key(|key| key.order_zyx());
        keys
    }

    pub(crate) fn hash_into(&self, mut add: impl FnMut(&[u8])) {
        add(&(self.blocks.len() as u64).to_le_bytes());
        for key in self.block_keys() {
            for coordinate in key.0 {
                add(&coordinate.to_le_bytes());
            }
            let block = &self.blocks[&key];
            add(&block.slots[..]);
            if let Some(flags) = &block.released_faces {
                add(&[1]);
                add(&flags[..]);
            } else {
                add(&[0]);
            }
        }
    }

    pub(crate) fn cached_label_keys(&self) -> Vec<Cell> {
        // Cached labels save work units when the next search reaches a block.
        let mut keys: Vec<_> = self.labels.keys().copied().collect();
        keys.sort_unstable();
        keys
    }

    pub fn block_cells(&self, key: Cell) -> impl Iterator<Item = Cell> + '_ {
        self.block_cells_in(key, 0..BLOCK_CELLS)
    }

    pub(crate) fn block_cells_in(
        &self,
        key: Cell,
        range: std::ops::Range<usize>,
    ) -> impl Iterator<Item = Cell> + '_ {
        self.blocks.get(&key).into_iter().flat_map(move |block| {
            block.slots[range.clone()]
                .iter()
                .enumerate()
                .filter(|(_, slot)| **slot != 0)
                .map(move |(index, _)| Cell::from_index(range.start + index, key.origin()))
        })
    }

    pub(crate) fn occupied_in_box(&self, min: Cell, max: Cell) -> bool {
        let min_block = min.block();
        let max_block = max.block();
        let block_size = Cell(std::array::from_fn(|axis| {
            max_block.0[axis] - min_block.0[axis] + 1
        }));
        cells(min_block, block_size).any(|key| {
            let Some(block) = self.blocks.get(&key) else {
                return false;
            };
            if block.occupied == BLOCK_CELLS {
                return true;
            }
            let origin = key.origin();
            let first = Cell(std::array::from_fn(|axis| min.0[axis].max(origin.0[axis])));
            let size = Cell(std::array::from_fn(|axis| {
                max.0[axis].min(origin.0[axis] + WIDTH - 1) - first.0[axis] + 1
            }));
            cells(first, size).any(|cell| block.slots[cell.index()] != 0)
        })
    }

    pub fn block_bits(&self, key: Cell) -> [u8; BLOCK_CELLS / 8] {
        self.blocks.get(&key).map_or([0; BLOCK_CELLS / 8], |block| *block.occupancy)
    }

    pub fn contains(&self, cell: Cell) -> bool {
        self.material_at(cell).is_some()
    }

    pub fn material_at(&self, cell: Cell) -> Option<u8> {
        self.material_and_ground(cell).map(|(material, _)| material)
    }

    pub(crate) fn material_and_ground(&self, cell: Cell) -> Option<(u8, GroundRole)> {
        Self::decode_slot(self.blocks.get(&cell.block())?.slots[cell.index()])
    }

    fn decode_slot(id: u8) -> Option<(u8, GroundRole)> {
        let role = if id & BEDROCK_COLUMN != 0 {
            GroundRole::BedrockColumn
        } else if id & ROCK != 0 {
            GroundRole::Rock
        } else {
            GroundRole::Structure
        };
        (id != 0).then_some((id & MATERIAL, role))
    }

    pub(crate) fn standing_neighbors(
        &self,
        cell: Cell,
    ) -> impl Iterator<Item = (Cell, Face, Option<(u8, GroundRole)>)> + '_ {
        let home = self.blocks.get(&cell.block());
        let local = cell.local().0;
        neighbors(cell).enumerate().map(move |(index, (next, face))| {
            let positive = index % 2 == 1;
            let seam = local[face.axis] == if positive { WIDTH - 1 } else { 0 };
            let block = if seam { self.blocks.get(&next.block()) } else { home };
            let lower = if positive { home } else { block };
            let released = lower.and_then(|block| block.released_faces.as_ref())
                .is_some_and(|flags| flags[face.lower.index()] & (1 << face.axis) != 0);
            let neighbor = (!released).then(|| block.and_then(|block| Self::decode_slot(block.slots[next.index()])))
                .flatten();
            (next, face, neighbor)
        })
    }

    pub fn stock(&self) -> crate::material::Stock {
        crate::material::Stock::from_counts(self.material_counts)
    }

    pub(crate) fn face_released(&self, face: Face) -> bool {
        self.released_mask(face.lower) & (1 << face.axis) != 0
    }

    pub(crate) fn released_mask(&self, lower: Cell) -> u8 {
        self.blocks
            .get(&lower.block())
            .and_then(|block| block.released_faces.as_ref())
            .map_or(0, |flags| flags[lower.index()])
    }

    pub fn remove(&mut self, cell: Cell) -> bool {
        let key = cell.block();
        let Some(block) = self.blocks.get_mut(&key) else {
            return false;
        };
        let index = cell.index();
        let slot = &mut block.slots[index];
        if *slot == 0 {
            return false;
        }
        if let Some(changed) = &mut self.changed_material_blocks {
            changed.insert(key);
        }
        let was_ground = *slot & BEDROCK_COLUMN != 0;
        self.material_counts[(*slot & MATERIAL) as usize] -= 1;
        block.material_digest ^= material_slot_digest(index, *slot & MATERIAL);
        *slot = 0;
        block.occupancy[index / 8] &= !(1 << (index % 8));
        block.occupied -= 1;
        block.slot_revision += 1;
        if block.occupied == 0 {
            self.blocks.remove(&key);
        }
        self.labels.remove(&key);
        if was_ground {
            self.interrupt_ground_column(cell.offset(1, 1));
        }
        true
    }

    pub(crate) fn prepare_release_block(
        &self,
        key: Cell,
        removed: &[Cell],
    ) -> ReleasedBlock {
        let mut release = self.begin_release_block(key);
        release.remove_cells(removed);
        release
    }

    pub(crate) fn begin_release_block(&self, key: Cell) -> ReleasedBlock {
        let current = &self.blocks[&key];
        ReleasedBlock {
            key,
            block: Block {
                slots: current.slots.clone(),
                occupancy: current.occupancy.clone(),
                occupied: current.occupied,
                material_digest: current.material_digest,
                slot_revision: current.slot_revision,
                released_faces: None,
            },
            removed_materials: [0; crate::material::COUNT],
        }
    }

    pub(crate) fn commit_release_block(&mut self, release: ReleasedBlock) {
        let ReleasedBlock { key, mut block, removed_materials } = release;
        if block.occupied == 0 {
            self.blocks.remove(&key);
        } else {
            let current = self.blocks.get_mut(&key).unwrap();
            block.released_faces = current.released_faces.take();
            block.slot_revision += 1;
            *current = block;
        }
        self.labels.remove(&key);
        if let Some(changed) = &mut self.changed_material_blocks {
            changed.insert(key);
        }
        for (total, removed) in self.material_counts.iter_mut().zip(removed_materials) {
            *total -= removed;
        }
    }

    pub(crate) fn release_block_current(&self, release: &ReleasedBlock) -> bool {
        self.blocks
            .get(&release.key)
            .is_some_and(|block| block.slot_revision == release.block.slot_revision)
    }

    pub fn apply(&mut self, changes: &Changes) -> AppliedChanges {
        let removed = changes
            .removed
            .iter()
            .copied()
            .filter(|&cell| self.remove(cell))
            .collect();
        let mut released_faces = Vec::new();
        for &face in &changes.released_faces {
            if self.release_face(face) {
                released_faces.push(face);
            }
        }
        AppliedChanges {
            removed,
            released_faces,
        }
    }

    pub(crate) fn release_face(&mut self, face: Face) -> bool {
        if !self.release_face_flag(face) {
            return false;
        }
        if face.axis == 1 && self.has_ground_column(face.lower) {
            self.interrupt_ground_column(face.upper());
        }
        true
    }

    fn release_face_flag(&mut self, face: Face) -> bool {
        if !self.contains(face.lower) || !self.contains(face.upper()) || self.face_released(face) {
            return false;
        }
        let key = face.lower.block();
        let block = self.blocks.get_mut(&key).unwrap();
        let flags = block.released_faces.get_or_insert_with(|| Box::new([0; BLOCK_CELLS]));
        flags[face.lower.index()] |= 1 << face.axis;
        block.slot_revision += 1;
        self.labels.remove(&key);
        true
    }

    #[cfg(test)]
    pub fn warm(&mut self) {
        for key in self.block_keys() {
            Self::advance_labels(self, key, &mut None, &mut crate::work::WorkBudget::new(usize::MAX));
        }
    }

    fn advance_labels(
        &mut self,
        key: Cell,
        build: &mut Option<LabelBuild>,
        budget: &mut crate::work::WorkBudget,
    ) -> bool {
        if self.labels.contains_key(&key) {
            return true;
        }
        let Some(block) = self.blocks.get(&key) else { return true };
        if build.is_none() {
            if !budget.try_charge(1) {
                return false;
            }
            *build = Some(LabelBuild::new(key));
        }
        let pending = build.as_mut().unwrap();
        debug_assert_eq!(pending.key, key);
        if !pending.advance(block, budget) {
            return false;
        }
        self.labels.insert(key, build.take().unwrap().labels);
        true
    }

    fn solid_ground_column(&self, key: Cell) -> bool {
        if !(0..=1).contains(&key.0[1]) {
            return false;
        }
        (0..=key.0[1]).all(|y| {
            self.blocks
                .get(&Cell([key.0[0], y, key.0[2]]))
                .is_some_and(|block| {
                    block.occupied == BLOCK_CELLS && block.released_faces.is_none()
                })
        })
    }

    fn vertex(&self, cell: Cell) -> Option<Vertex> {
        let block = cell.block();
        let label = self.labels.get(&block)?.slots[cell.index()];
        (label != 0).then_some(Vertex { block, label })
    }

    fn cached_seam_vertex(&self, cell: Cell, block: Cell) -> Option<Option<Vertex>> {
        if let Some(labels) = self.labels.get(&block) {
            let label = labels.slots[cell.index()];
            return Some((label != 0).then_some(Vertex { block, label }));
        }
        (!self.contains(cell)).then_some(None)
    }

    fn component(&self, vertex: Vertex) -> &Component {
        &self.labels[&vertex.block].components[vertex.label as usize - 1]
    }

    #[cfg(test)]
    pub fn connected_fragments(&mut self, changes: &AppliedChanges) -> Connectivity {
        ConnectivitySearch::new(changes, Vec::new())
            .advance(self, &mut crate::work::WorkBudget::new(usize::MAX))
            .unwrap()
    }

    #[cfg(test)]
    pub fn occupied(&self) -> usize {
        self.blocks.values().map(|block| block.occupied).sum()
    }
}

#[derive(serde::Serialize, Default)]
pub struct ConnectivitySearch {
    seeds: SearchSeeds,
    walk: Option<Walk>,
    labels: Option<LabelBuild>,
    #[serde(serialize_with = "crate::checksum::sorted_set")]
    touched_blocks: HashSet<Cell>,
    #[serde(serialize_with = "crate::checksum::sorted_set")]
    anchored: HashSet<Vertex>,
    #[serde(serialize_with = "crate::checksum::sorted_set")]
    detached: HashSet<Vertex>,
    fragments: Vec<Vec<Voxel>>,
    proof_steps: VecDeque<Option<u64>>,
    detached_cells: usize,
    detached_blocks: BTreeSet<Cell>,
    detached_cell_set: BlockCellSet,
}

#[derive(serde::Serialize)]
struct Walk {
    queue: Vec<Vertex>,
    #[serde(serialize_with = "crate::checksum::sorted_set")]
    seen: HashSet<Vertex>,
    blocks: BTreeSet<Cell>,
    cursor: usize,
    boundary: usize,
    support_probe: usize,
    unknown: bool,
    grounded: Option<bool>,
    proved_at: Option<u64>,
    ordered_members: MemberRows,
    members: Vec<Voxel>,
}

#[derive(serde::Serialize, Default)]
struct MemberRows {
    #[serde(serialize_with = "serialize_member_rows")]
    rows: BTreeMap<[i32; 3], MemberRow>,
}

#[derive(serde::Serialize, Default)]
struct MemberRow {
    occupied: u32,
    materials: [u8; 32],
}

fn serialize_member_rows<S: serde::Serializer>(
    rows: &BTreeMap<[i32; 3], MemberRow>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.collect_seq(rows)
}

impl MemberRows {
    fn add(&mut self, voxels: &[Voxel]) {
        for &Voxel { cell: Cell([x, y, z]), material_id } in voxels {
            let row = self.rows.entry([z, y, x.div_euclid(32)]).or_default();
            let bit = x.rem_euclid(32) as usize;
            debug_assert!(row.occupied & (1 << bit) == 0 || row.materials[bit] == material_id);
            row.occupied |= 1 << bit;
            row.materials[bit] = material_id;
        }
    }

    fn emit(&mut self, output: &mut Vec<Voxel>) {
        let mut left = 16;
        while left > 0 {
            let Some(mut entry) = self.rows.first_entry() else { break };
            let [z, y, word] = *entry.key();
            let row = entry.get_mut();
            while row.occupied != 0 && left > 0 {
                let bit = row.occupied.trailing_zeros();
                row.occupied &= row.occupied - 1;
                output.push(Voxel {
                    cell: Cell([word * 32 + bit as i32, y, z]),
                    material_id: row.materials[bit as usize],
                });
                left -= 1;
            }
            if row.occupied == 0 {
                entry.remove();
            }
        }
    }
}

pub(crate) struct ConnectivitySlices {
    pub(crate) labels: crate::work::WorkBudget,
    pub(crate) members: crate::work::WorkBudget,
    pub(crate) seams: crate::work::WorkBudget,
}

impl ConnectivitySlices {
    fn advance_labels(
        &mut self,
        terrain: &mut Terrain,
        key: Cell,
        build: &mut Option<LabelBuild>,
        budget: &mut crate::work::WorkBudget,
    ) -> bool {
        let before = budget.used();
        let complete = budget.with_allowance(self.labels.remaining(), |slice| {
            terrain.advance_labels(key, build, slice)
        });
        self.labels.charge(budget.used() - before);
        complete
    }
}

impl ConnectivitySearch {
    pub(crate) fn detached_inventory(&self) -> (usize, usize, Option<u64>) {
        let oldest = self.proof_steps.front().copied().flatten().into_iter()
            .chain(self.walk.as_ref().and_then(|walk| walk.proved_at))
            .min();
        (self.detached_cells, self.fragments.len(), oldest)
    }

    pub(crate) fn materializing_detached_walk(&self) -> bool {
        self.walk.as_ref().is_some_and(|walk| walk.grounded == Some(false))
    }

    #[cfg(test)]
    pub(crate) fn protects_detached_block(&self, touches: impl Fn(&Cell) -> bool) -> bool {
        self.detached_blocks.iter().any(&touches)
            || self.walk.as_ref().is_some_and(|walk| {
                walk.grounded == Some(false) && walk.blocks.iter().any(&touches)
            })
    }

    pub(crate) fn protects_detached_near(
        &self,
        min_cell: Cell,
        max_cell: Cell,
        block_overlaps: impl Fn(&Cell) -> bool,
    ) -> bool {
        self.detached_cell_set.intersects_box(min_cell, max_cell)
            || self.walk.as_ref().is_some_and(|walk| {
                walk.grounded == Some(false)
                    && walk.queue.get(walk.cursor..).is_some_and(|rest| {
                        rest.iter().any(|vertex| block_overlaps(&vertex.block))
                    })
            })
    }

    pub(crate) fn take_completed_proof(&mut self) -> Connectivity {
        Connectivity {
            status: Status::Ready,
            fragments: std::mem::take(&mut self.fragments),
            detached_cells: std::mem::take(&mut self.detached_cells),
            detached_blocks: std::mem::take(&mut self.detached_blocks),
            detached_cell_set: std::mem::take(&mut self.detached_cell_set),
            proof_steps: std::mem::take(&mut self.proof_steps),
        }
    }

    pub(crate) fn touches_blocks(&self, blocks: &HashSet<Cell>) -> bool {
        blocks.iter().any(|&block| self.touches_block(block))
    }

    pub(crate) fn touches_block(&self, block: Cell) -> bool {
        self.touched_blocks.contains(&block)
    }

    fn seed_is_resolved(&self, terrain: &Terrain, cell: Cell) -> bool {
        let block = cell.block();
        let Some(labels) = terrain.labels.get(&block) else { return !terrain.contains(cell) };
        let label = labels.slots[cell.index()];
        let vertex = Vertex { block, label };
        label == 0 || self.anchored.contains(&vertex) || self.detached.contains(&vertex)
    }

    #[cfg(test)]
    pub fn new(changes: &AppliedChanges, seeds: Vec<Cell>) -> Self {
        let mut search = Self::default();
        search.prepare(changes, &seeds, &mut crate::work::WorkBudget::new(usize::MAX));
        search
    }

    pub(crate) fn prepare(
        &mut self,
        changes: &AppliedChanges,
        seeds: &[Cell],
        budget: &mut crate::work::WorkBudget,
    ) -> bool {
        self.seeds.prepare(changes, seeds, budget, |_| true)
    }

    #[cfg(test)]
    pub fn advance(
        &mut self,
        terrain: &mut Terrain,
        budget: &mut crate::work::WorkBudget,
    ) -> Option<Connectivity> {
        self.advance_at(terrain, budget, None, &mut ConnectivitySlices {
            labels: crate::work::WorkBudget::new(usize::MAX),
            members: crate::work::WorkBudget::new(usize::MAX),
            seams: crate::work::WorkBudget::new(usize::MAX),
        })
    }

    pub(crate) fn advance_at(
        &mut self,
        terrain: &mut Terrain,
        budget: &mut crate::work::WorkBudget,
        proof_step: Option<u64>,
        slices: &mut ConnectivitySlices,
    ) -> Option<Connectivity> {
        debug_assert!(self.seeds.ready);
        let Some((min, max)) = self.seeds.bounds else {
            return Some(Connectivity {
                status: Status::NoChange,
                fragments: Vec::new(),
                detached_cells: 0,
                detached_blocks: BTreeSet::new(),
                detached_cell_set: BlockCellSet::default(),
                proof_steps: VecDeque::new(),
            });
        };
        if terrain.grid_size.is_some_and(|size| !min.in_grid(size) || !max.in_grid(size)) {
            return Some(Connectivity {
                status: Status::UnknownBoundary,
                fragments: Vec::new(),
                detached_cells: 0,
                detached_blocks: BTreeSet::new(),
                detached_cell_set: BlockCellSet::default(),
                proof_steps: VecDeque::new(),
            });
        }
        while budget.remaining() != 0 {
            let Some(walk) = &mut self.walk else {
                let Some(seed) = self.seeds.first() else {
                    return Some(self.take_completed_proof());
                };
                if self.seed_is_resolved(terrain, seed) {
                    budget.charge(1);
                    self.seeds.pop_first();
                    // Proven seeds only require lookups; a new walk pays its
                    // own label and graph work in seed order.
                    for _ in 1..8 {
                        if !self.seeds.first().is_some_and(|cell| self.seed_is_resolved(terrain, cell)) {
                            break;
                        }
                        self.seeds.pop_first();
                    }
                    continue;
                }
                let key = seed.block();
                if terrain.contains(seed) {
                    self.touched_blocks.insert(key);
                    if !slices.advance_labels(terrain, key, &mut self.labels, budget) {
                        return None;
                    }
                }
                if !budget.try_charge(1) {
                    return None;
                }
                self.seeds.pop_first();
                if let Some(start) = terrain.vertex(seed)
                    && !self.anchored.contains(&start)
                    && !self.detached.contains(&start)
                {
                    self.walk = Some(Walk {
                        queue: vec![start],
                        seen: HashSet::from([start]),
                        blocks: BTreeSet::from([start.block]),
                        cursor: 0,
                        boundary: 0,
                        support_probe: 0,
                        unknown: false,
                        grounded: None,
                        proved_at: None,
                        ordered_members: MemberRows::default(),
                        members: Vec::new(),
                    });
                }
                continue;
            };
            if let Some(grounded) = walk.grounded {
                if let Some(&vertex) = walk.queue.get(walk.cursor) {
                    if grounded {
                        budget.charge(1);
                        self.anchored.insert(vertex);
                    } else {
                        if !slices.members.try_charge(1) {
                            return None;
                        }
                        budget.charge(1);
                        let members = &terrain.component(vertex).members;
                        let end = (walk.boundary + 8).min(members.len());
                        walk.ordered_members.add(&members[walk.boundary..end]);
                        for voxel in &members[walk.boundary..end] {
                            self.detached_cell_set.insert(voxel.cell);
                        }
                        walk.boundary = end;
                        if end < members.len() {
                            continue;
                        }
                        self.detached.insert(vertex);
                        self.detached_blocks.insert(vertex.block);
                    }
                    walk.cursor += 1;
                    walk.boundary = 0;
                } else if !walk.ordered_members.rows.is_empty() {
                    if !slices.members.try_charge(1) {
                        return None;
                    }
                    budget.charge(1);
                    walk.ordered_members.emit(&mut walk.members);
                } else {
                    budget.charge(1);
                    if !grounded {
                        self.detached_cells += walk.members.len();
                        self.fragments.push(std::mem::take(&mut walk.members));
                        self.proof_steps.push_back(walk.proved_at);
                    }
                    self.walk = None;
                }
                continue;
            }
            let Some(&vertex) = walk.queue.get(walk.cursor) else {
                budget.charge(1);
                if walk.unknown {
                    return Some(Connectivity {
                        status: Status::UnknownBoundary,
                        fragments: Vec::new(),
                        detached_cells: 0,
                        detached_blocks: BTreeSet::new(),
                        detached_cell_set: BlockCellSet::default(),
                        proof_steps: VecDeque::new(),
                    });
                }
                walk.grounded = Some(false);
                walk.proved_at = proof_step;
                walk.cursor = 0;
                walk.boundary = 0;
                continue;
            };
            let component = terrain.component(vertex);
            if component.anchored || self.anchored.contains(&vertex) {
                budget.charge(1);
                walk.grounded = Some(true);
                walk.cursor = 0;
                walk.boundary = 0;
                continue;
            }
            // A full, uncut column down to y=0 proves support without
            // building its labels or visiting the surrounding blocks.
            if walk.support_probe < component.boundary.len() {
                budget.charge(1);
                let end = (walk.support_probe + 16).min(component.boundary.len());
                if component.boundary[walk.support_probe..end].iter().any(|&(neighbor, face)| {
                    if neighbor.0[1] >= vertex.block.origin().0[1]
                        || terrain.grid_size.is_some_and(|size| !neighbor.in_grid(size))
                        || terrain.face_released(face)
                    {
                        return false;
                    }
                    let block = neighbor.block();
                    self.touched_blocks.insert(block);
                    if block.0[1] == 1 {
                        self.touched_blocks.insert(block.offset(1, -1));
                    }
                    terrain.solid_ground_column(block)
                }) {
                    walk.grounded = Some(true);
                    walk.cursor = 0;
                    walk.boundary = 0;
                }
                walk.support_probe = end;
                continue;
            }
            if walk.boundary == component.boundary.len() {
                budget.charge(1);
                walk.cursor += 1;
                walk.boundary = 0;
                walk.support_probe = 0;
                continue;
            }
            let start = walk.boundary;
            let end = (start + slices.seams.remaining().min(4)).min(component.boundary.len());
            for &(neighbor, face) in &component.boundary[start..end] {
                if terrain.face_released(face) {
                    // Closed faces require no vertex lookup.
                } else if terrain.grid_size.is_some_and(|size| !neighbor.in_grid(size)) {
                    walk.unknown = true;
                } else {
                    let key = neighbor.block();
                    self.touched_blocks.insert(key);
                    let Some(next) = terrain.cached_seam_vertex(neighbor, key) else { break };
                    if let Some(next) = next && walk.seen.insert(next) {
                        walk.queue.push(next);
                        walk.blocks.insert(next.block);
                    }
                }
                walk.boundary += 1;
            }
            if walk.boundary != start {
                budget.charge(1);
                slices.seams.charge(walk.boundary - start);
                continue;
            }
            let &(neighbor, _) = component.boundary.get(start).unwrap();
            let key = neighbor.block();
            if slices.seams.remaining() == 0
                || !slices.advance_labels(terrain, key, &mut self.labels, budget)
                || !budget.try_charge(1)
            {
                return None;
            }
            slices.seams.charge(1);
            walk.boundary += 1;
            if let Some(next) = terrain.vertex(neighbor)
                && walk.seen.insert(next)
            {
                walk.queue.push(next);
                walk.blocks.insert(next.block);
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn label_and_member_slices_resume_to_the_same_sorted_piece() {
        let mut terrain = Terrain::default();
        let expected: Vec<_> = cells(Cell([-34, WIDTH, -1]), Cell([70, 2, 2]))
            .map(|cell| Voxel { cell, material_id: if cell.0[0] % 2 == 0 { 1 } else { 4 } })
            .collect();
        for &voxel in expected.iter().rev() {
            terrain.insert(voxel);
        }
        let mut search = ConnectivitySearch::new(&AppliedChanges::default(), vec![expected[0].cell]);
        let mut touched_labels = false;
        let mut touched_members = false;
        let result = (0..5_000).find_map(|_| {
            let mut work = crate::work::WorkBudget::new(32);
            let mut slices = ConnectivitySlices {
                labels: crate::work::WorkBudget::new(3),
                members: crate::work::WorkBudget::new(2),
                seams: crate::work::WorkBudget::new(17),
            };
            let result = search.advance_at(&mut terrain, &mut work, None, &mut slices);
            touched_labels |= slices.labels.used() == 3;
            touched_members |= slices.members.used() == 2;
            result
        }).expect("both limited phases resume");
        assert!(touched_labels && touched_members);
        assert_eq!(result.fragments, [expected]);
    }

    #[test]
    fn standing_neighbor_slots_keep_the_lower_cell_face_at_block_seams() {
        let mut terrain = Terrain::default();
        let left = Cell([15, 17, -1]);
        let right = left.offset(0, 1);
        for cell in [left.offset(0, -1), left, right, right.offset(0, 1)] {
            terrain.insert(Voxel { cell, material_id: 1 });
        }
        let face = Face { lower: left, axis: 0 };
        assert!(terrain.release_face(face));
        for cell in [left, right] {
            let actual: Vec<_> = terrain.standing_neighbors(cell).collect();
            let expected: Vec<_> = neighbors(cell).map(|(next, face)| {
                let contents = if terrain.face_released(face) { None }
                    else { terrain.material_and_ground(next) };
                (next, face, contents)
            }).collect();
            assert!(actual == expected);
        }
    }

    #[test]
    fn an_empty_seam_does_not_build_the_adjacent_occupied_block() {
        let mut terrain = Terrain::default();
        let voxel = |x| Voxel { cell: Cell([x, WIDTH, 3]), material_id: 1 };
        terrain.insert(voxel(15));
        terrain.insert(voxel(17));
        let search = |terrain: &mut Terrain| {
            ConnectivitySearch::new(&AppliedChanges::default(), vec![voxel(15).cell])
                .advance(terrain, &mut crate::work::WorkBudget::new(usize::MAX))
                .unwrap()
        };
        assert_eq!(search(&mut terrain).fragments, vec![vec![voxel(15)]]);
        assert!(!terrain.labels.contains_key(&voxel(17).cell.block()));
        terrain.insert(voxel(16));
        assert_eq!(search(&mut terrain).fragments, vec![vec![voxel(15), voxel(16), voxel(17)]]);
    }

    #[test]
    fn a_cold_block_search_does_not_build_all_labels_on_its_first_unit() {
        let mut terrain = Terrain::default();
        let seed = Cell([0, WIDTH, 0]);
        terrain.insert(Voxel { cell: seed, material_id: 1 });
        let mut search = ConnectivitySearch::new(&AppliedChanges::default(), vec![seed]);
        let mut budget = crate::work::WorkBudget::new(1);
        assert!(search.advance(&mut terrain, &mut budget).is_none());
        assert!(!terrain.labels.contains_key(&seed.block()));
        for _ in 0..10_000 {
            let mut budget = crate::work::WorkBudget::new(1);
            if let Some(result) = search.advance(&mut terrain, &mut budget) {
                assert_eq!(result.status, Status::Ready);
                assert_eq!(result.fragments, vec![vec![Voxel { cell: seed, material_id: 1 }]]);
                return;
            }
        }
        panic!("a one-unit budget must make progress");
    }

    #[test]
    fn dense_seed_rows_keep_lattice_order_across_negative_coordinates_and_word_seams() {
        let expected: Vec<_> = cells(Cell([-67, -2, -1]), Cell([134, 5, 4]))
            .filter(|cell| (cell.0[0] + cell.0[2]) % 5 != 0)
            .collect();
        let mut seeds: Vec<_> = expected.iter().rev().chain(&expected).copied().collect();
        let mut ordered = SearchSeeds::default();
        let changes = AppliedChanges::default();
        while !ordered.prepare(&changes, &seeds, &mut crate::work::WorkBudget::new(1), |_| true) {}
        for &cell in &expected {
            assert_eq!(ordered.first(), Some(cell));
            ordered.pop_first();
        }
        assert_eq!(ordered.first(), None);
        sort_unique_seeds(&mut seeds);
        assert_eq!(seeds, expected);
    }

    #[test]
    fn filled_column_only_supports_the_upper_blocks_across_an_intact_seam() {
        let mut terrain = Terrain::default();
        let size = Cell([WIDTH, 3 * WIDTH, WIDTH]);
        let origin = Cell([0, 0, 0]);
        let voxel = |cell| Voxel {
            cell,
            material_id: 1,
        };
        for cell in cells(origin, size) {
            terrain.insert(voxel(cell));
        }
        let top_seed = Cell([0, 2 * WIDTH, 0]);
        let search = |terrain: &mut Terrain| {
            ConnectivitySearch::new(&AppliedChanges::default(), vec![top_seed])
                .advance(terrain, &mut crate::work::WorkBudget::new(usize::MAX))
                .unwrap()
        };
        assert!(search(&mut terrain).fragments.is_empty());

        terrain.apply(&Changes {
            released_faces: cells(Cell([0, WIDTH - 1, 0]), Cell([WIDTH, 1, WIDTH]))
                .map(|lower| Face { lower, axis: 1 })
                .collect(),
            ..Changes::default()
        });
        let result = search(&mut terrain);
        assert_eq!(result.status, Status::Ready);
        let expected: Vec<_> = cells(Cell([0, WIDTH, 0]), Cell([WIDTH, 2 * WIDTH, WIDTH]))
            .map(voxel)
            .collect();
        assert_eq!(result.fragments, vec![expected]);
    }

    #[test]
    fn releasing_a_face_detaches_an_otherwise_anchored_neighbor() {
        // The last pair shares a face at a block boundary.
        let mut terrain = Terrain::default();
        for cell in [
            Cell([15, 0, 0]),
            Cell([15, 1, 0]),
            Cell([16, 1, 0]),
            Cell([15, 2, 0]),
        ] {
            terrain.insert(Voxel {
                cell,
                material_id: 1,
            });
        }
        let removed = Cell([15, 2, 0]);
        let applied = terrain.apply(&Changes {
            removed: vec![removed],
            ..Changes::default()
        });
        assert!(terrain.connected_fragments(&applied).fragments.is_empty());
        let face = Face {
            lower: Cell([15, 1, 0]),
            axis: 0,
        };
        let applied = terrain.apply(&Changes {
            removed: Vec::new(),
            released_faces: vec![face],
        });
        let result = terrain.connected_fragments(&applied);
        assert_eq!(
            result.fragments,
            vec![vec![Voxel {
                cell: Cell([16, 1, 0]),
                material_id: 1
            }]]
        );
    }

    #[test]
    fn detached_walk_protects_only_its_own_blocks_not_grounded_walks() {
        let mut terrain = Terrain::default();
        for cell in [Cell([1, 0, 0]), Cell([1, 1, 0])] {
            terrain.insert(Voxel { cell, material_id: 1 });
        }
        for cell in cells(Cell([10, 48, 0]), Cell([10, 2, 1])) {
            terrain.insert(Voxel { cell, material_id: 1 });
        }
        let grounded_block = Cell([0, 0, 0]);
        let detached_blocks = [Cell([0, 3, 0]), Cell([1, 3, 0])];
        let mut search = ConnectivitySearch::new(
            &AppliedChanges::default(),
            vec![Cell([1, 1, 0]), Cell([10, 48, 0])],
        );
        let mut checked = false;
        for _ in 0..10_000 {
            let mut budget = crate::work::WorkBudget::new(1);
            let done = search.advance(&mut terrain, &mut budget).is_some();
            if search.materializing_detached_walk() {
                assert!(search.touched_blocks.contains(&grounded_block));
                assert!(!search.protects_detached_block(|&block| block == grounded_block));
                for block in detached_blocks {
                    assert!(search.protects_detached_block(|&candidate| candidate == block));
                }
                checked = true;
                break;
            }
            assert!(!done, "detached walk must materialize before finishing");
        }
        assert!(checked);
    }

    #[test]
    fn block_cell_set_intersects_box_checks_exact_cell_ranges() {
        let mut set = BlockCellSet::default();
        set.insert(Cell([2, 14, 2]));
        set.insert(Cell([16, 0, 15]));
        // Different Y inside the same block must not collide.
        assert!(!set.intersects_box(Cell([1, 1, 1]), Cell([3, 5, 3])));
        // Hit inside the same block.
        assert!(set.intersects_box(Cell([2, 13, 2]), Cell([2, 15, 2])));
        // Hit crossing block boundary at x=15..16, z=15.
        assert!(!set.intersects_box(Cell([15, 0, 14]), Cell([15, 1, 15])));
        assert!(set.intersects_box(Cell([15, 0, 14]), Cell([16, 1, 15])));
    }
}
