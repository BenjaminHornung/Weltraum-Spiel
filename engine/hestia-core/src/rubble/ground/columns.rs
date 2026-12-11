use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;

use crate::{
    rubble::{COLLIDER_TILE_SIZE, COLLIDER_TILES_PER_GROUND_UNIT},
    structure::Cell,
};

use super::{Ground, GroundChange, DIRECTIONS};

const MAX_SAG_DISTANCE: i32 = 8;
const MAX_FALL_PACKAGE: i32 = 64;

#[derive(Serialize)]
pub(super) enum ColumnWork {
    Sag {
        x: i32,
        z: i32,
        bottom_y: i32,
        top_y: i32,
        distance: i32,
        paid: usize,
    },
    Fall {
        x: i32,
        z: i32,
        bottom_y: i32,
        top_y: i32,
        next_y: i32,
        package: Option<PackageWork>,
    },
}

#[derive(Serialize)]
pub(super) struct PackageWork {
    bottom_y: i32,
    top_y: i32,
    material_id: u8,
    paid: usize,
}

impl ColumnWork {
    fn column(&self) -> (i32, i32, i32, i32) {
        match self {
            Self::Sag { x, z, bottom_y, top_y, .. }
            | Self::Fall { x, z, bottom_y, top_y, .. } => (*x, *z, *bottom_y, *top_y),
        }
    }

    fn intersects(&self, cell: Cell) -> bool {
        let (x, z, bottom_y, top_y) = self.column();
        cell.0[0] == x
            && cell.0[2] == z
            && cell.0[1] >= bottom_y.saturating_sub(1)
            && cell.0[1] <= top_y.saturating_add(1)
    }

    pub(super) fn intersects_box(&self, min: Cell, max: Cell) -> bool {
        let (x, z, bottom_y, top_y) = self.column();
        x >= min.0[0]
            && x <= max.0[0]
            && z >= min.0[2]
            && z <= max.0[2]
            && bottom_y.saturating_sub(1) <= max.0[1]
            && top_y.saturating_add(1) >= min.0[1]
    }
}

pub(super) fn wake_insert(ground: &mut Ground, cell: Cell) {
    wake_stack_at(ground, cell);
}

pub(super) fn wake_removed_below(ground: &mut Ground, cell: Cell) {
    let Cell([x, y, z]) = cell;
    if let Some(below_y) = y.checked_sub(1) {
        wake_stack_at(ground, Cell([x, below_y, z]));
    }
}

pub(super) fn wake_support_change(ground: &mut Ground, cell: Cell) {
    interrupt_work(ground, cell);
    ground.interrupt_slide(cell);
    wake_support_band(ground, cell.0[0], cell.0[2], cell.0[1], cell.0[1]);
}

fn wake_support_band(ground: &mut Ground, x: i32, z: i32, low_y: i32, high_y: i32) {
    let mut affected = BTreeMap::<(i32, i32), (i32, i32)>::new();
    if let (Some(low), Some(high)) = (low_y.checked_add(1), high_y.checked_add(1)) {
        include(&mut affected, x, z, low, high);
    }
    for [dx, dz] in DIRECTIONS {
        for run in 1..=2 {
            let (Some(nx), Some(nz)) = (x.checked_add(dx * run), z.checked_add(dz * run)) else {
                continue;
            };
            let diagonal = i32::from(dx != 0 && dz != 0);
            let Some(affected_high) = high_y.checked_add(run + diagonal) else { continue };
            include(&mut affected, nx, nz, low_y, affected_high);
            if diagonal != 0 {
                if let Some(side_x) = x.checked_add(dx) {
                    include(&mut affected, side_x, z, low_y, high_y);
                }
                if let Some(side_z) = z.checked_add(dz) {
                    include(&mut affected, x, side_z, low_y, high_y);
                }
            }
        }
    }
    for ((x, z), (low_y, high_y)) in affected {
        wake_range(ground, x, z, low_y, high_y);
    }
}

pub(super) fn interrupt_work(ground: &mut Ground, changed: Cell) {
    let Some(work) = ground.column_work.as_ref() else { return };
    if !work.intersects(changed) {
        return;
    }
    let (x, z, _, top_y) = work.column();
    ground.column_work = None;
    wake_stack_at(ground, Cell([x, top_y, z]));
}

