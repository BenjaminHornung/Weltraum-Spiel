use crate::physics::{Edit, MAX_SPHERE_RADIUS};
#[cfg(test)]
use crate::structure::Changes;
use crate::structure::{Cell, Face, Terrain, Voxel, cells};
use crate::work::WorkBudget;

pub const SIZE_CELLS: [i32; 3] = [512, 128, 512];
pub const DEFAULT_SEED: u64 = 17845293;
pub const CUT_CELL: [i32; 3] = [34, 32, 34];
pub const GRENADE_CELL: [i32; 3] = [112, 51, 80];
pub const FLOOR_GRENADE_CELL: [i32; 3] = [256, 31, 256];
pub const SPHERE_CENTER: [i32; 3] = [112, 51, 80];
pub const SPHERE_RADIUS: u32 = 14;
pub const SPHERE_IMPULSE: f32 = 2.0;
pub const REPEAT_SPHERE_INTERVAL_STEPS: usize = 120;
pub const REPEAT_SPHERE_REST_STEPS: usize = 2400;
pub const REPEAT_SPHERE_CENTERS: [[i32; 3]; 10] = [
    SPHERE_CENTER,
    [184, 31, 136],
    [256, 31, 136],
    [328, 31, 136],
    [184, 31, 208],
    [256, 31, 208],
    [328, 31, 208],
    [184, 31, 280],
    [256, 31, 280],
    [328, 31, 280],
];
pub(crate) const SPHERE_FRACTURE_MARGIN: u32 = 4;

const STONE: u8 = 1;
const NO_REGION: usize = usize::MAX;
const GRENADE_SIZE: [i32; 3] = [25, 8, 25];
const GRENADE_CELLS: usize = 5000;
const RIM_CHIPS: usize = 24;

pub fn terrain() -> Terrain {
    let mut terrain = Terrain::default();
    for (min, size) in [
        ([0, 0, 0], [512, 32, 512]),
        (CUT_CELL, [4, 4, 4]),
        ([34, 36, 34], [8, 6, 8]),
        ([80, 32, 48], [74, 9, 66]),
        ([134, 41, 59], [8, 3, 43]),
        ([91, 44, 59], [51, 8, 43]),
        ([432, 32, 432], [64, 24, 64]),
        ([448, 56, 448], [32, 72, 32]),
    ] {
        for cell in cells(Cell(min), Cell(size)) {
            let voxel = Voxel {
                cell,
                material_id: STONE,
            };
            if min == [0; 3] {
                terrain.insert_ground(voxel);
            } else {
                terrain.insert(voxel);
            }
        }
    }
    terrain
}

#[derive(serde::Serialize, Clone, Copy)]
pub(crate) struct RegionBox {
    min: Cell,
    size: Cell,
}

impl RegionBox {
    pub(crate) fn new(min: [i32; 3], size: [i32; 3]) -> Self {
        Self {
            min: Cell(min),
            size: Cell(size),
        }
    }

    fn cells(self) -> impl Iterator<Item = Cell> {
        cells(self.min, self.size)
    }

    pub(crate) fn volume(self) -> usize {
        self.size.0.into_iter().map(|size| size as usize).product()
    }

    pub(crate) fn cell_at(self, index: usize) -> Cell {
        let [sx, sy, _] = self.size.0;
        let index = index as i32;
        Cell([
            self.min.0[0] + index % sx,
            self.min.0[1] + index / sx % sy,
            self.min.0[2] + index / (sx * sy),
        ])
    }

    fn index(self, cell: Cell) -> Option<usize> {
        let [x, y, z] = std::array::from_fn(|axis| cell.0[axis] - self.min.0[axis]);
        let [sx, sy, sz] = self.size.0;
        (x >= 0 && x < sx && y >= 0 && y < sy && z >= 0 && z < sz)
            .then(|| (x + sx * (y + sy * z)) as usize)
    }

    fn include_with_margin(&mut self, cell: Cell) {
        for (axis, upper) in SIZE_CELLS.into_iter().enumerate() {
            let end = (self.min.0[axis] + self.size.0[axis]).max((cell.0[axis] + 2).min(upper));
            self.min.0[axis] = self.min.0[axis].min((cell.0[axis] - 1).max(0));
            self.size.0[axis] = end - self.min.0[axis];
        }
    }
}

