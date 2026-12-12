use super::*;
use std::collections::BTreeMap;

#[cfg(test)]
const STONE: u8 = 1;
#[cfg(test)]
const SAND: u8 = 8;
const BUDGET: usize = 6_000;

#[cfg(test)]
fn slope(material_id: u8) -> u32 {
    crate::material::material(material_id).repose_slope_squared_ppm().unwrap()
}

#[test]
fn deposit_resumes_with_one_unit_and_takes_nearest_then_lowest_then_coordinates() {
    let origin = Cell([0, 3, 0]);
    let mut ground = Ground::default();
    ground.insert(origin, STONE);
    let solid = |Cell([x, y, z]): Cell| {
        y == 2 && (-3..=3).contains(&x) && (-3..=3).contains(&z)
            || (x == 0 && y == 4 && z == 0)
    };
    let mut search = DepositSearch::new(origin);
    let mut deposited = None;
    for _ in 0..128 {
        let mut budget = 1;
        deposited = ground.deposit(&mut search, SAND, 0, solid, |_| false, 0, slope(SAND), &mut budget).map(|p| p.cell);
        assert!(budget == 0 || deposited.is_some(), "pending work must spend its unit");
        if deposited.is_some() {
            break;
        }
    }
    assert_eq!(deposited, Some(Cell([-1, 3, 0])));
    assert_eq!(ground.material(Cell([-1, 3, 0])), Some(SAND));
    assert_eq!(
        ground.deposit(&mut search, SAND, 0, solid, |_| false, 0, slope(SAND), &mut 32).map(|p| p.cell),
        Some(Cell([0, 3, -1]))
    );
    ground.remove(origin);
    assert_eq!(ground.deposit(&mut search, SAND, 0, solid, |_| false, 0, slope(SAND), &mut 32).map(|p| p.cell), Some(origin));
}

#[test]
fn deposit_cannot_go_through_solid_and_resumes_after_opening() {
    let origin = Cell([0, 0, 0]);
    let mut ground = Ground::default();
    ground.insert(origin, STONE);
    let opening = Cell([-1, 0, 0]);
    let mut search = DepositSearch::new(origin);
    let mut budget = 9;
    assert_eq!(ground.deposit(&mut search, SAND, 0, |c| c != origin, |_| false, 0, slope(SAND), &mut budget).map(|p| p.cell), None);
    assert_eq!(ground.len(), 1);
    assert!(search.path.contains(&opening), "the sealed boundary is the selected search target");
    ground.terrain_changed(opening);
    assert_eq!(
        ground.deposit(&mut search, SAND, 0, |c| c != origin && c != opening, |_| false, 0, slope(SAND), &mut 9).map(|p| p.cell),
        Some(opening)
    );
}

#[test]
fn newly_empty_nearest_cell_is_reconsidered_during_and_after_search() {
    let origin = Cell([0, 0, 0]);
    let mut ground = Ground::default();
    ground.insert(origin, STONE);
    let mut search = DepositSearch::new(origin);
    let first = Cell([-1, 0, 0]);
    ground.insert(first, STONE);
    let solid = |c| c != origin && c != first;
    assert_eq!(ground.deposit(&mut search, SAND, 0, solid, |_| false, 0, slope(SAND), &mut 1).map(|p| p.cell), None);
    ground.terrain_changed(Cell([100, 100, 100]));
    assert_eq!(ground.deposit(&mut search, SAND, 0, solid, |_| false, 0, slope(SAND), &mut 4).map(|p| p.cell), None);
    assert!(!search.frontier.is_empty(), "distant edit preserves search progress");
    ground.remove(first);
    assert_eq!(ground.deposit(&mut search, SAND, 0, solid, |_| false, 0, slope(SAND), &mut 16).map(|p| p.cell), Some(first));
    assert_eq!(ground.deposit(&mut search, SAND, 0, solid, |_| false, 0, slope(SAND), &mut 16).map(|p| p.cell), None);
    assert!(search.frontier.is_empty());
    ground.remove(first);
    assert_eq!(ground.deposit(&mut search, STONE, 0, solid, |_| false, 0, slope(STONE), &mut 16).map(|p| p.cell), Some(first));
}

#[test]
fn undermining_releases_falling_cells_and_quiescence_costs_zero() {
    let mut ground = Ground::default();
    let support = Cell([3, 5, 0]);
    let low = support.offset(1, 1);
    let high = support.offset(1, 2);
    ground.insert(low, SAND);
    ground.insert(high, STONE);
    let solid = |c: Cell| c == support || c.0[0] != 3 || c.0[2] != 0;
    for _ in 0..100 {
        ground.advance(0, solid, |_| false, slope, &mut 1, |_| {});
    }
    assert_eq!(ground.active_len(), 0);
    assert_eq!(ground.len(), 2);
    let mut budget = 9;
    ground.advance(0, solid, |_| false, slope, &mut budget, |_| panic!("idle changed the world"));
    assert_eq!(budget, 9);
    ground.terrain_changed(support);
    let mut changes = Vec::new();
    for _ in 0..100 {
        ground.advance(0, |c| c != support && solid(c), |_| false, slope, &mut 1, |change| changes.push(change));
    }
    assert_eq!(changes, [
        GroundChange::Moved { from: low, to: Cell([3, 0, 0]), material_id: SAND },
        GroundChange::Moved { from: high, to: Cell([3, 1, 0]), material_id: STONE },
    ]);
    assert_eq!(ground.len(), 2);
    assert_eq!(ground.material(Cell([3, 0, 0])), Some(SAND));
    assert_eq!(ground.material(Cell([3, 1, 0])), Some(STONE));
    assert_eq!(ground.active_len(), 0);
}

