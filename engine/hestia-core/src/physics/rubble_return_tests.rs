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
fn read_raster_dependencies(world: &World, batch: &mut RetirementBatch) {
    let index = world.bodies.iter().position(|body| body.handle == batch.seed.handle).unwrap();
    let body = &world.bodies[index];
    let blockers = world.retirement_blockers(index, |_| false);
    batch.raster.set_body_read_context(body.handle.into_raw_parts(), batch.current);
    batch.raster.advance_with_rubble(
        &body.members,
        &body.released_faces,
        body.origin,
        batch.seed.pose,
        &world.terrain,
        &batch.staged_cells,
        &world.rubble.ground,
        &blockers,
        &mut WorkBudget::new(1_000_000),
    ).expect("fixture raster completes");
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
    let mut batch = world.begin_retirement(6_000).expect("prepared retirement candidate");
    read_raster_dependencies(&world, &mut batch);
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
fn return_footprint_reopens_for_a_new_local_fixed_cell_after_raster_starts() {
    let mut world = return_fixture(false);
    assert_eq!(world.step().released_bodies, 1);
    let body = &mut world.bodies[0];
    world.physics.bodies[body.handle].sleep();
    body.sleeping_since = Some(0);
    world.step = RETURN_AFTER_STEPS + 1;
    let mut batch = world.begin_retirement(6_000).unwrap();
    read_raster_dependencies(&world, &mut batch);
    let target = grid_cell_at(batch.seed.pose.translation + Vector::splat(CELL_SIZE * 0.5));

    world.terrain.insert(Voxel { cell: target, material_id: STONE });
    assert!(!world.retirement_batch_valid(&batch));
    let next = world.begin_retirement(6_000).unwrap();
    assert!(world.retirement_batch_valid(&next));
}

#[cfg(test)]
#[test]
fn fixed_return_with_32768_cells_completes_under_the_work_budget() {
    let origin = Cell([16, 1, 16]);
    let mut terrain = Terrain::default();
    for cell in crate::structure::cells(origin.offset(1, -1), Cell([64, 1, 64])) {
        terrain.insert_ground(Voxel { cell, material_id: STONE });
    }
    let mut world = WorldLoader::new(
        WorldConfig { terrain: TerrainKind::Sprengplatz, seed: sprengplatz::DEFAULT_SEED, haufen_count: 0 },
        terrain, None, false, now_ms(),
    ).complete().unwrap();
    let members: Vec<_> = crate::structure::cells(Cell([0; 3]), Cell([64, 8, 64]))
        .map(|cell| Voxel { cell, material_id: STONE }).collect();
    world.initial_stock.add(Stock::from_voxels(&members));
    let handle = world.insert_fragment(
        PreparedFragment::new(&members), members,
        Pose::from_translation(local_meters(origin, WORLD_ORIGIN)), Vector::ZERO,
    );
    world.step();
    world.physics.bodies[handle].sleep();
    world.bodies[0].sleeping_since = Some(0);
    world.step = RETURN_AFTER_STEPS + 1;
    world.take_changes();
    assert!(!world.rubble.ground.has_landing_columns());

    let mut peak_work = 0;
    for _ in 0..512 {
        let report = world.step();
        peak_work = peak_work.max(report.work_units);
        assert!(report.work_units <= 6_000);
        assert_eq!(report.initial_cells, report.terrain_cells + report.body_cells);
        if let Some(transfer) = report.return_transfer {
            assert_eq!(transfer.terrain_cells, 32_768);
            assert_eq!(transfer.particle_cells, 0);
            assert_eq!(report.body_cells, 0);
            assert!((1..=6_000).contains(&report.return_commit_demand_units));
            println!("32768 fixed return: step={} commit_units={} peak_work={peak_work}",
                report.step, report.return_commit_demand_units);
            return;
        }
    }
    panic!("32768 cells did not finish their fixed return");
}

#[cfg(test)]
#[test]
fn prepared_fixed_return_waits_for_a_flying_packet_to_clear_its_cell() {
    let mut world = return_fixture(false);
    assert_eq!(world.step().released_bodies, 1);
    for _ in 0..20 {
        assert_eq!(world.step().returned_bodies, 0);
    }
    let body = &mut world.bodies[0];
    world.physics.bodies[body.handle].sleep();
    body.sleeping_since = Some(0);
    world.step = RETURN_AFTER_STEPS + 1;
    let raster = retirement::Rasterization::default().advance_with_rubble(
        &body.members, &body.released_faces, body.origin, *world.physics.bodies[body.handle].position(),
        &world.terrain, &HashSet::new(), &world.rubble.ground, &[], &mut WorkBudget::new(6_000),
    ).unwrap();
    assert_eq!(raster.terrain.len(), BODY_CELLS);
    let cell = raster.terrain[BODY_CELLS / 2].cell;
    let location = local_meters(cell, WORLD_ORIGIN) + Vector::splat(CELL_SIZE * 0.5);
    let dt = world.physics.integration_parameters.dt;
    world.rubble.launch(SAND, 1, location.to_array(), [30., 0., 0.], dt, 0);
    world.initial_stock.add(Stock::from_material(SAND, 1));

    let ready = (0..100).any(|_| {
        let mut work = WorkBudget::new(6_000);
        let mut report = StepReport::default();
        world.advance_retirement(&mut work, 6_000, &mut report);
        assert_eq!(report.returned_bodies, 0);
        world.retirement_batch.as_ref().is_some_and(|batch| {
            !batch.prepared_shapes.is_empty() && batch.changed_blocks.is_empty() && batch.pending_seams.is_empty()
        })
    });
    assert!(ready);
    assert!(!world.terrain.contains(cell));
    assert!(world.rubble.flight_footprint().contains(cell));

    let terrain = &world.terrain;
    for step in 1..=4 {
        world.rubble.advance(step, 0, [0; 3], |cell| terrain.contains(cell), |_| 1_000_000, 32, |_| {});
    }
    // Queuing the neighborhood alone does not change any prepared cell.
    let prepared = world.retirement_batch.as_ref().unwrap().prepared_shapes.len();
    assert!(world.queued_blocks.insert(cell.block()));
    let mut pending = StepReport::default();
    world.advance_retirement(&mut WorkBudget::new(6_000), 6_000, &mut pending);
    assert_eq!(pending.returned_bodies, 0);
    assert_eq!(pending.retirement_preparations_discarded, 0);
    assert_eq!(world.retirement_batch.as_ref().unwrap().prepared_shapes.len(), prepared);
    assert!(world.queued_blocks.remove(&cell.block()));
    let mut report = StepReport::default();
    world.advance_retirement(&mut WorkBudget::new(6_000), 6_000, &mut report);
    assert_eq!(report.returned_bodies, 1);
    assert!(world.terrain.contains(cell));
    assert_eq!(world.rubble.particle_cells(), 1);
}

#[cfg(test)]
#[test]
fn sleeping_bodies_embedded_in_two_fixed_layers_return_all_350_cells() {
    let mut terrain = Terrain::default();
    for cell in crate::structure::cells(Cell([0, 0, 0]), Cell([48, 2, 48])) {
        terrain.insert_ground(Voxel { cell, material_id: STONE });
    }
    let config = WorldConfig { terrain: TerrainKind::Sprengplatz, seed: 1, haufen_count: 0 };
    let mut world = World::from_terrain(config, terrain, None).unwrap();
    for origin in [Cell([8, 1, 8]), Cell([8, 0, 26])] {
        let members: Vec<_> = crate::structure::cells(origin, Cell([25, 1, 7]))
            .map(|cell| Voxel { cell, material_id: SAND }).collect();
        assert!(members.iter().all(|member| world.terrain.material_at(member.cell) == Some(STONE)));
        world.initial_stock.add(Stock::from_voxels(&members));
        let handle = world.insert_fragment(PreparedFragment::new(&members), members,
            Pose::from_translation(local_meters(origin, WORLD_ORIGIN)), Vector::ZERO);
        world.physics.bodies[handle].sleep();
        world.bodies.last_mut().unwrap().sleeping_since = Some(0);
    }
    world.take_changes();
    let mut returned = 0;
    for _ in 1..=300 {
        let report = world.step();
        super::material_balance::assert_conserved(&report);
        assert!(report.work_units <= report.work_available_units && report.work_available_units <= 6000);
        assert_eq!(report.implicit_lost_cells_total, 0);
        assert_eq!(report.direct_removed_cells_total, 0);
        returned += report.returned_bodies;
        world.take_changes();
        if report.body_count == 0 && report.flight_packets == 0 && report.loose_active_cells == 0 {
            assert_eq!(returned, 2);
            let stock = &report.material_balance[usize::from(SAND)];
            assert_eq!(stock.fixed.cells + stock.loose.cells, 350);
            let mut placed = 0;
            for cell in crate::structure::cells(Cell([0, 0, 0]), Cell([48, 32, 48])) {
                let fixed = world.terrain.material_at(cell);
                let loose = world.rubble.ground.material(cell);
                assert!(fixed.is_none() || loose.is_none());
                if cell.0[1] < 2 { assert_eq!(fixed, Some(STONE)); }
                placed += usize::from(fixed == Some(SAND) || loose == Some(SAND));
            }
            assert_eq!(placed, 350);
            eprintln!("embedded return: 2 bodies, 350 initially overlapping cells; step={}, fixed={}, loose={}, lost=0",
                report.step, stock.fixed.cells, stock.loose.cells);
            return;
        }
    }
    panic!("embedded bodies did not finish their return within 300 steps");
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
        batch.staged_handles.insert(batch.seed.handle, 0);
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
        assert!(world.retirement_batch_valid(&batch));
        world.terrain.insert(Voxel { cell: expected[0], material_id: STONE });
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

#[cfg(test)]
fn flat_floor_world() -> World {
    let mut terrain = Terrain::default();
    for z in 8..24 {
        for x in 8..28 {
            terrain.insert_ground(Voxel { cell: Cell([x, 0, z]), material_id: STONE });
            terrain.insert_ground(Voxel { cell: Cell([x, 1, z]), material_id: STONE });
        }
    }
    WorldLoader::new(
        WorldConfig { terrain: TerrainKind::Sprengplatz, seed: sprengplatz::DEFAULT_SEED, haufen_count: 0 },
        terrain,
        None,
        false,
        now_ms(),
    ).complete().unwrap()
}

#[cfg(test)]
#[test]
fn overhanging_sleeping_plank_retires_with_higher_min_support_in_small_batch() {
    let mut world = flat_floor_world();
    // Raise a small pedestal at x = 15..18, z = 14..17, y = 2..4 (top at y = 4).
    let pedestal_cells: Vec<_> = crate::structure::cells(Cell([15, 2, 14]), Cell([3, 2, 3])).collect();
    let mut pedestal_blocks = BTreeSet::new();
    for cell in &pedestal_cells {
        let voxel = Voxel { cell: *cell, material_id: STONE };
        world.terrain.insert_ground(voxel);
        world.initial_stock.add(Stock::from_material(STONE, 1));
        pedestal_blocks.insert(cell.block());
    }
    world.refresh_terrain_colliders(pedestal_blocks.into_iter());

    // Support block rests on pedestal at y = 4..7 (mins.y = 4 * CELL_SIZE).
    let support_origin = Cell([15, 4, 14]);
    let support_members: Vec<_> = crate::structure::cells(support_origin, Cell([3, 3, 3]))
        .map(|cell| Voxel { cell, material_id: STONE })
        .collect();
    world.initial_stock.add(Stock::from_voxels(&support_members));
    let support = world.insert_fragment(
        PreparedFragment::new(&support_members),
        support_members,
        Pose::from_translation(local_meters(support_origin, WORLD_ORIGIN)),
        Vector::ZERO,
    );

    // Overhanging plank rests on the support block at y = 7..9 with a hanging lip
    // reaching down to y = 3..7 at x = 12 (mins.y = 3 * CELL_SIZE < support mins.y),
    // keeping 1 cell clearance above the y = 1 floor and 2 cells clear of the pedestal.
    let plank_origin = Cell([12, 3, 14]);
    let mut plank_members: Vec<_> = crate::structure::cells(Cell([12, 7, 14]), Cell([8, 2, 3]))
        .chain(crate::structure::cells(plank_origin, Cell([1, 4, 3])))
        .map(|cell| Voxel { cell, material_id: STONE })
        .collect();
    plank_members.sort_by_key(|v| v.cell);
    plank_members.dedup_by_key(|v| v.cell);
    world.initial_stock.add(Stock::from_voxels(&plank_members));
    let plank = world.insert_fragment(
        PreparedFragment::new(&plank_members),
        plank_members,
        Pose::from_translation(local_meters(plank_origin, WORLD_ORIGIN)),
        Vector::ZERO,
    );

    world.physics.step();
    let plank_idx = world.bodies.iter().position(|b| b.handle == plank).unwrap();
    let support_idx = world.bodies.iter().position(|b| b.handle == support).unwrap();
    assert!(!world.rests_on_body(support_idx));
    assert!(world.rests_on_body(plank_idx));

    for handle in [support, plank] {
        world.physics.bodies[handle].sleep();
    }
    world.step = RETURN_AFTER_STEPS;
    for body in &mut world.bodies {
        if body.handle == support || body.handle == plank {
            body.sleeping_since = Some(0);
        }
    }
    let batch = world.begin_retirement(usize::MAX).expect("stack forms retirement batch");
    let handles: Vec<_> = batch.members.iter().map(|m| m.handle).collect();
    assert!(handles.contains(&support) && handles.contains(&plank), "both retire together: {handles:?}");
    let sup_pos = handles.iter().position(|&h| h == support).unwrap();
    let plank_pos = handles.iter().position(|&h| h == plank).unwrap();
    assert!(sup_pos < plank_pos, "support must precede overhanging plank");

    for _ in 0..60 {
        let report = world.step();
        assert!(report.work_units <= report.work_budget_units);
        if !world.bodies.iter().any(|b| b.handle == support || b.handle == plank) {
            break;
        }
    }
    assert!(!world.bodies.iter().any(|b| b.handle == support || b.handle == plank));
}

#[cfg(test)]
#[test]
fn distant_active_loose_rubble_does_not_block_settled_internal_support_only() {
    let mut world = flat_floor_world();
    let bottom_origin = Cell([14, 2, 14]);
    let bottom_members: Vec<_> = crate::structure::cells(bottom_origin, Cell([3, 1, 3]))
        .map(|cell| Voxel { cell, material_id: STONE })
        .collect();
    world.initial_stock.add(Stock::from_voxels(&bottom_members));
    let bottom = world.insert_fragment(
        PreparedFragment::new(&bottom_members),
        bottom_members,
        Pose::from_translation(local_meters(bottom_origin, WORLD_ORIGIN)),
        Vector::ZERO,
    );

    let top_origin = Cell([14, 3, 14]);
    let top_members: Vec<_> = crate::structure::cells(top_origin, Cell([3, 1, 3]))
        .map(|cell| Voxel { cell, material_id: STONE })
        .collect();
    world.initial_stock.add(Stock::from_voxels(&top_members));
    let top = world.insert_fragment(
        PreparedFragment::new(&top_members),
        top_members,
        Pose::from_translation(local_meters(top_origin, WORLD_ORIGIN)),
        Vector::ZERO,
    );

    world.physics.step();
    world.physics.bodies[bottom].sleep();
    world.physics.bodies[top].sleep();

    world.rubble.ground.insert(Cell([100, 1, 100]), SAND);
    world.initial_stock.add(Stock::from_material(SAND, 1));
    assert!(world.rubble.ground.active_len() > 0);

    let top_idx = world.bodies.iter().position(|b| b.handle == top).unwrap();
    assert!(world.settled_internal_support_only(top_idx, &HashSet::from([bottom, top])));
}

#[cfg(test)]
#[test]
fn awake_quiet_supported_body_retires_independently_of_moving_neighbor() {
    let mut world = flat_floor_world();
    let quiet_origin = Cell([12, 2, 14]);
    let quiet_members: Vec<_> = crate::structure::cells(quiet_origin, Cell([3, 2, 3]))
        .map(|cell| Voxel { cell, material_id: STONE })
        .collect();
    world.initial_stock.add(Stock::from_voxels(&quiet_members));
    let quiet_body = world.insert_fragment(
        PreparedFragment::new(&quiet_members),
        quiet_members,
        Pose::from_translation(local_meters(quiet_origin, WORLD_ORIGIN)),
        Vector::ZERO,
    );

    // Adjacent body rests in the same island while rotating gently in place so
    // the island cannot go to sleep in Rapier.
    let moving_origin = Cell([15, 2, 14]);
    let moving_members: Vec<_> = crate::structure::cells(moving_origin, Cell([3, 2, 3]))
        .map(|cell| Voxel { cell, material_id: STONE })
        .collect();
    world.initial_stock.add(Stock::from_voxels(&moving_members));
    let moving_body = world.insert_fragment(
        PreparedFragment::new(&moving_members),
        moving_members,
        Pose::from_translation(local_meters(moving_origin, WORLD_ORIGIN)),
        Vector::ZERO,
    );

    let mut returned_before_sleep = false;
    for step in 0..45u64 {
        if world.physics.bodies.contains(moving_body) {
            let vz = if step % 2 == 0 { 0.25 } else { -0.25 };
            world.physics.bodies[moving_body].set_linvel(Vector::new(0.0, 0.0, vz), true);
        }
        let report = world.step();
        assert!(report.work_units <= report.work_budget_units);
        assert_eq!(report.implicit_lost_cells_total, 0);
        if !world.bodies.iter().any(|b| b.handle == quiet_body) {
            returned_before_sleep = true;
            break;
        }
        assert!(
            !world.physics.bodies[quiet_body].is_sleeping(),
            "quiet body stays awake on shared contact island"
        );
    }
    assert!(returned_before_sleep, "awake quiet supported body must retire within QUIET_RETIRE_AFTER_STEPS");
    assert!(world.bodies.iter().any(|b| b.handle == moving_body), "moving neighbor must remain dynamic");
}

#[cfg(test)]
#[test]
fn creeping_or_unsupported_awake_body_does_not_quiet_retire() {
    let mut world = flat_floor_world();
    // 1. Creeping beam moves slower than MOVING_LINEAR_MPS / MOVING_ANGULAR_RADPS
    //    (0.045 m/s, 0.09 rad/s) yet exceeds 2.5 cm envelope drift before step 18
    //    -> resets quiet_rest_anchor and must stay dynamic.
    let creep_origin = Cell([10, 2, 14]);
    let creep_members: Vec<_> = crate::structure::cells(creep_origin, Cell([6, 2, 3]))
        .map(|cell| Voxel { cell, material_id: STONE })
        .collect();
    world.initial_stock.add(Stock::from_voxels(&creep_members));
    let creep_body = world.insert_fragment(
        PreparedFragment::new(&creep_members),
        creep_members,
        Pose::from_translation(local_meters(creep_origin, WORLD_ORIGIN)),
        Vector::new(0.045, 0.0, 0.0),
    );
    world.physics.bodies[creep_body].set_linear_damping(0.0);
    world.physics.bodies[creep_body].set_angular_damping(0.0);
    let creep_collider = world.physics.bodies[creep_body].colliders()[0];
    world.physics.colliders[creep_collider].set_friction(0.0);
    world.physics.colliders[creep_collider]
        .set_friction_combine_rule(CoefficientCombineRule::Min);
    let creep_start_com_x = world.physics.bodies[creep_body].center_of_mass().x;
    let creep_start_pose = *world.physics.bodies[creep_body].position();
    let creep_size = world.bodies.iter().find(|b| b.handle == creep_body).unwrap().size;

    // 2. Unsupported body high above the floor stays weightless (no contact support)
    //    -> must not quiet-retire mid-air.
    let air_origin = Cell([20, 40, 14]);
    let air_members: Vec<_> = crate::structure::cells(air_origin, Cell([2, 2, 2]))
        .map(|cell| Voxel { cell, material_id: STONE })
        .collect();
    world.initial_stock.add(Stock::from_voxels(&air_members));
    let air_body = world.insert_fragment(
        PreparedFragment::new(&air_members),
        air_members,
        Pose::from_translation(local_meters(air_origin, WORLD_ORIGIN)),
        Vector::ZERO,
    );
    world.physics.bodies[air_body].set_gravity_scale(0.0, true);

    let mut had_support = false;
    for _ in 0..45 {
        if world.physics.bodies.contains(creep_body) {
            world.physics.bodies[creep_body].set_linvel(Vector::new(0.045, 0.0, 0.0), true);
            world.physics.bodies[creep_body].set_angvel(Vector::new(0.0, 0.09, 0.0), true);
        }
        if world.physics.bodies.contains(air_body) {
            world.physics.bodies[air_body].set_linvel(Vector::new(0.0, -0.01, 0.0), true);
            world.physics.bodies[air_body].wake_up(true);
        }
        let report = world.step();
        assert!(report.work_units <= report.work_budget_units);
        had_support |= support_contacts(&world.physics, creep_collider)
            .any(|c| world.physics.colliders.contains(c));
        let air_state = world.bodies.iter().find(|b| b.handle == air_body).unwrap();
        assert!(air_state.quiet_rest_since.is_none(), "unsupported body must not start quiet_rest_since");
    }
    assert!(world.bodies.iter().any(|b| b.handle == creep_body), "creeping body must not freeze");
    assert!(had_support, "creeping body stayed supported on floor");
    assert!(
        world.physics.bodies[creep_body].center_of_mass().x - creep_start_com_x > 0.025,
        "creeping body COM actually displaced"
    );
    assert!(
        pose_delta_mm_per_second(
            creep_start_pose,
            *world.physics.bodies[creep_body].position(),
            creep_size,
        ) > QUIET_RETIRE_ANCHOR_DRIFT_MM_PER_SEC,
        "creeping body exceeded quiet anchor drift"
    );
    assert!(world.bodies.iter().any(|b| b.handle == air_body), "unsupported body must not freeze");
}

#[cfg(test)]
#[test]
fn retirement_prefers_urgent_and_rubble_free_over_backoff_lower_body() {
    let mut world = flat_floor_world();
    // Make sure three separated bodies are well outside PACK_RADIUS (> 2.0 m apart).
    // Low body (y=2..4) at x=10, Middle urgent/rubble-free body (y=4..6 on pedestal) at x=40,
    // Fresh non-backoff body (y=3..5) at x=70.
    // First put a pedestal at x=40..42, z=14..16, y=2..4 so middle sits higher (mins.y = 4) than low (mins.y = 2).
    let mut extra_blocks = BTreeSet::new();
    for x in 38..74 {
        for z in 12..18 {
            for y in 0..2 {
                let voxel = Voxel { cell: Cell([x, y, z]), material_id: STONE };
                world.terrain.insert_ground(voxel);
                world.initial_stock.add(Stock::from_material(STONE, 1));
                extra_blocks.insert(voxel.cell.block());
            }
        }
    }
    for cell in crate::structure::cells(Cell([40, 2, 14]), Cell([2, 2, 2])) {
        let voxel = Voxel { cell, material_id: STONE };
        world.terrain.insert_ground(voxel);
        world.initial_stock.add(Stock::from_material(STONE, 1));
        extra_blocks.insert(voxel.cell.block());
    }
    world.refresh_terrain_colliders(extra_blocks.into_iter());

    let insert_box = |w: &mut World, origin: Cell| {
        let members: Vec<_> = crate::structure::cells(origin, Cell([2, 2, 2]))
            .map(|cell| Voxel { cell, material_id: STONE })
            .collect();
        w.initial_stock.add(Stock::from_voxels(&members));
        w.insert_fragment(
            PreparedFragment::new(&members),
            members,
            Pose::from_translation(local_meters(origin, WORLD_ORIGIN)),
            Vector::ZERO,
        )
    };
    let low = insert_box(&mut world, Cell([10, 2, 14]));
    let middle_urgent = insert_box(&mut world, Cell([40, 4, 14]));
    let high_clean = insert_box(&mut world, Cell([70, 2, 14]));

    world.physics.step();
    world.step = 50;
    for handle in [low, middle_urgent, high_clean] {
        world.physics.bodies[handle].sleep();
    }
    // low: fresh (age 12), in backoff -> should be skipped while others are ready
    // high_clean: fresh (age 12), not urgent, clean
    // middle_urgent: age 40 (>= 30 urgent) -> wins over both even at higher y!
    world.bodies.iter_mut().find(|b| b.handle == low).unwrap().sleeping_since = Some(38);
    world.bodies.iter_mut().find(|b| b.handle == low).unwrap().retirement_retry_after = 55;
    world.bodies.iter_mut().find(|b| b.handle == middle_urgent).unwrap().sleeping_since = Some(10);
    world.bodies.iter_mut().find(|b| b.handle == high_clean).unwrap().sleeping_since = Some(38);

    let batch = world.begin_retirement(usize::MAX).expect("selects urgent candidate");
    assert_eq!(batch.seed.handle, middle_urgent);

    // Clear urgent age so both middle_urgent (now near active rubble) and low (in backoff)
    // lose to high_clean (rubble-free, non-backoff).
    world.bodies.iter_mut().find(|b| b.handle == middle_urgent).unwrap().sleeping_since = Some(38);
    world.rubble.ground.insert(Cell([40, 6, 14]), SAND);
    world.initial_stock.add(Stock::from_material(SAND, 1));
    let batch2 = world.begin_retirement(usize::MAX).expect("selects clean non-backoff candidate");
    assert_eq!(batch2.seed.handle, high_clean);
}

#[cfg(test)]
#[test]
fn blocked_retirement_batch_yields_to_unblocked_sleeping_body() {
    let mut world = flat_floor_world();
    let mut extra_blocks = BTreeSet::new();
    for x in 38..48 {
        for z in 8..18 {
            for y in 0..2 {
                let voxel = Voxel { cell: Cell([x, y, z]), material_id: STONE };
                world.terrain.insert_ground(voxel);
                world.initial_stock.add(Stock::from_material(STONE, 1));
                extra_blocks.insert(voxel.cell.block());
            }
        }
    }
    world.refresh_terrain_colliders(extra_blocks.into_iter());

    let insert_box = |w: &mut World, origin: Cell| {
        let members: Vec<_> = crate::structure::cells(origin, Cell([3, 3, 3]))
            .map(|cell| Voxel { cell, material_id: STONE })
            .collect();
        w.initial_stock.add(Stock::from_voxels(&members));
        w.insert_fragment(
            PreparedFragment::new(&members),
            members,
            Pose::from_translation(local_meters(origin, WORLD_ORIGIN)),
            Vector::ZERO,
        )
    };
    let blocked_body = insert_box(&mut world, Cell([9, 2, 10]));
    let free_body = insert_box(&mut world, Cell([40, 2, 10]));

    world.physics.step();
    world.physics.bodies[blocked_body].sleep();
    world.step = 20;
    world.bodies.iter_mut().find(|b| b.handle == blocked_body).unwrap().sleeping_since = Some(0);

    let mut report = StepReport { step: world.step, ..StepReport::default() };
    world.return_debris(&mut WorkBudget::new(10), 6_000, &mut report);
    assert_eq!(
        world.retirement_batch.as_ref().map(|batch| batch.seed.handle),
        Some(blocked_body),
    );

    world.physics.bodies[free_body].sleep();
    world.bodies.iter_mut().find(|b| b.handle == free_body).unwrap().sleeping_since = Some(0);
    world.queued_blocks.insert(Cell([0, 0, 0]));

    world.step = 21;
    let mut first_yield_report = StepReport { step: world.step, ..StepReport::default() };
    world.return_debris(&mut WorkBudget::new(6_000), 6_000, &mut first_yield_report);
    assert_eq!(first_yield_report.retirement_preparations_discarded, 1);
    assert_eq!(first_yield_report.retirement_discards_by_reason.terrain, 1);
    for step in 22..26 {
        if !world.bodies.iter().any(|b| b.handle == free_body) {
            break;
        }
        world.step = step;
        let mut step_report = StepReport { step, ..StepReport::default() };
        world.return_debris(&mut WorkBudget::new(6_000), 6_000, &mut step_report);
    }
    assert!(!world.bodies.iter().any(|b| b.handle == free_body), "unblocked body must retire promptly");
    assert!(world.bodies.iter().any(|b| b.handle == blocked_body), "blocked body stays dynamic");
}

#[cfg(test)]
#[test]
fn aging_sleeping_bodies_receive_expanded_return_budget_under_competing_damage() {
    let mut world = flat_floor_world();
    let origin = Cell([10, 2, 10]);
    let members: Vec<_> = crate::structure::cells(origin, Cell([10, 6, 10]))
        .map(|cell| Voxel { cell, material_id: STONE })
        .collect();
    world.initial_stock.add(Stock::from_voxels(&members));
    let aged_body = world.insert_fragment(
        PreparedFragment::new(&members),
        members,
        Pose::from_translation(local_meters(origin, WORLD_ORIGIN)),
        Vector::ZERO,
    );
    world.physics.step();
    world.physics.bodies[aged_body].sleep();
    world.step = 45;
    world.bodies.iter_mut().find(|b| b.handle == aged_body).unwrap().sleeping_since = Some(0);

    // Queue competing damage away from `aged_body` (x=100) so `competing_damage`
    // is true while `aged_body` remains eligible and aged >= 24 steps.
    let detached_cell = Cell([100, 10, 100]);
    world.terrain.insert(Voxel { cell: detached_cell, material_id: STONE });
    world.initial_stock.add(Stock::from_material(STONE, 1));
    world.queue_fixture(QueuedFragment {
        members: vec![Voxel { cell: detached_cell, material_id: STONE }],
        detached_step: world.step,
        distance_squared: 100,
        overload_started: false,
        geometry: None,
    });
    // Also place a distant queued edit so competing_damage stays true before/during retirement.
    world.submit(Edit::Cut { cell: [120, 10, 120] });

    let report = world.step();
    assert!(report.work_units <= report.work_available_units && report.work_available_units <= 6_000);
    assert!(
        report.return_work_units > report.work_available_units / 6,
        "aged body under competing_damage should receive > 1/6 reserve (got {} of {})",
        report.return_work_units,
        report.work_available_units,
    );
    super::material_balance::assert_conserved(&report);
}

#[cfg(test)]
#[test]
fn discard_backoff_enforces_cooldown_and_escalates_on_repeat() {
    let mut world = flat_floor_world();
    let origin = Cell([10, 2, 10]);
    let members: Vec<_> = crate::structure::cells(origin, Cell([2, 2, 2]))
        .map(|cell| Voxel { cell, material_id: STONE })
        .collect();
    world.initial_stock.add(Stock::from_voxels(&members));
    let handle = world.insert_fragment(
        PreparedFragment::new(&members),
        members,
        Pose::from_translation(local_meters(origin, WORLD_ORIGIN)),
        Vector::ZERO,
    );
    world.physics.step();
    world.physics.bodies[handle].sleep();
    world.step = 20;
    world.bodies[0].sleeping_since = Some(0);
    let impacted = HashSet::new();

    assert!(world.body_eligible_for_retirement(&world.bodies[0], 6_000, &impacted));
    let member = SleepingMember {
        id: world.bodies[0].id,
        handle,
        pose: *world.physics.bodies[handle].position(),
        size: world.bodies[0].size,
        sleeping: true,
    };
    world.apply_retirement_discard_backoff(&[member], RetirementDiscardReason::NeighborMovedOrWoken);
    assert_eq!(world.bodies[0].retirement_discard_streak, 1);
    assert_eq!(world.bodies[0].retirement_retry_after, 20 + RETIREMENT_DISCARD_BACKOFF_STEPS);

    world.step = 20 + RETIREMENT_DISCARD_BACKOFF_STEPS - 1;
    assert!(!world.body_eligible_for_retirement(&world.bodies[0], 6_000, &impacted));
    world.step = 20 + RETIREMENT_DISCARD_BACKOFF_STEPS;
    assert!(world.body_eligible_for_retirement(&world.bodies[0], 6_000, &impacted));

    world.apply_retirement_discard_backoff(&[member], RetirementDiscardReason::NeighborMovedOrWoken);
    assert_eq!(world.bodies[0].retirement_discard_streak, 2);
    assert_eq!(
        world.bodies[0].retirement_retry_after,
        20 + RETIREMENT_DISCARD_BACKOFF_STEPS * 3,
    );
    world.step = 20 + RETIREMENT_DISCARD_BACKOFF_STEPS * 3 - 1;
    assert!(!world.body_eligible_for_retirement(&world.bodies[0], 6_000, &impacted));
    world.step = 20 + RETIREMENT_DISCARD_BACKOFF_STEPS * 3;
    assert!(world.body_eligible_for_retirement(&world.bodies[0], 6_000, &impacted));

    // Waking and actually moving clears the discard streak and cooldown.
    world.physics.wake_up(handle, true);
    world.physics.bodies[handle].set_linvel(Vector::new(1.0, 0.0, 0.0), true);
    let _ = world.step();
    assert_eq!(world.bodies[0].retirement_discard_streak, 0);
    assert_eq!(world.bodies[0].retirement_retry_after, 0);
}

#[cfg(test)]
#[test]
fn away_from_queued_terrain_ignores_distant_detached_cells_in_same_block() {
    let mut world = World::landscape_loader(1, Terrain::default(), false, now_ms()).complete().unwrap();
    let min = local_meters(Cell([4, 2, 4]), WORLD_ORIGIN);
    let max = local_meters(Cell([6, 4, 6]), WORLD_ORIGIN) + Vector::splat(CELL_SIZE);
    assert!(world.away_from_queued_terrain(min, max));

    // Wait cell in the same block (by = 0) at y = 14 must not block floor body at y = 2..4.
    let roof = Cell([5, 14, 5]);
    world.damage.remember_waiting(roof, 1);
    assert!(world.away_from_queued_terrain(min, max));

    // A waiting cell within 1 cell (y = 5) in the same block must block retirement.
    let adjacent = Cell([5, 5, 5]);
    world.damage.remember_waiting(adjacent, 1);
    assert!(!world.away_from_queued_terrain(min, max));
}
