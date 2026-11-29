use crate::physics::TerrainKind;
use crate::structure::{Cell, Terrain, Voxel, cells};

pub(crate) const MASONRY: u8 = 5;
const SUPPORT: u8 = 6;
const FLOOR: u8 = 7;
const HALL_ROOF: [i32; 3] = [24, 34, 8];
const TOWER_SIZE: [i32; 3] = [24, 96, 24];
const TOWER_CUT_HEIGHT: i32 = 8;
#[cfg(test)]
pub(crate) const HALL_ROOF_CELLS: usize = 112 * 8 * 112;
#[cfg(test)]
pub(crate) const HALL_SUPPORT_CELLS: usize = 4 * 3 * 32 * 3;
#[cfg(test)]
pub(crate) const TOWER_CELLS: usize = 24 * 96 * 24;
#[cfg(test)]
pub(crate) const TOWER_CUT_CELLS: usize = 24 * TOWER_CUT_HEIGHT as usize * 24;

pub(crate) fn hall() -> Terrain {
    let mut terrain = Terrain::default();
    fill(&mut terrain, [0; 3], [160, 2, 144], FLOOR);
    fill(&mut terrain, HALL_ROOF, [112, 8, 112], MASONRY);
    for x in [72, 86] {
        for z in [56, 70] {
            fill(&mut terrain, [x, 2, z], [3, 32, 3], SUPPORT);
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

pub(crate) struct Blast {
    pub center: Cell,
    bottom: i32,
    height: i32,
    radius: i32,
    pub base_velocity: f32,
}

impl Blast {
    pub(crate) fn for_terrain(terrain: TerrainKind) -> Option<Self> {
        match terrain {
            TerrainKind::Halle => Some(Self {
                center: Cell([80, 18, 64]),
                bottom: 2,
                height: 32,
                radius: 14,
                base_velocity: 0.0,
            }),
            TerrainKind::Turm => Some(Self {
                center: Cell([124, 6, 68]),
                bottom: 2,
                height: TOWER_CUT_HEIGHT,
                radius: 17,
                base_velocity: 2.8,
            }),
            _ => None,
        }
    }

    pub(crate) fn cells(&self) -> impl Iterator<Item = Cell> + '_ {
        let [x, _, z] = self.center.0;
        let diameter = 2 * self.radius + 1;
        cells(
            Cell([x - self.radius, self.bottom, z - self.radius]),
            Cell([diameter, self.height, diameter]),
        )
        .filter(move |cell| (cell.0[0] - x).pow(2) + (cell.0[2] - z).pow(2) <= self.radius.pow(2))
    }
}

fn fill(terrain: &mut Terrain, min: [i32; 3], size: [i32; 3], material_id: u8) {
    for cell in cells(Cell(min), Cell(size)) {
        terrain.insert(Voxel { cell, material_id });
    }
}
