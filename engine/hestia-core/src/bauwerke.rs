use crate::einsturz::{FLOOR, MASONRY, fill};
use crate::structure::{Cell, Terrain, cells};

const STONE: u8 = 1;
const ANALYSIS_CUBE: i32 = 4;
const ORIGIN: [i32; 3] = [64, 2, 48];

#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize)]
pub enum BuildingScene {
    Hall,
    Tower,
    House,
    Bridge,
    Arch,
    Cantilever,
    HollowTower,
    HillsideHouse,
    RockLedge,
    RockBridge,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn expanded_reference_geometry_and_every_support_match_the_python_fixtures() {
        // Independent FNV-1a fingerprints of (x,y,z,group or 255), sorted as in results.json.
        let expected = [
            0x0ef99a22, 0x188e632d, 0x8ba69ee1, 0xd9c72423, 0x2747506d, 0x24d780d1,
        ];
        for (index, fingerprint) in expected.into_iter().enumerate() {
            let scene = BuildingScene::from_id(6 + index as u32).unwrap();
            let terrain = scene.terrain();
            let mut supports = BTreeMap::new();
            for group in 0..scene.group_count() {
                for cell in scene.support_cells(group) {
                    assert!(terrain.contains(cell));
                    assert!(supports.insert(cell, group as u8).is_none());
                }
            }
            let mut cubes = BTreeMap::new();
            for cell in terrain.structure_cells() {
                let coord: [i32; 3] =
                    std::array::from_fn(|axis| (cell.0[axis] - ORIGIN[axis]).div_euclid(4));
                let group = supports.get(&cell).copied().unwrap_or(255);
                let (count, cube_group) = cubes.entry(coord).or_insert((0, group));
                assert_eq!(*cube_group, group, "{scene:?} partially assigned group");
                *count += 1;
            }
            let mut hash = 2166136261u32;
            for ([x, y, z], (count, group)) in cubes {
                assert_eq!(count, 64, "{scene:?} partial analysis cube");
                for byte in [x as u8, y as u8, z as u8, group] {
                    hash = (hash ^ u32::from(byte)).wrapping_mul(16777619);
                }
            }
            assert_eq!(hash, fingerprint, "{scene:?}");
        }
    }
}

impl BuildingScene {
    pub fn from_id(id: u32) -> Option<Self> {
        use BuildingScene::*;
        Some(match id {
            6 => Hall,
            7 => Tower,
            8 => House,
            9 => Bridge,
            10 => Arch,
            11 => Cantilever,
            12 => HollowTower,
            13 => HillsideHouse,
            14 => RockLedge,
            15 => RockBridge,
            _ => return None,
        })
    }

    pub fn group_count(self) -> u32 {
        use BuildingScene::*;
        match self {
            Hall | Tower | House | Bridge => 4,
            Cantilever => 3,
            Arch | HollowTower | RockBridge => 2,
            HillsideHouse | RockLedge => 1,
        }
    }

    fn dimensions(self) -> [i32; 3] {
        use BuildingScene::*;
        match self {
            Hall => [9, 7, 5],
            Tower => [4, 13, 4],
            House => [7, 9, 5],
            Bridge => [15, 7, 3],
            Arch => [11, 9, 2],
            Cantilever => [12, 7, 3],
            HollowTower => [24, 96, 24],
            HillsideHouse => [28, 36, 20],
            RockLedge => [40, 4, 16],
            RockBridge => [48, 10, 12],
        }
    }

    fn scale(self) -> i32 {
        match self {
            Self::HollowTower | Self::HillsideHouse | Self::RockLedge | Self::RockBridge => 1,
            _ => ANALYSIS_CUBE,
        }
    }

    fn world_cell(self, cell: Cell) -> Cell {
        let origin = match self {
            Self::HollowTower => [112, 2, 56],
            Self::HillsideHouse => [64, 6, 48],
            Self::RockLedge => [64, 18, 48],
            Self::RockBridge => [64, 11, 48],
            _ => ORIGIN,
        };
        Cell(std::array::from_fn(|i| {
            origin[i] + self.scale() * cell.0[i]
        }))
    }