#[test]
fn staged_terrain_removal_hashes_and_wakes_supported_loose_under_the_slice_limit() {
    let support = Cell([0, 15, 0]);
    let loose = support.offset(1, 1);
    let far = Cell([-100, 0, 0]);
    let mut ground = Ground::default();
    ground.insert(loose, STONE);
    let walls = |c: Cell| c.0[0] != 0 || c.0[2] != 0;
    let mut budget = BUDGET;
    ground.advance(0, |c| c == support || walls(c), |_| false, slope, &mut budget, |_| {});
    assert_eq!(ground.active_len(), 0);

    ground.terrain_removed_blocks(BTreeMap::from([(far.block(), vec![far]), (support.block(), vec![support])]));
    let mut queued = Checksum::default();
    ground.hash_into(&mut queued);
    ground.advance_terrain_removals(&mut 2);
    assert!(ground.has_pending_removals());
    assert_eq!(ground.active_len(), 0);
    ground.advance_terrain_removals(&mut 1);
    assert!(!ground.has_pending_removals());
    assert_eq!(ground.active_len(), 1);
    let mut advanced = Checksum::default();
    ground.hash_into(&mut advanced);
    assert_ne!(queued.finish(), advanced.finish());
    let mut changes = Vec::new();
    let mut budget = BUDGET;
    ground.advance(0, walls, |_| false, slope, &mut budget, |change| changes.push(change));
    assert_eq!(changes, [GroundChange::Falling { cell: loose, material_id: STONE, cell_count: 1 }]);
}

#[test]
fn support_change_queues_only_the_affected_stack_top() {
    let support = Cell([0, 5, 0]);
    let far = Cell([10, 5, 0]);
    let mut ground = Ground::default();
    for y in 6..=9 {
        ground.insert(Cell([0, y, 0]), SAND);
    }
    ground.insert(far, STONE);
    let supported = |cell: Cell| cell == support || cell.0[0] != 0 || cell.0[2] != 0;
    let mut budget = BUDGET;
    ground.advance(0, supported, |_| false, slope, &mut budget, |_| {});
    assert_eq!(ground.active_len(), 0);

    ground.terrain_changed(support);

    assert_eq!(ground.active.len(), 1);
    assert_eq!(ground.active.front().unwrap().1, Cell([0, 9, 0]));
}

#[test]
fn eight_cell_sag_prepays_in_slices_then_moves_the_whole_column() {
    let support = Cell([0, 7, 0]);
    let bottom = Cell([0, 8, 0]);
    let top = Cell([0, 9, 0]);
    let mut ground = Ground::default();
    ground.insert(bottom, SAND);
    ground.insert(top, STONE);
    let supported = |cell: Cell| cell == support || cell.0[0] != 0 || cell.0[2] != 0;
    let mut budget = BUDGET;
    ground.advance(0, supported, |_| false, slope, &mut budget, |_| {});
    assert_eq!(ground.active_len(), 0);

    ground.terrain_changed(support);
    let mut changes = Vec::new();
    for index in 0..3 {
        let mut budget = 1;
        ground.advance(0, |cell| cell.0[0] != 0 || cell.0[2] != 0, |_| false, slope, &mut budget, |event| changes.push(event));
        assert_eq!(budget, 0);
        if index < 2 {
            assert_eq!(ground.material(bottom), Some(SAND));
            assert_eq!(ground.material(top), Some(STONE));
            assert!(changes.is_empty());
        }
    }
    assert_eq!(changes, [
        GroundChange::Moved { from: bottom, to: Cell([0, 0, 0]), material_id: SAND },
        GroundChange::Moved { from: top, to: Cell([0, 1, 0]), material_id: STONE },
    ]);
    assert_eq!(ground.len(), 2);
    let committed_moves = changes.len();
    let mut settle_budget = BUDGET;
    ground.advance(0, |cell| cell.0[0] != 0 || cell.0[2] != 0, |_| false, slope, &mut settle_budget, |event| changes.push(event));
    assert_eq!(changes.len(), committed_moves, "the exposed top is stable after sagging");
    assert_eq!(ground.active_len(), 0);
}

