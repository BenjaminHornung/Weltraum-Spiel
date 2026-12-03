use std::collections::{BTreeSet, HashMap, HashSet};

use rapier3d::math::{Pose, Vector};
use rapier3d::parry::bounding_volume::Aabb;
use rapier3d::parry::query::details::intersection_test_cuboid_cuboid;
use rapier3d::parry::shape::{Cuboid, Voxels};
use serde::Serialize;

use crate::material::Stock;
use crate::physics::local_meters;
use crate::rubble::ground::Ground;
use crate::sprengplatz::SIZE_CELLS;
use crate::structure::{CELL_METERS, Cell, Face, Terrain, Voxel, neighbors};
use crate::work::WorkBudget;

#[cfg(test)]
mod rubble_tests;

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
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub rubble: Vec<RubbleReturn>,
}

#[derive(Clone, Copy, Serialize)]
pub(crate) enum RubbleReturn {
    // The free cell retains its transformed center before its first flight step.
    Fall { material_id: u8, position_m: [f32; 3] },
    // The occupied target is the origin of the normal resumable deposit search.
    Deposit(Voxel),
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
    #[serde(skip_serializing_if = "Vec::is_empty")]
    rubble: Vec<RubbleReturn>,
    placed: Vec<Voxel>,
    #[serde(serialize_with = "crate::checksum::sorted_set")]
    supported: HashSet<Cell>,
    stack: Vec<Cell>,
    processed: usize,
    support_seed: usize,
    checked: usize,
    no_room: usize,
    shaft_exit: ShaftExit,
    checked_shaft: bool,
}

#[derive(Default, serde::Serialize)]
struct ShaftExit {
    charged_voxel: bool,
    side: usize,
    next_y: Option<i32>,
}

impl ShaftExit {
    fn advance(
        &mut self,
        Cell([x, y, z]): Cell,
        ground: &Ground,
        fixed: impl Fn(Cell) -> bool,
        budget: &mut WorkBudget,
        checked: &mut bool,
    ) -> Option<bool> {
        const SIDES: [(i32, i32); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];
        while let Some(&(dx, dz)) = SIDES.get(self.side) {
            let (ax, az) = (x + dx, z + dz);
            let anchor = Cell([ax, y, az]);
            if self.next_y.is_none() {
                if !ground.has_landing_anchor(anchor) {
                    self.side += 1;
                    continue;
                }
                if !budget.try_charge(1) {
                    return None;
                }
                let wall = |(sx, sz)| (sx, sz) == (-dx, -dz) || fixed(Cell([ax + sx, y, az + sz]));
                if fixed(anchor) || (y > 0 && !fixed(anchor.offset(1, -1))) || !SIDES.into_iter().all(wall) {
                    self.side += 1;
                    continue;
                }
                *checked = true;
                self.next_y = Some(y + 1);
            }
            while let Some(level) = self.next_y {
                if level >= SIZE_CELLS[1] {
                    break;
                }
                if !budget.try_charge(1) {
                    return None;
                }
                if fixed(Cell([ax, level, az])) {
                    return Some(true);
                }
                if SIDES.into_iter().any(|(sx, sz)| !fixed(Cell([ax + sx, level, az + sz]))) {
                    break;
                }
                self.next_y = Some(level + 1);
            }
            self.next_y = None;
            self.side += 1;
        }
        Some(false)
    }
}