#[derive(serde::Serialize)]
pub(crate) struct FractureEdit {
    edit: Edit,
    hit: Cell,
    cut: RegionBox,
    damage: RegionBox,
    release_border: bool,
    impact_radius: i32,
    cursor: usize,
    removed: Vec<Cell>,
    nearby: std::collections::BTreeSet<(i32, [i32; 3])>,
    cut_mask: Vec<bool>,
    regions: Vec<usize>,
    mask_cursor: usize,
}

impl FractureEdit {
    pub(crate) fn new(terrain: &Terrain, edit: Edit) -> Option<Self> {
        let hit = Cell(match edit {
            Edit::StructureBlast
            | Edit::HouseSideBlast
            | Edit::HouseWallHole
            | Edit::SupportGroup { .. } => return None,
            Edit::Cut { cell } | Edit::Grenade { cell } | Edit::Impact { cell, .. } => cell,
            Edit::Sphere { center, .. } => center,
        });
        if !matches!(edit, Edit::Sphere { .. }) && !terrain.contains(hit) {
            return None;
        }
        let impact_radius = match edit {
            Edit::Impact { energy_j_kg, .. } => {
                let material = crate::material::material(terrain.material_at(hit)?);
                let material_span = *material.fracture_cells.iter().max().unwrap();
                let excess = (energy_j_kg / material.fracture_energy_j_kg - 1.0).max(0.0);
                (excess.sqrt() * material_span as f32)
                    .ceil()
                    .clamp(3.0, 24.0) as i32
            }
            _ => 0,
        };
        let impact_chip_radius = (impact_radius / 10).max(1);
        let (cut, damage, release_border) = match edit {
            Edit::StructureBlast
            | Edit::HouseSideBlast
            | Edit::HouseWallHole
            | Edit::SupportGroup { .. } => return None,
            Edit::Cut { cell } => (
                RegionBox::new(cell, [4, 4, 4]),
                RegionBox::new(cell.map(|v| v - 1), [6, 6, 6]),
                false,
            ),
            Edit::Impact { cell, .. } => (
                RegionBox::new(
                    cell.map(|v| v - impact_chip_radius),
                    [2 * impact_chip_radius + 1; 3],
                ),
                RegionBox::new(cell.map(|v| v - impact_radius), [2 * impact_radius + 1; 3]),
                false,
            ),
            Edit::Grenade { .. } => {
                let cut = grenade_cut(terrain, hit);
                let [x, y, z] = cut.min.0;
                let min = [
                    (x - 9).clamp(0, SIZE_CELLS[0] - 43),
                    (y - 2).clamp(1, SIZE_CELLS[1] - 12),
                    (z - 9).clamp(0, SIZE_CELLS[2] - 43),
                ];
                (cut, RegionBox::new(min, [43, 12, 43]), true)
            }
            Edit::Sphere { radius, .. } => {
                if !(1..=MAX_SPHERE_RADIUS).contains(&radius)
                    || hit
                        .0
                        .into_iter()
                        .zip(SIZE_CELLS)
                        .any(|(v, size)| !(-16..size + 16).contains(&v))
                {
                    return None;
                }
                let box_around = |r: i32| RegionBox::new(hit.0.map(|v| v - r), [2 * r + 1; 3]);
                (
                    box_around(radius as i32),
                    box_around(radius as i32 + SPHERE_FRACTURE_MARGIN as i32),
                    true,
                )
            }
        };
        Some(Self {
            edit,
            hit,
            cut,
            damage,
            release_border,
            impact_radius,
            cursor: 0,
            removed: Vec::new(),
            nearby: Default::default(),
            cut_mask: Vec::new(),
            regions: Vec::new(),
            mask_cursor: 0,
        })
    }

    #[cfg(test)]
    pub(crate) fn advance(&mut self, terrain: &Terrain, work: &mut WorkBudget) -> bool {
        self.advance_observing_sphere(terrain, work, |_| {})
    }

