use std::collections::{BTreeSet, HashMap, HashSet};

use crate::material::{cell_mass, material};
use crate::sprengplatz::{TileSeeds, material_region, material_tile};
use crate::structure::{
    AppliedChanges, BlockCellSet, CELL_METERS, Cell, Face, GroundRole, SearchSeeds, Terrain, Voxel,
    neighbors,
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

#[derive(Default)]
pub(crate) struct StructureRegions {
    cells: HashMap<Cell, StructureCellRegions>,
}

struct StructureCellRegions {
    material_id: u8,
    fine: Cell,
    coarse: Cell,
}

impl StructureRegions {
    pub(crate) fn prepare_cell(&mut self, voxel: Voxel, seed: u64) {
        self.cells.insert(voxel.cell, StructureCellRegions {
            material_id: voxel.material_id,
            fine: material_region(seed, voxel, 1),
            coarse: material_region(seed, voxel, 4),
        });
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
    seeds: SearchSeeds,
    explicit: Option<Vec<Cell>>,
    #[serde(serialize_with = "serialize_visited")]
    visited: BlockCellSet,
    ground: GroundSearch,
    component: Option<Component>,
    completed: Option<Separation>,
    merged_faces: usize,
    merged_remainder: usize,
    result: Separation,
}

fn serialize_visited<S: serde::Serializer>(visited: &BlockCellSet, serializer: S) -> Result<S::Ok, S::Error> {
    serde::Serialize::serialize(&visited.cells().collect::<BTreeSet<_>>(), serializer)
}

impl StabilitySearch {
    pub(crate) fn visited(&self, cell: Cell) -> bool {
        self.visited.contains(cell)
    }

    pub(crate) fn add_initial_seed(&mut self, cell: Cell) {
        self.seeds.insert(cell);
    }

    pub(crate) fn touches(&self, cell: Cell) -> bool {
        self.visited.contains(cell)
            || self.ground_depends_on(cell)
            || neighbors(cell).any(|(neighbor, _)| self.visited.contains(neighbor))
    }

    pub(crate) fn touches_return(&self, returned: &BlockCellSet, adjacent: &BlockCellSet) -> bool {
        self.visited.intersects(adjacent)
            || self.ground.rock_dependencies.intersects(returned)
            || returned.blocks().any(|(key, changed)| {
                let [x, y, z] = key.0;
                y >= 0 && self.ground.column_blocks.get(&[x, z]).is_some_and(|columns| {
                    columns.iter().zip(changed).any(|(&top, &mask)| {
                        mask != 0 && y * 16 + mask.trailing_zeros() as i32 <= top
                    })
                })
            })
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

    #[cfg(test)]
    fn new(changes: &AppliedChanges, seed: u64) -> Self {
        let mut search = Self::pending(seed);
        search.prepare(changes, &mut WorkBudget::new(usize::MAX), |_| true);
        search
    }

    pub(crate) fn from_seeds(seeds: Vec<Cell>, seed: u64) -> Self {
        Self { explicit: Some(seeds), ..Self::pending(seed) }
    }

    pub(crate) fn pending(seed: u64) -> Self {
        Self {
            seed,
            seeds: SearchSeeds::default(),
            explicit: None,
            visited: BlockCellSet::default(),
            ground: GroundSearch::default(),
            component: None,
            completed: None,
            merged_faces: 0,
            merged_remainder: 0,
            result: Separation::default(),
        }
    }

    pub(crate) fn prepare(
        &mut self,
        changes: &AppliedChanges,
        work: &mut WorkBudget,
        retain: impl FnMut(Cell) -> bool,
    ) -> bool {
        let ready = if let Some(explicit) = &self.explicit {
            self.seeds.prepare(&AppliedChanges::default(), explicit, work, |_| true)
        } else {
            self.seeds.prepare(changes, &[], work, retain)
        };
        if ready {
            self.explicit = None;
        }
        ready
    }

    pub(crate) fn advance(
        &mut self,
        terrain: &Terrain,
        work: &mut WorkBudget,
        regions: Option<&StructureRegions>,
    ) -> Option<Separation> {
        if !self.prepare(&AppliedChanges::default(), work, |_| true) {
            return None;
        }
        loop {
            if let Some(separation) = &mut self.completed {
                if self.result.faces.is_empty() {
                    self.result.faces = std::mem::take(&mut separation.faces);
                }
                if self.result.remainder.is_empty() {
                    self.result.remainder = std::mem::take(&mut separation.remainder);
                }
                while let Some(&face) = separation.faces.get(self.merged_faces) {
                    if !work.try_charge(1) {
                        return None;
                    }
                    self.merged_faces += 1;
                    self.result.faces.push(face);
                }
                while let Some(&cell) = separation.remainder.get(self.merged_remainder) {
                    if !work.try_charge(1) {
                        return None;
                    }
                    self.merged_remainder += 1;
                    self.result.remainder.push(cell);
                }
                self.merged_faces = 0;
                self.merged_remainder = 0;
                self.completed = None;
            }
            if let Some(component) = &mut self.component {
                let separation = component.advance(
                    terrain,
                    work,
                    self.seed,
                    regions,
                    &mut self.visited,
                    &mut self.ground,
                )?;
                self.result.cells += separation.cells;
                self.result.unsupported_cells += separation.unsupported_cells;
                self.result.center_outside_support |= separation.center_outside_support;
                self.component = None;
                self.completed = Some(separation);
                continue;
            }
            let Some(cell) = self.seeds.first() else {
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
            self.seeds.pop_first();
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
    #[serde(skip)]
    column_blocks: HashMap<[i32; 2], Box<[i32]>>,
    #[serde(skip)]
    rock_dependencies: BlockCellSet,
    anchored: Vec<bool>,
    frontier: Vec<Cell>,
}

impl GroundSearch {
    fn record_column(&mut self, cell: Cell) {
        let [x, y, z] = cell.0;
        let top = self.columns.entry([x, z]).or_insert(y);
        *top = (*top).max(y);
        let [bx, _, bz] = cell.block().0;
        let [lx, _, lz] = cell.local().0;
        self.column_blocks
            .entry([bx, bz])
            .or_insert_with(|| vec![i32::MIN; 256].into_boxed_slice())[(lx + 16 * lz) as usize] = *top;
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
            self.rock_dependencies.insert(start);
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
            for (next, _, contents) in terrain.standing_neighbors(cell) {
                match contents {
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
                            self.rock_dependencies.insert(next);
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
    hull: HullBuild,
    footprint: Option<Vec<[i32; 2]>>,
    center_outside: Option<bool>,
    hull_query: HullQuery,
    contact_cursor: usize,
    measured: usize,
    #[serde(serialize_with = "crate::checksum::sorted_map")]
    tile_membership: HashMap<Cell, Region>,
    #[serde(serialize_with = "crate::checksum::sorted_map")]
    tipping_seeds: HashMap<Region, TileSeeds>,
    tipping_tiled: usize,
    #[serde(serialize_with = "crate::checksum::sorted_set")]
    overhang: HashSet<Region>,
    #[serde(serialize_with = "crate::checksum::sorted_set")]
    supported: HashSet<Region>,
    separated: usize,
    separation_credit: usize,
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
            hull: HullBuild::default(),
            footprint: None,
            center_outside: None,
            hull_query: HullQuery::default(),
            contact_cursor: 0,
            measured: 0,
            tile_membership: HashMap::new(),
            tipping_seeds: HashMap::new(),
            tipping_tiled: 0,
            overhang: HashSet::new(),
            supported: HashSet::new(),
            separated: 0,
            separation_credit: 0,
            result: Separation::default(),
        }
    }

    fn advance(
        &mut self,
        terrain: &Terrain,
        work: &mut WorkBudget,
        seed: u64,
        regions: Option<&StructureRegions>,
        visited: &mut BlockCellSet,
        ground: &mut GroundSearch,
    ) -> Option<Separation> {
        while let Some(&voxel) = self.members.get(self.explored) {
            if self.next_neighbor == 0 && ground.frontier.is_empty() && !work.try_charge(1) {
                return None;
            }
            for (cell, face, contents) in terrain.standing_neighbors(voxel.cell).skip(self.next_neighbor) {
                if let Some((material_id, role)) = contents {
                    if ground.resolve(cell, role, terrain, work)? {
                        self.contacts.push((face, voxel));
                        self.hull.points.extend(projected_face(face));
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
        if self.footprint.is_none() {
            self.footprint = Some(self.hull.advance(work)?);
        }
        let footprint = self.footprint.as_ref().unwrap();
        if self.center_outside.is_none() {
            let center = self.moment.map(|moment| moment / self.mass);
            self.center_outside = Some(self.hull_query.advance(footprint, center, false, work)? > 0.0);
            self.hull_query = HullQuery::default();
        }
        if self.center_outside == Some(true) {
            self.result.center_outside_support = true;
            return self.separate_tipping_component(terrain, work, seed, regions);
        }

        while let Some(&voxel) = self.members.get(self.measured) {
            let point = projected_center(voxel.cell);
            let distance = self.hull_query.advance(footprint, point, true, work)?;
            self.hull_query = HullQuery::default();
            self.measured += 1;
            let limit = material(voxel.material_id).cantilever_m / CELL_METERS;
            if distance > limit * limit {
                let region = Region::at(seed, voxel, 1, regions);
                self.overhang.insert(region);
                self.tile_membership.insert(voxel.cell, region);
            }
        }
        if self.overhang.is_empty() {
            return Some(Separation::default());
        }
        while let Some(&(_, voxel)) = self.contacts.get(self.contact_cursor) {
            if !work.try_charge(1) {
                return None;
            }
            self.contact_cursor += 1;
            self.supported.insert(Region::at(seed, voxel, 1, regions));
        }
        while let Some(&voxel) = self.members.get(self.separated) {
            if !self.pay_separation(5, work) {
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
    ) -> Option<Separation> {
        self.result.cells = self.members.len();
        while let Some(&(face, _)) = self.contacts.get(self.contact_cursor) {
            if !work.try_charge(1) {
                return None;
            }
            self.contact_cursor += 1;
            self.result.faces.push(face);
        }
        let scale = if self.members.len() >= 3_000 { 4 } else { 1 };
        while let Some(&voxel) = self.members.get(self.tipping_tiled) {
            let (tile, size) = material_tile(voxel, scale);
            let key = Region { material: voxel.material_id, tile };
            if regions.and_then(|regions| regions.get(voxel)).is_none()
                && !self.tipping_seeds.contains_key(&key)
            {
                if !self.pay_separation(8, work) {
                    return None;
                }
                let candidates = TileSeeds::new(seed, tile, size);
                let nearest = candidates.nearest(voxel.cell);
                self.tipping_seeds.insert(key, candidates);
                self.tile_membership.insert(voxel.cell, Region { tile: nearest, ..key });
                self.tipping_tiled += 1;
                continue;
            }
            if !work.try_charge(1) {
                return None;
            }
            // A batch compares at most one full unpruned set of 27 seeds.
            let mut comparisons = 27;
            for _ in 0..4 {
                let Some(&voxel) = self.members.get(self.tipping_tiled) else { break };
                let tile = if let Some(entry) = regions.and_then(|regions| regions.get(voxel)) {
                    if scale == 4 { entry.coarse } else { entry.fine }
                } else {
                    let (tile, _) = material_tile(voxel, scale);
                    let key = Region { material: voxel.material_id, tile };
                    let Some(candidates) = self.tipping_seeds.get(&key) else { break };
                    if candidates.len() > comparisons {
                        break;
                    }
                    comparisons -= candidates.len();
                    candidates.nearest(voxel.cell)
                };
                self.tile_membership.insert(voxel.cell, Region { material: voxel.material_id, tile });
                self.tipping_tiled += 1;
            }
        }
        while self.separated < self.members.len() {
            if !work.try_charge(1) {
                return None;
            }
            let end = (self.separated + 4).min(self.members.len());
            for voxel in &self.members[self.separated..end] {
                let region = self.tile_membership[&voxel.cell];
                for axis in 0..3 {
                    let face = Face { lower: voxel.cell, axis };
                    if self.tile_membership.get(&face.upper()).is_some_and(|&other| other != region)
                        && !terrain.face_released(face)
                    {
                        self.result.faces.push(face);
                    }
                }
            }
            self.separated = end;
        }
        Some(std::mem::take(&mut self.result))
    }

    fn pay_separation(&mut self, cost: usize, work: &mut WorkBudget) -> bool {
        let charge = (cost - self.separation_credit).min(work.remaining());
        work.charge(charge);
        self.separation_credit += charge;
        if self.separation_credit < cost {
            return false;
        }
        self.separation_credit = 0;
        true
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

#[derive(serde::Serialize, Default)]
struct HullBuild {
    points: BTreeSet<[i32; 2]>,
    lower: Vec<[i32; 2]>,
    upper: Vec<[i32; 2]>,
    lower_done: bool,
    joining: bool,
}

impl HullBuild {
    fn advance(&mut self, work: &mut WorkBudget) -> Option<Vec<[i32; 2]>> {
        while let Some(&point) = self.points.first() {
            if !work.try_charge(1) {
                return None;
            }
            let chain = if self.lower_done { &mut self.upper } else { &mut self.lower };
            if chain.len() >= 2 {
                let turn = cross(chain[chain.len() - 2], chain[chain.len() - 1], point.map(f64::from));
                if (self.lower_done && turn >= 0.0) || (!self.lower_done && turn <= 0.0) {
                    chain.pop();
                    continue;
                }
            }
            chain.push(point);
            if self.lower_done {
                self.points.pop_first();
            }
            self.lower_done = !self.lower_done;
        }
        if !self.joining {
            if self.lower.len() == 1 {
                return Some(std::mem::take(&mut self.lower));
            }
            // Both chains were built left to right. Keep each endpoint once.
            self.lower.pop();
            self.joining = true;
        }
        while self.upper.len() > 1 {
            if !work.try_charge(1) {
                return None;
            }
            self.lower.push(self.upper.pop().unwrap());
        }
        Some(std::mem::take(&mut self.lower))
    }
}

#[derive(serde::Serialize, Default)]
struct HullQuery {
    edge: usize,
    distance: bool,
    closest: Option<f64>,
}

impl HullQuery {
    fn advance(
        &mut self,
        hull: &[[i32; 2]],
        point: [f64; 2],
        need_distance: bool,
        work: &mut WorkBudget,
    ) -> Option<f64> {
        self.distance |= hull.len() <= 2;
        while self.edge < hull.len() {
            if !work.try_charge(1) {
                return None;
            }
            for _ in 0..8 {
                let Some(&a) = hull.get(self.edge) else { break };
                let b = hull[(self.edge + 1) % hull.len()];
                self.edge += 1;
                if self.distance {
                    let distance = edge_distance_squared(a, b, point);
                    self.closest = Some(self.closest.map_or(distance, |best| best.min(distance)));
                } else if cross(a, b, point) < 0.0 {
                    if !need_distance {
                        return Some(f64::INFINITY);
                    }
                    self.distance = true;
                    self.edge = 0;
                }
            }
        }
        Some(self.closest.unwrap_or(0.0))
    }
}

fn edge_distance_squared(a: [i32; 2], b: [i32; 2], [x, z]: [f64; 2]) -> f64 {
    let [ax, az] = a.map(f64::from);
    let [bx, bz] = b.map(f64::from);
    let [dx, dz] = [bx - ax, bz - az];
    let length_squared = dx * dx + dz * dz;
    if length_squared == 0.0 {
        return (x - ax).powi(2) + (z - az).powi(2);
    }
    let fraction = (((x - ax) * dx + (z - az) * dz) / length_squared).clamp(0.0, 1.0);
    (x - ax - fraction * dx).powi(2) + (z - az - fraction * dz).powi(2)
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
            let separation = (0..3000)
                .find_map(|_| search.advance(&terrain, &mut WorkBudget::new(1), None))
                .expect("stability must make progress with a one-unit slice");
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
