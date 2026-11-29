use std::collections::HashSet;

use rapier3d::math::{Pose, Vector};
use rapier3d::parry::bounding_volume::Aabb;
use rapier3d::parry::query::details::intersection_test_cuboid_cuboid;
use rapier3d::parry::shape::{Cuboid, Voxels};
use serde::Serialize;

use crate::material::Stock;
use crate::physics::{local_meters, now_ms};
use crate::sprengplatz::SIZE_CELLS;
use crate::structure::{CELL_METERS, Cell, Terrain, Voxel, cells, neighbors};

const CELL_SIZE: f32 = CELL_METERS as f32;
const PLACEMENT_RADIUS: i32 = 2;
pub(crate) const PLACEMENT_MARGIN: f32 = (PLACEMENT_RADIUS + 1) as f32 * CELL_SIZE;

pub(crate) struct Blocker<'a> {
    pub world_bounds: Aabb,
    pub world_to_local: Pose,
    pub voxels: &'a Voxels,
    pub tolerance: f32,
}

impl Blocker<'_> {
    fn overlaps(&self, cell: Cell) -> bool {
        let min = local_meters(cell, Cell([0; 3]));
        let max = min + Vector::splat(CELL_SIZE);
        if !(0..3).all(|axis| {
            min[axis] + self.tolerance < self.world_bounds.maxs[axis]
                && self.world_bounds.mins[axis] + self.tolerance < max[axis]
        }) {
            return false;
        }
        // The enclosing box is only a search bound. Empty space in a jagged
        // fragment must stay available for a neighbor's returned cells.
        let local_bounds = Aabb::new(min, max).transform_by(&self.world_to_local);
        let mut candidate = self.world_to_local * Pose::from_translation((min + max) * 0.5);
        let center = candidate.translation;
        let placed = Cuboid::new(Vector::splat(CELL_SIZE * 0.5 - self.tolerance));
        let occupied = Cuboid::new(Vector::splat(CELL_SIZE * 0.5));
        self.voxels
            .voxels_intersecting_local_aabb(&local_bounds)
            .any(|voxel| {
                candidate.translation = center - voxel.center;
                intersection_test_cuboid_cuboid(&candidate, &occupied, &placed)
            })
    }
}

pub(crate) struct Placement {
    pub terrain: Vec<Voxel>,
    pub particles: Vec<Voxel>,
    pub no_room_cells: usize,
}

