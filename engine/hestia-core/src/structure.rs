use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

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

    pub(crate) fn intersects(&self, other: &Self) -> bool {
        other.0.iter().any(|(key, changed)| {
            self.0.get(key).is_some_and(|present| {
                present.iter().zip(changed).any(|(a, b)| a & b != 0)
            })
        })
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
}

#[derive(Default)]
pub struct Terrain {
    blocks: HashMap<Cell, Block>,
    labels: HashMap<Cell, Labels>,
    material_counts: [usize; crate::material::COUNT],
    changed_material_blocks: Option<BTreeSet<Cell>>,
    // Reference fixtures have unknown edges. The Sprengplatz is fully loaded.
    grid_size: Option<Cell>,
}

#[derive(Default)]
pub struct MaterialBlocks {
    pub keys: Vec<i32>,
    pub offsets: Vec<u32>,
    pub values: Vec<u8>,
}

impl Terrain {
    pub(crate) fn track_material_changes(&mut self) {
        self.changed_material_blocks = Some(BTreeSet::new());
    }

    pub(crate) fn tracks_material_changes(&self) -> bool {
        self.changed_material_blocks.is_some()
    }

    pub(crate) fn take_material_blocks(&mut self) -> MaterialBlocks {
        let mut result = MaterialBlocks::default();
        let Some(changed) = &mut self.changed_material_blocks else { return result };
        result.offsets.push(0);
        for key in std::mem::take(changed) {
            result.keys.extend(key.0);
            if let Some(block) = self.blocks.get(&key) {
                let first = block.slots[0] & MATERIAL;
                if block.occupied == BLOCK_CELLS && block.slots.iter().all(|slot| slot & MATERIAL == first) {
                    result.values.push(first);
                } else {
                    result.values.extend(block.slots.iter().map(|slot| slot & MATERIAL));
                }
            } else {
                result.values.push(0);
            }
            result.offsets.push(result.values.len() as u32);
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
        let id = self.blocks.get(&cell.block())?.slots[cell.index()];
        let role = if id & BEDROCK_COLUMN != 0 {
            GroundRole::BedrockColumn
        } else if id & ROCK != 0 {
            GroundRole::Rock
        } else {
            GroundRole::Structure
        };
        (id != 0).then_some((id & MATERIAL, role))
    }

    pub fn stock(&self) -> crate::material::Stock {
        let mut stock = crate::material::Stock::default();
        for (id, count) in self.material_counts.iter().copied().enumerate().skip(1) {
            stock.cells += count;
            stock.mass_kg += count as f64 * crate::material::cell_mass(id as u8);
        }
        stock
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
}

#[derive(serde::Serialize)]
struct Walk {
    queue: Vec<Vertex>,
    #[serde(serialize_with = "crate::checksum::sorted_set")]
    seen: HashSet<Vertex>,
    cursor: usize,
    boundary: usize,
    support_probe: usize,
    unknown: bool,
    grounded: Option<bool>,
    ordered_members: BTreeSet<([i32; 3], u8)>,
    members: Vec<Voxel>,
}

impl ConnectivitySearch {
    pub(crate) fn touches_blocks(&self, blocks: &HashSet<Cell>) -> bool {
        blocks.iter().any(|block| self.touched_blocks.contains(block))
    }

    pub(crate) fn is_detached(&self, terrain: &Terrain, cell: Cell) -> bool {
        let block = cell.block();
        terrain.labels.get(&block).is_some_and(|labels| {
            self.detached.contains(&Vertex {
                block,
                label: labels.slots[cell.index()],
            })
        })
    }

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

    pub fn advance(
        &mut self,
        terrain: &mut Terrain,
        budget: &mut crate::work::WorkBudget,
    ) -> Option<Connectivity> {
        debug_assert!(self.seeds.ready);
        let Some((min, max)) = self.seeds.bounds else {
            return Some(Connectivity {
                status: Status::NoChange,
                fragments: Vec::new(),
            });
        };
        if terrain.grid_size.is_some_and(|size| !min.in_grid(size) || !max.in_grid(size)) {
            return Some(Connectivity {
                status: Status::UnknownBoundary,
                fragments: Vec::new(),
            });
        }
        while budget.remaining() != 0 {
            let Some(walk) = &mut self.walk else {
                let Some(seed) = self.seeds.first() else {
                    return Some(Connectivity {
                        status: Status::Ready,
                        fragments: std::mem::take(&mut self.fragments),
                    });
                };
                let key = seed.block();
                if terrain.contains(seed) {
                    self.touched_blocks.insert(key);
                    if !terrain.advance_labels(key, &mut self.labels, budget) {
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
                        cursor: 0,
                        boundary: 0,
                        support_probe: 0,
                        unknown: false,
                        grounded: None,
                        ordered_members: BTreeSet::new(),
                        members: Vec::new(),
                    });
                }
                continue;
            };
            if let Some(grounded) = walk.grounded {
                budget.charge(1);
                if let Some(&vertex) = walk.queue.get(walk.cursor) {
                    if grounded {
                        self.anchored.insert(vertex);
                    } else {
                        let members = &terrain.component(vertex).members;
                        let end = (walk.boundary + 8).min(members.len());
                        walk.ordered_members.extend(members[walk.boundary..end].iter()
                            .map(|voxel| (voxel.cell.order_zyx(), voxel.material_id)));
                        walk.boundary = end;
                        if end < members.len() {
                            continue;
                        }
                        self.detached.insert(vertex);
                    }
                    walk.cursor += 1;
                    walk.boundary = 0;
                } else if !walk.ordered_members.is_empty() {
                    for _ in 0..8 {
                        let Some(([z, y, x], material_id)) = walk.ordered_members.pop_first() else {
                            break;
                        };
                        walk.members.push(Voxel { cell: Cell([x, y, z]), material_id });
                    }
                } else {
                    if !grounded {
                        self.fragments.push(std::mem::take(&mut walk.members));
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
                    });
                }
                walk.grounded = Some(false);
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
            let Some(&(neighbor, face)) = component.boundary.get(walk.boundary) else {
                budget.charge(1);
                walk.cursor += 1;
                walk.boundary = 0;
                walk.support_probe = 0;
                continue;
            };
            if terrain.face_released(face) {
                budget.charge(1);
                walk.boundary += 1;
                continue;
            }
            if terrain
                .grid_size
                .is_some_and(|size| !neighbor.in_grid(size))
            {
                budget.charge(1);
                walk.boundary += 1;
                walk.unknown = true;
                continue;
            }
            let key = neighbor.block();
            self.touched_blocks.insert(key);
            if !terrain.advance_labels(key, &mut self.labels, budget) || !budget.try_charge(1) {
                return None;
            }
            walk.boundary += 1;
            if let Some(next) = terrain.vertex(neighbor)
                && walk.seen.insert(next)
            {
                walk.queue.push(next);
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
