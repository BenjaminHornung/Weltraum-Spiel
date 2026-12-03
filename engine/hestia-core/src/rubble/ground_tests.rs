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
    let solid = |cell| cell == Cell([0, 2, 0]);
    let mut search = DepositSearch::new(origin);
    let mut deposited = None;
    for _ in 0..5 {
        let mut budget = 1;
        deposited = ground.deposit(&mut search, SAND, 0, solid, |_| false, &mut budget);
        assert_eq!(budget, 0);
        if deposited.is_some() {
            break;
        }
    }
    assert_eq!(deposited, Some(Cell([-1, 3, 0])));
    assert_eq!(ground.material(Cell([-1, 3, 0])), Some(SAND));
    assert_eq!(
        ground.deposit(&mut search, SAND, 0, solid, |_| false, &mut 32),
        Some(Cell([0, 3, -1]))
    );
    ground.remove(origin);
    assert_eq!(ground.deposit(&mut search, SAND, 0, solid, |_| false, &mut 32), Some(origin));
}

#[test]
fn deposit_cannot_go_through_solid_and_resumes_after_opening() {
    let origin = Cell([0, 0, 0]);
    let mut ground = Ground::default();
    ground.insert(origin, STONE);
    let opening = Cell([0, 0, 1]);
    let mut search = DepositSearch::new(origin);
    let mut budget = 9;
    assert_eq!(ground.deposit(&mut search, SAND, 0, |c| c != origin, |_| false, &mut budget), None);
    assert_eq!(ground.len(), 1);
    ground.terrain_changed(opening);
    assert_eq!(
        ground.deposit(&mut search, SAND, 0, |c| c != origin && c != opening, |_| false, &mut 9),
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
    assert_eq!(ground.deposit(&mut search, SAND, 0, solid, |_| false, &mut 1), None);
    ground.terrain_changed(Cell([100, 100, 100]));
    assert_eq!(ground.deposit(&mut search, SAND, 0, solid, |_| false, &mut 2), None);
    assert_eq!(search.frontier.len(), 8, "distant edit preserves search progress");
    ground.remove(first);
    assert_eq!(ground.deposit(&mut search, SAND, 0, solid, |_| false, &mut 16), Some(first));
    assert_eq!(ground.deposit(&mut search, SAND, 0, solid, |_| false, &mut 16), None);
    assert!(search.frontier.is_empty());
    ground.remove(first);
    assert_eq!(ground.deposit(&mut search, STONE, 0, solid, |_| false, &mut 16), Some(first));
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
        GroundChange::Falling { cell: low, material_id: SAND },
        GroundChange::Falling { cell: high, material_id: STONE },
    ]);
    assert_eq!(ground.len(), 0);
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
    assert_eq!(changes, [GroundChange::Falling { cell: loose, material_id: STONE }]);
}

#[test]
fn forty_five_degree_staircase_needs_a_checked_two_column_path() {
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
    let mut budget = BUDGET;
    let mut first_move = None;
    ground.advance(1, solid, |_| false, slope, &mut budget, |event| {
        if first_move.is_none() {
            first_move = Some(event);
        }
    });
    let Some(GroundChange::Moved { from, to, .. }) = first_move else { panic!("no jump") };
    assert_eq!((to.0[0] - from.0[0]).abs(), 2);
    assert!(from.0[1] > to.0[1]);
    assert_eq!(ground.len(), 1331);
    let measured_angle = (10.0_f64 / 10.0).atan().to_degrees();
    let target_angle = crate::material::material(SAND).repose_angle_deg.unwrap();
    assert!(measured_angle - f64::from(target_angle) > 5.0);
    println!("E staircase: cells=1331 neighbors_per_surface_cell=8 adjacent_downward_destinations={allowed_targets} target_angle={target_angle} initial_angle={measured_angle:.0} first_jump={from:?}->{to:?} work={}", BUDGET - budget);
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
    assert_eq!(changes, [GroundChange::Falling { cell, material_id: SAND }]);
    assert_eq!(ground.active_len(), 0);
    assert_eq!(ground.len(), 0);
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
        GroundChange::Falling { cell, material_id } => falling.push((cell, material_id)),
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
                assert!(ground.deposit(&mut DepositSearch::new(cell), id, 0, solid, |_| false, &mut 512).is_some());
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
) -> (Ground, usize, usize) {
    let mut ground = Ground::default();
    let mut launched = 0;
    let mut landed = 0;
    let mut wait = std::collections::VecDeque::new();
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
            if ground.deposit(search, *id, 0, solid, |_| false, &mut deposit_budget).is_none() {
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
            if ground.deposit(&mut DepositSearch::new(site), material_id, 0, solid, |_| false, &mut deposit_budget).is_none() {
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
            return (ground, step - last_input_step, work);
        }
    }
    panic!("pile did not settle: held={} wait={} active={} work={work}", ground.len(), wait.len(), ground.active_len());
}

#[test]
fn point_source_drains_ten_thousand_cells() {
    let start = std::time::Instant::now();
    let (ground, steps, work) = pile(10_000, STONE, slope(STONE), 8);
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
    pub(crate) state_hash: String,
}

pub(crate) fn flank_fixture(id: u8) -> FlankMeasurement {
    let material = crate::material::material(id);
    let angle = material.repose_angle_deg.unwrap();
    let (ground, steps, work) = pile(40_000, id, material.repose_slope_squared_ppm().unwrap(), 1);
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
        pass, steps, work, state_hash: hash.finish(),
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