pub(super) fn is_top(ground: &Ground, cell: Cell) -> bool {
    ground.cells.contains_key(&cell)
        && cell.0[1]
            .checked_add(1)
            .is_none_or(|above_y| !ground.cells.contains_key(&Cell([cell.0[0], above_y, cell.0[2]])))
}

fn wake_stack_at(ground: &mut Ground, cell: Cell) {
    if !ground.cells.contains_key(&cell) {
        return;
    }
    let Cell([x, mut y, z]) = cell;
    while let Some(above_y) = y.checked_add(1) {
        if !ground.cells.contains_key(&Cell([x, above_y, z])) {
            break;
        }
        y = above_y;
    }
    ground.enqueue(Cell([x, y, z]));
}

fn wake_range(ground: &mut Ground, x: i32, z: i32, low_y: i32, high_y: i32) {
    let mut covered_through = None;
    for y in low_y..=high_y {
        if covered_through.is_some_and(|top| y <= top) {
            continue;
        }
        let cell = Cell([x, y, z]);
        if !ground.cells.contains_key(&cell) {
            continue;
        }
        let top = stack_top(ground, cell);
        covered_through = Some(top.0[1]);
        ground.enqueue(top);
    }
}

fn include(affected: &mut BTreeMap<(i32, i32), (i32, i32)>, x: i32, z: i32, low: i32, high: i32) {
    affected
        .entry((x, z))
        .and_modify(|range| {
            range.0 = range.0.min(low);
            range.1 = range.1.max(high);
        })
        .or_insert((low, high));
}

fn stack_top(ground: &Ground, cell: Cell) -> Cell {
    let Cell([x, mut y, z]) = cell;
    while let Some(above_y) = y.checked_add(1) {
        if !ground.cells.contains_key(&Cell([x, above_y, z])) {
            break;
        }
        y = above_y;
    }
    Cell([x, y, z])
}

pub(super) fn start_if_unsupported(
    ground: &mut Ground,
    source: Cell,
    floor_y: i32,
    solid: &impl Fn(Cell) -> bool,
    body_occupied: &impl Fn(Cell) -> bool,
) -> bool {
    if !is_top(ground, source) {
        return false;
    }

    let Cell([x, source_y, z]) = source;
    let mut bottom_y = source_y;
    while let Some(below_y) = bottom_y.checked_sub(1) {
        if !ground.cells.contains_key(&Cell([x, below_y, z])) {
            break;
        }
        bottom_y = below_y;
    }

    if ground.finite_floor_support
        && bottom_y <= floor_y
        && !supports_floor(ground, x, z, floor_y, solid, body_occupied)
    {
        ground.column_work = Some(ColumnWork::Fall {
            x,
            z,
            bottom_y,
            top_y: source_y,
            next_y: bottom_y,
            package: None,
        });
        return true;
    }
    if source_y <= floor_y {
        return false;
    }

    let mut landing_y = bottom_y;
    let mut distance = 0;
    while landing_y > floor_y && distance <= MAX_SAG_DISTANCE {
        let Some(below_y) = landing_y.checked_sub(1) else { break };
        let below = Cell([x, below_y, z]);
        if ground.occupied(below, solid) || body_occupied(below) {
            break;
        }
        landing_y = below_y;
        distance += 1;
    }
    if distance == 0 {
        return false;
    }
    if ground.finite_floor_support
        && landing_y == floor_y
        && !supports_floor(ground, x, z, floor_y, solid, body_occupied)
    {
        ground.column_work = Some(ColumnWork::Fall {
            x,
            z,
            bottom_y,
            top_y: source_y,
            next_y: bottom_y,
            package: None,
        });
        return true;
    }

    ground.column_work = Some(if distance <= MAX_SAG_DISTANCE {
        ColumnWork::Sag { x, z, bottom_y, top_y: source_y, distance, paid: 0 }
    } else {
        ColumnWork::Fall { x, z, bottom_y, top_y: source_y, next_y: bottom_y, package: None }
    });
    true
}

