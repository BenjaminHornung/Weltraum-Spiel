use std::collections::{HashMap, HashSet};

#[cfg(test)]
use serde::Deserialize;

pub const WIDTH: i32 = 16;
const BLOCK_CELLS: usize = 4096;
pub const CELL_METERS: f64 = 0.125;

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[cfg_attr(test, derive(Deserialize), serde(transparent))]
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

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Face {
    pub lower: Cell,
    pub axis: usize,
}

impl Face {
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

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg_attr(test, derive(Deserialize), serde(rename_all = "camelCase"))]
pub struct Voxel {
    pub cell: Cell,
    pub material_id: u8,
}

struct Block {
    slots: Box<[u8; BLOCK_CELLS]>,
    // The lower cell owns each positive face, including faces across a block seam.
    released_faces: Option<Box<[u8; BLOCK_CELLS]>>,
    occupied: usize,
}

impl Default for Block {
    fn default() -> Self {
        Self {
            slots: Box::new([0; BLOCK_CELLS]),
            released_faces: None,
            occupied: 0,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
struct Vertex {
    block: Cell,
    label: u16,
}

#[derive(Default)]
struct Component {
    anchored: bool,
    members: Vec<Voxel>,
    boundary: Vec<(Cell, Face)>,
}

struct Labels {
    slots: Box<[u16; BLOCK_CELLS]>,
    components: Vec<Component>,
}

#[derive(Default)]
pub struct Changes {
    pub removed: Vec<Cell>,
    pub released_faces: Vec<Face>,
}

#[derive(Default)]
pub struct AppliedChanges {
    pub removed: Vec<Cell>,
    pub released_faces: Vec<Face>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg_attr(test, derive(Deserialize))]
pub enum Status {
    Ready,
    NoChange,
    UnknownBoundary,
}

pub struct Connectivity {
    pub status: Status,
    pub fragments: Vec<Vec<Voxel>>,
}

#[derive(Default)]
pub struct Terrain {
    blocks: HashMap<Cell, Block>,
    labels: HashMap<Cell, Labels>,
    material_counts: [usize; crate::material::COUNT],
    // Reference fixtures have unknown edges. The Sprengplatz is fully loaded.
    grid_size: Option<Cell>,
}

impl Terrain {
    #[cfg(test)]
    pub fn bounded(size: Cell) -> Self {
        Self {
            grid_size: Some(size),
            ..Self::default()
        }
    }

    pub fn insert(&mut self, voxel: Voxel) {
        let key = voxel.cell.block();
        let block = self.blocks.entry(key).or_default();
        let slot = &mut block.slots[voxel.cell.index()];
        if *slot != 0 {
            self.material_counts[*slot as usize] -= 1;
        }
        self.material_counts[voxel.material_id as usize] += 1;
        block.occupied += usize::from(*slot == 0);
        *slot = voxel.material_id;
        self.labels.remove(&key);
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
            if let Some(flags) = self
                .blocks
                .get_mut(&neighbor)
                .and_then(|block| block.released_faces.as_mut())
            {
                flags[voxel.cell.offset(axis, -1).index()] &= !(1 << axis);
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

    pub fn block_cells(&self, key: Cell) -> impl Iterator<Item = Cell> + '_ {
        self.blocks.get(&key).into_iter().flat_map(move |block| {
            block
                .slots
                .iter()
                .enumerate()
                .filter(|(_, slot)| **slot != 0)
                .map(move |(index, _)| Cell::from_index(index, key.origin()))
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
        let mut bits = [0; BLOCK_CELLS / 8];
        if let Some(block) = self.blocks.get(&key) {
            for (index, &slot) in block.slots.iter().enumerate() {
                if slot != 0 {
                    bits[index / 8] |= 1 << (index % 8);
                }
            }
        }
        bits
    }

    pub fn contains(&self, cell: Cell) -> bool {
        self.material_at(cell).is_some()
    }

    pub fn material_at(&self, cell: Cell) -> Option<u8> {
        let id = self.blocks.get(&cell.block())?.slots[cell.index()];
        (id != 0).then_some(id)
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
        self.blocks
            .get(&face.lower.block())
            .and_then(|block| block.released_faces.as_ref())
            .is_some_and(|flags| flags[face.lower.index()] & (1 << face.axis) != 0)
    }

    pub fn remove(&mut self, cell: Cell) -> bool {
        let key = cell.block();
        let Some(block) = self.blocks.get_mut(&key) else {
            return false;
        };
        let slot = &mut block.slots[cell.index()];
        if *slot == 0 {
            return false;
        }
        self.material_counts[*slot as usize] -= 1;
        *slot = 0;
        block.occupied -= 1;
        if block.occupied == 0 {
            self.blocks.remove(&key);
        }
        self.labels.remove(&key);
        true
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
            if self.contains(face.lower) && self.contains(face.upper()) && !self.face_released(face)
            {
                let key = face.lower.block();
                let block = self.blocks.get_mut(&key).unwrap();
                let flags = block
                    .released_faces
                    .get_or_insert_with(|| Box::new([0; BLOCK_CELLS]));
                flags[face.lower.index()] |= 1 << face.axis;
                self.labels.remove(&key);
                released_faces.push(face);
            }
        }
        AppliedChanges {
            removed,
            released_faces,
        }
    }

    #[cfg(test)]
    pub fn warm(&mut self) {
        for key in self.block_keys() {
            self.build_labels(key);
        }
    }

    fn build_labels(&mut self, key: Cell) {
        if self.labels.contains_key(&key) {
            return;
        }
        let Some(block) = self.blocks.get(&key) else {
            return;
        };
        let mut labels = Labels {
            slots: Box::new([0; BLOCK_CELLS]),
            components: Vec::new(),
        };
        let origin = key.origin();
        let width = WIDTH as usize;
        let strides = [1, width, width * width];
        let mut queue = Vec::new();
        for index in 0..BLOCK_CELLS {
            if block.slots[index] == 0 || labels.slots[index] != 0 {
                continue;
            }
            let label = labels.components.len() as u16 + 1;
            let mut component = Component::default();
            labels.slots[index] = label;
            queue.push(index);
            while let Some(index) = queue.pop() {
                let cell = Cell::from_index(index, origin);
                component.anchored |= cell.0[1] == 0;
                component.members.push(Voxel {
                    cell,
                    material_id: block.slots[index],
                });
                for (axis, stride) in strides.into_iter().enumerate() {
                    let local = (index / stride) % width;
                    for (direction, edge) in [(-1, local == 0), (1, local == width - 1)] {
                        if edge {
                            let neighbor = cell.offset(axis, direction);
                            let lower = if direction == -1 { neighbor } else { cell };
                            component.boundary.push((neighbor, Face { lower, axis }));
                            continue;
                        }
                        let slot = if direction == -1 {
                            index - stride
                        } else {
                            index + stride
                        };
                        if labels.slots[slot] != 0 || block.slots[slot] == 0 {
                            continue;
                        }
                        let lower = index.min(slot);
                        let released = block
                            .released_faces
                            .as_ref()
                            .is_some_and(|flags| flags[lower] & (1 << axis) != 0);
                        if !released {
                            labels.slots[slot] = label;
                            queue.push(slot);
                        }
                    }
                }
            }
            labels.components.push(component);
        }
        self.labels.insert(key, labels);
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

    fn vertex(&mut self, cell: Cell) -> Option<Vertex> {
        let block = cell.block();
        self.build_labels(block);
        let label = self.labels.get(&block)?.slots[cell.index()];
        (label != 0).then_some(Vertex { block, label })
    }

    fn pay_for_labels(&self, cell: Cell, budget: &mut crate::work::WorkBudget) -> bool {
        let key = cell.block();
        if self.labels.contains_key(&key) {
            return true;
        }
        let Some(block) = self.blocks.get(&key) else {
            return true;
        };
        // Within a block the flood follows slot indices. Only seam entries
        // need world coordinates and face records.
        let charge = 80 + block.occupied.div_ceil(8);
        budget.try_charge(charge.min(budget.limit().saturating_sub(1)))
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

pub struct ConnectivitySearch {
    seeds: Vec<Cell>,
    cursor: usize,
    walk: Option<Walk>,
    anchored: HashSet<Vertex>,
    detached: HashSet<Vertex>,
    fragments: Vec<Vec<Voxel>>,
}

struct Walk {
    queue: Vec<Vertex>,
    seen: HashSet<Vertex>,
    cursor: usize,
    boundary: usize,
    unknown: bool,
}

impl ConnectivitySearch {
    pub fn new(changes: &AppliedChanges, mut seeds: Vec<Cell>) -> Self {
        seeds.extend(
            changes
                .removed
                .iter()
                .flat_map(|&cell| neighbors(cell).map(|(cell, _)| cell)),
        );
        seeds.extend(
            changes
                .released_faces
                .iter()
                .flat_map(|face| [face.lower, face.upper()]),
        );
        seeds.sort_unstable_by_key(|cell| cell.order_zyx());
        seeds.dedup();
        Self {
            seeds,
            cursor: 0,
            walk: None,
            anchored: HashSet::new(),
            detached: HashSet::new(),
            fragments: Vec::new(),
        }
    }

    pub fn advance(
        &mut self,
        terrain: &mut Terrain,
        budget: &mut crate::work::WorkBudget,
    ) -> Option<Connectivity> {
        if self.seeds.is_empty() {
            return Some(Connectivity {
                status: Status::NoChange,
                fragments: Vec::new(),
            });
        }
        if self.cursor == 0
            && terrain
                .grid_size
                .is_some_and(|size| self.seeds.iter().any(|seed| !seed.in_grid(size)))
        {
            return Some(Connectivity {
                status: Status::UnknownBoundary,
                fragments: Vec::new(),
            });
        }
        while budget.try_charge(1) {
            let Some(walk) = &mut self.walk else {
                let Some(&seed) = self.seeds.get(self.cursor) else {
                    return Some(Connectivity {
                        status: Status::Ready,
                        fragments: std::mem::take(&mut self.fragments),
                    });
                };
                if !terrain.contains(seed) {
                    self.cursor += 1;
                    continue;
                }
                if !terrain.pay_for_labels(seed, budget) {
                    return None;
                }
                self.cursor += 1;
                if let Some(start) = terrain.vertex(seed)
                    && !self.anchored.contains(&start)
                    && !self.detached.contains(&start)
                {
                    self.walk = Some(Walk {
                        queue: vec![start],
                        seen: HashSet::from([start]),
                        cursor: 0,
                        boundary: 0,
                        unknown: false,
                    });
                }
                continue;
            };
            let Some(&vertex) = walk.queue.get(walk.cursor) else {
                let walk = self.walk.take().unwrap();
                if walk.unknown {
                    return Some(Connectivity {
                        status: Status::UnknownBoundary,
                        fragments: Vec::new(),
                    });
                }
                self.detached.extend(walk.seen);
                let mut members: Vec<_> = walk
                    .queue
                    .into_iter()
                    .flat_map(|vertex| terrain.component(vertex).members.iter().copied())
                    .collect();
                members.sort_unstable_by_key(|voxel| voxel.cell.order_zyx());
                self.fragments.push(members);
                continue;
            };
            let component = terrain.component(vertex);
            if component.anchored || self.anchored.contains(&vertex) {
                self.anchored.extend(self.walk.take().unwrap().seen);
                continue;
            }
            // A full, uncut column down to y=0 proves support without
            // building its labels or visiting the surrounding blocks.
            if walk.boundary == 0
                && component.boundary.iter().any(|&(neighbor, face)| {
                    neighbor.0[1] < vertex.block.origin().0[1]
                        && terrain.grid_size.is_none_or(|size| neighbor.in_grid(size))
                        && !terrain.face_released(face)
                        && terrain.solid_ground_column(neighbor.block())
                })
            {
                self.anchored.extend(self.walk.take().unwrap().seen);
                continue;
            }
            let Some(&(neighbor, face)) = component.boundary.get(walk.boundary) else {
                walk.cursor += 1;
                walk.boundary = 0;
                continue;
            };
            if terrain.face_released(face) {
                walk.boundary += 1;
                continue;
            }
            if terrain
                .grid_size
                .is_some_and(|size| !neighbor.in_grid(size))
            {
                walk.boundary += 1;
                walk.unknown = true;
                continue;
            }
            if !terrain.pay_for_labels(neighbor, budget) {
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