    pub(crate) fn advance_observing_sphere(
        &mut self,
        terrain: &Terrain,
        work: &mut WorkBudget,
        mut observe_empty_sphere_cell: impl FnMut(Cell),
    ) -> bool {
        const VISITS_PER_UNIT: usize = 16;
        let (edit, hit) = (self.edit, self.hit);
        let impact_chip_radius = (self.impact_radius / 10).max(1);
        let cut_volume = self.cut.volume();
        while self.cursor < cut_volume {
            if !work.try_charge(1) {
                return false;
            }
            let end = (self.cursor + VISITS_PER_UNIT).min(cut_volume);
            for index in self.cursor..end {
                let cell = self.cut.cell_at(index);
                let removed = if let Edit::Impact {
                    force_n,
                    energy_j_kg,
                    ..
                } = edit
                {
                    distance_squared(cell, hit) <= impact_chip_radius.pow(2)
                        && terrain
                            .material_at(cell)
                            .is_some_and(|id| crate::impact::breaks(id, force_n, energy_j_kg))
                } else if let Edit::Sphere { radius, .. } = edit {
                    if distance_squared(cell, hit) > (radius as i32).pow(2) {
                        false
                    } else if terrain.contains(cell) {
                        true
                    } else {
                        observe_empty_sphere_cell(cell);
                        false
                    }
                } else {
                    terrain.contains(cell)
                };
                if removed {
                    self.removed.push(cell);
                }
            }
            self.cursor = end;
            if self.cursor == cut_volume && matches!(edit, Edit::Impact { .. }) {
                self.removed.sort_unstable_by_key(|&cell| (distance_squared(cell, hit), cell.order_zyx()));
                self.removed.truncate(7);
            }
        }

        if matches!(edit, Edit::Grenade { .. }) {
            // Keep only the nearest missing cells, in the same order as the full sort.
            let radius = [20, 16, 20];
            let min = std::array::from_fn(|axis| hit.0[axis] - radius[axis]);
            let box_ = RegionBox::new(min, radius.map(|r| 2 * r + 1));
            let end = cut_volume + box_.volume();
            let missing = GRENADE_CELLS - self.removed.len();
            while missing > 0 && self.cursor < end {
                if !work.try_charge(1) {
                    return false;
                }
                let next = (self.cursor + VISITS_PER_UNIT).min(end);
                for index in self.cursor..next {
                    let cell = box_.cell_at(index - cut_volume);
                    if cell.0[1] > 0 && self.cut.index(cell).is_none() && terrain.contains(cell) {
                        self.nearby.insert((distance_squared(cell, hit), cell.order_zyx()));
                        if self.nearby.len() > missing {
                            self.nearby.pop_last();
                        }
                    }
                }
                self.cursor = next;
            }
            while !self.nearby.is_empty() {
                if !work.try_charge(1) {
                    return false;
                }
                for _ in 0..VISITS_PER_UNIT {
                    let Some((_, [z, y, x])) = self.nearby.pop_first() else { break };
                    let cell = Cell([x, y, z]);
                    self.damage.include_with_margin(cell);
                    self.removed.push(cell);
                }
            }
        }

        if self.removed.is_empty() {
            return true;
        }
        let volume = self.damage.volume();
        while self.regions.len() < volume {
            if !work.try_charge(1) {
                return false;
            }
            let next = (self.regions.len() + 256).min(volume);
            self.regions.resize(next, NO_REGION);
            self.cut_mask.resize(next, false);
        }
        while self.mask_cursor < self.removed.len() {
            if !work.try_charge(1) {
                return false;
            }
            let next = (self.mask_cursor + VISITS_PER_UNIT).min(self.removed.len());
            for &cell in &self.removed[self.mask_cursor..next] {
                if let Some(index) = self.damage.index(cell) {
                    self.cut_mask[index] = true;
                }
            }
            self.mask_cursor = next;
        }
        true
    }

    pub(crate) fn finish(self, seed: u64, queued_step: u64) -> Option<FracturePlan> {
        if self.removed.is_empty() {
            return None;
        }
        let edit = self.edit;
        Some(FracturePlan {
            queued_step,
            damage: self.damage,
            removed: self.removed,
            cut_mask: self.cut_mask,
            release_border: self.release_border,
            sphere_limit: match edit {
                Edit::Sphere { center, radius, .. } => Some((
                    Cell(center),
                    ((radius + SPHERE_FRACTURE_MARGIN) as i32).pow(2),
                )),
                Edit::Impact { cell, .. } => Some((Cell(cell), self.impact_radius.pow(2))),
                _ => None,
            },
            impact_load: match edit {
                Edit::Impact {
                    force_n,
                    energy_j_kg,
                    ..
                } => Some(ImpactLoad {
                    force_n,
                    energy_j_kg,
                }),
                _ => None,
            },
            seed,
            patterns: std::array::from_fn(|_| None),
            regions: self.regions,
            rim: std::collections::BTreeSet::new(),
            pattern_pending: None,
            cursor: 0,
            faces: Vec::new(),
        })
    }
}

