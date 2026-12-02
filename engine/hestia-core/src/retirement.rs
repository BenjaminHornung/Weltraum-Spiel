use std::collections::{BTreeSet, HashMap, HashSet};

use rapier3d::math::{Pose, Vector};
use rapier3d::parry::bounding_volume::Aabb;
use rapier3d::parry::query::details::intersection_test_cuboid_cuboid;
use rapier3d::parry::shape::{Cuboid, Voxels};
use serde::Serialize;

use crate::material::Stock;
use crate::physics::local_meters;
use crate::sprengplatz::SIZE_CELLS;
use crate::structure::{CELL_METERS, Cell, Face, Terrain, Voxel, cells, neighbors};
use crate::work::WorkBudget;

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
    pub(crate) fn overlaps(&self, cell: Cell) -> bool {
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

#[derive(serde::Serialize)]
pub(crate) struct Placement {
    pub terrain: Vec<Voxel>,
    pub released_faces: Vec<Face>,
    pub particles: Vec<Voxel>,
    pub no_room_cells: usize,
}

pub(crate) fn rasterize(
    source: &[Voxel],
    released_faces: &BTreeSet<Face>,
    source_origin: Cell,
    pose: Pose,
    terrain: &Terrain,
    blockers: &[Blocker<'_>],
) -> Placement {
    Rasterization::default()
        .advance(
            source,
            released_faces,
            source_origin,
            pose,
            terrain,
            &HashSet::new(),
            blockers,
            &mut WorkBudget::new(usize::MAX),
        )
        .unwrap()
}

#[derive(serde::Serialize, Default)]
pub(crate) struct Rasterization {
    #[serde(serialize_with = "crate::checksum::sorted_map")]
    source_at: HashMap<Cell, Cell>,
    released_faces: Vec<Face>,
    proposed: Vec<Voxel>,
    rejected: Vec<Voxel>,
    placed: Vec<Voxel>,
    #[serde(serialize_with = "crate::checksum::sorted_set")]
    supported: HashSet<Cell>,
    stack: Vec<Cell>,
    processed: usize,
    support_seed: usize,
    checked: usize,
    no_room: usize,
}

impl Rasterization {
    pub(crate) fn advance(
        &mut self,
        source: &[Voxel],
        source_faces: &BTreeSet<Face>,
        origin: Cell,
        pose: Pose,
        terrain: &Terrain,
        staged: &HashSet<Cell>,
        blockers: &[Blocker<'_>],
        budget: &mut WorkBudget,
    ) -> Option<Placement> {
        let fixed = |cell| terrain.contains(cell) || staged.contains(&cell);
        while let Some(&voxel) = source.get(self.processed) {
            if !budget.try_charge(2 + blockers.len().min(6).div_ceil(3)) {
                return None;
            }
            self.processed += 1;
            let center = pose * (local_meters(voxel.cell, origin) + Vector::splat(0.5 * CELL_SIZE));
            let Some(cell) = nearest_free(center, fixed, &self.source_at, blockers) else {
                self.rejected.push(voxel);
                self.no_room += 1;
                continue;
            };
            self.source_at.insert(cell, voxel.cell);
            self.proposed.push(Voxel { cell, ..voxel });
        }
        // Trace the load path into terrain or a lower, already rasterized
        // member of the same batch before publishing any part of the batch.
        while let Some(voxel) = self.proposed.get(self.support_seed) {
            if !budget.try_charge(1) {
                return None;
            }
            self.support_seed += 1;
            let cell = voxel.cell;
            if cell.0[1] == 0 || neighbors(cell).any(|(neighbor, _)| fixed(neighbor)) {
                self.supported.insert(cell);
                self.stack.push(cell);
            }
        }
        while let Some(&cell) = self.stack.last() {
            if !budget.try_charge(1) {
                return None;
            }
            self.stack.pop();
            for (neighbor, _) in neighbors(cell) {
                if self.source_at.contains_key(&neighbor) && self.supported.insert(neighbor) {
                    self.stack.push(neighbor);
                }
            }
        }
        while let Some(&voxel) = self.proposed.get(self.checked) {
            if !budget.try_charge(3) {
                return None;
            }
            self.checked += 1;
            if self.supported.contains(&voxel.cell) {
                self.placed.push(voxel);
                let source = self.source_at[&voxel.cell];
                for (neighbor, face) in neighbors(voxel.cell) {
                    if fixed(neighbor) {
                        // Contact with an older body or the ground transmits no tensile bond.
                        self.released_faces.push(face);
                    } else if face.lower == voxel.cell && self.supported.contains(&neighbor) {
                        let old_face = Face::between(source, self.source_at[&neighbor]);
                        if old_face.is_none_or(|old| source_faces.contains(&old)) {
                            self.released_faces.push(face);
                        }
                    }
                }
            } else {
                self.rejected.push(Voxel {
                    cell: self.source_at[&voxel.cell],
                    ..voxel
                });
            }
        }
        Some(Placement {
            terrain: std::mem::take(&mut self.placed),
            released_faces: std::mem::take(&mut self.released_faces),
            particles: std::mem::take(&mut self.rejected),
            no_room_cells: self.no_room,
        })
    }
}

fn nearest_free(
    position: Vector,
    fixed: impl Fn(Cell) -> bool,
    occupied: &HashMap<Cell, Cell>,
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
            || fixed(cell)
            || occupied.contains_key(&cell)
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
    pub removed_cells: usize,
    pub before_mass_kg: f64,
    pub terrain_mass_kg: f64,
    pub particle_mass_kg: f64,
    pub removed_mass_kg: f64,
}

#[derive(Clone, Copy, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Stats {
    pub bodies: usize,
    pub terrain_bodies: usize,
    pub before_cells: usize,
    pub terrain_cells: usize,
    pub particle_cells: usize,
    pub removed_cells: usize,
    pub lost_cells: usize,
    pub gained_cells: usize,
    pub before_mass_kg: f64,
    pub terrain_mass_kg: f64,
    pub particle_mass_kg: f64,
    pub removed_mass_kg: f64,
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
        removed: Stock,
    ) -> Transfer {
        self.bodies += 1;
        self.terrain_bodies += usize::from(terrain.cells > 0);
        self.before_cells += before.cells;
        self.terrain_cells += terrain.cells;
        self.particle_cells += particles.cells;
        self.removed_cells += removed.cells;
        self.before_mass_kg += before.mass_kg;
        self.terrain_mass_kg += terrain.mass_kg;
        self.particle_mass_kg += particles.mass_kg;
        self.removed_mass_kg += removed.mass_kg;
        let cell_delta =
            before.cells as i64 - (terrain.cells + particles.cells + removed.cells) as i64;
        let mass_delta = before.mass_kg - terrain.mass_kg - particles.mass_kg - removed.mass_kg;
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
            removed_cells: removed.cells,
            before_mass_kg: before.mass_kg,
            terrain_mass_kg: terrain.mass_kg,
            particle_mass_kg: particles.mass_kg,
            removed_mass_kg: removed.mass_kg,
        }
    }
}