impl Rasterization {
    pub(crate) fn checked_shaft(&self) -> bool {
        self.checked_shaft
    }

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
        self.advance_inner(source, source_faces, origin, pose, terrain, staged, None, blockers, budget)
    }

    pub(crate) fn advance_with_rubble(
        &mut self,
        source: &[Voxel],
        source_faces: &BTreeSet<Face>,
        origin: Cell,
        pose: Pose,
        terrain: &Terrain,
        staged: &HashSet<Cell>,
        loose: &Ground,
        blockers: &[Blocker<'_>],
        budget: &mut WorkBudget,
    ) -> Option<Placement> {
        self.advance_inner(source, source_faces, origin, pose, terrain, staged, Some(loose), blockers, budget)
    }

    fn advance_inner(
        &mut self,
        source: &[Voxel],
        source_faces: &BTreeSet<Face>,
        origin: Cell,
        pose: Pose,
        terrain: &Terrain,
        staged: &HashSet<Cell>,
        loose: Option<&Ground>,
        blockers: &[Blocker<'_>],
        budget: &mut WorkBudget,
    ) -> Option<Placement> {
        // Only this predicate contributes to the existing standing test.
        let fixed = |cell| terrain.contains(cell) || staged.contains(&cell);
        let world_center = |cell| pose * (local_meters(cell, origin) + Vector::splat(0.5 * CELL_SIZE));
        while let Some(&voxel) = source.get(self.processed) {
            let passage_check = usize::from(
                self.processed.is_multiple_of(4) && loose.is_some_and(Ground::has_landing_columns),
            );
            if !self.shaft_exit.charged_voxel && !budget.try_charge(2 + blockers.len().min(6).div_ceil(3) + passage_check) {
                return None;
            }
            self.shaft_exit.charged_voxel = true;
            let center = world_center(voxel.cell);
            let keep_shaft_exit = match (loose, preferred_cell(center)) {
                (Some(ground), Some(cell)) if ground.has_landing_columns() && inside_terrain(cell) && !fixed(cell)
                    && !self.source_at.contains_key(&cell) && ground.material(cell).is_none() => {
                    let proposed = &self.source_at;
                    self.shaft_exit.advance(cell, ground, |cell| fixed(cell) || proposed.contains_key(&cell),
                        budget, &mut self.checked_shaft)?
                }
                _ => false,
            };
            self.shaft_exit = ShaftExit::default();
            self.processed += 1;
            let cell = if let Some(loose) = loose {
                let Some(cell) = preferred_cell(center) else {
                    self.rejected.push(voxel);
                    self.no_room += 1;
                    continue;
                };
                if fixed(cell) || loose.material(cell).is_some() || keep_shaft_exit || loose.protects_landing_passage(cell, terrain)
                    || self.source_at.contains_key(&cell)
                    || blockers.iter().any(|blocker| blocker.overlaps(cell))
                {
                    self.rubble.push(RubbleReturn::Deposit(Voxel { cell, ..voxel }));
                    self.no_room += 1;
                    continue;
                }
                if !inside_terrain(cell) {
                    self.rubble.push(RubbleReturn::Fall { material_id: voxel.material_id, position_m: center.to_array() });
                    continue;
                }
                cell
            } else {
                let Some(cell) = nearest_free(center, fixed, &self.source_at, blockers) else {
                    self.rejected.push(voxel);
                    self.no_room += 1;
                    continue;
                };
                cell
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
        // Once all proposals are supported, the unused frontier is immaterial.
        while self.supported.len() < self.proposed.len() {
            let Some(&cell) = self.stack.last() else { break };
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
        self.stack.clear();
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
            } else if loose.is_some() {
                self.rubble.push(RubbleReturn::Fall {
                    material_id: voxel.material_id,
                    position_m: world_center(self.source_at[&voxel.cell]).to_array(),
                });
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
            rubble: std::mem::take(&mut self.rubble),
        })
    }
}

fn preferred_cell(position: Vector) -> Option<Cell> {
    position.is_finite().then(|| Cell(
        (position / CELL_SIZE).floor().to_array().map(|value| value as i32),
    ))
}

fn inside_terrain(cell: Cell) -> bool {
    cell.0.into_iter().zip(SIZE_CELLS).all(|(value, size)| (0..size).contains(&value))
}

fn nearest_free(
    position: Vector,
    fixed: impl Fn(Cell) -> bool,
    occupied: &HashMap<Cell, Cell>,
    blockers: &[Blocker<'_>],
) -> Option<Cell> {
    let preferred = preferred_cell(position)?;
    if preferred
        .0
        .into_iter()
        .zip(SIZE_CELLS)
        .any(|(value, size)| !(-PLACEMENT_RADIUS..size + PLACEMENT_RADIUS).contains(&value))
    {
        return None;
    }
    let has_room = |cell: Cell| {
        inside_terrain(cell) && !fixed(cell)
            && !occupied.contains_key(&cell)
    };
    let clear_of_bodies = |cell| !blockers.iter().any(|blocker| blocker.overlaps(cell));
    if has_room(preferred) && clear_of_bodies(preferred) {
        return Some(preferred);
    }
    let [x, y, z] = preferred.0;
    let mut best: Option<(Cell, f32)> = None;
    for dz in -PLACEMENT_RADIUS..=PLACEMENT_RADIUS {
        let radius_y = PLACEMENT_RADIUS - dz.abs();
        for dy in -radius_y..=radius_y {
            let radius_x = radius_y - dy.abs();
            for dx in -radius_x..=radius_x {
                let cell = Cell([x + dx, y + dy, z + dz]);
                if cell == preferred || !has_room(cell) {
                    continue;
                }
                let center = local_meters(cell, Cell([0; 3])) + Vector::splat(0.5 * CELL_SIZE);
                let distance = (center - position).length_squared();
                // Only a candidate that can win needs the exact voxel overlap test.
                if best.is_none_or(|(old, old_distance)| {
                    distance.total_cmp(&old_distance)
                        .then_with(|| cell.order_zyx().cmp(&old.order_zyx()))
                        .is_lt()
                }) && clear_of_bodies(cell) {
                    best = Some((cell, distance));
                }
            }
        }
    }
    best.map(|(cell, _)| cell)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::structure::cells;
    use rapier3d::math::{IVector, Rotation};

    #[test]
    fn a_single_anchor_proves_the_connected_raster_without_revisiting_all_seeds() {
        let anchor = Cell([4, 0, 4]);
        let mut terrain = Terrain::default();
        terrain.insert(Voxel { cell: anchor, material_id: 1 });
        let supported: Vec<_> = (4..68)
            .map(|x| Voxel { cell: Cell([x, 1, 4]), material_id: 1 })
            .collect();
        let floating = Voxel { cell: Cell([120, 2, 4]), material_id: 1 };
        let rasterize_sliced = |members: &[Voxel]| {
            let mut raster = Rasterization::default();
            let mut spent = 0;
            for _ in 0..members.len() * 7 {
                let mut work = WorkBudget::new(7);
                let result = raster.advance(
                    members, &BTreeSet::new(), Cell([0; 3]), Pose::IDENTITY, &terrain,
                    &HashSet::new(), &[], &mut work,
                );
                spent += work.used();
                if let Some(result) = result {
                    return (result, spent);
                }
            }
            panic!("raster failed to finish in bounded slices");
        };
        let (placement, spent) = rasterize_sliced(&supported);
        assert_eq!(placement.terrain, supported);
        assert!(placement.particles.is_empty());
        assert_eq!(placement.released_faces, [Face { lower: anchor, axis: 1 }]);
        assert!(spent < supported.len() * 7, "the exhaustive seed/flood passes cost seven units per cell");

        let mut mixed = supported.clone();
        mixed.push(floating);
        let (placement, _) = rasterize_sliced(&mixed);
        assert_eq!(placement.terrain, supported);
        assert_eq!(placement.particles, [floating]);
    }

    fn exhaustive_nearest(
        position: Vector,
        fixed: impl Fn(Cell) -> bool,
        occupied: &HashMap<Cell, Cell>,
        blockers: &[Blocker<'_>],
    ) -> Option<Cell> {
        let preferred = Cell((position / CELL_SIZE).floor().to_array().map(|value| value as i32));
        let available = |cell: Cell| {
            cell.0.into_iter().zip(SIZE_CELLS).all(|(value, size)| (0..size).contains(&value))
                && !fixed(cell)
                && !occupied.contains_key(&cell)
                && !blockers.iter().any(|blocker| blocker.overlaps(cell))
        };
        if available(preferred) {
            return Some(preferred);
        }
        let distance = |cell| {
            let center = local_meters(cell, Cell([0; 3])) + Vector::splat(0.5 * CELL_SIZE);
            (center - position).length_squared()
        };
        cells(
            Cell(preferred.0.map(|axis| axis - PLACEMENT_RADIUS)),
            Cell([PLACEMENT_RADIUS * 2 + 1; 3]),
        )
        .filter(|cell| {
            cell.0.into_iter().zip(preferred.0).map(|(a, b)| (a - b).abs()).sum::<i32>()
                <= PLACEMENT_RADIUS
        })
        .filter(|&cell| available(cell))
        .min_by(|&a, &b| distance(a).total_cmp(&distance(b)).then_with(|| a.order_zyx().cmp(&b.order_zyx())))
    }

    #[test]
    fn nearest_candidate_matches_exhaustive_search_with_ties_and_rotated_blockers() {
        let position = |cell, offset: Vector| local_meters(cell, Cell([0; 3])) + offset * CELL_SIZE;
        let preferred = Cell([8, 1, 8]);
        let center = position(preferred, Vector::splat(0.5));
        let occupied = HashMap::from([(Cell([9, 1, 8]), preferred), (Cell([8, 1, 9]), preferred)]);
        assert_eq!(
            nearest_free(center, |cell| cell == preferred, &occupied, &[]),
            Some(Cell([8, 1, 7])),
            "equal distances use z/y/x ordering",
        );
        assert_eq!(nearest_free(center, |_| true, &occupied, &[]), None);

        let shape = Voxels::new(
            Vector::splat(CELL_SIZE),
            &[IVector::ZERO, IVector::X, IVector::Z, IVector::Y + IVector::Z],
        );
        for radians in [0.0, 0.41, -0.89] {
            let pose = Pose::from_parts(
                position(preferred, Vector::new(0.08, 0.1, 0.13)),
                Rotation::from_rotation_y(radians) * Rotation::from_rotation_x(0.22),
            );
            let blockers = [Blocker {
                world_bounds: Aabb::new(Vector::ZERO, Vector::splat(2.0 * CELL_SIZE)).transform_by(&pose),
                world_to_local: pose.inverse(),
                voxels: &shape,
                tolerance: 0.001,
            }];
            assert!(blockers[0].overlaps(preferred));
            let fixed = |cell: Cell| cell.0[1] == 0 || cell == Cell([7, 1, 8]);
            for cell in cells(Cell([6, 0, 6]), Cell([6, 4, 6])).chain([
                Cell([-1, 1, 0]),
                Cell([SIZE_CELLS[0] - 1, 1, SIZE_CELLS[2]]),
            ]) {
                for offset in [Vector::splat(0.5), Vector::new(0.1, 0.7, 0.3)] {
                    let center = position(cell, offset);
                    assert_eq!(
                        nearest_free(center, fixed, &occupied, &blockers),
                        exhaustive_nearest(center, fixed, &occupied, &blockers),
                        "cell={cell:?} offset={offset:?} rotation={radians}",
                    );
                }
            }
        }
    }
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
