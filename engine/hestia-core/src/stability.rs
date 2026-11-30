use std::collections::{HashMap, HashSet};

use crate::material::{cell_mass, material};
use crate::sprengplatz::material_region;
use crate::structure::{AppliedChanges, CELL_METERS, Cell, Face, Terrain, Voxel, neighbors};
use crate::work::WorkBudget;

#[derive(Default)]
pub(crate) struct Separation {
    pub faces: Vec<Face>,
    pub cells: usize,
}

pub(crate) struct StructureRegions {
    cells: HashMap<Cell, StructureCellRegions>,
}

struct StructureCellRegions {
    material_id: u8,
    fine: Cell,
    coarse: Cell,
}

impl StructureRegions {
    pub(crate) fn prepare(terrain: &Terrain, seed: u64, foundation_top: i32) -> Self {
        let cells = terrain
            .block_keys()
            .into_iter()
            .flat_map(|key| terrain.block_cells(key))
            .filter(|cell| cell.0[1] >= foundation_top)
            .map(|cell| {
                let material_id = terrain.material_at(cell).unwrap();
                let voxel = Voxel { cell, material_id };
                (
                    cell,
                    StructureCellRegions {
                        material_id,
                        fine: material_region(seed, voxel, 1),
                        coarse: material_region(seed, voxel, 4),
                    },
                )
            })
            .collect();
        Self { cells }
    }

    fn get(&self, voxel: Voxel) -> Option<&StructureCellRegions> {
        self.cells
            .get(&voxel.cell)
            .filter(|entry| entry.material_id == voxel.material_id)
    }
}

pub(crate) struct StabilitySearch {
    foundation_top: i32,
    seed: u64,
    seeds: Vec<Cell>,
    next_seed: usize,
    visited: HashSet<Cell>,
    component: Option<Component>,
    result: Separation,
}

impl StabilitySearch {
    pub(crate) fn new(changes: &AppliedChanges, foundation_top: i32, seed: u64) -> Self {
        let mut seeds: Vec<_> = changes
            .removed
            .iter()
            .flat_map(|&cell| neighbors(cell).map(|(neighbor, _)| neighbor))
            .chain(
                changes
                    .released_faces
                    .iter()
                    .flat_map(|face| [face.lower, face.upper()]),
            )
            .filter(|cell| cell.0[1] >= foundation_top)
            .collect();
        seeds.sort_unstable_by_key(|cell| cell.order_zyx());
        seeds.dedup();
        Self {
            foundation_top,
            seed,
            seeds,
            next_seed: 0,
            visited: HashSet::new(),
            component: None,
            result: Separation::default(),
        }
    }

    pub(crate) fn advance(
        &mut self,
        terrain: &Terrain,
        work: &mut WorkBudget,
        regions: Option<&StructureRegions>,
    ) -> Option<Separation> {
        loop {
            if let Some(component) = &mut self.component {
                let separation = component.advance(
                    terrain,
                    work,
                    self.foundation_top,
                    self.seed,
                    regions,
                    &mut self.visited,
                )?;
                self.result.faces.extend(separation.faces);
                self.result.cells += separation.cells;
                self.component = None;
            }
            let Some(&cell) = self.seeds.get(self.next_seed) else {
                return Some(std::mem::take(&mut self.result));
            };
            if !work.try_charge(1) {
                return None;
            }
            self.next_seed += 1;
            if let Some(material_id) = terrain.material_at(cell)
                && self.visited.insert(cell)
            {
                self.component = Some(Component::new(Voxel { cell, material_id }));
            }
        }
    }
}

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
struct Region {
    material: u8,
    tile: Cell,
}

impl Region {
    fn at(seed: u64, voxel: Voxel, scale: i32, regions: Option<&StructureRegions>) -> Self {
        let tile = regions.and_then(|regions| regions.get(voxel)).map_or_else(
            || material_region(seed, voxel, scale),
            |entry| {
                if scale == 4 { entry.coarse } else { entry.fine }
            },
        );
        Self {
            material: voxel.material_id,
            tile,
        }
    }
}

struct Component {
    members: Vec<Voxel>,
    explored: usize,
    mass: f64,
    moment: [f64; 2],
    contacts: Vec<Face>,
    footprint: Option<Vec<[i32; 2]>>,
    measured: usize,
    tile_membership: HashMap<Cell, Region>,
    overhang: HashSet<Region>,
    supported: HashSet<Region>,
    separated: usize,
    result: Separation,
}

impl Component {
    fn new(first: Voxel) -> Self {
        Self {
            members: vec![first],
            explored: 0,
            mass: 0.0,
            moment: [0.0; 2],
            contacts: Vec::new(),
            footprint: None,
            measured: 0,
            tile_membership: HashMap::new(),
            overhang: HashSet::new(),
            supported: HashSet::new(),
            separated: 0,
            result: Separation::default(),
        }
    }

