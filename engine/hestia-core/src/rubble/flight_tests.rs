use std::time::{Duration, Instant};

use super::*;
use crate::material::{SAND, STONE, cell_mass};

const DT: f32 = 1.0 / 60.0;
fn advance(
    rubble: &mut Rubble,
    step: u64,
    budget: usize,
    solid: impl Fn(Cell) -> bool,
    emit: impl FnMut(RubbleChange),
) -> usize {
    rubble.advance(step, 0, fixed_acceleration([0., -9.81, 0.], DT), solid,
        |id| crate::material::material(id).repose_slope_squared_ppm().unwrap(), budget, emit)
}

#[test]
fn flight_and_return_place_on_supported_cells_during_other_searches() {
    let mut rubble = Rubble::default();
    rubble.queue_deposit(SAND, 1, Cell([-32, 0, 0]), 0);
    let floor_cell = Cell([0, 0, 0]);
    let return_cell = Cell([3, 0, 0]);
    let mut batch = ReturnBatch::default();
    batch.push(crate::retirement::RubbleReturn::Deposit(crate::structure::Voxel {
        cell: return_cell, material_id: STONE,
    }));
    rubble.accept_return_batch(batch, 0);
    rubble.launch(STONE, 1, [0.0625, 0.0625, 0.0625], [0., -40., 0.], DT, 0);

    let mut placements = Vec::new();
    let spent = advance(&mut rubble, 1, 6, |cell| cell.0[0] < -1, |change| {
        if let RubbleChange::Deposited { cell, material_id } = change {
            placements.push((cell, material_id));
        }
    });
    assert!(spent <= 6);
    assert_eq!(placements, [(return_cell, STONE), (floor_cell, STONE)]);
    assert_eq!(rubble.ground.len(), 2);
    assert_eq!(rubble.particle_cells(), 1);
    assert_eq!(rubble.flight_stock()[SAND as usize], 1);
    assert_eq!(rubble.flight_stock()[STONE as usize], 0);
}

#[test]
fn enclosed_packet_reaches_the_nearest_free_cells_after_120_steps() {
    let mut rubble = Rubble::default();
    let origin = Cell([0, 0, 0]);
    let solid = |Cell([x, y, z])| x.abs() + y.abs() + z.abs() <= 1;
    rubble.queue_deposit(SAND, 3, origin, 0);
    let mut events = Vec::new();
    for step in 1..=300 {
        let used = advance(&mut rubble, step, 64, solid, |change| {
            if let RubbleChange::EmergencyDeposit { cell, material_id } = change {
                assert!(step >= 120 && !solid(cell));
                assert_eq!(material_id, SAND);
                events.push(cell);
            }
        });
        assert!(used <= 64);
        assert_eq!(rubble.flight_stock()[SAND as usize] + rubble.ground.material_counts()[SAND as usize], 3);
        if step < 120 { assert_eq!(rubble.particle_cells(), 3); }
        if rubble.particle_cells() == 0 { break; }
    }
    assert_eq!(events, [Cell([-2, 0, 0]), Cell([-1, 0, -1]), Cell([-1, 0, 1])]);
    assert_eq!(rubble.particle_cells(), 0);
}

#[test]
fn same_step_landing_defers_excess_without_losing_cells() {
    let mut rubble = Rubble::default();
    let initial = 3_001;
    for x in 0..initial {
        let position = metres(center(Cell([i32::try_from(x).unwrap(), 0, 0])));
        rubble.launch(STONE, 1, position, [0., -40., 0.], DT, 0);
    }

    let spent = advance(&mut rubble, 1, 6_000, |_| false, |_| {});
    assert_eq!(spent, 6_000);
    assert_eq!(rubble.ground.len(), 3_000);
    assert_eq!(rubble.flight_stock()[STONE as usize], 1);
    assert_eq!(rubble.particle_cells(), 1);

    let spent = advance(&mut rubble, 2, 6_000, |_| false, |_| {});
    assert!(spent <= 6_000);
    assert_eq!(rubble.ground.len(), initial);
    assert_eq!(rubble.particle_cells(), 0);
}

