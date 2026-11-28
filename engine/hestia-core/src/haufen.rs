use std::collections::VecDeque;

use rapier3d::math::{Pose, Rotation, Vector};

use crate::sprengplatz::{rubble, spatial_hash};
use crate::structure::{CELL_METERS, Cell, Terrain, Voxel, cells};

const SIDE: i32 = 96;
const WALL: i32 = 8;
const FLOOR: i32 = 8;
const TOP: i32 = 72;
const CELL: f32 = CELL_METERS as f32;
const OUTER: f32 = SIDE as f32 * CELL;
const RIM: f32 = TOP as f32 * CELL;
pub const FLOOR_TOP: f32 = FLOOR as f32 * CELL;
pub const POPULATION: usize = 200;

pub fn terrain() -> Terrain {
    let mut terrain = Terrain::default();
    for cell in cells(Cell([0; 3]), Cell([SIDE, TOP, SIDE])) {
        let [x, y, z] = cell.0;
        if y < FLOOR || x.min(z).min(SIDE - 1 - x).min(SIDE - 1 - z) < WALL {
            terrain.insert(Voxel {
                cell,
                material_id: 1,
            });
        }
    }
    terrain
}

pub struct Haufen {
    pub stock: VecDeque<Vec<Voxel>>,
    pub spawned: usize,
    seed: u64,
    pub over_wall: usize,
    pub through_wall: usize,
    pub through_floor: usize,
}

impl Haufen {
    pub fn new(seed: u64) -> Self {
        let mut stock = Vec::with_capacity(POPULATION);
        let mut batch = 0;
        while stock.len() < POPULATION {
            let batch_seed = spatial_hash(seed, Cell([batch, 0, 0]));
            let mut pieces = rubble(batch_seed);
            pieces.sort_by_key(|part| spatial_hash(batch_seed, part[0].cell));
            stock.extend(pieces);
            batch += 1;
        }
        stock.truncate(POPULATION);
        Self {
            stock: stock.into(),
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
        let center = Vector::new(
            6.0 + 6.5 * (sample(0) - 0.5),
            0.0,
            6.0 + 6.5 * (sample(8) - 0.5),
        );
        let half = size * 0.5;
        let radius = (rotation * Vector::X).abs() * half.x
            + (rotation * Vector::Y).abs() * half.y
            + (rotation * Vector::Z).abs() * half.z;
        let top = highest(center - radius, center + radius);
        let y = (FLOOR_TOP + 2.0).max(top + radius.y + 0.25);
        if y + radius.y >= RIM - 0.25 {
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
pub fn cell_exit(local: Vector, previous: Pose, current: Pose) -> Option<Exit> {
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
                    } else if end[axis] > OUTER {
                        OUTER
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
                    if start.y + (end.y - start.y) * t < RIM {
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

pub fn outside_aabb(min: Vector, max: Vector) -> bool {
    min.y < 0.0 || min.x < 0.0 || min.z < 0.0 || max.x > OUTER || max.z > OUTER
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crossing_uses_rim_height_at_the_wall_instead_of_final_height() {
        let pose = |x, y| Pose::from_translation(Vector::new(x, y, 6.0));
        assert_eq!(
            cell_exit(Vector::ZERO, pose(11.75, 2.0), pose(12.25, 2.0)),
            Some(Exit::ThroughWall)
        );
        assert_eq!(
            cell_exit(Vector::ZERO, pose(11.75, 11.0), pose(12.25, 8.0)),
            Some(Exit::OverWall)
        );
        assert_eq!(
            cell_exit(Vector::ZERO, pose(6.0, 0.25), pose(6.0, -0.25)),
            Some(Exit::ThroughFloor)
        );
        assert_eq!(
            cell_exit(Vector::ZERO, pose(11.5, 2.0), pose(11.75, 2.0)),
            None
        );
    }
}
