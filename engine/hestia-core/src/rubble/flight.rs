use crate::checksum::Checksum;
use crate::structure::{CELL_METERS, Cell};

const SCALE: i64 = 1 << 20;
const MIN_POS: i64 = i32::MIN as i64 * SCALE;
const MAX_POS: i64 = (i32::MAX as i64 + 1) * SCALE - 1;
const CELLS_PER_UNIT: usize = 8;

pub(super) fn fixed_position(position_m: [f32; 3]) -> [i64; 3] {
    fixed_units(position_m, 1.)
}

pub(super) fn metres(position: [i64; 3]) -> [f32; 3] {
    position.map(|axis| (axis as f64 * CELL_METERS / SCALE as f64) as f32)
}

pub(super) fn fixed_units(value: [f32; 3], multiplier: f64) -> [i64; 3] {
    value.map(|axis| {
        ((f64::from(axis) * multiplier * SCALE as f64 / CELL_METERS).round() as i64)
            .clamp(MIN_POS, MAX_POS)
    })
}

pub(super) fn center(cell: Cell) -> [i64; 3] {
    cell.0.map(|axis| i64::from(axis) * SCALE + SCALE / 2)
}

fn containing_cell(position: [i64; 3]) -> Cell {
    Cell(position.map(|axis| axis.div_euclid(SCALE) as i32))
}

pub(super) struct Motion {
    pub(super) position: [i64; 3],
    pub(super) velocity: [i64; 3],
    sweep: Option<Sweep>,
    previous_free: Option<Cell>,
}

pub(super) enum Advance {
    Flying,
    Pending,
    Hit(Cell),
    BelowFloor,
}

impl Motion {
    pub(super) fn new(position: [i64; 3], velocity: [i64; 3]) -> Self {
        Self { position, velocity, sweep: None, previous_free: None }
    }

    pub(super) fn visible_position(&self) -> [i64; 3] {
        self.sweep.as_ref().map_or(self.position, |sweep| center(sweep.cell))
    }

    pub(super) fn current_cell(&self) -> Cell {
        self.sweep.as_ref().map_or_else(|| containing_cell(self.position), |sweep| sweep.cell)
    }

    pub(super) fn advance(
        &mut self,
        floor_y: i32,
        acceleration: [i64; 3],
        floor_column: Option<&dyn Fn(Cell) -> bool>,
        occupied: impl Fn(Cell) -> bool,
    ) -> Advance {
        let current = self.current_cell();
        if occupied(current) {
            return Advance::Hit(self.previous_free.unwrap_or(current));
        }
        if current.0[1] < floor_y {
            if let Some(floor_column) = floor_column {
                let surface = Cell([current.0[0], floor_y, current.0[2]]);
                return if floor_column(surface) { Advance::Hit(surface) } else { Advance::BelowFloor };
            }
            return Advance::BelowFloor;
        }
        if self.sweep.is_none() {
            let target = std::array::from_fn(|axis| {
                self.velocity[axis] = self.velocity[axis].saturating_add(acceleration[axis]);
                self.position[axis].saturating_add(self.velocity[axis]).clamp(MIN_POS, MAX_POS)
            });
            let target_cell = containing_cell(target);
            if target_cell == current {
                self.position = target;
                return Advance::Flying;
            }
            self.sweep = Some(Sweep::new(self.position, current, target, target_cell));
        }

        let sweep = self.sweep.as_mut().unwrap();
        for _ in 0..CELLS_PER_UNIT {
            let previous = sweep.cell;
            let cell = sweep.next_cell();
            if cell.0[1] < floor_y {
                if let Some(floor_column) = floor_column {
                    let surface = Cell([cell.0[0], floor_y, cell.0[2]]);
                    if floor_column(surface) {
                        return Advance::Hit(surface);
                    }
                } else {
                    return Advance::Hit(previous);
                }
            }
            if occupied(cell) {
                return Advance::Hit(previous);
            }
            self.previous_free = Some(previous);
            if cell == sweep.target_cell {
                self.position = sweep.target;
                self.sweep = None;
                return Advance::Flying;
            }
        }
        Advance::Pending
    }

    pub(super) fn hash_into(&self, hash: &mut Checksum) {
        for axis in self.position.into_iter().chain(self.velocity) {
            hash.bytes(&axis.to_le_bytes());
        }
        hash.bytes(&[u8::from(self.previous_free.is_some())]);
        if let Some(cell) = self.previous_free {
            for axis in cell.0 {
                hash.bytes(&axis.to_le_bytes());
            }
        }
        hash.bytes(&[u8::from(self.sweep.is_some())]);
        if let Some(sweep) = &self.sweep {
            for axis in sweep.target.into_iter().chain(sweep.next) {
                hash.bytes(&axis.to_le_bytes());
            }
            for axis in sweep.cell.0 {
                hash.bytes(&axis.to_le_bytes());
            }
        }
    }
}

struct Sweep {
    target: [i64; 3],
    target_cell: Cell,
    direction: [i32; 3],
    distance: [i64; 3],
    next: [i64; 3],
    cell: Cell,
}

impl Sweep {
    fn new(position: [i64; 3], cell: Cell, target: [i64; 3], target_cell: Cell) -> Self {
        let delta: [i64; 3] = std::array::from_fn(|axis| target[axis] - position[axis]);
        let direction = delta.map(|axis| axis.signum() as i32);
        let next = std::array::from_fn(|axis| {
            let boundary = i64::from(cell.0[axis]) * SCALE + if direction[axis] > 0 { SCALE } else { 0 };
            (boundary - position[axis]).abs()
        });
        Self { target, target_cell, direction, distance: delta.map(i64::abs), next, cell }
    }

    fn next_cell(&mut self) -> Cell {
        // Compare exact boundary times and cross coincident boundaries together.
        let previous = self.cell;
        let crosses = |axis| previous.0[axis] != self.target_cell.0[axis];
        let before = |a: usize, b: usize| {
            (i128::from(self.next[a]) * i128::from(self.distance[b]))
                .cmp(&(i128::from(self.next[b]) * i128::from(self.distance[a])))
        };
        let first = (0..3).filter(|&axis| crosses(axis)).min_by(|&a, &b| before(a, b)).unwrap();
        let crossed = [0, 1, 2].map(|axis| crosses(axis) && before(axis, first).is_eq());
        for (axis, crossed) in crossed.into_iter().enumerate() {
            if crossed {
                self.cell.0[axis] += self.direction[axis];
                self.next[axis] += SCALE;
            }
        }
        self.cell
    }
}