#[test]
fn high_sag_at_tile_boundaries_reserves_its_two_changed_projection_tiles() {
    let bottom_y = 1;
    let top_y = 1_000;
    let support = Cell([0, 0, 0]);
    let solid = |Cell([x, _, z]): Cell| x != 0 || z != 0;
    let mut ground = Ground::default();
    for y in bottom_y..=top_y {
        ground.insert_raw(Cell([0, y, 0]), if (y - bottom_y) % 2 == 0 { SAND } else { STONE });
    }
    ground.terrain_changed(support);
    ground.project_colliders = true;

    let mut changes = Vec::new();
    let mut first_budget = 1;
    ground.advance(0, solid, |_| false, slope, &mut first_budget, |event| changes.push(event));
    assert_eq!(first_budget, 0);
    assert!(changes.is_empty());

    let count = usize::try_from(top_y - bottom_y + 1).unwrap();
    for _ in 0..count {
        let mut budget = 1;
        ground.advance(0, solid, |_| false, slope, &mut budget, |event| changes.push(event));
        assert_eq!(budget, 0);
    }
    assert!(changes.is_empty(), "the tall column remains unchanged until its output is funded");
    assert_eq!(ground.len(), count);
    assert_eq!(ground.material(Cell([0, bottom_y, 0])), Some(SAND));
    assert_eq!(ground.material(Cell([0, top_y, 0])), Some(STONE));

    // The final one-unit slice pays for two 4³ tiles, matching World allowance.
    let mut commit_budget = 1;
    ground.advance(0, solid, |_| false, slope, &mut commit_budget, |event| changes.push(event));
    assert_eq!(commit_budget, 0);
    assert_eq!(changes.len(), count);
    assert_eq!(changes.first(), Some(&GroundChange::Moved {
        from: Cell([0, bottom_y, 0]), to: Cell([0, bottom_y - 1, 0]), material_id: SAND,
    }));
    assert_eq!(changes.last(), Some(&GroundChange::Moved {
        from: Cell([0, top_y, 0]), to: Cell([0, top_y - 1, 0]), material_id: STONE,
    }));
    assert_eq!(ground.material_counts()[SAND as usize], count / 2);
    assert_eq!(ground.material_counts()[STONE as usize], count / 2);
}

#[test]
fn falling_64_cell_package_waits_for_all_sixteen_projection_tiles() {
    let mut ground = Ground::default();
    for y in 64..=127 {
        ground.insert_raw(Cell([0, y, 0]), SAND);
    }
    ground.terrain_changed(Cell([0, 63, 0]));
    ground.project_colliders = true;
    let solid = |Cell([x, _, z]): Cell| x != 0 || z != 0;
    let mut changes = Vec::new();

    let mut start_budget = 1;
    ground.advance(0, solid, |_| false, slope, &mut start_budget, |event| changes.push(event));
    assert_eq!(start_budget, 0);
    for _ in 0..64 {
        let mut budget = 1;
        ground.advance(0, solid, |_| false, slope, &mut budget, |event| changes.push(event));
        assert_eq!(budget, 0);
    }
    assert_eq!(ground.len(), 64);
    assert!(changes.is_empty());

    let mut insufficient = 7;
    ground.advance(0, solid, |_| false, slope, &mut insufficient, |event| changes.push(event));
    assert_eq!(insufficient, 7);
    assert_eq!(ground.len(), 64);
    assert!(changes.is_empty());

    let mut commit_budget = 8;
    ground.advance(0, solid, |_| false, slope, &mut commit_budget, |event| changes.push(event));
    assert_eq!(commit_budget, 0);
    assert_eq!(ground.len(), 0);
    assert_eq!(changes, [GroundChange::Falling {
        cell: Cell([0, 64, 0]), material_id: SAND, cell_count: 64,
    }]);
}

#[test]
fn unsupported_tall_column_falls_in_mixed_material_packages_of_at_most_64() {
    let mut ground = Ground::default();
    for y in 20..84 {
        ground.insert(Cell([0, y, 0]), SAND);
    }
    for y in 84..154 {
        ground.insert(Cell([0, y, 0]), STONE);
    }
    let solid = |Cell([x, _, z])| x != 0 || z != 0;
    let mut changes = Vec::new();
    for _ in 0..400 {
        let mut budget = 1;
        ground.advance(0, solid, |_| false, slope, &mut budget, |event| changes.push(event));
        assert_eq!(budget, 0);
        if ground.len() == 0 && ground.active_len() == 0 {
            break;
        }
    }
    assert_eq!(ground.len(), 0);
    assert_eq!(ground.active_len(), 0);
    assert_eq!(changes, [
        GroundChange::Falling { cell: Cell([0, 20, 0]), material_id: SAND, cell_count: 64 },
        GroundChange::Falling { cell: Cell([0, 84, 0]), material_id: STONE, cell_count: 64 },
        GroundChange::Falling { cell: Cell([0, 148, 0]), material_id: STONE, cell_count: 6 },
    ]);
}