#[derive(serde::Serialize)]
pub(crate) struct FracturePlan {
    pub(crate) queued_step: u64,
    damage: RegionBox,
    pub(crate) removed: Vec<Cell>,
    cut_mask: Vec<bool>,
    release_border: bool,
    sphere_limit: Option<(Cell, i32)>,
    impact_load: Option<ImpactLoad>,
    seed: u64,
    patterns: [Option<Voronoi>; crate::material::REGION_SLOTS],
    regions: Vec<usize>,
    rim: std::collections::BTreeSet<(u64, usize)>,
    pattern_pending: Option<usize>,
    cursor: usize,
    faces: Vec<Face>,
}

impl FracturePlan {
    pub(crate) fn check_intersection(
        &self,
        members: &[Voxel],
        cursor: &mut usize,
        visits: usize,
    ) -> (bool, bool) {
        let [x, y, z] = self.damage.min.0;
        let [width, height, depth] = self.damage.size.0;
        let Some(first) = members.first() else {
            return (false, true);
        };
        let first_z = z.max(first.cell.0[2]);
        let last_z = (z + depth - 1).min(members.last().unwrap().cell.0[2]);
        if first_z > last_z {
            return (false, true);
        }
        let rows = ((last_z - first_z + 1) * height) as usize;
        let len = members.len().min(rows);
        let end = (*cursor + visits).min(len);
        let touches = if members.len() <= rows {
            members[*cursor..end].iter().any(|voxel| self.damage.index(voxel.cell).is_some())
        } else {
            (*cursor..end).any(|row| {
                let z = first_z + row as i32 / height;
                let y = y + row as i32 % height;
                let i = members.partition_point(|voxel| voxel.cell.order_zyx() < [z, y, x]);
                members.get(i).is_some_and(|voxel| voxel.cell.order_zyx() < [z, y, x + width])
            })
        };
        *cursor = end;
        (touches, end == len)
    }

    pub(crate) fn affected_blocks(&self) -> impl Iterator<Item = Cell> {
        let first = self.damage.min.block();
        let last = Cell(std::array::from_fn(|axis| {
            self.damage.min.0[axis] + self.damage.size.0[axis] - 1
        }))
        .block();
        cells(
            first,
            Cell(std::array::from_fn(|axis| last.0[axis] - first.0[axis] + 1)),
        )
    }
}

#[derive(serde::Serialize)]
struct ImpactLoad {
    force_n: f32,
    energy_j_kg: f32,
}

impl FracturePlan {
    fn removed_at(&self, cell: Cell) -> bool {
        self.damage.index(cell).is_some_and(|i| self.cut_mask[i])
    }

    fn region_at(&self, cell: Cell) -> usize {
        self.damage
            .index(cell)
            .map_or(NO_REGION, |i| self.regions[i])
    }

    pub(crate) fn advance(
        &mut self,
        terrain: &Terrain,
        budget: &mut crate::work::WorkBudget,
    ) -> Option<Vec<Face>> {
        let volume = self.regions.len();
        // A region or face visit costs about 0.03–0.06 µs in the browser.
        // Charge groups of cells and keep the ordering of both passes.
        const FRACTURE_VISITS_PER_UNIT: usize = 16;
        while self.cursor < 2 * volume {
            if let Some(slot) = self.pattern_pending {
                let pattern = self.patterns[slot].as_mut().unwrap();
                if !pattern.advance_seeds(self.seed, budget) {
                    return None;
                }
                self.pattern_pending = None;
            }
            if !budget.try_charge(1) {
                return None;
            }
            let visits = (2 * volume - self.cursor).min(FRACTURE_VISITS_PER_UNIT);
            for _ in 0..visits {
                if self.cursor == volume {
                    for &(_, index) in &self.rim {
                        self.regions[index] = usize::MAX / 2 + index;
                    }
                }
                let index = self.cursor % volume;
                let cell = self.damage.cell_at(index);
                if self.cursor < volume {
                    if !self.assign_region(terrain, cell, index) {
                        break;
                    }
                } else {
                    self.release_faces(terrain, cell, index);
                }
                self.cursor += 1;
            }
        }
        Some(std::mem::take(&mut self.faces))
    }