pub(crate) fn rasterize(
    source: &[Voxel],
    source_origin: Cell,
    pose: Pose,
    terrain: &Terrain,
    blockers: &[Blocker<'_>],
    deadline: f64,
) -> Option<Placement> {
    let mut occupied = HashSet::with_capacity(source.len());
    let mut proposed = Vec::with_capacity(source.len());
    let mut particles = Vec::new();
    for (index, &voxel) in source.iter().enumerate() {
        if index % 32 == 0 && now_ms() >= deadline {
            return None;
        }
        let center =
            pose * (local_meters(voxel.cell, source_origin) + Vector::splat(0.5 * CELL_SIZE));
        let Some(cell) = nearest_free(center, terrain, &occupied, blockers) else {
            particles.push(voxel);
            continue;
        };
        occupied.insert(cell);
        proposed.push(Voxel { cell, ..voxel });
    }

    let no_room_cells = particles.len();
    // Keep only components that are attached to the terrain. A rotated
    // piece can give disconnected single cells after rounding.
    let mut stack = Vec::new();
    let mut supported = HashSet::new();
    for (index, voxel) in proposed.iter().enumerate() {
        if index % 64 == 0 && now_ms() >= deadline {
            return None;
        }
        let cell = voxel.cell;
        if cell.0[1] == 0 || neighbors(cell).any(|(neighbor, _)| terrain.contains(neighbor)) {
            supported.insert(cell);
            stack.push(cell);
        }
    }
    let mut visited = 0;
    while let Some(cell) = stack.pop() {
        if visited % 64 == 0 && now_ms() >= deadline {
            return None;
        }
        visited += 1;
        for (neighbor, _) in neighbors(cell) {
            if occupied.contains(&neighbor) && supported.insert(neighbor) {
                stack.push(neighbor);
            }
        }
    }
    let mut placed = Vec::with_capacity(supported.len());
    for (index, voxel) in proposed.into_iter().enumerate() {
        if index % 128 == 0 && now_ms() >= deadline {
            return None;
        }
        if supported.contains(&voxel.cell) {
            placed.push(voxel);
        } else {
            particles.push(voxel);
        }
    }
    Some(Placement {
        terrain: placed,
        particles,
        no_room_cells,
    })
}

fn nearest_free(
    position: Vector,
    terrain: &Terrain,
    occupied: &HashSet<Cell>,
    blockers: &[Blocker<'_>],
) -> Option<Cell> {
    if !position.is_finite() {
        return None;
    }
    let preferred = Cell(
        (position / CELL_SIZE)
            .floor()
            .to_array()
            .map(|value| value as i32),
    );
    if preferred
        .0
        .into_iter()
        .zip(SIZE_CELLS)
        .any(|(value, size)| !(-PLACEMENT_RADIUS..size + PLACEMENT_RADIUS).contains(&value))
    {
        return None;
    }
    let available = |cell: Cell| {
        if cell
            .0
            .into_iter()
            .zip(SIZE_CELLS)
            .any(|(value, size)| !(0..size).contains(&value))
            || terrain.contains(cell)
            || occupied.contains(&cell)
        {
            return false;
        }
        !blockers.iter().any(|blocker| blocker.overlaps(cell))
    };
    if available(preferred) {
        return Some(preferred);
    }
    cells(
        Cell(preferred.0.map(|value| value - PLACEMENT_RADIUS)),
        Cell([PLACEMENT_RADIUS * 2 + 1; 3]),
    )
    .filter(|cell| {
        (0..3)
            .map(|axis| (cell.0[axis] - preferred.0[axis]).abs())
            .sum::<i32>()
            <= PLACEMENT_RADIUS
    })
    .filter(|&cell| available(cell))
    .min_by(|&a, &b| {
        let distance = |cell| {
            let center = local_meters(cell, Cell([0; 3])) + Vector::splat(0.5 * CELL_SIZE);
            (center - position).length_squared()
        };
        distance(a)
            .total_cmp(&distance(b))
            .then_with(|| a.order_zyx().cmp(&b.order_zyx()))
    })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BodyRetirementStatus {
    pub body_id: u32,
    pub cells: usize,
    pub center_meters: [f32; 3],
    pub outside_terrain: bool,
    pub sleeping: bool,
    pub sleeping_steps: u64,
    pub eligible_seconds: f32,
    pub speed_mps: f32,
    pub rotation_speed_radps: f32,
    pub return_attempts: u32,
    pub supporting_body: bool,
    pub status: &'static str,
    pub placement_terrain_cells: usize,
    pub placement_no_room_cells: usize,
    pub placement_unsupported_cells: usize,
}

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Transfer {
    pub body_id: u32,
    pub before_cells: usize,
    pub terrain_cells: usize,
    pub particle_cells: usize,
    pub before_mass_kg: f64,
    pub terrain_mass_kg: f64,
    pub particle_mass_kg: f64,
}

#[derive(Clone, Copy, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Stats {
    pub bodies: usize,
    pub terrain_bodies: usize,
    pub before_cells: usize,
    pub terrain_cells: usize,
    pub particle_cells: usize,
    pub lost_cells: usize,
    pub gained_cells: usize,
    pub before_mass_kg: f64,
    pub terrain_mass_kg: f64,
    pub particle_mass_kg: f64,
    pub lost_mass_kg: f64,
    pub gained_mass_kg: f64,
    pub max_cell_deviation: usize,
    pub mean_cell_deviation: f64,
    pub max_mass_deviation_kg: f64,
    pub mean_mass_deviation_kg: f64,
}

impl Stats {
    pub(crate) fn record(
        &mut self,
        body_id: u32,
        before: Stock,
        terrain: Stock,
        particles: Stock,
    ) -> Transfer {
        self.bodies += 1;
        self.terrain_bodies += usize::from(terrain.cells > 0);
        self.before_cells += before.cells;
        self.terrain_cells += terrain.cells;
        self.particle_cells += particles.cells;
        self.before_mass_kg += before.mass_kg;
        self.terrain_mass_kg += terrain.mass_kg;
        self.particle_mass_kg += particles.mass_kg;
        let cell_delta = before.cells as i64 - (terrain.cells + particles.cells) as i64;
        let mass_delta = before.mass_kg - terrain.mass_kg - particles.mass_kg;
        self.lost_cells += cell_delta.max(0) as usize;
        self.gained_cells += (-cell_delta).max(0) as usize;
        self.lost_mass_kg += mass_delta.max(0.0);
        self.gained_mass_kg += (-mass_delta).max(0.0);
        self.max_cell_deviation = self
            .max_cell_deviation
            .max(before.cells.abs_diff(terrain.cells));
        self.max_mass_deviation_kg = self
            .max_mass_deviation_kg
            .max((before.mass_kg - terrain.mass_kg).abs());
        self.mean_cell_deviation =
            self.before_cells.abs_diff(self.terrain_cells) as f64 / self.bodies as f64;
        self.mean_mass_deviation_kg =
            (self.before_mass_kg - self.terrain_mass_kg).abs() / self.bodies as f64;
        Transfer {
            body_id,
            before_cells: before.cells,
            terrain_cells: terrain.cells,
            particle_cells: particles.cells,
            before_mass_kg: before.mass_kg,
            terrain_mass_kg: terrain.mass_kg,
            particle_mass_kg: particles.mass_kg,
        }
    }
}