#[test]
fn forty_five_degree_staircase_uses_a_verified_multihop_end_place() {
    let mut ground = Ground::default();
    let loose_range = -5..=5;
    let solid = |Cell([x, y, z])| {
        let surface = 11 - x;
        if loose_range.contains(&x) && loose_range.contains(&z) {
            y == 0
        } else {
            y <= surface
        }
    };
    for x in loose_range.clone() {
        for z in loose_range.clone() {
            for y in 1..=11-x {
                ground.insert(Cell([x, y, z]), SAND);
            }
        }
    }
    let mut allowed_targets = 0;
    for x in loose_range.clone() {
        let y = 11 - x;
        for [dx, _] in DIRECTIONS {
            let neighbor_surface = 11 - (x + dx);
            allowed_targets += usize::from(neighbor_surface + 1 < y);
        }
    }
    assert_eq!(allowed_targets, 0);

    let before_len = ground.len();
    let mut selected = None;
    for x in loose_range.clone() {
        for z in loose_range.clone() {
            let source = Cell([x, 11 - x, z]);
            let mut runout = Runout::existing(
                source, SAND, ground.current_search_revision(), ground.fixed_added_revision(),
            );
            let mut plan_work = 0;
            let placement = loop {
                let mut plan_budget = BUDGET;
                let placement = ground.advance_runout(
                    &mut runout, 1, &solid, &|_| false, &slope, &mut plan_budget,
                );
                plan_work += BUDGET - plan_budget;
                if placement != RunoutResult::Pending {
                    break placement;
                }
                assert!(plan_work < BUDGET * 32, "budgeted runout did not finish from {source:?}");
            };
            let RunoutResult::Placed { cell: endpoint, hops } = placement else {
                unreachable!("pending was handled above")
            };
            if hops > 1 && (endpoint.0[0] - source.0[0]).abs() == 16 {
                selected = Some((source, endpoint, hops, runout));
                break;
            }
        }
        if selected.is_some() {
            break;
        }
    }
    let Some((source, endpoint, hops, runout)) = selected else {
        panic!("no stack top took a verified multi-hop end place 16 columns away");
    };
    assert_eq!((endpoint.0[0] - source.0[0]).abs(), 16);
    assert!(hops > 1);
    assert!(runout.steps.windows(2).all(|pair| pair[1].0[1] <= pair[0].0[1]));
    assert!(runout.steps.windows(2).any(|pair| {
        (pair[1].0[0] - pair[0].0[0]).abs() == 2
            || (pair[1].0[2] - pair[0].0[2]).abs() == 2
    }), "the chosen route must contain a checked two-column hop");
    assert_eq!(ground.len(), before_len, "route planning must not materialize intermediate hops");
    assert!(runout.steps.iter().skip(1).all(|&cell| ground.material(cell).is_none()));
    assert!(runout.steps.windows(2).all(|pair| pair[1].0[1] < pair[0].0[1]));
    let measured_angle = (10.0_f64 / 10.0).atan().to_degrees();
    let target_angle = crate::material::material(SAND).repose_angle_deg.unwrap();
    assert!(measured_angle - f64::from(target_angle) > 5.0);
    println!("E staircase: cells=1331 neighbors_per_surface_cell=8 adjacent_downward_destinations={allowed_targets} target_angle={target_angle} initial_angle={measured_angle:.0} hops={hops} route={source:?}->{endpoint:?}");
}

#[test]
fn longer_slide_cannot_cross_a_wall_or_body() {
    let source = Cell([0, 3, 0]);
    let middle = Cell([1, 3, 0]);
    let landing = Cell([2, 2, 0]);
    let free = [source, middle, landing, Cell([2, 3, 0])];
    for wall in [false, true] {
        let mut ground = Ground::default();
        ground.insert(source, SAND);
        let solid = |cell| !free.contains(&cell) || (wall && cell == middle);
        let body = |cell| !wall && cell == middle;
        let mut budget = BUDGET;
        ground.advance(0, solid, body, slope, &mut budget, |event| panic!("crossed barrier: {event:?}"));
        assert_eq!(ground.material(source), Some(SAND));
        assert_eq!(ground.active_len(), 0);
    }
}

#[test]
fn landing_runout_resumes_one_unit_at_a_time_and_keeps_only_the_end_cell() {
    let origin = Cell([0, 4, 0]);
    let solid = |Cell([x, y, z]): Cell| {
        if z != 0 || !(0..=3).contains(&x) {
            return true;
        }
        y <= [3, 2, 1, 0][x as usize]
    };
    let mut ground = Ground::default();
    let mut runout = Runout::new(origin, SAND);
    let mut calls = 0;
    let result = loop {
        let mut budget = 1;
        let result = ground.try_place_supported(
            &mut runout, 0, &solid, &|_| false, &|_| 0, &mut budget,
        );
        calls += 1;
        if result != RunoutResult::Pending {
            break result;
        }
        assert!(calls < 100, "one-unit runout did not finish");
    };

    let end = Cell([3, 1, 0]);
    assert_eq!(result, RunoutResult::Placed { cell: end, hops: 3 });
    assert!(calls > 1);
    assert_eq!(ground.len(), 0, "planning must not write virtual intermediate cells");
    ground.insert(end, SAND);
    assert_eq!(ground.len(), 1);
    assert_eq!(ground.material(end), Some(SAND));
    assert_eq!(ground.material(Cell([1, 3, 0])), None);
    assert_eq!(ground.material(Cell([2, 2, 0])), None);
}

#[test]
fn runout_cache_reuses_exact_hops_and_invalidates_nearby_column_edits() {
    let origin = Cell([0, 4, 0]);
    let solid = |Cell([x, y, z]): Cell| {
        z != 0 || !(0..=3).contains(&x) || y <= [3, 2, 1, 0][x as usize]
    };
    let mut ground = Ground::default();
    ground.begin_runout_cache_slice();

    let mut first = Runout::new(origin, SAND);
    let mut first_budget = BUDGET;
    let first_result = ground.try_place_supported(
        &mut first, 0, &solid, &|_| false, &slope, &mut first_budget,
    );
    assert!(matches!(first_result, RunoutResult::Placed { .. }));
    let first_units = BUDGET - first_budget;
    let first_hop = first.steps.get(1).copied().expect("route has a first hop");

    let mut repeated = Runout::new(origin, SAND);
    let mut repeated_budget = BUDGET;
    let repeated_result = ground.try_place_supported(
        &mut repeated, 0, &solid, &|_| false, &slope, &mut repeated_budget,
    );
    assert_eq!(repeated_result, first_result);
    assert!(BUDGET - repeated_budget < first_units, "cached route should spend fewer units");
    assert_eq!(repeated.steps, first.steps);

    ground.end_runout_cache_slice();
    let blocked_solid = |cell| solid(cell) || cell == first_hop;
    let mut outside_slice = Runout::new(origin, SAND);
    let mut outside_budget = BUDGET;
    let _ = ground.try_place_supported(
        &mut outside_slice, 0, &blocked_solid, &|_| false, &slope, &mut outside_budget,
    );
    assert_ne!(outside_slice.steps.get(1), Some(&first_hop), "cache must not cross slice boundaries");

    ground.begin_runout_cache_slice();
    let mut seed = Runout::new(origin, SAND);
    let mut seed_budget = BUDGET;
    let _ = ground.try_place_supported(
        &mut seed, 0, &solid, &|_| false, &slope, &mut seed_budget,
    );
    assert_eq!(seed.steps.get(1), Some(&first_hop));
    ground.insert(first_hop, STONE);
    let mut changed = Runout::new(origin, SAND);
    let mut changed_budget = BUDGET;
    let changed_result = ground.try_place_supported(
        &mut changed, 0, &solid, &|_| false, &slope, &mut changed_budget,
    );
    assert_ne!(changed.steps.get(1), Some(&first_hop), "nearby edits must invalidate the cached hop");
    assert!(!matches!(changed_result, RunoutResult::Pending));
    ground.end_runout_cache_slice();
}