    fn assign_region(&mut self, terrain: &Terrain, cell: Cell, index: usize) -> bool {
        if cell.0[1] == 0
            || self.cut_mask[index]
            || self
                .sphere_limit
                .is_some_and(|(center, limit)| distance_squared(cell, center) > limit)
        {
            return true;
        }
        let Some(material_id) = terrain.material_at(cell) else {
            return true;
        };
        if self
            .impact_load
            .as_ref()
            .is_some_and(|load| !crate::impact::breaks(material_id, load.force_n, load.energy_j_kg))
        {
            return true;
        }
        let id = crate::material::region_slot(material_id);
        let Some(pattern) = &self.patterns[id] else {
            self.patterns[id] = Some(Voronoi::unseeded(
                self.damage, crate::material::material(material_id).fracture_cells,
            ));
            self.pattern_pending = Some(id);
            return false;
        };
        self.regions[index] = pattern.region(cell) * crate::material::REGION_SLOTS + id;
        if self.release_border
            && (0..3).any(|axis| {
                [-1, 1]
                    .into_iter()
                    .any(|sign| self.removed_at(cell.offset(axis, sign)))
            })
        {
            self.rim.insert((spatial_hash(self.seed ^ 0x0dce_ba5e, cell), index));
            if self.rim.len() > RIM_CHIPS {
                self.rim.pop_last();
            }
        }
        true
    }

    fn release_faces(&mut self, terrain: &Terrain, cell: Cell, index: usize) {
        let region = self.regions[index];
        if region == NO_REGION {
            return;
        }
        for axis in 0..3 {
            let next = cell.offset(axis, 1);
            let next_region = self.region_at(next);
            if (next_region != NO_REGION && next_region != region)
                || (next_region == NO_REGION
                    && self.release_border
                    && !self.removed_at(next)
                    && terrain.contains(next))
            {
                self.faces.push(Face { lower: cell, axis });
            }
            let previous = cell.offset(axis, -1);
            if self.release_border
                && self.region_at(previous) == NO_REGION
                && !self.removed_at(previous)
                && terrain.contains(previous)
            {
                self.faces.push(Face {
                    lower: previous,
                    axis,
                });
            }
        }
    }
}

#[cfg(test)]
fn changes(terrain: &Terrain, seed: u64, edit: Edit, fracture_slice: usize) -> Changes {
    let Some(mut edit) = FractureEdit::new(terrain, edit) else {
        return Changes::default();
    };
    let mut work = crate::work::WorkBudget::new(usize::MAX);
    assert!(edit.advance(terrain, &mut work));
    let Some(mut plan) = edit.finish(seed, 0) else {
        return Changes::default();
    };
    let released_faces = (0..1_000_000)
        .find_map(|_| plan.advance(terrain, &mut WorkBudget::new(fracture_slice)))
        .expect("fracture generation makes progress at each positive slice");
    Changes {
        removed: plan.removed,
        released_faces,
    }
}

fn grenade_cut(terrain: &Terrain, hit: Cell) -> RegionBox {
    let mut min = hit.0;
    // Keep the cut inside the rock at a vertical face and inside the map
    // at its edge. On a horizontal surface it stays centered on the hit.
    for axis in [0, 2] {
        let negative = terrain.contains(hit.offset(axis, -12));
        let positive = terrain.contains(hit.offset(axis, 12));
        let offset = match (negative, positive) {
            (true, false) => 24,
            (false, true) => 0,
            _ => 12,
        };
        min[axis] = (min[axis] - offset).clamp(0, SIZE_CELLS[axis] - GRENADE_SIZE[axis]);
    }
    let above = terrain.contains(hit.offset(1, 4));
    let below = terrain.contains(hit.offset(1, -4));
    let depth = if above && !below { 0 } else { 7 };
    min[1] = (min[1] - depth).clamp(i32::from(hit.0[1] != 0), SIZE_CELLS[1] - GRENADE_SIZE[1]);
    RegionBox::new(min, GRENADE_SIZE)
}

