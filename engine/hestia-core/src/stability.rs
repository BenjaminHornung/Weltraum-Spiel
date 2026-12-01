use std::collections::{HashMap, HashSet};

use crate::material::{cell_mass, material};
use crate::sprengplatz::material_region;
use crate::structure::{
    AppliedChanges, CELL_METERS, Cell, Face, GroundRole, Terrain, Voxel, neighbors,
};
use crate::work::WorkBudget;

#[derive(serde::Serialize, Default)]
pub(crate) struct Separation {
    pub faces: Vec<Face>,
    pub cells: usize,
    pub unsupported_cells: usize,
    // Classification of the intact import. Legacy replay state hashes use the original fields.
    #[serde(skip)]
    pub center_outside_support: bool,
    pub remainder: Vec<Cell>,
}

pub(crate) fn initial_standing_check(
    terrain: &Terrain, seed: u64, regions: Option<&StructureRegions>,
) -> (StabilitySearch, Separation) {
    let mut search = StabilitySearch::from_seeds(terrain.structure_cells(), seed);
    let result = search.advance(terrain, &mut WorkBudget::new(usize::MAX), regions)
        .expect("initial stability check must finish");
    (search, result)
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
    pub(crate) fn prepare(terrain: &Terrain, seed: u64) -> Self {
        let cells = terrain
            .structure_cells()
            .into_iter()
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

#[derive(serde::Serialize)]
pub(crate) struct StabilitySearch {
    seed: u64,
    seeds: Vec<Cell>,
    next_seed: usize,
    #[serde(serialize_with = "crate::checksum::sorted_set")]
    visited: HashSet<Cell>,
    ground: GroundSearch,
    component: Option<Component>,
    result: Separation,
}

impl StabilitySearch {
    pub(crate) fn checked_structure_cells(self) -> Vec<Cell> {
        let mut cells: Vec<_> = self.visited.into_iter().collect();
        crate::structure::sort_unique_seeds(&mut cells);
        cells
    }

    pub(crate) fn retain_seeds(&mut self, mut retain: impl FnMut(Cell) -> bool) {
        self.seeds.retain(|&cell| retain(cell));
    }

    pub(crate) fn touches(&self, cell: Cell) -> bool {
        self.visited.contains(&cell)
            || self.ground_depends_on(cell)
            || neighbors(cell).any(|(neighbor, _)| self.visited.contains(&neighbor))
    }

    pub(crate) fn ground_depends_on(&self, cell: Cell) -> bool {
        let [x, y, z] = cell.0;
        self.ground.component.contains_key(&cell)
            || self
                .ground
                .columns
                .get(&[x, z])
                .is_some_and(|&top| (0..=top).contains(&y))
    }

    pub(crate) fn new(changes: &AppliedChanges, seed: u64) -> Self {
        let seeds = changes
            .removed
            .iter()
            .flat_map(|&cell| neighbors(cell).map(|(neighbor, _)| neighbor))
            .chain(
                changes
                    .released_faces
                    .iter()
                    .flat_map(|face| [face.lower, face.upper()]),
            )
            .collect();
        Self::from_seeds(seeds, seed)
    }

    pub(crate) fn from_seeds(mut seeds: Vec<Cell>, seed: u64) -> Self {
        crate::structure::sort_unique_seeds(&mut seeds);
        Self {
            seed,
            seeds,
            next_seed: 0,
            visited: HashSet::new(),
            ground: GroundSearch::default(),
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
                    self.seed,
                    regions,
                    &mut self.visited,
                    &mut self.ground,
                )?;
                self.result.faces.extend(separation.faces);
                self.result.cells += separation.cells;
                self.result.unsupported_cells += separation.unsupported_cells;
                self.result.center_outside_support |= separation.center_outside_support;
                self.result.remainder.extend(separation.remainder);
                self.component = None;
            }
            let Some(&cell) = self.seeds.get(self.next_seed) else {
                return Some(std::mem::take(&mut self.result));
            };
            if self.ground.frontier.is_empty() && !work.try_charge(1) {
                return None;
            }
            if let Some((material_id, role)) = terrain.material_and_ground(cell)
                && !self.ground.resolve(cell, role, terrain, work)?
                && self.visited.insert(cell)
            {
                self.component = Some(Component::new(Voxel { cell, material_id }));
            }
            self.next_seed += 1;
        }
    }
}

