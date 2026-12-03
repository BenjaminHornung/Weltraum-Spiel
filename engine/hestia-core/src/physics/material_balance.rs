use serde::Serialize;

use crate::material::{COUNT, Stock, cell_mass};

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MaterialQuantity {
    pub cells: usize,
    pub mass_kg: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MaterialBalanceRow {
    pub material_id: u8,
    pub initial: MaterialQuantity,
    pub fixed: MaterialQuantity,
    pub loose: MaterialQuantity,
    /// Includes impact transfers until their prepared pieces are published.
    pub bodies: MaterialQuantity,
    /// Includes waiting landings and return packages after body ownership ends.
    pub flight: MaterialQuantity,
    pub direct_removed: MaterialQuantity,
    pub unspawned: MaterialQuantity,
    pub implicit_lost: MaterialQuantity,
}

pub(super) fn rows(
    initial: &Stock,
    fixed: &Stock,
    loose: &Stock,
    bodies: &Stock,
    flight: &Stock,
    direct_removed: &Stock,
    unspawned: &Stock,
    implicit_lost: &Stock,
) -> [MaterialBalanceRow; COUNT] {
    std::array::from_fn(|id| {
        let material_id = id as u8;
        let mass_per_cell = cell_mass(material_id);
        let quantity = |stock: &Stock| {
            let cells = stock.material_counts[id];
            MaterialQuantity { cells, mass_kg: cells as f64 * mass_per_cell }
        };
        MaterialBalanceRow {
            material_id,
            initial: quantity(initial),
            fixed: quantity(fixed),
            loose: quantity(loose),
            bodies: quantity(bodies),
            flight: quantity(flight),
            direct_removed: quantity(direct_removed),
            unspawned: quantity(unspawned),
            implicit_lost: quantity(implicit_lost),
        }
    })
}

#[cfg(test)]
pub(super) fn assert_conserved(report: &super::StepReport) {
    let rows = &report.material_balance;
    let check_total = |cells, mass_kg: f64, field: fn(&MaterialBalanceRow) -> MaterialQuantity| {
        assert_eq!(rows.iter().map(|row| field(row).cells).sum::<usize>(), cells);
        let sum: f64 = rows.iter().map(|row| field(row).mass_kg).sum();
        assert!((sum - mass_kg).abs() < 1e-6, "step {}: {sum} vs {mass_kg}", report.step);
    };
    check_total(report.initial_cells, report.initial_mass_kg, |row| row.initial);
    check_total(report.terrain_cells, report.terrain_mass_kg, |row| row.fixed);
    check_total(report.loose_cells, report.loose_mass_kg, |row| row.loose);
    check_total(report.body_cells, report.body_mass_kg, |row| row.bodies);
    check_total(report.particle_cells, report.particle_mass_kg, |row| row.flight);
    check_total(report.direct_removed_cells_total, report.direct_removed_mass_kg, |row| row.direct_removed);
    check_total(report.unspawned_cells, report.unspawned_mass_kg, |row| row.unspawned);
    check_total(report.implicit_lost_cells_total, report.implicit_lost_mass_kg, |row| row.implicit_lost);

    for (id, row) in rows.iter().enumerate() {
        assert_eq!(usize::from(row.material_id), id);
        let accounts = [row.fixed, row.loose, row.bodies, row.flight,
            row.direct_removed, row.unspawned, row.implicit_lost];
        assert_eq!(accounts.iter().map(|quantity| quantity.cells).sum::<usize>(), row.initial.cells,
            "step {}, material {id}", report.step);
        assert!((accounts.iter().map(|quantity| quantity.mass_kg).sum::<f64>() - row.initial.mass_kg).abs() < 1e-6,
            "step {}, material {id}", report.step);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        material::{SAND, STONE, material_id},
        physics::{Edit, ImplicitLossReason, PreparedFragment, TerrainKind, World, WorldConfig, now_ms},
        structure::{Cell, Terrain, Voxel},
    };
    use rapier3d::prelude::{Pose, Vector};

    #[test]
    fn world_material_accounts_follow_sphere_flight_settlement_and_below_floor() {
        let mut terrain = Terrain::default();
        for x in 0..32 {
            for z in 0..32 {
                terrain.insert_ground(Voxel { cell: Cell([x, 0, z]), material_id: STONE });
            }
        }
        terrain.insert(Voxel { cell: Cell([5, 1, 5]), material_id: SAND });
        let mut world = World::landscape_loader(1, terrain, false, now_ms()).complete().unwrap();

        let wood = material_id("Holz").unwrap();
        let loose = Cell([6, 1, 5]);
        world.rubble.ground.insert(loose, wood);
        world.note_loose_change(loose);
        world.initial_stock.add(Stock::from_material(wood, 1));

        let glass = material_id("Glas").unwrap();
        world.rubble.launch(glass, 8, [2.5, 2.0, 2.5], [0.0; 3], 1.0 / 60.0, 0);
        world.initial_stock.add(Stock::from_material(glass, 8));

        let asphalt = material_id("Asphalt").unwrap();
        // The packet starts outside the original floor footprint, so its loss
        // exercises the distinct legal side-exit reason. The body below is
        // deliberately forced through a supported column to cover belowFloor.
        world.rubble.launch(asphalt, 3, [4.0625, -0.5, 0.0625], [0.0; 3], 1.0 / 60.0, 0);
        world.initial_stock.add(Stock::from_material(asphalt, 3));
        let members = vec![
            Voxel { cell: Cell([0, 0, 0]), material_id: asphalt },
            Voxel { cell: Cell([1, 0, 0]), material_id: SAND },
        ];
        world.initial_stock.add(Stock::from_voxels(&members));
        world.insert_fragment(
            PreparedFragment::new(&members), members,
            Pose::from_translation(Vector::new(0.0, -2.0, 0.0)), -Vector::Y,
        );

        let mut losses = [0; COUNT];
        let mut packet_loss_seen = false;
        let mut body_loss_seen = false;
        let mut saw_flight = false;
        let mut finished = false;
        for step in 1..=240 {
            if step == 2 {
                world.offer_edit(Edit::Sphere { center: [5, 1, 5], radius: 1, impulse: 0.0 }, None);
            }
            let report = world.step();
            assert_conserved(&report);
            for event in &report.implicit_losses {
                assert!(matches!(event.reason,
                    ImplicitLossReason::BelowFloor | ImplicitLossReason::OutsideWorldSide));
                losses[event.material_id as usize] += event.cell_count as usize;
                if event.material_id == asphalt {
                    packet_loss_seen |= event.body_id == 0 && event.cell_count == 3
                        && event.reason == ImplicitLossReason::OutsideWorldSide;
                    body_loss_seen |= event.body_id != 0 && event.cell_count == 1
                        && event.reason == ImplicitLossReason::BelowFloor;
                }
            }
            for row in &report.material_balance {
                assert_eq!(row.implicit_lost.cells, losses[row.material_id as usize]);
            }
            let row = |id| &report.material_balance[usize::from(id)];
            if step == 1 {
                assert_eq!(row(wood).loose.cells, 1);
                assert_eq!(row(SAND).fixed.cells, 1);
            }
            saw_flight |= row(glass).flight.cells == 8;
            if row(glass).loose.cells == 8 && report.loose_active_cells == 0 {
                assert_eq!(row(wood).direct_removed.cells, 1);
                assert_eq!(row(SAND).direct_removed.cells, 1);
                assert_eq!(row(SAND).implicit_lost.cells, 1);
                assert_eq!(row(asphalt).implicit_lost.cells, 4);
                assert_eq!(report.body_cells, 0);
                assert_eq!(report.particle_cells, 0);
                finished = true;
                break;
            }
        }
        assert!(saw_flight && finished && packet_loss_seen && body_loss_seen);
    }

    #[test]
    fn haufen_material_stock_moves_from_unspawned_to_body() {
        let mut world = World::new(WorldConfig { terrain: TerrainKind::Haufen, seed: 1, haufen_count: 200 });
        let mut unspawned = [0; COUNT];
        let mut first_body = [0; COUNT];
        let stock = &world.haufen.as_ref().unwrap().stock;
        for voxel in stock.iter().flatten() {
            unspawned[usize::from(voxel.material_id)] += 1;
        }
        for voxel in stock.front().unwrap() {
            first_body[usize::from(voxel.material_id)] += 1;
        }
        let report = world.step();
        assert_conserved(&report);
        assert_eq!(report.spawned_haufen_bodies, 1);
        for (id, row) in report.material_balance.iter().enumerate() {
            assert_eq!(row.bodies.cells, first_body[id]);
            assert_eq!(row.unspawned.cells, unspawned[id] - first_body[id]);
        }
    }
}
