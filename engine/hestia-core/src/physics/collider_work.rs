use std::ops::Range;

use super::*;

// Fifty fixed spatial slices fit even the 20-unit reserved lane at minimum budget.
const COLLIDER_SLICES: usize = 50;
pub(super) const COLLIDER_CHUNK_UNITS: usize = 13;
pub(super) const COLLIDER_EMPTY_SEAM_UNITS: usize = 2;
const BLOCK_SLOTS: usize = (WIDTH * WIDTH * WIDTH) as usize;
const FACE_SLOTS: usize = (WIDTH * WIDTH) as usize;

#[derive(Default)]
pub(super) struct ColliderShapeWork {
    next_slice: usize,
    next_addition: usize,
    shape: Option<Voxels>,
}

impl ColliderShapeWork {
    pub(super) fn started(&self) -> bool {
        self.next_slice != 0
    }

    pub(super) fn advance(
        &mut self,
        key: Cell,
        mut terrain_cells: impl FnMut(Range<usize>) -> Vec<Cell>,
        additions: &[Cell],
        work: &mut WorkBudget,
    ) -> Option<Option<SharedShape>> {
        if self.next_slice == 0 && work.limit() >= STAGED_COLLIDER_BLOCK_UNITS {
            return work.try_charge(STAGED_COLLIDER_BLOCK_UNITS).then(|| {
                terrain_shape_from_cells(
                    key,
                    terrain_cells(0..BLOCK_SLOTS).into_iter().chain(additions.iter().copied()),
                )
            });
        }
        let origin = key.origin();
        while self.next_slice < COLLIDER_SLICES {
            if !work.try_charge(COLLIDER_CHUNK_UNITS) {
                return None;
            }
            let range = partition(self.next_slice, BLOCK_SLOTS);
            for cell in terrain_cells(range) {
                self.insert(cell, origin);
            }
            self.next_slice += 1;
        }
        while self.next_addition < additions.len() {
            if !work.try_charge(COLLIDER_CHUNK_UNITS) {
                return None;
            }
            let end = (self.next_addition + BLOCK_SLOTS.div_ceil(COLLIDER_SLICES))
                .min(additions.len());
            for &cell in &additions[self.next_addition..end] {
                self.insert(cell, origin);
            }
            self.next_addition = end;
        }
        Some(self.shape.take().map(SharedShape::new))
    }

    fn insert(&mut self, cell: Cell, origin: Cell) {
        self.shape
            .get_or_insert_with(|| Voxels::new(Vector::splat(CELL_SIZE), &[]))
            .set_voxel(grid_offset(cell, origin), true);
    }

    pub(super) fn hash_state(&self) -> impl Serialize + '_ {
        (self.next_slice, self.next_addition)
    }
}

#[derive(Default)]
pub(super) struct ColliderSeamWork {
    next_slice: usize,
    target: Option<SharedShape>,
    neighbors: Vec<(IVector, SharedShape)>,
}

impl ColliderSeamWork {
    pub(super) fn started(&self) -> bool {
        self.next_slice != 0
    }

    pub(super) fn advance(
        &mut self,
        world: &World,
        key: Cell,
        shapes: &BTreeMap<Cell, Option<SharedShape>>,
        work: &mut WorkBudget,
    ) -> Option<Option<SharedShape>> {
        if !self.started() && shapes[&key].is_none() {
            return work.try_charge(COLLIDER_EMPTY_SEAM_UNITS).then_some(None);
        }
        if self.next_slice == 0 && work.limit() >= STAGED_COLLIDER_BLOCK_UNITS {
            return work.try_charge(STAGED_COLLIDER_BLOCK_UNITS)
                .then(|| world.prepare_terrain_seams(key, shapes));
        }
        while self.next_slice < COLLIDER_SLICES {
            if !work.try_charge(COLLIDER_CHUNK_UNITS) {
                return None;
            }
            if self.next_slice == 0 {
                let Some(target) = shapes[&key].clone() else { return Some(None) };
                self.neighbors = neighbors(key).filter_map(|(neighbor, _)| {
                    collider_shape(world, shapes, neighbor).map(|shape| {
                        (grid_offset(neighbor.origin(), key.origin()), shape)
                    })
                }).collect();
                if self.neighbors.is_empty() {
                    return Some(Some(target));
                }
                self.target = Some(target);
            }
            let target = self.target.as_mut().unwrap().make_mut().as_voxels_mut().unwrap();
            let range = partition(self.next_slice, self.neighbors.len() * FACE_SLOTS);
            let mut start = range.start;
            while start < range.end {
                let end = range.end.min((start / FACE_SLOTS + 1) * FACE_SLOTS);
                let (shift, neighbor) = &mut self.neighbors[start / FACE_SLOTS];
                let neighbor = neighbor.make_mut().as_voxels_mut().unwrap();
                let offset = start / FACE_SLOTS * FACE_SLOTS;
                join_voxel_face_range(target, neighbor, *shift, (start - offset)..(end - offset));
                start = end;
            }
            self.next_slice += 1;
        }
        Some(self.target.take())
    }

    pub(super) fn hash_state(&self) -> impl Serialize + '_ {
        self.next_slice
    }
}

fn partition(index: usize, total: usize) -> Range<usize> {
    (index * total / COLLIDER_SLICES)..((index + 1) * total / COLLIDER_SLICES)
}