fn supports_floor(
    ground: &Ground,
    x: i32,
    z: i32,
    floor_y: i32,
    solid: &impl Fn(Cell) -> bool,
    body_occupied: &impl Fn(Cell) -> bool,
) -> bool {
    floor_y.checked_sub(1).is_some_and(|support_y| {
        let support = Cell([x, support_y, z]);
        ground.occupied(support, solid) || body_occupied(support)
    })
}

/// Pays for every changed cell across calls, then commits the small vertical operation atomically.
pub(super) fn advance_work(
    ground: &mut Ground,
    floor_y: i32,
    solid: &impl Fn(Cell) -> bool,
    body_occupied: &impl Fn(Cell) -> bool,
    budget: &mut usize,
    emit: &mut impl FnMut(GroundChange),
) -> bool {
    let Some(mut work) = ground.column_work.take() else { return true };
    match &mut work {
        ColumnWork::Sag { x, z, bottom_y, top_y, distance, paid } => {
            let count = usize::try_from(i64::from(*top_y) - i64::from(*bottom_y) + 1)
                .expect("nonempty loose column");
            let payment = count.saturating_sub(*paid).min(*budget);
            *paid += payment;
            *budget -= payment;
            if *paid < count {
                ground.column_work = Some(work);
                return false;
            }
            if sag_reserved(ground, *x, *z, *bottom_y, *top_y, *distance) {
                ground.column_work = Some(work);
                return false;
            }
            if !sag_clear(ground, *x, *z, *bottom_y, *top_y, *distance, floor_y, solid, body_occupied) {
                wake_stack_at(ground, Cell([*x, *top_y, *z]));
                return true;
            }
            let projection_tiles = sag_projection_tiles(*x, *z, *bottom_y, *top_y, *distance);
            if !reserve_projection_budget(ground, projection_tiles.len(), budget) {
                ground.column_work = Some(work);
                return false;
            }
            let (x, z, bottom_y, top_y, distance) = (*x, *z, *bottom_y, *top_y, *distance);
            for source_y in bottom_y..=top_y {
                let from = Cell([x, source_y, z]);
                let material_id = ground.remove_raw(from).expect("planned loose column cell");
                let to = Cell([x, source_y - distance, z]);
                ground.insert_raw(to, material_id);
                ground.record_search_change(to);
                emit(GroundChange::Moved { from, to, material_id });
            }
            wake_support_band(ground, x, z, bottom_y - distance, top_y);
            wake_stack_at(ground, Cell([x, top_y - distance, z]));
            return true;
        }
        ColumnWork::Fall { x, z, bottom_y, top_y, next_y, package } => {
            loop {
                if package.is_none() {
                    if *next_y > *top_y {
                        wake_support_band(ground, *x, *z, *bottom_y, *top_y);
                        return true;
                    }
                    let first = Cell([*x, *next_y, *z]);
                    let Some(material_id) = ground.cells.get(&first).copied() else {
                        wake_stack_at(ground, Cell([*x, *top_y, *z]));
                        return true;
                    };
                    let package_top = next_y.saturating_add(MAX_FALL_PACKAGE - 1).min(*top_y);
                    let mut end_y = *next_y;
                    while end_y < package_top {
                        let Some(candidate_y) = end_y.checked_add(1) else { break };
                        let candidate = Cell([*x, candidate_y, *z]);
                        if ground.cells.get(&candidate) != Some(&material_id) {
                            break;
                        }
                        end_y += 1;
                    }
                    *package = Some(PackageWork {
                        bottom_y: *next_y,
                        top_y: end_y,
                        material_id,
                        paid: 0,
                    });
                }

                let current = package.as_mut().expect("created package");
                let count = usize::try_from(i64::from(current.top_y) - i64::from(current.bottom_y) + 1)
                    .expect("nonempty fall package");
                let payment = count.saturating_sub(current.paid).min(*budget);
                current.paid += payment;
                *budget -= payment;
                if current.paid < count {
                    ground.column_work = Some(work);
                    return false;
                }

                let package_bottom = current.bottom_y;
                let package_top = current.top_y;
                let material_id = current.material_id;
                if (package_bottom..=package_top)
                    .any(|y| ground.write_reserved(Cell([*x, y, *z])))
                {
                    ground.column_work = Some(work);
                    return false;
                }
                let projection_tiles = fall_projection_tiles(*x, *z, package_bottom, package_top);
                if !reserve_projection_budget(ground, projection_tiles.len(), budget) {
                    ground.column_work = Some(work);
                    return false;
                }
                for y in package_bottom..=package_top {
                    let cell = Cell([*x, y, *z]);
                    let removed = ground.remove_raw(cell).expect("planned loose fall package");
                    debug_assert_eq!(removed, material_id);
                }
                emit(GroundChange::Falling {
                    cell: Cell([*x, package_bottom, *z]),
                    material_id,
                    cell_count: u32::try_from(package_top - package_bottom + 1).expect("package is at most 64 cells"),
                });
                *next_y = package_top + 1;
                *package = None;
                if *next_y > *top_y {
                    wake_support_band(ground, *x, *z, *bottom_y, *top_y);
                    return true;
                }
                if *budget == 0 {
                    ground.column_work = Some(work);
                    return false;
                }
            }
        }
    }
}