// Each search sees one terrain revision. A solid vertical column proves a
// bedrock path immediately. For side-attached rock, follow intact rock faces.
#[derive(serde::Serialize, Default)]
struct GroundSearch {
    #[serde(serialize_with = "crate::checksum::sorted_map")]
    component: HashMap<Cell, usize>,
    #[serde(serialize_with = "crate::checksum::sorted_map")]
    columns: HashMap<[i32; 2], i32>,
    anchored: Vec<bool>,
    frontier: Vec<Cell>,
}

impl GroundSearch {
    fn record_column(&mut self, cell: Cell) {
        let [x, y, z] = cell.0;
        let top = self.columns.entry([x, z]).or_insert(y);
        *top = (*top).max(y);
    }

    fn known(&self, cell: Cell, role: GroundRole) -> bool {
        match role {
            GroundRole::BedrockColumn => true,
            GroundRole::Structure => false,
            GroundRole::Rock => self.anchored[self.component[&cell]],
        }
    }

    fn resolve(
        &mut self,
        start: Cell,
        role: GroundRole,
        terrain: &Terrain,
        budget: &mut WorkBudget,
    ) -> Option<bool> {
        if role != GroundRole::Rock {
            if role == GroundRole::BedrockColumn {
                self.record_column(start);
            }
            return Some(role == GroundRole::BedrockColumn);
        }
        if self.frontier.is_empty() {
            if self.component.contains_key(&start) {
                return Some(self.known(start, role));
            }
            self.component.insert(start, self.anchored.len());
            self.anchored.push(false);
            self.frontier.push(start);
        }
        // The owner resumes at the same seed or neighbor until this walk ends.
        let current = self.component[&start];
        while !self.frontier.is_empty() {
            if !budget.try_charge(1) {
                return None;
            }
            let cell = self.frontier.pop().unwrap();
            for (next, face) in neighbors(cell) {
                if terrain.face_released(face) {
                    continue;
                }
                match terrain.material_and_ground(next) {
                    Some((_, GroundRole::BedrockColumn)) => {
                        self.record_column(next);
                        self.anchored[current] = true;
                    }
                    Some((_, GroundRole::Rock)) => {
                        if let Some(&other) = self.component.get(&next) {
                            if self.anchored[other] {
                                self.anchored[current] = true;
                            }
                        } else {
                            self.component.insert(next, current);
                            self.frontier.push(next);
                        }
                    }
                    _ => {}
                }
                if self.anchored[current] {
                    self.frontier.clear();
                    return Some(true);
                }
            }
        }
        Some(false)
    }
}

#[derive(serde::Serialize, Clone, Copy, Eq, Hash, Ord, PartialEq, PartialOrd)]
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

#[derive(serde::Serialize)]
struct Component {
    members: Vec<Voxel>,
    explored: usize,
    next_neighbor: usize,
    mass: f64,
    moment: [f64; 2],
    contacts: Vec<(Face, Voxel)>,
    footprint: Option<Vec<[i32; 2]>>,
    measured: usize,
    #[serde(serialize_with = "crate::checksum::sorted_map")]
    tile_membership: HashMap<Cell, Region>,
    #[serde(serialize_with = "crate::checksum::sorted_set")]
    overhang: HashSet<Region>,
    #[serde(serialize_with = "crate::checksum::sorted_set")]
    supported: HashSet<Region>,
    separated: usize,
    result: Separation,
}