#[derive(serde::Serialize)]
pub(crate) struct Voronoi {
    tiles: RegionBox,
    seeds: Vec<Cell>,
    tile_size: [i32; 3],
}

impl Voronoi {
    pub(crate) fn new(seed: u64, damage: RegionBox, tile_size: [i32; 3]) -> Self {
        let mut pattern = Self::unseeded(damage, tile_size);
        pattern.advance_seeds(seed, &mut WorkBudget::new(usize::MAX));
        pattern
    }

    pub(crate) fn unseeded(damage: RegionBox, tile_size: [i32; 3]) -> Self {
        let first = tile_at(damage.min, tile_size);
        let last = tile_at(
            Cell(std::array::from_fn(|axis| {
                damage.min.0[axis] + damage.size.0[axis] - 1
            })),
            tile_size,
        );
        let tiles = RegionBox::new(
            first.0.map(|v| v - 1),
            std::array::from_fn(|axis| last.0[axis] - first.0[axis] + 3),
        );
        Self {
            tiles,
            seeds: Vec::new(),
            tile_size,
        }
    }

    pub(crate) fn advance_seeds(&mut self, seed: u64, work: &mut WorkBudget) -> bool {
        let total = self.tiles.volume();
        while self.seeds.len() < total {
            if !work.try_charge(1) {
                return false;
            }
            let end = (self.seeds.len() + 16).min(total);
            for index in self.seeds.len()..end {
                self.seeds.push(tile_center(seed, self.tiles.cell_at(index), self.tile_size));
            }
        }
        true
    }

    pub(crate) fn region(&self, cell: Cell) -> usize {
        let tile = tile_at(cell, self.tile_size);
        // With this jitter the nearest seed lies in this tile or one of
        // its 26 neighbors. The global tile order also resolves distance ties.
        cells(Cell(tile.0.map(|v| v - 1)), Cell([3; 3]))
            .map(|tile| self.tiles.index(tile).unwrap())
            .min_by_key(|&index| distance_squared(cell, self.seeds[index]))
            .unwrap()
    }
}

fn tile_center(seed: u64, tile: Cell, tile_size: [i32; 3]) -> Cell {
    let hash = spatial_hash(seed, tile);
    Cell(std::array::from_fn(|axis| {
        let jitter = ((hash >> (axis * 16)) % 3) as i32 - 1;
        tile.0[axis] * tile_size[axis] + tile_size[axis] / 2 + jitter
    }))
}

pub(crate) fn material_region(seed: u64, voxel: Voxel, scale: i32) -> Cell {
    let (tile, tile_size) = material_tile(voxel, scale);
    cells(Cell(tile.0.map(|v| v - 1)), Cell([3; 3]))
        .min_by_key(|&tile| distance_squared(voxel.cell, tile_center(seed, tile, tile_size)))
        .unwrap()
}

pub(crate) fn material_tile(voxel: Voxel, scale: i32) -> (Cell, [i32; 3]) {
    let size = crate::material::material(voxel.material_id).fracture_cells.map(|n| n * scale);
    (tile_at(voxel.cell, size), size)
}

#[derive(serde::Serialize)]
pub(crate) struct TileSeeds(Vec<(Cell, Cell)>);

impl TileSeeds {
    pub(crate) fn new(seed: u64, tile: Cell, size: [i32; 3]) -> Self {
        let own = tile_center(seed, tile, size);
        let minimum = std::array::from_fn::<_, 3, _>(|axis| tile.0[axis] * size[axis]);
        let candidates = cells(Cell(tile.0.map(|axis| axis - 1)), Cell([3; 3]))
            .filter_map(|candidate| {
                let center = tile_center(seed, candidate, size);
                // The difference between squared distances is linear in the
                // point. Its smallest value over these cells is at a corner.
                let corner = Cell(std::array::from_fn(|axis| {
                    if own.0[axis] > center.0[axis] {
                        minimum[axis]
                    } else {
                        minimum[axis] + size[axis] - 1
                    }
                }));
                let distance = distance_squared(corner, center);
                let own_distance = distance_squared(corner, own);
                (distance < own_distance
                    || (distance == own_distance && candidate.order_zyx() <= tile.order_zyx()))
                    .then_some((candidate, center))
            })
            .collect();
        Self(candidates)
    }

