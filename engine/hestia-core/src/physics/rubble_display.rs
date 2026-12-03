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
        self.projected_flight_particles(false)
    }

    pub(crate) fn projected_flight_particles(&self, hide_returns: bool) -> impl Iterator<Item = Particle> + '_ {
        self.rubble.packets(self.physics.integration_parameters.dt)
            .filter(move |view| !hide_returns || !view.from_return)
            .map(|view| Particle {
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
    use crate::retirement::RubbleReturn;
    use crate::rubble::ReturnBatch;
    use crate::structure::Voxel;

    #[test]
    fn return_packets_stay_out_of_render_projection_until_voxel_placement() {
        let config = WorldConfig { terrain: TerrainKind::Sprengplatz, seed: 1, haufen_count: 0 };
        let mut terrain = Terrain::default();
        for x in 0..10 {
            for z in 0..7 {
                terrain.insert_ground(Voxel { cell: Cell([x, 0, z]), material_id: STONE });
            }
        }
        let mut world = World::from_terrain(config, terrain, None).unwrap();
        let dt = world.physics.integration_parameters.dt;
        let deposit = Cell([2, 1, 3]);
        let fall = Cell([5, 1, 3]);
        let mut batch = ReturnBatch::default();
        batch.push(RubbleReturn::Deposit(Voxel { cell: deposit, material_id: SAND }));
        batch.push(RubbleReturn::Fall { material_id: SAND, position_m: [0.6875, 0.6, 0.4375] });
        world.rubble.accept_return_batch(batch, 0);
        world.rubble.launch(STONE, 2, [1.0625, 5., 0.0625], [0.; 3], dt, 0);
        world.initial_stock.add(crate::material::Stock::from_material(SAND, 2));
        world.initial_stock.add(crate::material::Stock::from_material(STONE, 2));

        assert_eq!(world.flight_particles().count(), 3);
        let mut placed = false;
        for _ in 0..60 {
            let hash = world.state_hash();
            let visible = world.projected_flight_particles(true);
            let full = world.flight_particles().filter(|particle| particle.material_id == STONE);
            assert!(visible.map(|p| (p.material_id, p.position, p.velocity, p.cell_count))
                .eq(full.map(|p| (p.material_id, p.position, p.velocity, p.cell_count))));
            assert_eq!(world.state_hash(), hash);
            assert!(world.projected_flight_particles(true).any(|p| p.material_id == STONE));

            world.step();
            let changes = world.take_changes();
            if world.terrain_material_at(fall.0[0], fall.0[1], fall.0[2]) == SAND {
                assert_eq!(world.terrain_material_at(deposit.0[0], deposit.0[1], deposit.0[2]), SAND);
                assert!(changes.material_blocks.values.contains(&SAND));
                assert_eq!(world.flight_particles().count(), 1);
                placed = true;
                break;
            }
        }
        assert!(placed, "the return flight never reached its voxel projection");
    }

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