#[test]
fn deposit_inserts_one_cell_at_the_runout_end_place() {
    let origin = Cell([0, 4, 0]);
    let end = Cell([3, 1, 0]);
    let solid = |Cell([x, y, z]): Cell| {
        if z != 0 || !(0..=3).contains(&x) {
            return true;
        }
        y <= [3, 2, 1, 0][x as usize]
    };
    let mut ground = Ground::default();
    let mut search = DepositSearch::new(origin);
    let mut budget = BUDGET;
    let placement = ground.deposit(
        &mut search, SAND, 0, solid, |_| false, 0, 0, &mut budget,
    ).expect("supported local landing completes within the offered budget");

    assert_eq!(placement.cell, end);
    assert_eq!(placement.hops, 3);
    assert!(!placement.fallback);
    assert_eq!(ground.len(), 1);
    assert_eq!(ground.material(end), Some(SAND));
    assert_eq!(ground.material(origin), None);
    assert_eq!(ground.material(Cell([1, 3, 0])), None);
    assert_eq!(ground.material(Cell([2, 2, 0])), None);
}

#[test]
fn active_rubble_runout_emits_one_move_from_source_to_end_place() {
    let source = Cell([0, 4, 0]);
    let end = Cell([3, 1, 0]);
    let solid = |Cell([x, y, z]): Cell| {
        if z != 0 || !(0..=3).contains(&x) {
            return true;
        }
        y <= [3, 2, 1, 0][x as usize]
    };
    let mut ground = Ground::default();
    ground.insert(source, SAND);
    let mut budget = BUDGET;
    let mut changes = Vec::new();
    ground.advance(0, solid, |_| false, |_| 0, &mut budget, |event| changes.push(event));

    assert_eq!(changes, [GroundChange::Moved { from: source, to: end, material_id: SAND }]);
    assert_eq!(ground.len(), 1);
    assert_eq!(ground.material(source), None);
    assert_eq!(ground.material(end), Some(SAND));
}

#[test]
fn covered_loose_cell_does_not_slide_before_the_stack_top() {
    let lower = Cell([0, 2, 0]);
    let upper = Cell([0, 3, 0]);
    let mut ground = Ground::default();
    ground.insert(lower, SAND);
    ground.insert(upper, SAND);
    let solid = |Cell([x, y, z]): Cell| {
        y == 0 || (Cell([x, y, z]) == Cell([0, 1, 0]))
            || (y == 3 && (x != 0 || z != 0))
    };
    let mut budget = BUDGET;
    ground.advance(0, solid, |_| false, |_| 0, &mut budget, |event| {
        panic!("a covered stack cell moved: {event:?}");
    });

    assert_eq!(ground.material(lower), Some(SAND));
    assert_eq!(ground.material(upper), Some(SAND));
    assert_eq!(ground.active_len(), 0);
}

#[test]
fn loose_cell_can_rest_on_body_and_falls_when_body_leaves() {
    let cell = Cell([0, 3, 0]);
    let body_cell = cell.offset(1, -1);
    let walls = |c: Cell| c.0[0] != 0 || c.0[2] != 0;
    let mut ground = Ground::default();
    ground.insert(cell, SAND);
    let mut budget = BUDGET;
    ground.advance(0, walls, |c| c == body_cell, slope, &mut budget, |event| panic!("supported: {event:?}"));
    assert_eq!(ground.active_len(), 0);
    assert_eq!(ground.material(cell), Some(SAND));
    ground.terrain_changed(body_cell);
    let mut changes = Vec::new();
    ground.advance(0, walls, |_| false, slope, &mut budget, |event| changes.push(event));
    assert_eq!(changes, [GroundChange::Moved { from: cell, to: Cell([0, 0, 0]), material_id: SAND }]);
    assert_eq!(ground.active_len(), 0);
    assert_eq!(ground.len(), 1);
}

