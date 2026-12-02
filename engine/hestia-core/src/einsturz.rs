use crate::physics::TerrainKind;
use crate::sprengplatz::RegionBox;
use crate::structure::{Cell, Terrain, Voxel, cells};

pub(crate) const MASONRY: u8 = 5;
const SUPPORT: u8 = 6;
pub(super) const FLOOR: u8 = 7;
const HALL_SUPPORT_HEIGHT: i32 = 32;
const PLATE_SUPPORT_HEIGHT: i32 = 4;
const ROOF_SUPPORT_X: [i32; 2] = [62, 95];
const ROOF_SUPPORT_Z: [i32; 2] = [46, 79];
const TOWER_SIZE: [i32; 3] = [24, 96, 24];
const TOWER_CUT_HEIGHT: i32 = 8;
const HOUSE_MIN: [i32; 3] = [64, 2, 48];
const HOUSE_SIZE: [i32; 3] = [64, 48, 48];
#[cfg(test)]
pub(crate) const HALL_ROOF_CELLS: usize = 112 * 8 * 112;
#[cfg(test)]
pub(crate) const HALL_SUPPORT_CELLS: usize = 4 * 3 * 32 * 3;
#[cfg(test)]
pub(crate) const TOWER_CELLS: usize = 24 * 96 * 24;
#[cfg(test)]
pub(crate) const TOWER_CUT_CELLS: usize = 24 * TOWER_CUT_HEIGHT as usize * 24;

pub(crate) fn hall() -> Terrain {
    supported_roof(HALL_SUPPORT_HEIGHT)
}

pub(crate) fn plate() -> Terrain {
    supported_roof(PLATE_SUPPORT_HEIGHT)
}

fn supported_roof(support_height: i32) -> Terrain {
    let mut terrain = Terrain::default();
    fill(&mut terrain, [0; 3], [160, 2, 144], FLOOR);
    fill(
        &mut terrain,
        [24, 2 + support_height, 8],
        [112, 8, 112],
        MASONRY,
    );
    for x in ROOF_SUPPORT_X {
        for z in ROOF_SUPPORT_Z {
            fill(&mut terrain, [x, 2, z], [3, support_height, 3], SUPPORT);
        }
    }
    terrain
}

pub(crate) fn tower() -> Terrain {
    let mut terrain = Terrain::default();
    fill(&mut terrain, [0; 3], [208, 2, 128], FLOOR);
    fill(&mut terrain, [112, 2, 56], TOWER_SIZE, MASONRY);
    terrain
}

pub(crate) fn house() -> Terrain {
    let mut terrain = Terrain::default();
    fill(&mut terrain, [0; 3], [192, 2, 144], FLOOR);
    let [x, y, z] = HOUSE_MIN;
    let [width, height, depth] = HOUSE_SIZE;
    for (start, size) in [
        ([x, y, z], [2, height, depth]),
        ([x + width - 2, y, z], [2, height, depth]),
        ([x + 2, y + 2, z], [width - 4, height - 2, 2]),
        ([x + 2, y + 2, z + depth - 2], [width - 4, height - 2, 2]),
        ([x, y + 22, z], [width, 2, depth]),
        ([x, y + height - 2, z], [width, 2, depth]),
    ] {
        fill(&mut terrain, start, size, MASONRY);
    }
    for (start, size) in [
        ([x, y, z + 20], [2, 16, 8]),
        ([x, y + 8, z + 7], [2, 8, 8]),
        ([x, y + 30, z + 8], [2, 8, 10]),
        ([x + width - 2, y + 30, z + 30], [2, 8, 10]),
        ([x + 24, y + 8, z], [12, 9, 2]),
        ([x + 24, y + 30, z + depth - 2], [12, 9, 2]),
    ] {
        for cell in cells(Cell(start), Cell(size)) {
            terrain.remove(cell);
        }
    }
    terrain
}

pub(crate) fn house_wall_edit(hole: bool) -> RegionBox {
    let [x, y, z] = HOUSE_MIN;
    let (start, size) = if hole {
        ([x, y + 5, z + 32], [2, 6, 6])
    } else {
        (HOUSE_MIN, [2, 22, HOUSE_SIZE[2]])
    };
    RegionBox::new(start, size)
}

#[derive(serde::Serialize)]
pub(crate) struct Blast {
    pub center: Cell,
    bottom: i32,
    height: i32,
    radius: Option<i32>,
    pub base_velocity: f32,
}

impl Blast {
    pub(crate) fn for_terrain(terrain: TerrainKind) -> Option<Self> {
        match terrain {
            TerrainKind::Halle | TerrainKind::Platte => {
                let height = if matches!(terrain, TerrainKind::Halle) {
                    HALL_SUPPORT_HEIGHT
                } else {
                    PLATE_SUPPORT_HEIGHT
                };
                Some(Self {
                    center: Cell([80, 2 + height / 2, 64]),
                    bottom: 2,
                    height,
                    radius: None,
                    base_velocity: 0.0,
                })
            }
            TerrainKind::Turm => Some(Self {
                center: Cell([124, 6, 68]),
                bottom: 2,
                height: TOWER_CUT_HEIGHT,
                radius: Some(17),
                base_velocity: 2.8,
            }),
            _ => None,
        }
    }

    pub(crate) fn regions(&self) -> Vec<RegionBox> {
        let Some(radius) = self.radius else {
            return ROOF_SUPPORT_X.into_iter().flat_map(move |x| {
                ROOF_SUPPORT_Z
                    .into_iter()
                    .map(move |z| RegionBox::new([x, self.bottom, z], [3, self.height, 3]))
            }).collect();
        };
        let [x, _, z] = self.center.0;
        let diameter = 2 * radius + 1;
        vec![RegionBox::new(
            [x - radius, self.bottom, z - radius],
            [diameter, self.height, diameter],
        )]
    }

    pub(crate) fn contains(&self, cell: Cell) -> bool {
        let [x, _, z] = self.center.0;
        self.radius.is_none_or(|radius| {
            (cell.0[0] - x).pow(2) + (cell.0[2] - z).pow(2) <= radius.pow(2)
        })
    }
}

pub(super) fn fill(terrain: &mut Terrain, min: [i32; 3], size: [i32; 3], material_id: u8) {
    for cell in cells(Cell(min), Cell(size)) {
        let voxel = Voxel { cell, material_id };
        if material_id == FLOOR {
            terrain.insert_ground(voxel);
        } else {
            terrain.insert(voxel);
        }
    }
}
