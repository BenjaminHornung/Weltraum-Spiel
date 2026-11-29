use crate::structure::{Cell, Face, Terrain, Voxel, cells};

pub const CENTER: Cell = Cell([116, 6, 66]);
const ROOF: [i32; 3] = [16, 6, 16];
const PANELS_X: i32 = 20;
const PANELS_Z: i32 = 10;
const PANEL: i32 = 10;
const ROOF_X: i32 = PANELS_X * PANEL;
const ROOF_Z: i32 = PANELS_Z * PANEL;
pub const ROOF_MATERIAL: u8 = 5;
pub const SUPPORT_MATERIAL: u8 = 6;
pub const FLOOR_MATERIAL: u8 = 7;

pub fn terrain() -> Terrain {
    let mut terrain = Terrain::default();
    fill(&mut terrain, [0; 3], [256, 2, 144], FLOOR_MATERIAL);
    fill(&mut terrain, ROOF, [ROOF_X, PANEL, ROOF_Z], ROOF_MATERIAL);
    for cell in supports() {
        terrain.insert(Voxel {
            cell,
            material_id: SUPPORT_MATERIAL,
        });
    }
    // Low perimeter walls outline the hall. The detachable roof rests on
    // the columns, with a clear seam above the wall.
    fill(&mut terrain, [16, 2, 15], [ROOF_X, 3, 1], ROOF_MATERIAL);
    fill(&mut terrain, [16, 2, 116], [ROOF_X, 3, 1], ROOF_MATERIAL);
    fill(&mut terrain, [15, 2, 16], [1, 3, ROOF_Z], ROOF_MATERIAL);
    fill(&mut terrain, [216, 2, 16], [1, 3, ROOF_Z], ROOF_MATERIAL);
    terrain
}

pub fn supports() -> impl Iterator<Item = Cell> {
    (0..PANELS_Z).flat_map(|z| {
        (0..PANELS_X).flat_map(move |x| {
            cells(
                Cell([ROOF[0] + x * PANEL + 4, 2, ROOF[2] + z * PANEL + 4]),
                Cell([2, 4, 2]),
            )
        })
    })
}

pub fn roof_seams() -> Vec<Face> {
    let x_faces = (1..PANELS_X).flat_map(|panel| {
        cells(
            Cell([ROOF[0] + panel * PANEL - 1, ROOF[1], ROOF[2]]),
            Cell([1, PANEL, ROOF_Z]),
        )
        .map(|lower| Face { lower, axis: 0 })
    });
    let z_faces = (1..PANELS_Z).flat_map(|panel| {
        cells(
            Cell([ROOF[0], ROOF[1], ROOF[2] + panel * PANEL - 1]),
            Cell([ROOF_X, PANEL, 1]),
        )
        .map(|lower| Face { lower, axis: 2 })
    });
    x_faces.chain(z_faces).collect()
}

fn fill(terrain: &mut Terrain, min: [i32; 3], size: [i32; 3], material_id: u8) {
    for cell in cells(Cell(min), Cell(size)) {
        terrain.insert(Voxel { cell, material_id });
    }
}
