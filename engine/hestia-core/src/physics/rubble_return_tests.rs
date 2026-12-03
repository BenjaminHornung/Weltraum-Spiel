use super::*;
use crate::material::{SAND, STONE};

#[cfg(test)]
const BODY_CELLS: usize = 5 * 3 * 5;

impl World {
    pub(crate) fn rubble_return_fixture() -> Self {
        return_fixture(true)
    }
}

fn return_fixture(loose_support: bool) -> World {
    let mut terrain = Terrain::default();
    let mut loose = Vec::new();
    for z in 8..24 {
        for x in 8..24 {
            terrain.insert_ground(Voxel { cell: Cell([x, 0, z]), material_id: STONE });
            let wall = x == 8 || x == 23 || z == 8 || z == 23;
            if loose_support && !wall {
                loose.push(Cell([x, 1, z]));
            } else {
                terrain.insert_ground(Voxel { cell: Cell([x, 1, z]), material_id: STONE });
            }
        }
    }
    let mut world = WorldLoader::new(
        WorldConfig { terrain: TerrainKind::Sprengplatz, seed: sprengplatz::DEFAULT_SEED, haufen_count: 0 },
        terrain,
        None,
        false,
        now_ms(),
    ).complete().unwrap();
    let loose_count = loose.len();
    for &cell in &loose {
        world.rubble.ground.insert(cell, SAND);
    }
    world.initial_stock.add(Stock::from_material(SAND, loose_count));
    world.loose_collision.project(&mut world.physics, &world.rubble.ground, loose, &mut WorkBudget::new(1_000));
    let origin = Cell([13, 3, 13]);
    let members: Vec<_> = crate::structure::cells(origin, Cell([5, 3, 5]))
        .map(|cell| Voxel { cell, material_id: if cell.0[1] == origin.0[1] { STONE } else { SAND } })
        .collect();
    world.initial_stock.add(Stock::from_voxels(&members));
    let mut source_blocks = BTreeSet::new();
    for &voxel in &members {
        world.terrain.insert(voxel);
        source_blocks.insert(voxel.cell.block());
    }
    world.refresh_terrain_colliders(source_blocks.into_iter());
    world.queue_fixture(QueuedFragment {
        members, detached_step: 0, distance_squared: 0, overload_started: false, geometry: None,
    });
    world.take_changes();
    world
}

#[cfg(test)]
#[test]
fn settled_body_returns_once_on_loose_ground_and_preserves_every_material() {
    for loose_support in [false, true] {
        let mut world = if loose_support { World::rubble_return_fixture() } else { return_fixture(false) };
        let initial_loose = world.rubble.ground.len();
        let mut body_identity = None;
        let mut supported = false;
        let mut return_step = None;
        let mut returns = 0;
        let mut releases = 0;
        let mut final_report = StepReport::default();
        for _ in 0..600 {
            let report = world.step();
            assert!(report.work_units <= report.work_budget_units, "step {}", report.step);
            assert_eq!(report.implicit_lost_cells_total, 0, "step {}", report.step);
            for row in &report.material_balance {
                let held = [row.fixed, row.loose, row.bodies, row.flight, row.direct_removed, row.unspawned, row.implicit_lost];
                assert_eq!(
                    row.initial.cells, held.iter().map(|count| count.cells).sum::<usize>(),
                    "step {} material {}", report.step, row.material_id,
                );
                let total_mass = held.iter().map(|count| count.mass_kg).sum::<f64>();
                assert!((row.initial.mass_kg - total_mass).abs() < 1e-8);
            }
            if body_identity.is_none() && report.released_bodies != 0 {
                let [body] = world.bodies.as_slice() else { panic!("expected exactly one released body"); };
                body_identity = Some((body.id, body.handle));
            }
            if let Some(rigid) = body_identity.and_then(|(_, handle)| world.physics.bodies.get(handle)) {
                let below = grid_cell_at(rigid.translation() + Vector::splat(CELL_SIZE * 0.5)).offset(1, -1);
                let occupied_support = if loose_support {
                    !world.terrain.contains(below) && world.rubble.ground.material(below).is_some()
                } else {
                    world.terrain.contains(below)
                };
                supported |= occupied_support && support_contacts(&world.physics, rigid.colliders()[0]).next().is_some();
            }
            releases += report.released_bodies;
            for transfer in &report.return_transfers {
                assert_eq!(Some(transfer.body_id), body_identity.map(|(id, _)| id));
                assert_eq!(transfer.before_cells, BODY_CELLS);
                assert_eq!(transfer.terrain_cells, if loose_support { 0 } else { BODY_CELLS });
                assert_eq!(transfer.particle_cells, if loose_support { BODY_CELLS } else { 0 });
                assert_eq!(transfer.removed_cells, 0);
                assert_eq!(report.return_rubble_cells, if loose_support { BODY_CELLS } else { 0 });
                assert_eq!(report.return_rubble_bodies, usize::from(loose_support));
                assert!(return_step.replace(report.step).is_none());
                returns += 1;
            }
            final_report = report;
            if return_step.is_some_and(|step| final_report.step >= step + 120)
                && final_report.flight_packets == 0 && final_report.loose_active_cells == 0
            {
                break;
            }
        }
        assert!(supported, "no contact with intended support, loose={loose_support}");
        assert_eq!(returns, 1, "loose={loose_support}");
        assert_eq!(releases, 1, "there must be no release after the first returning body");
        assert!(world.bodies.is_empty());
        assert_eq!(final_report.flight_packets, 0);
        assert_eq!(final_report.loose_active_cells, 0);
        assert_eq!(final_report.loose_cells, if loose_support { initial_loose + BODY_CELLS } else { 0 });
        println!(
            "I loose_support={loose_support} releases={releases} returns={returns} return_step={} end={} fixed_return_cells={} loose_cells={} hash={}",
            return_step.unwrap(), final_report.step, if loose_support { 0 } else { BODY_CELLS },
            final_report.loose_cells, world.state_hash(),
        );
    }
}

