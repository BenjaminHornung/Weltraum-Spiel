use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};

pub const WIDTH: i32 = 16;
const BLOCK_CELLS: usize = 4096;
pub const CELL_METERS: f64 = 0.125;
pub const DENSITIES: [f64; 5] = [0.0, 2400.0, 2400.0, 1500.0, 1200.0];

#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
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

fn neighbors(cell: Cell) -> impl Iterator<Item = (Cell, Face)> {
    (0..3).flat_map(move |axis| {
        let lower = cell.offset(axis, -1);
        [
            (lower, Face { lower, axis }),
            (cell.offset(axis, 1), Face { lower: cell, axis }),
        ]
    })
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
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

#[derive(Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppliedChanges {
    pub removed: Vec<Cell>,
    #[serde(skip)]
    pub released_faces: Vec<Face>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub enum Status {
    Ready,
    NoChange,
    UnknownBoundary,
}

#[derive(Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConnectivityWork {
    pub blocks_built: usize,
    pub components_visited: usize,
    pub slots_scanned: usize,
    pub occupied_cells_labeled: usize,
    pub cells_in_visited_components: usize,
    pub boundary_cells_tested: usize,
}

pub struct Connectivity {
    pub status: Status,
    pub fragments: Vec<Vec<Voxel>>,
    pub work: ConnectivityWork,
}

#[derive(Default)]
pub struct Terrain {
    blocks: HashMap<Cell, Block>,
    labels: HashMap<Cell, Labels>,
    face_mask_blocks: usize,
    // The reference fixtures have finite, unknown edges. Spike scenes use sparse known space.
    grid_size: Option<Cell>,
}

impl Terrain {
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
        block.occupied += usize::from(*slot == 0);
        *slot = voxel.material_id;
        self.labels.remove(&key);
    }

    pub fn block_keys(&self) -> Vec<Cell> {
        let mut keys: Vec<_> = self.blocks.keys().copied().collect();
        keys.sort_unstable_by_key(|key| key.order_zyx());
        keys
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

    pub fn contains(&self, cell: Cell) -> bool {
        self.blocks
            .get(&cell.block())
            .is_some_and(|block| block.slots[cell.index()] != 0)
    }

    pub fn face_storage_bytes(&self) -> usize {
        self.face_mask_blocks * BLOCK_CELLS
    }

    fn face_released(&self, face: Face) -> bool {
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
        *slot = 0;
        block.occupied -= 1;
        if block.occupied == 0 {
            self.face_mask_blocks -= usize::from(block.released_faces.is_some());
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
                self.face_mask_blocks += usize::from(block.released_faces.is_none());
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

    pub fn warm(&mut self) {
        for key in self.block_keys() {
            self.build_labels(key);
        }
    }

    fn build_labels(&mut self, key: Cell) -> bool {
        if self.labels.contains_key(&key) {
            return false;
        }
        let Some(block) = self.blocks.get(&key) else {
            return false;
        };
        let mut labels = Labels {
            slots: Box::new([0; BLOCK_CELLS]),
            components: Vec::new(),
        };
        let mut queue = Vec::new();
        for index in 0..BLOCK_CELLS {
            if block.slots[index] == 0 || labels.slots[index] != 0 {
                continue;
            }
            let label = labels.components.len() as u16 + 1;
            let mut component = Component::default();
            labels.slots[index] = label;
            queue.push(Cell::from_index(index, key.origin()));
            while let Some(cell) = queue.pop() {
                component.anchored |= cell.0[1] == 0;
                component.members.push(Voxel {
                    cell,
                    material_id: block.slots[cell.index()],
                });
                for (neighbor, face) in neighbors(cell) {
                    if neighbor.block() != key {
                        component.boundary.push((neighbor, face));
                        continue;
                    }
                    let slot = neighbor.index();
                    let released = block
                        .released_faces
                        .as_ref()
                        .is_some_and(|flags| flags[face.lower.index()] & (1 << face.axis) != 0);
                    if labels.slots[slot] == 0 && block.slots[slot] != 0 && !released {
                        labels.slots[slot] = label;
                        queue.push(neighbor);
                    }
                }
            }
            labels.components.push(component);
        }
        self.labels.insert(key, labels);
        true
    }

    fn vertex(&mut self, cell: Cell, work: &mut ConnectivityWork) -> Option<Vertex> {
        let block = cell.block();
        if self.build_labels(block) {
            work.blocks_built += 1;
            work.slots_scanned += BLOCK_CELLS;
            work.occupied_cells_labeled += self.blocks[&block].occupied;
        }
        let label = self.labels.get(&block)?.slots[cell.index()];
        (label != 0).then_some(Vertex { block, label })
    }

    fn component(&self, vertex: Vertex) -> &Component {
        &self.labels[&vertex.block].components[vertex.label as usize - 1]
    }

    pub fn connected_fragments(&mut self, changes: &AppliedChanges) -> Connectivity {
        let mut work = ConnectivityWork::default();
        if changes.removed.is_empty() && changes.released_faces.is_empty() {
            return Connectivity {
                status: Status::NoChange,
                fragments: Vec::new(),
                work,
            };
        }
        let mut seeds: Vec<_> = changes
            .removed
            .iter()
            .flat_map(|&cell| neighbors(cell).map(|(cell, _)| cell))
            .chain(
                changes
                    .released_faces
                    .iter()
                    .flat_map(|face| [face.lower, face.upper()]),
            )
            .collect();
        seeds.sort_unstable_by_key(|cell| cell.order_zyx());
        seeds.dedup();
        if self
            .grid_size
            .is_some_and(|size| seeds.iter().any(|seed| !seed.in_grid(size)))
        {
            return Connectivity {
                status: Status::UnknownBoundary,
                fragments: Vec::new(),
                work,
            };
        }

        let mut anchored = HashSet::new();
        let mut detached = HashSet::new();
        let mut fragments = Vec::new();
        for seed in seeds {
            let Some(start) = self.vertex(seed, &mut work) else {
                continue;
            };
            if anchored.contains(&start) || detached.contains(&start) {
                continue;
            }
            let mut queue = vec![start];
            let mut visited = HashSet::from([start]);
            let mut cursor = 0;
            let mut supported = false;
            let mut unknown = false;
            while cursor < queue.len() {
                let vertex = queue[cursor];
                cursor += 1;
                work.components_visited += 1;
                let component = self.component(vertex);
                work.cells_in_visited_components += component.members.len();
                if component.anchored || anchored.contains(&vertex) {
                    supported = true;
                    break;
                }
                let boundary_count = component.boundary.len();
                work.boundary_cells_tested += boundary_count;
                for index in 0..boundary_count {
                    let (neighbor, face) = self.component(vertex).boundary[index];
                    if self.face_released(face) {
                        continue;
                    }
                    if self.grid_size.is_some_and(|size| !neighbor.in_grid(size)) {
                        unknown = true;
                        continue;
                    }
                    if let Some(next) = self.vertex(neighbor, &mut work) {
                        if visited.insert(next) {
                            queue.push(next);
                        }
                    }
                }
            }
            if supported {
                anchored.extend(visited);
            } else if unknown {
                return Connectivity {
                    status: Status::UnknownBoundary,
                    fragments: Vec::new(),
                    work,
                };
            } else {
                detached.extend(visited);
                let mut members: Vec<_> = queue
                    .into_iter()
                    .flat_map(|vertex| self.component(vertex).members.iter().copied())
                    .collect();
                members.sort_unstable_by_key(|voxel| voxel.cell.order_zyx());
                fragments.push(members);
            }
        }
        Connectivity {
            status: Status::Ready,
            fragments,
            work,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
