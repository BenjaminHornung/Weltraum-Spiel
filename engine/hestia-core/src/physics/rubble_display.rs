use crate::rubble::ground::Ground;
use crate::structure::{BLOCK_CELLS, Cell, Terrain};

use super::{Particle, World};

pub(super) fn block_bits(terrain: &Terrain, ground: &Ground, key: Cell) -> [u8; BLOCK_CELLS / 8] {
    let mut bits = terrain.block_bits(key);
    for (byte, loose) in bits.iter_mut().zip(ground.block_bits(key)) {
        debug_assert_eq!(*byte & loose, 0, "fixed and loose cells overlap in {key:?}");
        *byte |= loose;
    }
    bits
}

pub(super) fn block_materials(terrain: &Terrain, ground: &Ground, key: Cell) -> [u8; BLOCK_CELLS] {
    let mut materials = terrain.block_material_slots(key);
    for (cell, material) in ground.block_materials(key) {
        let [x, y, z] = cell.local().0;
        let slot = &mut materials[(x + 16 * (y + 16 * z)) as usize];
        if *slot == 0 {
            *slot = material;
        }
    }
    materials
}

pub(super) fn material_digest(terrain: &Terrain, ground: &Ground, key: Cell) -> u64 {
    terrain.block_material_digest(key) ^ ground.block_material_digest(key)
}

impl World {
    pub fn flight_particles(&self) -> impl Iterator<Item = Particle> + '_ {
        self.rubble.packets(self.physics.integration_parameters.dt).map(|view| Particle {
            position: view.position_m,
            velocity: view.velocity_mps,
            cell_count: view.cell_count,
            material_id: view.material_id,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::{SAND, STONE};
    use crate::physics::{TerrainKind, WorldConfig};
    use crate::structure::Voxel;

    #[test]
    fn publishes_material_when_fixed_cell_becomes_loose_without_an_occupancy_change() {
        let cell = Cell([1, 0, 0]);
        let mut terrain = Terrain::default();
        terrain.insert_ground(Voxel { cell, material_id: STONE });
        let mut world = World::from_terrain(
            WorldConfig { terrain: TerrainKind::Sprengplatz, seed: 1, haufen_count: 0 },
            terrain,
            None,
        ).unwrap();
        let before = world.take_changes();
        assert_eq!(before.blocks.len(), 1);
        assert_eq!(before.material_blocks.values[1], STONE);

        assert!(world.terrain.remove(cell));
        world.rubble.ground.insert(cell, SAND);
        world.note_loose_change(cell);
        let changes = world.take_changes();
        assert_eq!(changes.blocks.len(), 1);
        assert_eq!(changes.blocks[0].bits, before.blocks[0].bits);
        assert_eq!(changes.material_blocks.values[1], SAND);
        assert_eq!(world.terrain_material_at(1, 0, 0), SAND);

        assert_eq!(world.rubble.ground.remove(cell), Some(SAND));
        world.terrain.insert_ground(Voxel { cell, material_id: SAND });
        world.note_loose_change(cell);
        let unchanged = world.take_changes();
        assert!(unchanged.blocks.is_empty());
        assert_eq!(unchanged.material_blocks.offsets, [0]);
        assert!(world.terrain.remove(cell));
        world.note_loose_change(cell);
        let empty = world.take_changes();
        assert_eq!(empty.blocks.len(), 1);
        assert_eq!(empty.blocks[0].bits, [0; 512]);
        assert_eq!(empty.material_blocks.values, [0]);
    }

    #[test]
    fn publishes_material_replacement_in_builtin_terrain() {
        let cell = Cell([1, 0, 0]);
        let mut terrain = Terrain::default();
        terrain.insert_ground(Voxel { cell, material_id: STONE });
        let mut world = World::from_terrain(
            WorldConfig { terrain: TerrainKind::Sprengplatz, seed: 1, haufen_count: 0 },
            terrain,
            None,
        ).unwrap();
        let before = world.take_changes();
        world.terrain.insert_ground(Voxel { cell, material_id: SAND });
        let changes = world.take_changes();
        assert_eq!(changes.blocks.len(), 1);
        assert_eq!(changes.blocks[0].bits, before.blocks[0].bits);
        assert_eq!(changes.material_blocks.values[1], SAND);
    }
}
