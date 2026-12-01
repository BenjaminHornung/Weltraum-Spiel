use std::collections::VecDeque;

use rapier3d::math::{Pose, Rotation, Vector};

use crate::sprengplatz::{rubble, spatial_hash};
use crate::structure::{CELL_METERS, Cell, Terrain, Voxel, cells};

const FLOOR: i32 = 8;
const CELL: f32 = CELL_METERS as f32;
pub const FLOOR_TOP: f32 = FLOOR as f32 * CELL;
pub const POPULATION: usize = 200;
pub const MAX_POPULATION: usize = 800;
const LARGE_PILE_SPAWN_HEIGHT_M: f32 = 6.0;
const SPAWN_WALL_CLEARANCE_M: f32 = 0.25;

#[derive(serde::Serialize)]
pub struct Basin {
    side: i32,
    top: i32,
    wall: i32,
}

impl Basin {
    fn for_population(population: usize) -> Self {
        match population {
            400 => Self {
                side: 128,
                top: 96,
                wall: 12,
            },
            800 => Self {
                side: 160,
                top: 104,
                wall: 12,
            },
            _ => Self {
                side: 96,
                top: 72,
                wall: 8,
            },
        }
    }

    pub fn terrain(&self) -> Terrain {
        let mut terrain = Terrain::default();
        for cell in cells(Cell([0; 3]), Cell([self.side, self.top, self.side])) {
            let [x, y, z] = cell.0;
            if y < FLOOR || x.min(z).min(self.side - 1 - x).min(self.side - 1 - z) < self.wall {
                terrain.insert_ground(Voxel {
                    cell,
                    material_id: 1,
                });
            }
        }
        terrain
    }
}

#[derive(serde::Serialize)]
pub struct Haufen {
    pub basin: Basin,
    pub stock: VecDeque<Vec<Voxel>>,
    pub spawn_per_step: usize,
    pub spawned: usize,
    seed: u64,
    pub over_wall: usize,
    pub through_wall: usize,
    pub through_floor: usize,
}

impl Haufen {
    pub fn new(seed: u64, population: usize) -> Self {
        let population = if [200, 400, 800].contains(&population) {
            population
        } else {
            POPULATION
        };
        let mut stock = Vec::with_capacity(population);
        let mut batch = 0;
        while stock.len() < population {
            let batch_seed = spatial_hash(seed, Cell([batch, 0, 0]));
            let mut pieces = rubble(batch_seed);
            pieces.sort_by_key(|part| spatial_hash(batch_seed, part[0].cell));
            stock.extend(pieces);
            batch += 1;
        }
        stock.truncate(population);
        Self {
            basin: Basin::for_population(population),
            stock: stock.into(),
            spawn_per_step: population / POPULATION,
            spawned: 0,
            seed,
            over_wall: 0,
            through_wall: 0,
            through_floor: 0,
        }
    }

    pub fn spawn_pose(
        &self,
        size: Vector,
        step: u64,
        highest: impl FnOnce(Vector, Vector) -> f32,
    ) -> Option<Pose> {
        let hash = spatial_hash(self.seed, Cell([self.spawned as i32, step as i32, 0]));
        let sample = |shift: u32| ((hash >> shift) & 255) as f32 / 255.0;
        let rotation = Rotation::from_rotation_y(sample(16) * std::f32::consts::TAU)
            * Rotation::from_rotation_x((sample(24) - 0.5) * 0.8)
            * Rotation::from_rotation_z((sample(32) - 0.5) * 0.8);
        let mid = self.basin.side as f32 * CELL * 0.5;
        let half = size * 0.5;
        let radius = (rotation * Vector::X).abs() * half.x
            + (rotation * Vector::Y).abs() * half.y
            + (rotation * Vector::Z).abs() * half.z;
        let range = if self.spawn_per_step > 1 {
            Vector::splat(mid - self.basin.wall as f32 * CELL - SPAWN_WALL_CLEARANCE_M) - radius
        } else {
            Vector::splat(3.25)
        };
        let center = Vector::new(
            mid + range.x * (2.0 * sample(0) - 1.0),
            0.0,
            mid + range.z * (2.0 * sample(8) - 1.0),
        );
        let top = highest(center - radius, center + radius);
        let y = (FLOOR_TOP + 2.0).max(top + radius.y + 0.25);
        let ceiling = if self.spawn_per_step > 1 {
            FLOOR_TOP + LARGE_PILE_SPAWN_HEIGHT_M
        } else {
            self.basin.top as f32 * CELL - 0.25
        };
        if y + radius.y >= ceiling {
            return None;
        }
        Some(Pose::from_parts(
            center + Vector::Y * y - rotation * half,
            rotation,
        ))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Exit {
    OverWall,
    ThroughWall,
    ThroughFloor,
}

/// Sample the eight corners of an occupied cell. For a wall exit, compare
/// height at the crossing plane to the rim, using the preceding pose.
impl Basin {
    pub fn cell_exit(&self, local: Vector, previous: Pose, current: Pose) -> Option<Exit> {
        let outer = self.side as f32 * CELL;
        let rim = self.top as f32 * CELL;
        let mut over = false;
        let mut floor = false;
        for x in [0.0, CELL] {
            for y in [0.0, CELL] {
                for z in [0.0, CELL] {
                    let point = local + Vector::new(x, y, z);
                    let end = current * point;
                    floor |= end.y < 0.0;
                    for axis in [0, 2] {
                        let plane = if end[axis] < 0.0 {
                            0.0
                        } else if end[axis] > outer {
                            outer
                        } else {
                            continue;
                        };
                        let start = previous * point;
                        let distance = end[axis] - start[axis];
                        let t = if distance == 0.0 {
                            0.0
                        } else {
                            ((plane - start[axis]) / distance).clamp(0.0, 1.0)
                        };
                        if start.y + (end.y - start.y) * t < rim {
                            return Some(Exit::ThroughWall);
                        }
                        over = true;
                    }
                }
            }
        }
        if floor {
            Some(Exit::ThroughFloor)
        } else if over {
            Some(Exit::OverWall)
        } else {
            None
        }
    }

    pub fn outside_aabb(&self, min: Vector, max: Vector) -> bool {
        let outer = self.side as f32 * CELL;
        min.y < 0.0 || min.x < 0.0 || min.z < 0.0 || max.x > outer || max.z > outer
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crossing_uses_rim_height_at_the_wall_instead_of_final_height() {
        let basin = Basin::for_population(200);
        let pose = |x, y| Pose::from_translation(Vector::new(x, y, 6.0));
        assert_eq!(
            basin.cell_exit(Vector::ZERO, pose(11.75, 2.0), pose(12.25, 2.0)),
            Some(Exit::ThroughWall)
        );
        assert_eq!(
            basin.cell_exit(Vector::ZERO, pose(11.75, 11.0), pose(12.25, 8.0)),
            Some(Exit::OverWall)
        );
        assert_eq!(
            basin.cell_exit(Vector::ZERO, pose(6.0, 0.25), pose(6.0, -0.25)),
            Some(Exit::ThroughFloor)
        );
        assert_eq!(
            basin.cell_exit(Vector::ZERO, pose(11.5, 2.0), pose(11.75, 2.0)),
            None
        );
    }
}