fn sag_reserved(ground: &Ground, x: i32, z: i32, bottom_y: i32, top_y: i32, distance: i32) -> bool {
    (bottom_y..=top_y).any(|source_y| {
        ground.write_reserved(Cell([x, source_y, z]))
            || ground.write_reserved(Cell([x, source_y - distance, z]))
    })
}

fn sag_clear(
    ground: &Ground,
    x: i32,
    z: i32,
    bottom_y: i32,
    top_y: i32,
    distance: i32,
    floor_y: i32,
    solid: &impl Fn(Cell) -> bool,
    body_occupied: &impl Fn(Cell) -> bool,
) -> bool {
    if (bottom_y..=top_y).any(|y| !ground.cells.contains_key(&Cell([x, y, z]))) {
        return false;
    }
    let landing_y = bottom_y - distance;
    if landing_y < floor_y {
        return false;
    }
    for y in landing_y..bottom_y {
        let cell = Cell([x, y, z]);
        if ground.cells.contains_key(&cell) || solid(cell) || body_occupied(cell) {
            return false;
        }
    }
    let support = Cell([x, landing_y - 1, z]);
    (!ground.finite_floor_support && landing_y == floor_y)
        || ground.occupied(support, solid)
        || body_occupied(support)
}

fn sag_projection_tiles(x: i32, z: i32, bottom_y: i32, top_y: i32, distance: i32) -> BTreeSet<Cell> {
    let height = i64::from(top_y) - i64::from(bottom_y) + 1;
    let mut tiles = BTreeSet::new();
    if i64::from(distance) >= height {
        for y in bottom_y..=top_y {
            tiles.insert(tile_origin(Cell([x, y, z])));
        }
        let new_bottom = bottom_y - distance;
        let new_top = top_y - distance;
        for y in new_bottom..=new_top {
            tiles.insert(tile_origin(Cell([x, y, z])));
        }
    } else {
        for offset in 0..distance {
            tiles.insert(tile_origin(Cell([x, bottom_y - distance + offset, z])));
            tiles.insert(tile_origin(Cell([x, top_y - distance + 1 + offset, z])));
        }
    }
    tiles
}

fn fall_projection_tiles(x: i32, z: i32, bottom_y: i32, top_y: i32) -> BTreeSet<Cell> {
    (bottom_y..=top_y)
        .map(|y| tile_origin(Cell([x, y, z])))
        .collect()
}

fn tile_origin(Cell([x, y, z]): Cell) -> Cell {
    Cell([
        x.div_euclid(COLLIDER_TILE_SIZE) * COLLIDER_TILE_SIZE,
        y.div_euclid(COLLIDER_TILE_SIZE) * COLLIDER_TILE_SIZE,
        z.div_euclid(COLLIDER_TILE_SIZE) * COLLIDER_TILE_SIZE,
    ])
}

fn reserve_projection_budget(ground: &Ground, tile_count: usize, budget: &mut usize) -> bool {
    if !ground.project_colliders {
        return true;
    }
    let required = tile_count.div_ceil(COLLIDER_TILES_PER_GROUND_UNIT);
    if required > *budget {
        return false;
    }
    *budget -= required;
    true
}