#[test]
fn flight_cannot_tunnel_through_a_single_cell_wall() {
    let mut rubble = Rubble::default();
    rubble.launch(STONE, 2, [0.0625, 0.5625, 0.0625], [900., 0., 0.], DT, 0);
    for step in 1..=4 {
        advance(&mut rubble, step, 1, |cell| cell.0[0] == 25, |_| {});
    }
    let views: Vec<_> = rubble.packets(DT).collect();
    assert_eq!(views.len(), 1);
    assert!(views[0].waiting);
    assert_eq!(views[0].cell_count, 2);
    assert_eq!(views[0].position_m[0], 24.5 / 8.0);
    assert_eq!(rubble.oldest_packet_wait_steps(9), 5);
}

#[test]
fn flight_finishes_a_long_sweep_in_one_step_with_budget_to_spare() {
    let mut rubble = Rubble::default();
    rubble.launch(STONE, 1, [0.0625, 0.5625, 0.0625], [120., 0., 0.], DT, 0);
    advance(&mut rubble, 1, 16, |_| false, |_| {});
    let [x, y, z] = rubble.packets(DT).next().unwrap().position_m;
    assert!((x - 2.0625).abs() < 1e-6);
    assert!((y - (0.5625 - 9.81 * DT * DT)).abs() < 1e-6);
    assert_eq!(z, 0.0625);
}

#[test]
fn flight_rechecks_a_suspended_cursor_against_new_terrain() {
    let cursor = Cell([8, 4, 0]);
    for loose in [false, true] {
        let mut rubble = Rubble::default();
        rubble.launch(STONE, 1, [0.0625, 0.5625, 0.0625], [120., 0., 0.], DT, 0);
        advance(&mut rubble, 1, 1, |_| false, |_| {});
        let paused = rubble.packets(DT).next().unwrap();
        assert!(!paused.waiting);
        assert_eq!(paused.position_m[0], 1.0625);
        if loose {
            rubble.ground.insert(cursor, SAND);
        }
        advance(&mut rubble, 2, 1, |cell| !loose && cell == cursor, |_| {});
        let landed = rubble.packets(DT).next().unwrap();
        assert!(landed.waiting, "loose={loose}");
        assert_eq!(landed.position_m[0], 0.9375);
        assert_eq!(rubble.flight_stock()[STONE as usize], 1);
    }
}

#[test]
fn flight_starting_inside_fixed_terrain_waits_at_its_start() {
    let mut rubble = Rubble::default();
    let start = [0.0625, 0.5625, 0.0625];
    rubble.launch(STONE, 1, start, [120., 0., 0.], DT, 0);
    advance(&mut rubble, 1, 1, |cell| cell == Cell([0, 4, 0]), |_| {});
    let landed = rubble.packets(DT).next().unwrap();
    assert!(landed.waiting);
    assert_eq!(landed.position_m, start);
}

#[test]
fn moving_packets_hit_loose_ground_and_track_material_counts() {
    let mut rubble = Rubble::default();
    let ground_cell = Cell([0, 0, 0]);
    rubble.ground.insert(ground_cell, SAND);
    rubble.launch(STONE, 1, [0.0625, 0.5625, 0.0625], [0., -40., 0.], DT, 0);
    let mut deposited = Vec::new();
    for step in 1..=300 {
        advance(&mut rubble, step, 1, |_| false, |change| {
            if let RubbleChange::Deposited { cell, material_id } = change {
                deposited.push((cell, material_id));
            }
        });
        if !deposited.is_empty() {
            break;
        }
    }
    // The stone hits the loose sand, runs off the one-cell stack and is
    // published only on the free floor cell reached at the end of its path.
    assert_eq!(deposited.len(), 1);
    let (Cell([x, y, z]), id) = deposited[0];
    assert_eq!((y, id), (0, STONE));
    assert_eq!(x.abs() + z.abs(), 1);
    assert_eq!(rubble.ground.material(ground_cell), Some(SAND));
    assert_eq!(rubble.flight_stock()[STONE as usize], 0);
    assert_eq!(rubble.packet_count(), 0);
}

