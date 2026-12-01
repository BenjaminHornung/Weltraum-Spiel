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
    #[serde(skip)]
    region_slot: usize,
    density_kg_m3: f64,
    pub strength_n: f32,
    pub fracture_cells: [i32; 3],
    #[serde(rename = "fractureEnergyJKg")]
    pub fracture_energy_j_kg: f32,
    pub cantilever_m: f64,
    pub compression_strength_ratio: Option<f32>,
}

// Each entry has its own persistent ID. A template copies only existing game values and
// its pattern slot, so a new display material needs no additional replay pattern array.
fn table() -> &'static [Material; COUNT] {
    static TABLE: OnceLock<[Material; COUNT]> = OnceLock::new();
    TABLE.get_or_init(|| {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Entry {
            Base(Material),
            Variant { name: String, template: String },
        }

        let entries: [Entry; COUNT] =
            serde_json::from_str(include_str!("../materials.json")).expect("material table");
        let mut rows = Vec::<Material>::with_capacity(COUNT);
        for (id, entry) in entries.into_iter().enumerate() {
            let row = match entry {
                Entry::Base(mut base) => {
                    assert!(id <= SAND as usize, "variants must name an existing game preset");
                    base.region_slot = id % REGION_SLOTS;
                    base
                }
                Entry::Variant { name, template } => {
                    assert!(id > SAND as usize, "legacy material IDs are fixed");
                    let base = rows[1..=SAND as usize].iter().find(|row| row.name == template)
                        .expect("unknown material template");
                    Material { name, ..base.clone() }
                }
            };
            assert!(!rows.iter().any(|existing| existing.name == row.name), "duplicate material name");
            rows.push(row);
        }
        rows.try_into().expect("material count")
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn city_material_ids_keep_their_names_and_share_their_game_presets() {
        // These are gameplay aliases of the original presets, with no building-material calibration.
        for (index, (name, preset)) in [
            ("Beton", "stone"), ("Stahl", "hallSupport"), ("Glas", "lightStone"),
            ("Ziegel", "hallMasonry"), ("Holz", "lightFill"), ("Asphalt", "hallFloor"),
        ].into_iter().enumerate() {
            let id = (9 + index) as u8;
            let source = material_id(preset).unwrap();
            assert_eq!(material_id(name), Some(id));
            assert_eq!(material(id).name, name);
            assert_eq!(cell_mass(id), cell_mass(source));
            assert_eq!(region_slot(id), region_slot(source));
            assert!(region_slot(id) < REGION_SLOTS);
            assert_eq!(material(id).fracture_cells, material(source).fracture_cells);
        }
        assert_eq!(REGION_SLOTS, 8);
        assert_eq!(region_slot(SAND), 0);
    }
}