    fn advance(
        &mut self,
        terrain: &Terrain,
        work: &mut WorkBudget,
        foundation_top: i32,
        seed: u64,
        regions: Option<&StructureRegions>,
        visited: &mut HashSet<Cell>,
    ) -> Option<Separation> {
        while let Some(&voxel) = self.members.get(self.explored) {
            if !work.try_charge(1) {
                return None;
            }
            self.explored += 1;
            let mass = cell_mass(voxel.material_id);
            self.mass += mass;
            let [x, z] = projected_center(voxel.cell);
            self.moment[0] += mass * x;
            self.moment[1] += mass * z;
            for (cell, face) in neighbors(voxel.cell) {
                if terrain.face_released(face) {
                    continue;
                }
                if cell.0[1] < foundation_top {
                    if terrain.contains(cell) {
                        self.contacts.push(face);
                    }
                } else if !visited.contains(&cell)
                    && let Some(material_id) = terrain.material_at(cell)
                {
                    visited.insert(cell);
                    self.members.push(Voxel { cell, material_id });
                }
            }
        }
        if self.contacts.is_empty() {
            // The connectivity index handles components with no contact.
            return Some(Separation::default());
        }
        let footprint = self.footprint.get_or_insert_with(|| {
            convex_hull(
                self.contacts
                    .iter()
                    .flat_map(|face| {
                        let [x, _, z] = face.lower.0;
                        [[x, z], [x + 1, z], [x + 1, z + 1], [x, z + 1]]
                    })
                    .collect(),
            )
        });
        if !contains(footprint, self.moment.map(|moment| moment / self.mass)) {
            return self.separate_tipping_component(terrain, work, seed, regions);
        }

        while let Some(&voxel) = self.members.get(self.measured) {
            if !work.try_charge(1) {
                return None;
            }
            self.measured += 1;
            let point = projected_center(voxel.cell);
            let limit = material(voxel.material_id).cantilever_m / CELL_METERS;
            if !contains(footprint, point)
                && hull_distance_squared(footprint, point) > limit * limit
            {
                let region = Region::at(seed, voxel, 1, regions);
                self.overhang.insert(region);
                self.tile_membership.insert(voxel.cell, region);
            }
        }
        if self.overhang.is_empty() {
            return Some(Separation::default());
        }
        if self.separated == 0 {
            for face in &self.contacts {
                let cell = face.upper();
                self.supported.insert(Region::at(
                    seed,
                    Voxel {
                        cell,
                        material_id: terrain.material_at(cell).unwrap(),
                    },
                    1,
                    regions,
                ));
            }
        }
        while let Some(&voxel) = self.members.get(self.separated) {
            if !work.try_charge(5) {
                return None;
            }
            self.separated += 1;
            let region = *self
                .tile_membership
                .entry(voxel.cell)
                .or_insert_with(|| Region::at(seed, voxel, 1, regions));
            if !self.overhang.contains(&region) || self.supported.contains(&region) {
                continue;
            }
            self.result.cells += 1;
            for (cell, face) in neighbors(voxel.cell) {
                if cell.0[1] < foundation_top || terrain.face_released(face) {
                    continue;
                }
                if let Some(material_id) = terrain.material_at(cell) {
                    let other = *self.tile_membership.entry(cell).or_insert_with(|| {
                        Region::at(seed, Voxel { cell, material_id }, 1, regions)
                    });
                    if !self.overhang.contains(&other) || self.supported.contains(&other) {
                        self.result.faces.push(face);
                    }
                }
            }
        }
        Some(std::mem::take(&mut self.result))
    }

    fn separate_tipping_component(
        &mut self,
        terrain: &Terrain,
        work: &mut WorkBudget,
        seed: u64,
        regions: Option<&StructureRegions>,
    ) -> Option<Separation> {
        if self.result.faces.is_empty() {
            self.result.faces.extend(&self.contacts);
            self.result.cells = self.members.len();
        }
        let scale = if self.members.len() >= 3_000 { 4 } else { 1 };
        while let Some(&voxel) = self.members.get(self.separated) {
            let cost = if regions.and_then(|regions| regions.get(voxel)).is_some() {
                2
            } else {
                6
            };
            if !work.try_charge(cost) {
                return None;
            }
            self.separated += 1;
            let region = *self
                .tile_membership
                .entry(voxel.cell)
                .or_insert_with(|| Region::at(seed, voxel, scale, regions));
            for axis in 0..3 {
                let face = Face {
                    lower: voxel.cell,
                    axis,
                };
                if terrain.face_released(face) {
                    continue;
                }
                let cell = face.upper();
                if let Some(material_id) = terrain.material_at(cell) {
                    let other = *self.tile_membership.entry(cell).or_insert_with(|| {
                        Region::at(seed, Voxel { cell, material_id }, scale, regions)
                    });
                    if other != region {
                        self.result.faces.push(face);
                    }
                }
            }
        }
        Some(std::mem::take(&mut self.result))
    }
}