fn settle_step(
    ground: &mut Ground,
    solid: impl Fn(Cell) -> bool + Copy,
    slope: impl Fn(u8) -> u32,
    budget: &mut usize,
) -> Vec<(Cell, u8)> {
    let mut falling = Vec::new();
    ground.advance(0, solid, |_| false, slope, budget, |change| match change {
        GroundChange::Moved { from, to, .. } => assert!(to.0[1] < from.0[1]),
        GroundChange::Falling { cell, material_id, cell_count } => {
            for offset in 0..cell_count {
                falling.push((Cell([cell.0[0], cell.0[1] + offset as i32, cell.0[2]]), material_id));
            }
        }
    });
    falling
}

#[test]
fn randomized_terrain_and_mixed_rubble_comes_to_rest() {
    let mut rng = 7331u32;
    let mut draw = |range| {
        rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
        ((rng >> 8) % range) as i32
    };
    let mut max_steps = 0;
    for _ in 0..2000 {
        let mut ground = Ground::default();
        let mut tops = BTreeMap::new();
        for x in -5..=5 {
            for z in -5..=5 {
                let wall = if x == -5 || z == 5 { 7 } else { 0 };
                tops.insert((x, z), draw(4) + wall);
            }
        }
        let solid = |Cell([x, y, z])| y <= tops.get(&(x, z)).copied().unwrap_or(-1);
        let mut expected = [0; 9];
        for _ in 0..32 {
            let (x, z) = (draw(9) - 4, draw(9) - 4);
            let id = if draw(2) == 0 { STONE } else { SAND };
            let mut cell = Cell([x, tops[&(x, z)] + 1, z]);
            while ground.material(cell).is_some() {
                cell = cell.offset(1, 1);
            }
            ground.insert(cell, id);
            expected[id as usize] += 1;
        }
        for step in 1..=140 {
            let falling = settle_step(&mut ground, solid, slope, &mut 64);
            for (mut cell, id) in falling {
                while cell.0[1] > 0
                    && !solid(cell.offset(1, -1))
                    && ground.material(cell.offset(1, -1)).is_none()
                {
                    cell = cell.offset(1, -1);
                }
                assert!(ground.deposit(&mut DepositSearch::new(cell), id, 0, solid, |_| false, 0, slope(id), &mut 512).map(|p| p.cell).is_some());
            }
            let mut actual = [0; 9];
            for material_id in ground.cells.values() {
                actual[*material_id as usize] += 1;
            }
            assert_eq!(actual, expected);
            if ground.active_len() == 0 {
                max_steps = max_steps.max(step);
                break;
            }
            assert!(step < 140, "scenario still active after {step} steps");
        }
    }
    println!("B: scenes=2000 max_steps={max_steps} work_budget=64 loose_cells_per_scene=32");
}

fn pile(
    count: usize,
    material_id: u8,
    slope_ppm: u32,
    landings_per_step: usize,
) -> (Ground, usize, usize, crate::rubble::SearchWork) {
    let mut ground = Ground::default();
    let mut launched = 0;
    let mut landed = 0;
    let mut wait = std::collections::VecDeque::new();
    let mut searches = crate::rubble::SearchWork::default();
    let mut work = 0;
    let solid = |_| false;
    let mut last_input_step = 0;
    for step in 1..=100_000 {
        let mut budget = BUDGET;
        if launched < count {
            launched = (launched + count.div_ceil(60)).min(count);
            last_input_step = step;
        }
        let mut deposit_budget = budget / 3;
        while let Some((search, id)) = wait.front_mut() {
            let placed = ground.deposit(search, *id, 0, solid, |_| false, 0,
                crate::material::material(*id).repose_slope_squared_ppm().unwrap(), &mut deposit_budget);
            searches.collect(search);
            if placed.is_none() {
                break;
            }
            wait.pop_front();
        }
        // Feed the current contact surface, as the vertical flight would.
        let mut site = Cell([0, 0, 0]);
        for _ in 0..(launched - landed).min(landings_per_step) {
            while ground.material(site).is_some() {
                site = site.offset(1, 1);
            }
            let mut search = DepositSearch::new(site);
            let before = deposit_budget;
            let prior_discards = searches.discarded_units;
            let placed = ground.deposit(&mut search, material_id, 0, solid, |_| false, 0, slope_ppm, &mut deposit_budget);
            searches.collect(&mut search);
            if placed.is_none() {
                // This fixture retries the source cell next step. Count any
                // partial search it drops, including work outside a BFS.
                if before != deposit_budget {
                    searches.discarded += 1;
                    searches.discarded_units = prior_discards + before - deposit_budget;
                }
                break;
            }
            landed += 1;
        }
        budget -= BUDGET / 3 - deposit_budget;
        for (mut cell, id) in settle_step(&mut ground, solid, |_| slope_ppm, &mut budget) {
            while cell.0[1] > 0 && ground.material(cell.offset(1, -1)).is_none() {
                cell = cell.offset(1, -1);
            }
            wait.push_back((DepositSearch::new(cell), id));
        }
        assert_eq!(ground.len() + wait.len(), landed);
        work += BUDGET - budget;
        if landed == count && wait.is_empty() && ground.active_len() == 0 {
            return (ground, step - last_input_step, work, searches);
        }
    }
    panic!("pile did not settle: held={} wait={} active={} work={work}", ground.len(), wait.len(), ground.active_len());
}