#[cfg(test)]
#[test]
fn return_footprint_invalidates_pending_raster_when_loose_occupancy_changes() {
    let mut world = World::rubble_return_fixture();
    assert_eq!(world.step().released_bodies, 1);
    let body = &mut world.bodies[0];
    world.physics.bodies[body.handle].sleep();
    body.sleeping_since = Some(0);
    world.step = RETURN_AFTER_STEPS + 1;
    let batch = world.begin_retirement(6_000).expect("prepared retirement candidate");
    let remote = Cell([200, 1, 200]);
    world.rubble.ground.insert(remote, SAND);
    world.note_loose_change(remote);
    assert!(world.retirement_batch_valid(&batch));
    let target = grid_cell_at(batch.seed.pose.translation + Vector::splat(CELL_SIZE * 0.5));
    world.rubble.ground.insert(target, SAND);
    world.note_loose_change(target);
    assert!(!world.retirement_batch_valid(&batch));
}

#[cfg(test)]
#[test]
fn return_reserves_distinct_targets_before_its_last_exit_becomes_fixed() {
    let origin = Cell([80, 2, 80]);
    let exit = origin.offset(0, 1);
    let expected = [Cell([81, 1, 80]), Cell([81, 2, 79])];
    for fixed_origin in [false, true] {
        let mut world = World::rubble_return_fixture();
        assert_eq!(world.step().released_bodies, 1);
        let body = &mut world.bodies[0];
        world.physics.bodies[body.handle].sleep();
        body.sleeping_since = Some(0);
        world.step = RETURN_AFTER_STEPS + 1;
        for (wall, _) in neighbors(origin).filter(|(cell, _)| *cell != exit) {
            world.terrain.insert(Voxel { cell: wall, material_id: STONE });
        }
        if fixed_origin {
            world.terrain.insert(Voxel { cell: origin, material_id: STONE });
        }

        let mut batch = world.begin_retirement(6_000).unwrap();
        batch.staged_handles.insert(batch.seed.handle);
        batch.staged_cells.insert(exit);
        if !fixed_origin {
            batch.staged_cells.insert(origin);
        }
        batch.placements.push(PreparedReturn {
            member: batch.seed,
            terrain_stock: Stock::default(),
            rubble: crate::rubble::ReturnBatch::default(),
            deposits: [
                Voxel { cell: origin, material_id: SAND },
                Voxel { cell: origin, material_id: STONE },
            ].into(),
        });
        let complete = (0..100).any(|_| {
            let mut work = WorkBudget::new(2);
            let finished = world.advance_return_deposits(&mut batch, &mut work);
            assert!(work.used() <= 2);
            finished
        });
        assert!(complete);
        assert_eq!(batch.deposit_plan.reserved, BTreeSet::from(expected));
        assert!(world.retirement_batch_valid(&batch));
        world.terrain_revision += 1;
        assert!(!world.retirement_batch_valid(&batch));
        let mut probe = crate::rubble::Rubble::default();
        probe.accept_return_batch(std::mem::take(&mut batch.placements[0].rubble), world.step);
        let planned: Vec<_> = probe.packets(1.0 / 60.0)
            .map(|packet| (grid_cell_at(Vector::from_array(packet.position_m)), packet.material_id))
            .collect();
        assert_eq!(planned, [(expected[0], SAND), (expected[1], STONE)]);
        batch.restart();
        assert!(batch.deposit_plan.reserved.is_empty());
        assert!(batch.deposit_plan.search.is_none());
    }
}