    // Coordinates of the six reference scenes are analysis cubes in scenes.py.
    // The four additional scenes use the engine's native cell size.
    fn occupied(self, [x, y, z]: [i32; 3]) -> bool {
        use BuildingScene::*;
        match self {
            Hall => y == 6 || (matches!(x, 0 | 8) && matches!(z, 0 | 4)),
            Tower => y == 12 || matches!(x, 0 | 3) || matches!(z, 0 | 3),
            House => {
                let shell = matches!(x, 0 | 6) || matches!(z, 0 | 4) || matches!(y, 4 | 8);
                let opening = match z {
                    0 => {
                        (x == 3 && (1..=3).contains(&y))
                            || (matches!(x, 1 | 2 | 4 | 5) && matches!(y, 6 | 7))
                            || (matches!(x, 1 | 5) && y == 2)
                    }
                    4 => matches!(x, 1 | 2 | 4 | 5) && matches!(y, 2 | 3 | 6 | 7),
                    2 => matches!(x, 0 | 6) && matches!(y, 2 | 3 | 6 | 7),
                    _ => false,
                };
                shell && !opening
            }
            Bridge => y == 5 || (y == 6 && z != 1) || (y < 5 && matches!(x, 0 | 5 | 9 | 14)),
            Arch => {
                let ranges = [
                    (0, 4),
                    (0, 5),
                    (4, 6),
                    (5, 7),
                    (6, 8),
                    (7, 8),
                    (6, 8),
                    (5, 7),
                    (4, 6),
                    (0, 5),
                    (0, 4),
                ];
                let (low, high) = ranges[x as usize];
                (low..=high).contains(&y)
            }
            Cantilever => y == 6 || x < 2 || (matches!(x, 6 | 10) && z == 1),
            HollowTower => x < 2 || x >= 22 || z < 2 || z >= 22 || y % 24 >= 22,
            HillsideHouse => {
                y >= x / 4
                    && (x < 2 || x >= 26 || z < 2 || z >= 18 || matches!(y, 16 | 17 | 34 | 35))
            }
            RockLedge => true,
            RockBridge => y >= 6 || (x >= 40 && y < 6),
        }
    }

    fn support_group(self, [x, y, z]: [i32; 3]) -> Option<u32> {
        use BuildingScene::*;
        match self {
            Cantilever => match (x, z) {
                (10, 1) if y < 6 => Some(0),
                (6, 1) if y < 6 => Some(1),
                (0 | 1, _) if y == 0 => Some(2),
                _ => None,
            },
            HollowTower if y < 8 => Some(u32::from(x >= 14)),
            HillsideHouse if y <= 7 => Some(0),
            RockLedge if x < 26 && y == 0 => Some(0),
            RockBridge if x < 8 && y == 6 => Some(0),
            RockBridge if x >= 40 && y == 0 => Some(1),
            _ if y != 0 => None,
            Hall | Tower => Some(
                match (x < self.dimensions()[0] / 2, z < self.dimensions()[2] / 2) {
                    (true, true) => 0,
                    (false, true) => 1,
                    (false, false) => 2,
                    (true, false) => 3,
                },
            ),
            House => Some(if z == 0 {
                0
            } else if z == 4 {
                2
            } else if x == 0 {
                1
            } else {
                3
            }),
            Bridge => match x {
                5 => Some(0),
                9 => Some(1),
                0 => Some(2),
                14 => Some(3),
                _ => None,
            },
            Arch => Some(u32::from(x >= 9)),
            _ => None,
        }
    }

    #[cfg(test)]
    pub(crate) fn support_cells(self, index: u32) -> impl Iterator<Item = Cell> {
        cells(Cell([0; 3]), Cell(self.dimensions()))
            .filter(move |cell| self.support_group(cell.0) == Some(index) && self.occupied(cell.0))
            .flat_map(move |cell| cells(self.world_cell(cell), Cell([self.scale(); 3])))
    }

    pub(crate) fn support_grid(self) -> crate::sprengplatz::RegionBox {
        crate::sprengplatz::RegionBox::new([0; 3], self.dimensions())
    }

    pub(crate) fn support_region(self, index: u32, cell: Cell) -> Option<crate::sprengplatz::RegionBox> {
        (self.support_group(cell.0) == Some(index) && self.occupied(cell.0))
            .then(|| crate::sprengplatz::RegionBox::new(self.world_cell(cell).0, [self.scale(); 3]))
    }

    pub(crate) fn terrain(self) -> Terrain {
        let mut terrain = Terrain::default();
        fill(&mut terrain, [48, 0, 32], [112, 2, 64], FLOOR);
        match self {
            Self::HillsideHouse => {
                for x in 0..28 {
                    fill(&mut terrain, [64 + x, 2, 48], [1, 4 + x / 4, 20], FLOOR);
                }
            }
            Self::RockLedge => {
                fill(&mut terrain, [60, 2, 44], [22, 16, 24], FLOOR);
                // Eight columns of rock project over air and reach bedrock sideways.
                fill(&mut terrain, [82, 16, 44], [8, 2, 24], FLOOR);
            }
            Self::RockBridge => {
                fill(&mut terrain, [60, 2, 44], [12, 15, 20], FLOOR);
                fill(&mut terrain, [104, 2, 44], [12, 9, 20], FLOOR);
            }
            _ => {}
        }
        let material = match self {
            Self::Hall | Self::Bridge | Self::Cantilever | Self::RockLedge => STONE,
            _ => MASONRY,
        };
        for cell in cells(Cell([0; 3]), Cell(self.dimensions())) {
            if self.occupied(cell.0) {
                fill(
                    &mut terrain,
                    self.world_cell(cell).0,
                    [self.scale(); 3],
                    material,
                );
            }
        }
        terrain
    }
}