#[test]
fn point_source_drains_ten_thousand_cells() {
    let start = std::time::Instant::now();
    let (ground, steps, work, _) = pile(10_000, STONE, slope(STONE), 8);
    let elapsed = start.elapsed();
    assert_eq!(ground.len(), 10_000);
    assert_eq!(ground.active_len(), 0);
    println!("C: cells={} post_input_steps={steps} work={work} elapsed_ms={:.1}", ground.len(), elapsed.as_secs_f64()*1000.);
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct FlankMeasurement {
    material_id: u8,
    angle_deg: u8,
    angles: Vec<f64>,
    radii: Vec<usize>,
    profiles: Vec<Vec<i32>>,
    spread: f64,
    pub(crate) pass: bool,
    steps: usize,
    work: usize,
    searches_started: usize,
    searches_discarded: usize,
    discarded_units: usize,
    pub(crate) state_hash: String,
}

pub(crate) fn flank_fixture(id: u8) -> FlankMeasurement {
    let material = crate::material::material(id);
    let angle = material.repose_angle_deg.unwrap();
    let (ground, steps, work, searches) = pile(40_000, id, material.repose_slope_squared_ppm().unwrap(), 1);
    let mut column_top = BTreeMap::new();
    for Cell([x, y, z]) in ground.cells.keys() {
        column_top.entry((*x, *z)).and_modify(|top: &mut i32| *top = (*top).max(*y)).or_insert(*y);
    }
    let directions = [(-1, 0), (1, 0), (0, -1), (0, 1), (-1, -1), (-1, 1), (1, -1), (1, 1)];
    let mut angles = Vec::new();
    let mut radii = Vec::new();
    let mut profiles = Vec::new();
    for (dx, dz) in directions {
        let radius = (0..).take_while(|r| column_top.contains_key(&(dx * r, dz * r))).count() - 1;
        radii.push(radius);
        profiles.push((0..=radius).map(|r| column_top[&(dx * r as i32, dz * r as i32)]).collect());
        let start = (radius / 5).max(1);
        let end = (radius * 4 / 5).max(start + 1);
        let rise = column_top[&(dx * start as i32, dz * start as i32)]
            - column_top.get(&(dx * end as i32, dz * end as i32)).copied().unwrap_or(0);
        let run = (end - start) as f64 * f64::from(dx * dx + dz * dz).sqrt();
        angles.push((f64::from(rise) / run).atan().to_degrees());
    }
    let spread = angles[..4].iter().flat_map(|x| angles[4..].iter().map(move |d| (x - d).abs()))
        .fold(0., f64::max);
    let pass = angles.iter().all(|actual| (*actual - f64::from(angle)).abs() <= 5.) && spread <= 6.;
    let mut hash = Checksum::default();
    ground.hash_into(&mut hash);
    FlankMeasurement {
        material_id: id, angle_deg: angle, angles, radii, profiles, spread,
        pass, steps, work, searches_started: searches.started, searches_discarded: searches.discarded,
        discarded_units: searches.discarded_units, state_hash: hash.finish(),
    }
}

#[test]
#[ignore = "40,000-cell-per-material calibration measurement"]
fn measure_eight_flanks() {
    let mut failed = 0;
    for id in 1..crate::material::COUNT as u8 {
        let start = std::time::Instant::now();
        let FlankMeasurement { angle_deg, angles, radii, profiles, spread, pass, steps, work, state_hash, .. } = flank_fixture(id);
        failed += usize::from(!pass);
        let elapsed_ms = start.elapsed().as_secs_f64() * 1000.;
        println!("E: material={id} target={angle_deg} angles={angles:.2?} radii={radii:?} spread={spread:.2} pass={pass} post_input_steps={steps} work={work} elapsed_ms={elapsed_ms:.1} state_hash={state_hash}");
        println!("E profiles: material={id} heights={profiles:?}");
    }
    assert_eq!(failed, 0, "{failed} materials exceed the flank tolerance");
}


#[test]
fn finite_floor_keeps_supported_negative_columns_and_sheds_ninety_nine_open_floor_cells() {
    let supported = HashSet::from([(-20, -20), (-20, 20), (20, -20), (20, 20)]);
    let mut unsupported = vec![(-21, -20), (21, -20), (20, 21), (-20, 21)];
    unsupported.extend((100..195).map(|x| (x, 0)));
    assert_eq!(unsupported.len(), 99);

    let mut rubble = crate::rubble::Rubble::default();
    for &(x, z) in &supported {
        rubble.ground.insert(Cell([x, 0, z]), SAND);
    }
    for &(x, z) in &unsupported {
        rubble.ground.insert(Cell([x, 0, z]), SAND);
    }

    let mut falling = 0;
    let used = rubble.advance_with_floor_columns(
        1,
        0,
        [0; 3],
        |_| false,
        |_| false,
        |cell| supported.contains(&(cell.0[0], cell.0[2])),
        slope,
        BUDGET,
        |change| {
            if matches!(change, crate::rubble::RubbleChange::Falling { .. }) {
                falling += 1;
            }
        },
    );

    assert!(used <= BUDGET);
    assert_eq!(falling, 99);
    assert_eq!(rubble.ground.len(), 4);
    assert!(supported.iter().all(|&(x, z)| rubble.ground.material(Cell([x, 0, z])) == Some(SAND)));
    assert!(unsupported.iter().all(|&(x, z)| rubble.ground.material(Cell([x, 0, z])).is_none()));
    assert_eq!(rubble.packet_count(), 99);
}

#[test]
fn n5_emergency_uses_nearest_free_cell_then_finite_floor_releases_it() {
    let origin = Cell([-20, 0, 40]);
    let mut ground = Ground::default();
    ground.finite_floor_support = true;
    let mut search = DepositSearch::new(origin);
    let mut budget = BUDGET;
    let emergency = ground.deposit(
        &mut search,
        SAND,
        0,
        |_| false,
        |_| false,
        120,
        slope(SAND),
        &mut budget,
    ).expect("N5 places at the nearest free cell even without a floor column");
    assert!(emergency.fallback);
    assert_eq!(emergency.cell, origin);
    assert_eq!(ground.material(origin), Some(SAND));

    let mut changes = Vec::new();
    let mut support_budget = BUDGET;
    ground.advance(0, |_| false, |_| false, slope, &mut support_budget, |change| changes.push(change));
    assert_eq!(ground.material(origin), None);
    assert_eq!(changes, [GroundChange::Falling { cell: origin, material_id: SAND, cell_count: 1 }]);
}

#[test]
fn packet_inside_body_with_open_top_climbs_and_deposits_without_fallback() {
    let mut ground = Ground::default();
    let solid = |Cell([_, y, _]): Cell| y == 0;
    let body_occupied = |Cell([x, y, z]): Cell| {
        (4..8).contains(&x) && (1..4).contains(&y) && (4..8).contains(&z)
    };
    let origin = Cell([6, 1, 6]);
    let mut search = DepositSearch::new(origin);
    let mut budget = BUDGET;
    let placement = ground
        .deposit(
            &mut search,
            SAND,
            1,
            solid,
            body_occupied,
            0,
            slope(SAND),
            &mut budget,
        )
        .expect("open-top body scan should place packet onto or beside body");
    assert!(!placement.fallback);
    assert!(!solid(placement.cell));
    assert!(!body_occupied(placement.cell));
    assert_eq!(ground.material(placement.cell), Some(SAND));
    assert!(budget > BUDGET - 100);
}

#[test]
fn packet_inside_body_under_solid_ceiling_exits_sideways_without_fallback() {
    let mut ground = Ground::default();
    let solid = |Cell([x, y, z]): Cell| {
        y == 0 || (y == 4 && (3..=8).contains(&x) && (3..=8).contains(&z))
    };
    let body_occupied = |Cell([x, y, z]): Cell| {
        (4..8).contains(&x) && (1..4).contains(&y) && (4..8).contains(&z)
    };
    let origin = Cell([6, 2, 6]);
    let mut search = DepositSearch::new(origin);
    let mut budget = BUDGET;
    let placement = ground
        .deposit(
            &mut search,
            SAND,
            1,
            solid,
            body_occupied,
            0,
            slope(SAND),
            &mut budget,
        )
        .expect("capped body BFS should traverse out the side without fallback");
    assert!(!placement.fallback);
    assert!(!solid(placement.cell));
    assert!(!body_occupied(placement.cell));
    assert_eq!(ground.material(placement.cell), Some(SAND));
}

#[test]
fn stale_packet_after_wait_tries_landing_scan_before_emergency_deposit() {
    let mut ground = Ground::default();
    let solid = |Cell([_, y, _]): Cell| y == 0;
    let body_occupied = |Cell([x, y, z]): Cell| {
        (4..8).contains(&x) && (1..4).contains(&y) && (4..8).contains(&z)
    };
    let origin = Cell([6, 1, 6]);
    ground.insert_settled(Cell([6, 4, 6]), SAND);
    let mut search = DepositSearch::new(origin);
    let mut budget = BUDGET;
    let placement = ground
        .deposit(
            &mut search,
            SAND,
            1,
            solid,
            body_occupied,
            150,
            slope(SAND),
            &mut budget,
        )
        .expect("waited packet should still climb and place without emergency");
    assert!(!placement.fallback);
    assert!(!search.emergency);
    assert!(!solid(placement.cell));
    assert!(!body_occupied(placement.cell));
    assert_eq!(ground.material(placement.cell), Some(SAND));
}

#[test]
fn landing_scan_drops_straight_down_from_midair_without_bfs() {
    let mut ground = Ground::default();
    let solid = |Cell([_, y, _]): Cell| y == 0;
    let mut search = DepositSearch::new(Cell([4, 25, 4]));
    let mut budget = BUDGET;
    let placement = ground
        .deposit(&mut search, SAND, 1, solid, |_| false, 0, slope(SAND), &mut budget)
        .expect("mid-air landing scan should drop straight to floor support");
    assert_eq!(placement.cell, Cell([4, 1, 4]));
    assert!(!placement.fallback);
    let spent = BUDGET - budget;
    assert!(spent <= 40, "expected <= 40 units, spent {spent}");
    assert_eq!(search.take_search_work().1, 0);
}

#[test]
fn deeply_buried_emergency_deposit_escapes_vertically_without_cubic_scan() {
    let mut ground = Ground::default();
    let solid = |Cell([x, y, z]): Cell| {
        (-15..=15).contains(&x) && (0..=15).contains(&y) && (-15..=15).contains(&z)
    };
    let mut search = DepositSearch::new(Cell([0, 2, 0]));
    let mut budget = 64;
    let placement = ground
        .deposit(&mut search, SAND, 0, solid, |_| false, 120, slope(SAND), &mut budget)
        .expect("deeply buried packet should escape up the column within 64 units");
    assert!(placement.fallback);
    assert_eq!(placement.cell, Cell([0, 16, 0]));
    assert!(64 - budget <= 64);
    assert_eq!(ground.material(Cell([0, 16, 0])), Some(SAND));
}