impl Component {
    fn new(first: Voxel) -> Self {
        Self {
            members: vec![first],
            explored: 0,
            next_neighbor: 0,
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
        seed: u64,
        regions: Option<&StructureRegions>,
        visited: &mut HashSet<Cell>,
        ground: &mut GroundSearch,
    ) -> Option<Separation> {
        while let Some(&voxel) = self.members.get(self.explored) {
            if self.next_neighbor == 0 && ground.frontier.is_empty() && !work.try_charge(1) {
                return None;
            }
            for (cell, face) in neighbors(voxel.cell).skip(self.next_neighbor) {
                if !terrain.face_released(face)
                    && let Some((material_id, role)) = terrain.material_and_ground(cell)
                {
                    if ground.resolve(cell, role, terrain, work)? {
                        self.contacts.push((face, voxel));
                    } else if visited.insert(cell) {
                        self.members.push(Voxel { cell, material_id });
                    }
                }
                self.next_neighbor += 1;
            }
            self.next_neighbor = 0;
            self.explored += 1;
            let mass = cell_mass(voxel.material_id);
            self.mass += mass;
            let [x, z] = projected_center(voxel.cell);
            self.moment[0] += mass * x;
            self.moment[1] += mass * z;
        }
        if self.contacts.is_empty() {
            // The connectivity index handles components with no contact.
            return Some(Separation {
                unsupported_cells: self.members.len(),
                ..Separation::default()
            });
        }
        let footprint = self.footprint.get_or_insert_with(|| {
            convex_hull(
                self.contacts
                    .iter()
                    .flat_map(|(face, _)| projected_face(*face))
                    .collect(),
            )
        });
        if !contains(footprint, self.moment.map(|moment| moment / self.mass)) {
            self.result.center_outside_support = true;
            return self.separate_tipping_component(terrain, work, seed, regions, ground);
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
            for &(_, voxel) in &self.contacts {
                self.supported.insert(Region::at(seed, voxel, 1, regions));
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
                if terrain.face_released(face) {
                    continue;
                }
                if let Some((material_id, role)) = terrain.material_and_ground(cell)
                    && !ground.known(cell, role)
                {
                    let other = *self.tile_membership.entry(cell).or_insert_with(|| {
                        Region::at(seed, Voxel { cell, material_id }, 1, regions)
                    });
                    if !self.overhang.contains(&other) || self.supported.contains(&other) {
                        self.result.faces.push(face);
                        self.result.remainder.push(cell);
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
        ground: &GroundSearch,
    ) -> Option<Separation> {
        if self.result.faces.is_empty() {
            self.result
                .faces
                .extend(self.contacts.iter().map(|(face, _)| *face));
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
                if let Some((material_id, role)) = terrain.material_and_ground(cell)
                    && !ground.known(cell, role)
                {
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

pub(crate) fn projected_center(cell: Cell) -> [f64; 2] {
    [f64::from(cell.0[0]) + 0.5, f64::from(cell.0[2]) + 0.5]
}

pub(crate) fn projected_face(face: Face) -> [[i32; 2]; 4] {
    let [x, _, z] = face.lower.0;
    let min_x = x + i32::from(face.axis == 0);
    let min_z = z + i32::from(face.axis == 2);
    [
        [min_x, min_z],
        [x + 1, min_z],
        [x + 1, z + 1],
        [min_x, z + 1],
    ]
}

fn cross(a: [i32; 2], b: [i32; 2], c: [f64; 2]) -> f64 {
    let [ax, az] = a.map(f64::from);
    let [bx, bz] = b.map(f64::from);
    (bx - ax) * (c[1] - az) - (bz - az) * (c[0] - ax)
}

pub(crate) fn convex_hull(mut points: Vec<[i32; 2]>) -> Vec<[i32; 2]> {
    points.sort_unstable();
    points.dedup();
    if points.len() <= 2 {
        return points;
    }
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

pub(crate) fn contains(hull: &[[i32; 2]], point: [f64; 2]) -> bool {
    if hull.len() <= 2 {
        return hull_distance_squared(hull, point) == 0.0;
    }
    edges(hull).all(|(a, b)| cross(a, b, point) >= 0.0)
}

pub(crate) fn hull_distance_squared(hull: &[[i32; 2]], [x, z]: [f64; 2]) -> f64 {
    edges(hull)
        .map(|(a, b)| {
            let [ax, az] = a.map(f64::from);
            let [bx, bz] = b.map(f64::from);
            let [dx, dz] = [bx - ax, bz - az];
            let length_squared = dx * dx + dz * dz;
            if length_squared == 0.0 {
                return (x - ax).powi(2) + (z - az).powi(2);
            }
            let fraction = (((x - ax) * dx + (z - az) * dz) / length_squared).clamp(0.0, 1.0);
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
        let mut stability = StabilitySearch::new(&applied, 17845293);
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
    fn undercut_sand_separates_while_lateral_rock_stays_anchored() {
        let mut heights = vec![0; 512 * 512];
        heights[..32].fill(3);
        for base in [crate::material::STONE, crate::material::SAND] {
            let mut terrain = Terrain::heightfield(&heights, base).unwrap();
            let removed = (1..32).map(|x| Cell([x, 1, 0])).collect();
            let detached = fragments(&mut terrain, removed);
            assert_eq!(detached > 0, base == crate::material::SAND, "base {base}");
        }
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
    fn raised_rock_supports_contribute_at_their_actual_contacts() {
        for remove_left in [false, true] {
            let mut terrain = Terrain::default();
            for cell in cells(Cell([0; 3]), Cell([24, 3, 2])) {
                terrain.insert_ground(Voxel {
                    cell,
                    material_id: 1,
                });
            }
            for (x, height) in [(2, 6), (19, 3)] {
                for cell in cells(Cell([x, 3, 0]), Cell([1, height, 2])) {
                    terrain.insert_ground(Voxel {
                        cell,
                        material_id: 1,
                    });
                }
            }
            fill(&mut terrain, [19, 6, 0], [1, 3, 2], 5);
            fill(&mut terrain, [2, 9, 0], [18, 1, 2], 5);
            fill(&mut terrain, [10, 10, 0], [1; 3], 5);
            let remove = if remove_left {
                vec![Cell([2, 8, 0]), Cell([2, 8, 1]), Cell([10, 10, 0])]
            } else {
                vec![Cell([10, 10, 0])]
            };
            assert_eq!(
                fragments(&mut terrain, remove),
                if remove_left { 42 } else { 0 }
            );
        }
    }

    #[test]
    fn a_side_attached_rock_ledge_supports_a_beam_until_its_last_rock_face_opens() {
        for open_face in [false, true] {
            let mut terrain = Terrain::default();
            fill(&mut terrain, [0; 3], [20, 1, 1], 1);
            for cell in cells(Cell([0, 1, 0]), Cell([1, 8, 1]))
                .chain(cells(Cell([1, 8, 0]), Cell([16, 1, 1])))
            {
                terrain.insert_ground(Voxel {
                    cell,
                    material_id: 1,
                });
            }
            fill(&mut terrain, [3, 9, 0], [14, 1, 1], 5);
            fill(&mut terrain, [16, 1, 0], [1, 7, 1], 5);
            let joint = Face {
                lower: Cell([0, 8, 0]),
                axis: 0,
            };
            if open_face {
                terrain.apply(&Changes {
                    removed: vec![],
                    released_faces: vec![joint],
                });
            }

            let mut search = StabilitySearch::from_seeds(vec![Cell([8, 9, 0])], 17_845_293);
            let separation = loop {
                let mut budget = WorkBudget::new(8);
                if let Some(result) = search.advance(&terrain, &mut budget, None) {
                    break result;
                }
            };
            assert_eq!(separation.center_outside_support, open_face);
            if open_face {
                assert_eq!(
                    separation.cells, 37,
                    "rock, beam and remaining strut must tip together"
                );
                assert!(separation.faces.contains(&Face {
                    lower: Cell([16, 0, 0]),
                    axis: 1
                }));
            } else {
                assert!(
                    separation.faces.is_empty(),
                    "intact rock ledge supports the beam"
                );
                assert!(
                    search.ground_depends_on(Cell([0, 2, 0])),
                    "deep edit invalidates the vertical certificate"
                );
                assert!(
                    search.ground_depends_on(Cell([3, 8, 0])),
                    "the horizontal rock path also participates"
                );
                assert!(
                    !search.ground_depends_on(Cell([1, 1, 0])),
                    "an unrelated column cannot restart this search"
                );
            }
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