#[test]
fn floor_escape_only_loses_material_already_below_the_floor() {
    let mut rubble = Rubble::default();
    rubble.launch(STONE, 1, [0.0625, -0.5, 0.0625], [0.; 3], DT, 0);
    rubble.launch(STONE, 1, [0.0625, 0.5625, 0.0625], [0., -40., 0.], DT, 0);
    let mut losses = Vec::new();
    advance(&mut rubble, 1, 64, |_| false, |change| {
        if let RubbleChange::BelowFloor { material_id, cell_count, position_m } = change {
            losses.push((material_id, cell_count, position_m));
        }
    });
    assert_eq!(losses, [(STONE, 1, [0.0625, -0.5, 0.0625])]);
    assert_eq!(rubble.ground.material(Cell([0, 0, 0])), Some(STONE));
}

#[test]
fn flight_hash_covers_pending_motion_and_ages() {
    fn hash(rubble: &Rubble) -> u64 {
        let mut hash = Checksum::default();
        rubble.hash_into(&mut hash);
        hash.raw()
    }
    let mut first = Rubble::default();
    let mut second = Rubble::default();
    for rubble in [&mut first, &mut second] {
        rubble.launch(STONE, 2, [0.0625, 0.5625, 0.0625], [-900., 0., 0.], DT, 0);
    }
    assert_eq!(hash(&first), hash(&second));
    advance(&mut first, 1, 1, |_| false, |_| {});
    assert_ne!(hash(&first), hash(&second));
    advance(&mut second, 1, 1, |_| false, |_| {});
    assert_eq!(hash(&first), hash(&second));
}

#[test]
fn undercut_pile_sags_in_place_without_flight_or_material_loss() {
    let mut rubble = Rubble::default();
    rubble.ground.insert(Cell([0, 1, 0]), STONE);
    rubble.ground.insert(Cell([0, 2, 0]), SAND);
    let mut initial_moves = Vec::new();
    advance(&mut rubble, 1, 256, |cell| cell.0[1] == 0, |change| {
        if let RubbleChange::Moved { from, to, material_id } = change {
            initial_moves.push((from, to, material_id));
        }
    });
    let initial_cells: Vec<_> = [-1, 0].into_iter()
        .flat_map(|x| [-1, 0].into_iter().map(move |z| Cell([x, 0, z])))
        .flat_map(|block| rubble.ground.block_materials(block))
        .collect();
    assert_eq!(initial_cells.len(), 2);
    assert!(initial_cells.contains(&(Cell([0, 1, 0]), STONE)));
    assert!(initial_cells.contains(&(Cell([0, 1, 1]), SAND)));
    assert!(initial_moves.contains(&(Cell([0, 2, 0]), Cell([0, 1, 1]), SAND)));
    assert_eq!(rubble.packet_count(), 0);
    assert_eq!(rubble.ground.active_len(), 0);

    for x in -1..=1 {
        for z in -1..=1 {
            rubble.ground.terrain_changed(Cell([x, 0, z]));
        }
    }
    let solid = |Cell([x, y, z])| y == 0 && (x.abs() > 1 || z.abs() > 1);
    let mut laid = [0; COUNT];
    laid[STONE as usize] = 1;
    laid[SAND as usize] = 1;
    let mut falling = [0; COUNT];
    let mut moves = Vec::new();
    for step in 2..=180 {
        advance(&mut rubble, step, 256, solid, |change| match change {
            RubbleChange::Falling { material_id, .. } => {
                laid[material_id as usize] -= 1;
                falling[material_id as usize] += 1;
            }
            RubbleChange::Deposited { material_id, .. } => laid[material_id as usize] += 1,
            RubbleChange::Moved { from, to, material_id } => moves.push((from, to, material_id)),
            RubbleChange::BelowFloor { .. } => panic!("undercutting crossed the world floor"),
            RubbleChange::EmergencyDeposit { .. } => {}
        });
        for material_id in [STONE, SAND] {
            let id = material_id as usize;
            assert_eq!(laid[id] + rubble.flight_stock()[id], 1, "step={step} material={id}");
        }
        if rubble.packet_count() == 0 && rubble.ground.active_len() == 0 {
            assert_eq!(rubble.ground.len(), 2);
            assert_eq!(rubble.ground.material_counts()[STONE as usize], 1);
            assert_eq!(rubble.ground.material_counts()[SAND as usize], 1);
            assert!(moves.contains(&(Cell([0, 1, 0]), Cell([0, 0, 0]), STONE)));
            assert!(moves.contains(&(Cell([0, 1, 1]), Cell([0, 0, 1]), SAND)));
            assert_eq!(falling[STONE as usize], 0);
            assert_eq!(falling[SAND as usize], 0);
            println!("G native rest={step} loose=2 sags=2 active=0 packets=0");
            return;
        }
    }
    panic!("undercut pile still active after 180 steps");
}

