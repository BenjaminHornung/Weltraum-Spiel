#[cfg(test)]
use std::collections::{BTreeSet, HashSet};

#[cfg(test)]
use serde::Deserialize;

#[cfg(test)]
use crate::structure::cells;
use crate::structure::{CELL_METERS, Cell, Voxel};

#[derive(serde::Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(test, derive(Deserialize))]
pub struct BoxCells {
    pub min: Cell,
    pub max: Cell,
}

pub fn bounds(members: &[Voxel]) -> BoxCells {
    let mut min = members[0].cell;
    let mut max = min;
    for voxel in members {
        for axis in 0..3 {
            min.0[axis] = min.0[axis].min(voxel.cell.0[axis]);
            max.0[axis] = max.0[axis].max(voxel.cell.0[axis]);
        }
    }
    BoxCells {
        min,
        max: Cell(max.0.map(|v| v + 1)),
    }
}

pub fn extent(min: Cell, max: Cell) -> Cell {
    Cell(std::array::from_fn(|axis| max.0[axis] - min.0[axis]))
}

#[cfg(test)]
pub fn exact_boxes(members: &[Voxel]) -> Vec<BoxCells> {
    let mut occupied: HashSet<_> = members.iter().map(|voxel| voxel.cell).collect();
    let seeds: BTreeSet<_> = occupied.iter().copied().collect();
    let mut boxes = Vec::new();
    for min in seeds {
        if !occupied.contains(&min) {
            continue;
        }
        let mut max = Cell(min.0.map(|v| v + 1));
        for axis in 0..3 {
            loop {
                let mut face = min;
                face.0[axis] = max.0[axis];
                if !cells(face, extent(face, max.offset(axis, 1)))
                    .all(|cell| occupied.contains(&cell))
                {
                    break;
                }
                max.0[axis] += 1;
            }
        }
        for cell in cells(min, extent(min, max)) {
            occupied.remove(&cell);
        }
        boxes.push(BoxCells { min, max });
    }
    boxes.sort_unstable_by_key(|entry| entry.min.order_zyx());
    boxes
}

#[derive(Clone, Copy, Debug)]
#[cfg_attr(test, derive(Deserialize), serde(rename_all = "camelCase"))]
pub struct Mass {
    pub total_mass_kg: f64,
    pub center: [f64; 3],
    // xx, yy, zz, xy, xz, yz at the center of mass, in kg m².
    pub inertia: [f64; 6],
}

fn voxel_mass(voxel: &Voxel) -> f64 {
    crate::material::cell_mass(voxel.material_id)
}

fn voxel_center(voxel: &Voxel, origin: Cell) -> [f64; 3] {
    std::array::from_fn(|axis| (f64::from(voxel.cell.0[axis] - origin.0[axis]) + 0.5) * CELL_METERS)
}

pub fn mass_from_cells(members: &[Voxel], origin: Cell) -> Mass {
    let mut total_mass_kg = 0.0;
    let mut moment = [0.0; 3];
    for voxel in members {
        let mass = voxel_mass(voxel);
        total_mass_kg += mass;
        for (sum, center) in moment.iter_mut().zip(voxel_center(voxel, origin)) {
            *sum += mass * center;
        }
    }
    let center = moment.map(|value| value / total_mass_kg);
    let mut inertia = [0.0; 6];
    let self_inertia = CELL_METERS.powi(2) / 6.0;
    for voxel in members {
        let mass = voxel_mass(voxel);
        let position = voxel_center(voxel, origin);
        let [x, y, z] = std::array::from_fn(|axis| position[axis] - center[axis]);
        let terms = [
            self_inertia + y * y + z * z,
            self_inertia + x * x + z * z,
            self_inertia + x * x + y * y,
            -x * y,
            -x * z,
            -y * z,
        ];
        for (sum, term) in inertia.iter_mut().zip(terms) {
            *sum += mass * term;
        }
    }
    Mass {
        total_mass_kg,
        center,
        inertia,
    }
}
