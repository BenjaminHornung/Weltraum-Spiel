use std::sync::OnceLock;

use serde::Deserialize;

use crate::structure::{CELL_METERS, Voxel};

pub const COUNT: usize = 8;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Material {
    density_kg_m3: f64,
    pub strength_n: f32,
    pub fracture_cells: [i32; 3],
    #[serde(rename = "fractureEnergyJKg")]
    pub fracture_energy_j_kg: f32,
    pub cantilever_m: f64,
    pub compression_strength_ratio: Option<f32>,
}

pub fn material(id: u8) -> &'static Material {
    static TABLE: OnceLock<[Material; COUNT]> = OnceLock::new();
    &TABLE.get_or_init(|| {
        serde_json::from_str(include_str!("../materials.json")).expect("material table")
    })[id as usize]
}

pub fn cell_mass(id: u8) -> f64 {
    material(id).density_kg_m3 * CELL_METERS.powi(3)
}

#[derive(serde::Serialize, Clone, Copy, Debug, Default)]
pub struct Stock {
    pub cells: usize,
    pub mass_kg: f64,
}

impl Stock {
    pub fn record(&mut self, voxel: Voxel) {
        self.cells += 1;
        self.mass_kg += cell_mass(voxel.material_id);
    }

    pub fn from_voxels(voxels: &[Voxel]) -> Self {
        let mut stock = Self::default();
        for &voxel in voxels {
            stock.record(voxel);
        }
        stock
    }

    pub fn add(&mut self, other: Self) {
        self.cells += other.cells;
        self.mass_kg += other.mass_kg;
    }

    pub fn subtract(&mut self, other: Self) {
        self.cells -= other.cells;
        self.mass_kg -= other.mass_kg;
    }
}