#[test]
#[ignore = "native point-source measurement"]
fn measure_point_source_10000() {
    measure_point_source("D", 10_000, 300);
}

#[test]
#[ignore = "native point-source measurement"]
fn measure_point_source_80000() {
    measure_point_source("D", 80_000, 1_200);
}

#[test]
#[ignore = "native point-source measurement"]
fn measure_point_source_convergence() {
    measure_point_source("C", 10_000, 12_000);
}

fn measure_point_source(check: &str, count: usize, settle_limit: u64) {
    let mut rubble = Rubble::default();
    let mut elapsed = Duration::ZERO;
    let mut last_land = 0_u64;
    let mut total_work = 0;
    let mut peak_work = 0;
    let mut step = 0_u64;
    for current in 1..=60 + settle_limit + 180 {
        step = current;
        let before = Instant::now();
        if step <= 60 {
            let i = step as usize;
            let arrivals = count * i / 60 - count * (i - 1) / 60;
            for chunk in (0..arrivals).step_by(64) {
                rubble.launch(STONE, (arrivals - chunk).min(64) as u32, [0.0625, 5., 0.0625], [0.; 3], DT, step);
            }
        }
        let units = advance(&mut rubble, step, 6_000, |_| false, |_| {});
        elapsed += before.elapsed();
        total_work += units;
        peak_work = peak_work.max(units);
        let source_flying = rubble.packets(DT).any(|packet| !packet.waiting && packet.cell_count > 1);
        if source_flying {
            last_land = step + 1;
        }
        let injected = count * (step as usize).min(60) / 60;
        let flight = rubble.flight_stock()[STONE as usize];
        assert_eq!(rubble.ground.len() + flight, injected);
        assert_eq!((rubble.ground.len() + flight) as f64 * cell_mass(STONE), injected as f64 * cell_mass(STONE));
        assert!(units <= 6_000);
        if step >= 60 && !source_flying
            && (step.saturating_sub(last_land) >= settle_limit
                || (rubble.packet_count() == 0 && rubble.ground.active_len() == 0))
        {
            break;
        }
    }
    let waiting = rubble.packets(DT).filter(|packet| packet.waiting).count();
    let end = if rubble.packet_count() == 0 && rubble.ground.active_len() == 0 { "quiet" } else { "deadline" };
    println!("{check} native cells={count} last_source_landing={last_land} final={step} after_landing={} end={end} loose={} packets={} waiting={waiting} particle_cells={} active={} work={total_work} peak_work={peak_work} measured_ms={:.3}",
        step.saturating_sub(last_land), rubble.ground.len(), rubble.packet_count(), rubble.particle_cells(),
        rubble.ground.active_len(), elapsed.as_secs_f64() * 1_000.0);
    assert_eq!(rubble.ground.len(), count, "cells={count}");
    assert_eq!(rubble.packet_count(), 0, "cells={count}");
    assert_eq!(rubble.ground.active_len(), 0, "cells={count}");
}