    pub(crate) fn len(&self) -> usize {
        self.0.len()
    }

    pub(crate) fn nearest(&self, cell: Cell) -> Cell {
        self.0.iter().min_by_key(|(_, center)| distance_squared(cell, *center)).unwrap().0
    }
}

fn distance_squared(a: Cell, b: Cell) -> i32 {
    (0..3).map(|axis| (a.0[axis] - b.0[axis]).pow(2)).sum()
}

fn tile_at(cell: Cell, tile_size: [i32; 3]) -> Cell {
    Cell(std::array::from_fn(|axis| {
        cell.0[axis].div_euclid(tile_size[axis])
    }))
}

pub(crate) fn spatial_hash(seed: u64, cell: Cell) -> u64 {
    let mut hash = seed;
    for (value, multiplier) in cell.0.into_iter().zip([
        0x9e37_79b9_7f4a_7c15,
        0xbf58_476d_1ce4_e5b9,
        0x94d0_49bb_1331_11eb,
    ]) {
        hash ^= (value as u64).wrapping_mul(multiplier);
    }
    hash = (hash ^ (hash >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    hash = (hash ^ (hash >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    hash ^ (hash >> 31)
}

pub(crate) fn rubble(seed: u64) -> Vec<Vec<Voxel>> {
    use std::collections::HashSet;
    let block = RegionBox::new([0; 3], [28, 14, 28]);
    let pattern = Voronoi::new(seed, block, crate::material::material(STONE).fracture_cells);
    let mut regions = vec![Vec::new(); pattern.seeds.len()];
    for cell in block.cells() {
        regions[pattern.region(cell)].push(cell);
    }
    let mut pieces = Vec::new();
    for region in regions {
        let mut remaining: HashSet<_> = region.iter().copied().collect();
        for start in region {
            if !remaining.remove(&start) {
                continue;
            }
            let mut component = vec![Voxel {
                cell: start,
                material_id: STONE,
            }];
            let mut cursor = 0;
            while let Some(voxel) = component.get(cursor).copied() {
                cursor += 1;
                for axis in 0..3 {
                    for direction in [-1, 1] {
                        let other = voxel.cell.offset(axis, direction);
                        if remaining.remove(&other) {
                            component.push(Voxel {
                                cell: other,
                                material_id: STONE,
                            });
                        }
                    }
                }
            }
            if !(50..=500).contains(&component.len()) {
                continue;
            }
            let bounds = crate::fragment::bounds(&component);
            let volume = crate::fragment::extent(bounds.min, bounds.max)
                .0
                .into_iter()
                .product::<i32>();
            if volume as usize != component.len() {
                pieces.push(component);
            }
        }
    }
    pieces
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cached_tipping_tiles_preserve_nearest_region_and_ties() {
        for material_id in 1..crate::material::COUNT as u8 {
            for scale in [1, 4] {
                for cell in cells(Cell([-19, -10, -11]), Cell([37, 19, 23])).step_by(7) {
                    let voxel = Voxel { cell, material_id };
                    let (tile, size) = material_tile(voxel, scale);
                    assert_eq!(
                        TileSeeds::new(DEFAULT_SEED, tile, size).nearest(cell),
                        material_region(DEFAULT_SEED, voxel, scale),
                        "{voxel:?}, scale {scale}",
                    );
                }
            }
        }
    }

    #[test]
    fn grenade_on_sparse_overhang_repeats_its_fracture_pattern_for_the_same_seed() {
        let terrain = terrain();
        let hit = [41, 41, 41];
        let edit = Edit::Grenade { cell: hit };
        let first = changes(&terrain, DEFAULT_SEED, edit, usize::MAX);
        let repeat = changes(&terrain, DEFAULT_SEED, edit, 1);
        let other_seed = changes(&terrain, DEFAULT_SEED + 1, edit, usize::MAX);
        assert_eq!(first.removed.len(), 5000);
        assert!(first.removed.contains(&Cell(hit)));
        assert_eq!(first.removed, repeat.removed);
        assert_eq!(first.released_faces, repeat.released_faces);
        assert_eq!(first.removed, other_seed.removed);
        assert_ne!(first.released_faces, other_seed.released_faces);
    }
}