pub(super) fn collider_shape(
    world: &World,
    shapes: &BTreeMap<Cell, Option<SharedShape>>,
    key: Cell,
) -> Option<SharedShape> {
    match shapes.get(&key) {
        Some(shape) => shape.clone(),
        None => world.terrain_colliders.get(&key).map(|handle| {
            world.physics.colliders[*handle].shared_shape().clone()
        }),
    }
}

pub(super) fn join_voxel_face_range(
    first: &mut Voxels,
    second: &mut Voxels,
    shift: IVector,
    slots: Range<usize>,
) {
    let axis = (0..3).find(|&axis| shift[axis] != 0).unwrap();
    let mut local = IVector::ZERO;
    local[axis] = if shift[axis] > 0 { WIDTH - 1 } else { 0 };
    for slot in slots {
        local[(axis + 1) % 3] = slot as i32 / WIDTH;
        local[(axis + 2) % 3] = slot as i32 % WIDTH;
        first.propagate_voxel_change(second, local, shift);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rapier3d::parry::shape::AxisMask;

    fn build_shape(key: Cell, slots: &[Option<Cell>], limit: usize) -> (Option<SharedShape>, usize) {
        let mut shape = ColliderShapeWork::default();
        let mut total = 0;
        for _ in 0..4 {
            let mut work = WorkBudget::new(limit);
            let result = shape.advance(key, |range| {
                slots[range].iter().flatten().copied().collect()
            }, &[], &mut work);
            assert!(work.used() <= limit);
            total += work.used();
            if let Some(result) = result {
                return (result, total);
            }
        }
        panic!("one collider block did not finish in four slices");
    }

    fn voxel_state(shape: &SharedShape, local: IVector) -> Option<(bool, AxisMask)> {
        shape.as_voxels().unwrap().voxel_state(local)
            .map(|state| (state.is_empty(), state.free_faces()))
    }

    #[test]
    fn collider_block_work_preserves_fast_shapes_and_fixed_charge_at_250_units() {
        let key = Cell([0, 0, 0]);
        let slots: Vec<_> = crate::structure::cells(key.origin(), Cell([WIDTH; 3])).collect();
        for case in 0..3 {
            let selected: Vec<_> = slots.iter().copied().map(|cell| {
                (case == 0 || (case == 1 && cell.0 != [7, 7, 7])).then_some(cell)
            }).collect();
            let (fast, fast_cost) = build_shape(key, &selected, STAGED_COLLIDER_BLOCK_UNITS);
            let (slow, slow_cost) = build_shape(key, &selected, 250);
            assert_eq!(fast_cost, STAGED_COLLIDER_BLOCK_UNITS);
            assert_eq!(slow_cost, COLLIDER_CHUNK_UNITS * COLLIDER_SLICES);
            if case == 2 {
                assert!(fast.is_none() && slow.is_none());
            } else {
                let fast = fast.unwrap();
                let slow = slow.unwrap();
                for &cell in &slots {
                    let local = grid_offset(cell, key.origin());
                    assert_eq!(voxel_state(&fast, local), voxel_state(&slow, local), "{cell:?}");
                }
            }
        }
    }

    #[test]
    fn collider_seam_work_charges_a_real_interface_and_preserves_its_faces_at_250_units() {
        let world = World::landscape_loader(1, Terrain::default(), false, now_ms())
            .complete().unwrap();
        let key = Cell([0, 0, 0]);
        let neighbor = key.offset(0, 1);
        let raw = terrain_shape_from_cells(
            key, crate::structure::cells(key.origin(), Cell([WIDTH; 3])),
        ).unwrap();
        let adjacent = terrain_shape_from_cells(
            neighbor, crate::structure::cells(neighbor.origin(), Cell([1, 8, 8])),
        ).unwrap();
        let shapes = BTreeMap::from([(key, Some(raw.clone())), (neighbor, Some(adjacent))]);
        let mut fast_work = WorkBudget::new(STAGED_COLLIDER_BLOCK_UNITS);
        let fast = ColliderSeamWork::default()
            .advance(&world, key, &shapes, &mut fast_work).unwrap().unwrap();
        assert_eq!(fast_work.used(), STAGED_COLLIDER_BLOCK_UNITS);
        let mut slow_work = ColliderSeamWork::default();
        let mut total = 0;
        let slow = (0..4).find_map(|_| {
            let mut work = WorkBudget::new(250);
            let result = slow_work.advance(&world, key, &shapes, &mut work);
            assert!(work.used() <= 250);
            total += work.used();
            result
        }).unwrap().unwrap();
        assert_eq!(total, COLLIDER_SLICES * COLLIDER_CHUNK_UNITS);
        for y in 0..WIDTH {
            for z in 0..WIDTH {
                let local = IVector::new(WIDTH - 1, y, z);
                let (_, faces) = voxel_state(&slow, local).unwrap();
                assert_eq!(faces.contains(AxisMask::X_POS), y >= 8 || z >= 8);
                assert_eq!(voxel_state(&fast, local), voxel_state(&slow, local));
            }
        }
        for shape in [Some(raw), None] {
            let mut work = WorkBudget::new(250);
            let mut seam = ColliderSeamWork::default();
            let shapes = BTreeMap::from([(key, shape.clone())]);
            assert_eq!(seam.advance(&world, key, &shapes, &mut work).unwrap().is_some(), shape.is_some());
            let expected = if shape.is_some() { COLLIDER_CHUNK_UNITS } else { COLLIDER_EMPTY_SEAM_UNITS };
            assert_eq!(work.used(), expected);
        }
    }
}
