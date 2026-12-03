use std::sync::OnceLock;

use serde::Deserialize;

use crate::structure::{CELL_METERS, Voxel};

pub const STONE: u8 = 1;
pub const SAND: u8 = 8;
pub const COUNT: usize = 15;
// Region IDs and in-flight pattern arrays are serialized in state hashes.
// The old air slot was never used by an occupied voxel.
pub const REGION_SLOTS: usize = 8;
pub fn region_slot(id: u8) -> usize {
    if id <= SAND {
        id as usize % REGION_SLOTS
    } else {
        material(id).region_slot
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Material {
    name: String,
    #[serde(default)]
    region_slot: usize,
    density_kg_m3: f64,
    pub strength_n: f32,
    pub fracture_cells: [i32; 3],
    #[serde(rename = "fractureEnergyJKg")]
    pub fracture_energy_j_kg: f32,
    pub cantilever_m: f64,
    pub compression_strength_ratio: Option<f32>,
    pub repose_angle_deg: Option<u8>,
}

impl Material {
    /// Floor of tan(repose angle) squared, scaled by 1,000,000.
    pub fn repose_slope_squared_ppm(&self) -> Option<u32> {
        Some(match self.repose_angle_deg? {
            32 => 390_461,
            35 => 490_290,
            36 => 527_864,
            37 => 567_843,
            38 => 610_407,
            39 => 655_750,
            40 => 704_088,
            angle => panic!("missing integer repose slope for {angle} degrees"),
        })
    }
}

fn table() -> &'static [Material; COUNT] {
    static TABLE: OnceLock<[Material; COUNT]> = OnceLock::new();
    TABLE.get_or_init(|| {
        let rows: [Material; COUNT] =
            serde_json::from_str(include_str!("../materials.json")).expect("material table");
        for (id, row) in rows.iter().enumerate() {
            assert!(id <= usize::from(SAND) || (1..REGION_SLOTS).contains(&row.region_slot));
            assert!(!rows[..id].iter().any(|other| other.name == row.name), "duplicate material name");
            assert_eq!(row.repose_slope_squared_ppm().is_some(), id != 0, "repose angle for {}", row.name);
        }
        rows
    })
}

pub fn material(id: u8) -> &'static Material {
    &table()[id as usize]
}

pub fn material_id(name: &str) -> Option<u8> {
    table().iter().position(|row| row.name == name).map(|id| id as u8)
}

pub fn cell_mass(id: u8) -> f64 {
    material(id).density_kg_m3 * CELL_METERS.powi(3)
}

#[derive(serde::Serialize, Clone, Copy, Debug, Default)]
pub struct Stock {
    pub cells: usize,
    pub mass_kg: f64,
    pub(crate) material_counts: [usize; COUNT],
}

impl Stock {
    pub fn record(&mut self, voxel: Voxel) {
        self.cells += 1;
        self.mass_kg += cell_mass(voxel.material_id);
        self.material_counts[usize::from(voxel.material_id)] += 1;
    }

    pub(crate) fn from_material(material_id: u8, cells: usize) -> Self {
        let mut material_counts = [0; COUNT];
        material_counts[usize::from(material_id)] = cells;
        Self { cells, mass_kg: cells as f64 * cell_mass(material_id), material_counts }
    }

    pub(crate) fn from_counts(material_counts: [usize; COUNT]) -> Self {
        let mass_kg = material_counts.iter().copied().enumerate().skip(1)
            .map(|(id, count)| count as f64 * cell_mass(id as u8)).sum();
        Self { cells: material_counts.iter().sum(), mass_kg, material_counts }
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
        for (total, added) in self.material_counts.iter_mut().zip(other.material_counts) {
            *total += added;
        }
    }

    pub fn subtract(&mut self, other: Self) {
        self.cells -= other.cells;
        self.mass_kg -= other.mass_kg;
        for (total, removed) in self.material_counts.iter_mut().zip(other.material_counts) {
            *total -= removed;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn depositable_materials_have_matching_integer_repose_limits() {
        assert_eq!(material(0).repose_slope_squared_ppm(), None);
        assert_eq!(material(SAND).repose_angle_deg, Some(35));
        for id in 1..COUNT as u8 {
            let row = material(id);
            let angle = f64::from(row.repose_angle_deg.expect("missing repose angle"));
            let expected = (1_000_000.0 * angle.to_radians().tan().powi(2)).floor() as u32;
            assert_eq!(row.repose_slope_squared_ppm(), Some(expected), "{}", row.name);
        }
    }

    #[test]
    fn city_material_ids_and_pattern_slots_are_stable() {
        for (index, (name, preset, density, span)) in [
            ("Beton", "stone", 2400., 5.), ("Stahl", "hallSupport", 7850., 6.),
            ("Glas", "lightStone", 2500., 2.), ("Ziegel", "hallMasonry", 1800., 3.),
            ("Holz", "lightFill", 600., 3.), ("Asphalt", "hallFloor", 2300., 2.),
        ].into_iter().enumerate() {
            let id = (9 + index) as u8;
            let source = material_id(preset).unwrap();
            assert_eq!(material_id(name), Some(id));
            assert_eq!(material(id).name, name);
            assert_eq!(cell_mass(id), density * CELL_METERS.powi(3));
            assert_eq!(material(id).cantilever_m, span);
            assert_eq!(material(id).strength_n, material(source).strength_n);
            assert_eq!(material(id).fracture_energy_j_kg, material(source).fracture_energy_j_kg);
            assert_eq!(material(id).compression_strength_ratio, material(source).compression_strength_ratio);
            assert_eq!(region_slot(id), region_slot(source));
            assert!(region_slot(id) < REGION_SLOTS);
            assert_eq!(material(id).fracture_cells, material(source).fracture_cells);
        }
        assert_eq!(REGION_SLOTS, 8);
        assert_eq!(region_slot(SAND), 0);
    }
}