#[test]
fn landed_packet_above_floor_does_not_initialize_one_unit_search_stub() {
    let mut rubble = Rubble::default();
    let slope = |id: u8| crate::material::material(id).repose_slope_squared_ppm().unwrap();
    let mut left = 100;
    let cargo = Cargo::new(SAND, 1);
    rubble.add_stock(cargo);
    rubble.land_or_place(
        cargo,
        Cell([2, 3, 2]),
        1,
        0,
        &|Cell([_, y, _])| y == 0,
        &|_| false,
        &slope,
        &mut left,
        &mut |_| {},
    );
    assert_eq!(left, 100);
    assert_eq!(rubble.waiting.items.len(), 1);
    let (waiting, _) = &rubble.waiting.items[0];
    assert!(rubble.ground.fixed_search_revision(&waiting.search).is_none());
    assert!(waiting.search.observed_changes_revision().is_none());
    assert_eq!(rubble.search_work.started, 0);
    assert_eq!(rubble.search_work.discarded, 0);
    assert_eq!(rubble.search_work.discarded_units, 0);

    let mut batch = crate::structure::BlockCellSet::default();
    batch.insert(Cell([2, 3, 2]));
    rubble.ground.queue_fixed_added(batch);
    let mut deposited = Vec::new();
    advance(&mut rubble, 2, 64, |Cell([_, y, _])| y == 0, |change| {
        if let RubbleChange::Deposited { cell, material_id } = change {
            deposited.push((cell, material_id));
        }
    });
    assert_eq!(deposited, [(Cell([2, 1, 2]), SAND)]);
    assert_eq!(rubble.search_work.discarded, 0);
    assert_eq!(rubble.search_work.discarded_units, 0);
}

#[test]
fn interrupted_deposit_search_resumes_at_front_before_later_packets_invalidate_it() {
    let mut rubble = Rubble::default();
    let origin1 = Cell([0, 2, 0]);
    let origin2 = Cell([20, 2, 20]);
    // Open only a narrow tunnel along x = 0..=6, y = 2, z = 0 above a solid y <= 1 floor,
    // and fill x = 0..=5 with settled loose rubble so BFS takes > 6 units to reach [6, 2, 0].
    for x in 0..=5 {
        rubble.ground.insert_settled(Cell([x, 2, 0]), STONE);
    }
    let solid = |Cell([x, y, z]): Cell| {
        if y <= 1 {
            return true;
        }
        let in_tunnel = y == 2 && z == 0 && (0..=6).contains(&x);
        let at_packet2 = Cell([x, y, z]) == origin2;
        !(in_tunnel || at_packet2)
    };
    rubble.queue_deposit(SAND, 1, origin1, 1);
    rubble.queue_deposit(STONE, 1, origin2, 1);

    let mut placements = Vec::new();
    let spent = advance(&mut rubble, 2, 6, solid, |change| {
        if let RubbleChange::Deposited { cell, material_id } = change {
            placements.push((cell, material_id));
        }
    });
    assert_eq!(spent, 6);
    assert!(placements.is_empty());
    assert_eq!(rubble.waiting.items.len(), 2);
    assert_eq!(
        rubble.waiting.items[0].0.origin, origin1,
        "interrupted search must stay at the front of waiting"
    );

    advance(&mut rubble, 3, 64, solid, |change| {
        if let RubbleChange::Deposited { cell, material_id } = change {
            placements.push((cell, material_id));
        }
    });
    assert_eq!(placements, [(Cell([6, 2, 0]), SAND), (origin2, STONE)]);
    assert_eq!(rubble.search_work.discarded, 0);
    assert_eq!(rubble.search_work.discarded_units, 0);
}