fn projected_center(cell: Cell) -> [f64; 2] {
    [f64::from(cell.0[0]) + 0.5, f64::from(cell.0[2]) + 0.5]
}

fn cross(a: [i32; 2], b: [i32; 2], c: [f64; 2]) -> f64 {
    let [ax, az] = a.map(f64::from);
    let [bx, bz] = b.map(f64::from);
    (bx - ax) * (c[1] - az) - (bz - az) * (c[0] - ax)
}

fn convex_hull(mut points: Vec<[i32; 2]>) -> Vec<[i32; 2]> {
    points.sort_unstable();
    points.dedup();
    fn half(points: impl Iterator<Item = [i32; 2]>) -> Vec<[i32; 2]> {
        let mut result = Vec::new();
        for point in points {
            while result.len() >= 2
                && cross(
                    result[result.len() - 2],
                    result[result.len() - 1],
                    point.map(f64::from),
                ) <= 0.0
            {
                result.pop();
            }
            result.push(point);
        }
        result.pop();
        result
    }
    let mut hull = half(points.iter().copied());
    hull.extend(half(points.iter().rev().copied()));
    hull
}

fn edges(hull: &[[i32; 2]]) -> impl Iterator<Item = ([i32; 2], [i32; 2])> + '_ {
    hull.iter()
        .copied()
        .zip(hull.iter().copied().cycle().skip(1))
}

fn contains(hull: &[[i32; 2]], point: [f64; 2]) -> bool {
    edges(hull).all(|(a, b)| cross(a, b, point) >= 0.0)
}

fn hull_distance_squared(hull: &[[i32; 2]], [x, z]: [f64; 2]) -> f64 {
    edges(hull)
        .map(|(a, b)| {
            let [ax, az] = a.map(f64::from);
            let [bx, bz] = b.map(f64::from);
            let [dx, dz] = [bx - ax, bz - az];
            let fraction = (((x - ax) * dx + (z - az) * dz) / (dx * dx + dz * dz)).clamp(0.0, 1.0);
            (x - ax - fraction * dx).powi(2) + (z - az - fraction * dz).powi(2)
        })
        .fold(f64::INFINITY, f64::min)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::structure::{Changes, ConnectivitySearch, cells};

    fn fill(terrain: &mut Terrain, start: [i32; 3], size: [i32; 3], material_id: u8) {
        for cell in cells(Cell(start), Cell(size)) {
            terrain.insert(Voxel { cell, material_id });
        }
    }

    fn fragments(terrain: &mut Terrain, removed: Vec<Cell>) -> usize {
        let mut applied = terrain.apply(&Changes {
            removed,
            released_faces: Vec::new(),
        });
        let mut stability = StabilitySearch::new(&applied, 1, 17845293);
        let separation = loop {
            if let Some(separation) = stability.advance(terrain, &mut WorkBudget::new(16), None) {
                break separation;
            }
        };
        applied.released_faces = terrain
            .apply(&Changes {
                removed: Vec::new(),
                released_faces: separation.faces,
            })
            .released_faces;
        ConnectivitySearch::new(&applied, Vec::new())
            .advance(terrain, &mut WorkBudget::new(usize::MAX))
            .unwrap()
            .fragments
            .iter()
            .map(Vec::len)
            .sum()
    }

    #[test]
    fn losing_one_support_tips_a_connected_span_but_a_small_hole_does_not() {
        for lose_support in [false, true] {
            let mut terrain = Terrain::default();
            fill(&mut terrain, [0, 0, 0], [16, 1, 2], 1);
            fill(&mut terrain, [2, 1, 0], [1, 2, 2], 1);
            fill(&mut terrain, [14, 1, 0], [1, 2, 2], 1);
            fill(&mut terrain, [2, 3, 0], [13, 1, 2], 1);
            let removed = if lose_support {
                vec![Cell([14, 1, 0]), Cell([14, 1, 1])]
            } else {
                vec![Cell([8, 3, 0])]
            };
            let detached = fragments(&mut terrain, removed);
            assert_eq!(detached, if lose_support { 32 } else { 0 });
        }
    }

    #[test]
    fn a_balanced_beam_sheds_only_the_overlength_regions() {
        for (min_x, width, overlength) in [(5, 15, false), (0, 25, true)] {
            let mut terrain = Terrain::default();
            fill(&mut terrain, [0, 0, 0], [25, 1, 2], 1);
            fill(&mut terrain, [12, 1, 0], [1, 2, 2], 4);
            fill(&mut terrain, [min_x, 3, 0], [width, 1, 2], 4);
            fill(&mut terrain, [12, 4, 0], [1, 1, 1], 4);
            let detached = fragments(&mut terrain, vec![Cell([12, 4, 0])]);
            if overlength {
                assert!(
                    (16..50).contains(&detached),
                    "unexpected shed cells: {detached}"
                );
            } else {
                assert_eq!(detached, 0);
            }
        }
    }
}
