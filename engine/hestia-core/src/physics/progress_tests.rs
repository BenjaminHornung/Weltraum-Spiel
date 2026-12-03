use super::*;
use crate::DEFAULT_SEED;

const CUT_COUNT: usize = 600;
const CITY: &[u8] = include_bytes!("../../../../apps/weltraum-browser/src/engine-v2/city/city-block.bin");

fn roof_cut(index: usize) -> [i32; 3] {
    [
        24 + 4 * (index % 28) as i32,
        34 + 4 * ((index / 28) % 2) as i32,
        8 + 8 * (index / 56) as i32,
    ]
}

fn hall() -> World {
    World::new(WorldConfig { terrain: TerrainKind::Halle, seed: DEFAULT_SEED, haufen_count: 200 })
}

#[test]
fn small_fragments_leave_body_slots_under_pressure() {
    let mut world = hall();
    world.limits.active_limit = 10;
    for x in 0..9 {
        let voxel = Voxel { cell: Cell([x, 0, 0]), material_id: 7 };
        world.insert_fragment(
            PreparedFragment::new(&[voxel]), vec![voxel], Pose::IDENTITY, Vector::ZERO,
        );
    }
    for (x, length) in [(0, 64), (8, 80)] {
        let members: Vec<_> = crate::structure::cells(Cell([x, 70, 32]), Cell([1, 1, length]))
            .map(|cell| Voxel { cell, material_id: 7 })
            .collect();
        for &voxel in &members {
            world.terrain.insert(voxel);
        }
        world.queue_fixture(QueuedFragment {
            members,
            detached_step: 0,
            distance_squared: x,
            overload_started: false,
            geometry: None,
        });
    }
    world.take_changes();
    world.step = 30;
    let mut report = StepReport::default();
    world.release_fragments(&mut WorkBudget::new(6_000), &mut report);
    assert_eq!(report.overload_particle_cells, 64, "small fragment consumes the last body slot");
    assert_eq!(report.large_terrain_body_cells, 80, "large fragment retains its geometry");
    assert_eq!(world.awake_for_admission(), 10);
    assert!(world.release_queue.is_empty());
}

impl StepReport {
    pub(super) fn measure_terrain_release(&mut self, packet: ReleasePacket, large: bool, cells: usize) {
        if large && packet.overload_particle {
            self.large_terrain_overload_cells += cells;
        }
        if large && packet.makes_body {
            self.large_terrain_body_cells += cells;
        }
    }
}

#[test]
#[ignore = "120 Kugeln, native Vergleichsmessung"]
fn hall_spheres_release_pressure() {
    let mut world = hall();
    world.take_changes();
    let mut total_overload = 0;
    let mut large_overload = 0;
    let mut large_bodies = 0;
    let mut max_detached_age = 0;
    let mut max_queue_age = 0;
    let mut max_release_age = 0;
    let mut max_awake = 0;
    let mut offered = 0;
    let mut accepted = 0;
    let mut peak_work = 0;
    let mut peak_total_ms: f64 = 0.0;
    let mut peak_physics_ms: f64 = 0.0;
    let mut peak_mean_60: f64 = 0.0;
    let mut mean_step = 0;
    let mut recent = [0.0; 60];
    let mut sum = 0.0;
    for step in 1..=1800 {
        if step <= 1200 && (step - 1) % 10 == 0 {
            offered += 1;
            let i = (step - 1) / 10;
            world.submit(Edit::Sphere {
                center: [28 + 9 * (i % 12), 37, 12 + 10 * (i / 12)],
                radius: 5,
                impulse: 2.0,
            });
        }
        let report = world.step();
        assert_step_accounting(&report);
        total_overload += report.overload_particle_cells;
        large_overload += report.large_terrain_overload_cells;
        large_bodies += report.large_terrain_body_cells;
        max_detached_age = max_detached_age.max(report.oldest_detached_wait_steps);
        max_queue_age = max_queue_age.max(report.oldest_queued_wait_steps);
        max_release_age = max_release_age.max(report.release_wait_max_steps);
        max_awake = max_awake.max(report.active_bodies);
        accepted += report.edits_accepted;
        peak_work = peak_work.max(report.work_units);
        peak_total_ms = peak_total_ms.max(report.total_ms);
        peak_physics_ms = peak_physics_ms.max(report.physics_ms);
        let age_slot = (step as usize - 1) % recent.len();
        sum += report.total_ms - recent[age_slot];
        recent[age_slot] = report.total_ms;
        if step >= 60 && sum / 60.0 > peak_mean_60 {
            peak_mean_60 = sum / 60.0;
            mean_step = step;
        }
        if report.overload_particle_cells >= 1000 {
            println!("p{step} overload={} largeLowerBound={} awake={} detached={}",
                report.overload_particle_cells, report.large_terrain_overload_cells,
                report.active_bodies, report.oldest_detached_wait_steps);
        }
        world.take_changes();
        if step == 1800 {
            println!(
                "p1800 totalOverload={total_overload} largeOverloadLowerBound={large_overload} largeBodyCells={large_bodies} maxDetached={max_detached_age} maxQueue={max_queue_age} maxRelease={max_release_age} maxAwake={max_awake} offered={offered} acceptedIncludingImpacts={accepted} peakWork={peak_work} terrain={} body={} particle={} directRemoved={} implicitLost={} returnedTerrain={} returnedParticle={} returned={} queued={} detached={} editPending={} impactPending={} hash={}",
                report.terrain_cells, report.body_cells, report.particle_cells,
                report.direct_removed_cells_total, report.implicit_lost_cells_total,
                report.return_stats.terrain_cells, report.return_stats.particle_cells,
                report.return_stats.bodies, report.release_queue_length, report.detached_waiting_cells,
                report.edits_waiting + report.edits_in_progress, report.impact_pending, world.state_hash()
            );
            println!("native peakTotalMs={peak_total_ms:.3} peakPhysicsMs={peak_physics_ms:.3} peakMean60Ms={peak_mean_60:.3} endOfPeakWindow={mean_step}");
            assert_eq!(offered, 120);
            assert!(max_detached_age <= 300 && max_queue_age <= 300 && max_release_age <= 300);
            assert_eq!(report.release_queue_length + report.detached_waiting_cells
                + report.edits_waiting + report.edits_in_progress + report.impact_pending, 0);
        }
    }
}

#[derive(Debug, Default)]
struct CutTrace {
    first_release: Option<u64>,
    threshold_cut_committed: Option<u64>,
    first_movement: Option<u64>,
    steps: u64,
    releases: usize,
    completed_searches: usize,
    restarts: usize,
    edits_accepted: usize,
    edits_waiting: usize,
    terrain_cells: usize,
    body_cells: usize,
    particle_cells: usize,
    detached_waiting_cells: usize,
    removed_cells: usize,
    implicit_lost_cells: usize,
}

fn assert_step_accounting(report: &StepReport) {
    assert!(report.work_units <= report.work_available_units && report.work_available_units <= 6000);
    assert!(report.work_by_kind.connectivity.units <= CONNECTIVITY_PRICE.units(CONNECTIVITY_STEP_UNITS));
    assert!(report.connectivity_label_operations <= CONNECTIVITY_LABEL_OPERATIONS);
    if report.edit_work_units > report.edits_accepted * edits::EDIT_ADMISSION_UNITS {
        assert!(report.work_by_kind.connectivity.units <= CONNECTIVITY_PRICE.units(CONNECTIVITY_STEP_UNITS_WITH_EDITS));
        assert!(report.connectivity_label_operations <= CONNECTIVITY_LABEL_OPERATIONS_WITH_EDITS);
    }
    assert!(report.connectivity_order_operations <= CONNECTIVITY_ORDER_OPERATIONS);
    assert!(report.connectivity_seam_operations <= CONNECTIVITY_SEAM_OPERATIONS);
    assert!(report.enqueue_member_visits <= ENQUEUE_MEMBER_VISITS);
    assert!(report.enqueue_geometry_visits <= report.enqueue_member_visits);
    assert!(report.enqueue_order_visits <= ENQUEUE_ORDER_VISITS);
    assert!(report.enqueue_distance_visits <= TOPOLOGY_STEP_UNITS * 16);
    super::material_balance::assert_conserved(report);
}

fn trace_cuts(prefix: usize, threshold: usize, continue_all_cuts: bool) -> CutTrace {
    let mut world = hall();
    world.take_changes();
    let mut trace = CutTrace::default();
    for step in 1..=prefix as u64 + 600 {
        if step <= prefix as u64 {
            world.submit(Edit::Cut { cell: roof_cut(step as usize - 1) });
        }
        let report = world.step();
        trace.steps = step;
        trace.restarts += report.edit_search_restarts;
        trace.edits_accepted += report.edits_accepted;
        trace.edits_waiting = report.edits_waiting + report.edits_in_progress;
        trace.terrain_cells = report.terrain_cells;
        trace.body_cells = report.body_cells;
        trace.particle_cells = report.particle_cells;
        trace.detached_waiting_cells = report.detached_waiting_cells;
        trace.removed_cells = report.direct_removed_cells_total;
        trace.implicit_lost_cells = report.implicit_lost_cells_total;
        trace.completed_searches += report.stability_passes_completed;
        trace.releases = report.fragment_cells_total;
        assert_step_accounting(&report);
        if trace.releases > 0 && trace.first_release.is_none() {
            trace.first_release = Some(step);
        }
        if report.moving_bodies > 0 && trace.first_movement.is_none() {
            trace.first_movement = Some(step);
        }
        if step >= threshold as u64 && trace.threshold_cut_committed.is_none()
            && !world.terrain.contains(Cell(roof_cut(threshold - 1)))
        {
            trace.threshold_cut_committed = Some(step);
        }
        world.take_changes();
        if trace.first_release.is_some() && (!continue_all_cuts || step == prefix as u64) {
            break;
        }
        if step >= prefix as u64 && report.edits_waiting + report.edits_in_progress
            + report.generation_pending + report.connectivity_pending + report.release_queue_length == 0
        {
            break;
        }
    }
    trace
}

#[test]
#[ignore = "native 600-cut progress acceptance with same-input prefix controls"]
fn roof_cuts_keep_releasing_under_continuous_input() {
    let mut lower = 0;
    let mut upper = CUT_COUNT;
    let full_prefix = trace_cuts(upper, upper, false);
    eprintln!("full prefix {upper}: {full_prefix:?}");
    assert!(full_prefix.first_release.is_some(), "all 600 cuts do not detach a fragment");
    while upper - lower > 1 {
        let prefix = lower + (upper - lower) / 2;
        let trace = trace_cuts(prefix, prefix, false);
        eprintln!("prefix {prefix}: {trace:?}");
        if trace.first_release.is_some() {
            upper = prefix;
        } else {
            lower = prefix;
        }
    }
    let negative = (lower > 0).then(|| trace_cuts(lower, lower, false));
    let positive = trace_cuts(upper, upper, false);
    let sustained = trace_cuts(CUT_COUNT, upper, true);
    eprintln!("boundary {lower}/{upper}: {negative:?} / {positive:?}; sustained {sustained:?}");
    assert!(negative.is_none_or(|trace| trace.first_release.is_none()));
    assert!(positive.first_release.is_some());
    let committed = sustained.threshold_cut_committed.expect("detaching cut must commit");
    let release = sustained.first_release.expect("continuous edits must release a fragment");
    assert!(release <= committed + 120 && release <= upper as u64 + 120,
        "first release {release}, cut offered {upper} and committed {committed}");
    assert!(sustained.completed_searches > 0);
}

fn first_movement(mut world: World, step_of_edit: u64, edit: Edit, through: u64) -> u64 {
    world.take_changes();
    for step in 1..=through {
        if step == step_of_edit {
            world.submit(edit);
        }
        let report = world.step();
        if report.removed_cells > 0 || report.stability_passes_completed > 0
            || report.released_bodies > 0 || report.moving_bodies > 0
            || report.work_by_kind.connectivity.units > 0
        {
            eprintln!("step {step}: removed={}, stability={}, connectivity={}, detached={}, queued={}, bodies={}, moving={}",
                report.removed_cells, report.stability_work_units, report.connectivity_work_units,
                report.stability_released_cells, report.release_queue_length, report.released_bodies,
                report.moving_bodies);
            if report.work_by_kind.connectivity.units > 0 {
                eprintln!("  graph {:.3}ms, {} units, {} label / {} order / {} seam operations",
                    report.connectivity_ms, report.work_by_kind.connectivity.units,
                    report.connectivity_label_operations, report.connectivity_order_operations,
                    report.connectivity_seam_operations);
            }
        }
        assert_step_accounting(&report);
        world.take_changes();
        if report.moving_bodies > 0 {
            return step;
        }
    }
    panic!("no first movement through step {through}");
}

#[test]
#[ignore = "native city and hall first-movement acceptance"]
fn city_f4_and_hall_blast_first_movement() {
    let city_step = first_movement(
        World::city_view(DEFAULT_SEED, CITY).unwrap(),
        30, Edit::Sphere { center: [238, 40, 266], radius: 10, impulse: 2.0 }, 130,
    );
    let hall_step = first_movement(hall(), 1, Edit::StructureBlast, 130);
    eprintln!("D first movement: F4={city_step}, hall blast={hall_step}");
    assert!(city_step <= 64 && hall_step <= 30, "first movement F4={city_step}, hall blast={hall_step}");
}

#[test]
#[ignore = "native F2 first-shot standing workload diagnostic"]
fn city_f2_first_shot_standing_slices() {
    let mut world = World::city_view(DEFAULT_SEED, CITY).unwrap();
    world.take_changes();
    let mut passes = 0;
    for step in 1..=89 {
        if step == 30 {
            world.submit(Edit::Sphere { center: [176, 22, 52], radius: 6, impulse: 2.0 });
        }
        let report = world.step();
        passes += report.stability_passes_completed;
        if report.stability_work_units > 0 {
            eprintln!("F2 step {step}: standing {:.3}ms, {} units, total {:.3}ms, detached {}",
                report.stability_ms, report.stability_work_units, report.total_ms, report.stability_released_cells);
        }
        assert_step_accounting(&report);
        world.take_changes();
    }
    assert!(passes > 0);
}

#[test]
#[ignore = "Schutt 1b: integrated native rest, material and retirement acceptance"]
fn rubble_city_and_hall_until_rest() {
    let mut passed = true;
    for (scene, mut world, deadline, limit) in [
        ("F4", World::city_view(DEFAULT_SEED, CITY).unwrap(), 1_800, 24_000),
        ("hall-spheres", hall(), 2_400, 24_000),
    ] {
        world.take_changes();
        let mut units = 0u64;
        let mut discarded = 0u64;
        let mut reasons = RetirementDiscardReasons::default();
        let (mut deposit_started, mut deposit_discarded, mut deposit_waste) = (0u64, 0u64, 0u64);
        let (mut return_started, mut return_discarded, mut return_waste) = (0u64, 0u64, 0u64);
        let mut emergency_cells = 0u64;
        let (mut tile_changes, mut tile_wakes, mut timer_resets) = (0, 0, 0);
        let mut below_floor = 0u64;
        let mut max_sleep = 0;
        let mut max_packet_age = 0;
        let mut first_movement = None;
        let mut first_quiet = None;
        let mut quiet_for = 0;
        for step in 1..=limit {
            if scene == "F4" && step == 30 {
                world.submit(Edit::Sphere { center: [238, 40, 266], radius: 10, impulse: 2.0 });
            }
            if scene == "hall-spheres" && step <= 1191 && (step - 1) % 10 == 0 {
                let i = ((step - 1) / 10) as i32;
                world.submit(Edit::Sphere {
                    center: [28 + 9 * (i % 12), 37, 12 + 10 * (i / 12)], radius: 5, impulse: 2.0,
                });
            }
            let report = world.step();
            assert_step_accounting(&report);
            units += report.work_units as u64;
            discarded += (report.deposit_discarded_work_units + report.retirement_discarded_work_units) as u64;
            deposit_started += report.deposit_searches_started as u64;
            deposit_discarded += report.deposit_searches_discarded as u64;
            deposit_waste += report.deposit_discarded_work_units as u64;
            return_started += report.retirement_preparations_started as u64;
            return_discarded += report.retirement_preparations_discarded as u64;
            return_waste += report.retirement_discarded_work_units as u64;
            emergency_cells += report.emergency_deposits.iter().map(|event| u64::from(event.cell_count)).sum::<u64>();
            let why = &report.retirement_discards_by_reason;
            assert_eq!(report.retirement_preparations_discarded,
                why.terrain + why.rubble + why.landing_surface + why.neighbor_moved_or_woken + why.other);
            reasons.terrain += why.terrain;
            reasons.rubble += why.rubble;
            reasons.landing_surface += why.landing_surface;
            reasons.neighbor_moved_or_woken += why.neighbor_moved_or_woken;
            reasons.other += why.other;
            tile_changes += report.loose_collider_tile_changes;
            tile_wakes += report.loose_sleeping_bodies_woken;
            timer_resets += report.loose_awake_sleep_timers_reset;
            below_floor += report.implicit_losses.iter()
                .filter(|loss| loss.reason == ImplicitLossReason::BelowFloor)
                .map(|loss| u64::from(loss.cell_count)).sum::<u64>();
            max_sleep = max_sleep.max(report.max_sleeping_body_age_steps);
            max_packet_age = max_packet_age.max(report.oldest_packet_wait_steps).max(report.completed_packet_age_steps);
            if report.moving_bodies > 0 { first_movement.get_or_insert(step); }
            let all_edits_offered = step >= if scene == "F4" { 30 } else { 1191 };
            if all_edits_offered && report.rest_stable_steps > 0 && report.body_count == 0
                && report.flight_packets == 0 && report.loose_active_cells == 0 && !report.loose_history_pending
                && report.impact_pending == 0 && report.connectivity_pending == 0 && report.generation_pending == 0
                && report.release_queue_length == 0 && report.edits_waiting == 0 && report.edits_in_progress == 0 {
                first_quiet.get_or_insert(step);
                quiet_for += 1;
            } else {
                first_quiet = None;
                quiet_for = 0;
            }
            if step == deadline || step % 6_000 == 0 {
                eprintln!("{scene} checkpoint={step} awake={} moving={} bodies={} flightPackets={} looseActive={} sleepingAge={} packetAge={} units={units} discarded={discarded}",
                    report.active_bodies, report.moving_bodies, report.body_count, report.flight_packets,
                    report.loose_active_cells, report.max_sleeping_body_age_steps, report.oldest_packet_wait_steps);
            }
            if quiet_for == 120 || step == limit {
                let ok = quiet_for == 120 && first_quiet.is_some_and(|s| s <= deadline)
                    && max_sleep <= 300 && max_packet_age <= 300 && discarded * 10 <= units
                    && below_floor == 0
                    && (scene != "F4" || first_movement.is_some_and(|s| s <= 64) && report.implicit_lost_cells_total == 0);
                passed &= ok;
                eprintln!("{scene} pass={ok} step={step} firstMovement={first_movement:?} quietSince={first_quiet:?} quietSteps={quiet_for} maxSleep={max_sleep} maxPacketAge={max_packet_age} discarded={discarded} units={units} hash={} material={}",
                    world.state_hash(), serde_json::to_string(&report.material_balance).unwrap());
                eprintln!("{scene} belowFloor={below_floor} lostTotal={} tileChanges={tile_changes} wokenByTile={tile_wakes} sleepTimersReset={timer_resets} discardReasons={}",
                    report.implicit_lost_cells_total, serde_json::to_string(&reasons).unwrap());
                eprintln!("{scene} depositStarted={deposit_started} depositDiscarded={deposit_discarded} depositWastedUnits={deposit_waste} returnStarted={return_started} returnDiscarded={return_discarded} returnWastedUnits={return_waste} emergencyCells={emergency_cells}");
                if report.body_count > 0 {
                    eprintln!("{scene} remainingBodies={}", serde_json::to_string(&world.retirement_diagnostics()).unwrap());
                }
                world.take_changes();
                break;
            }
            world.take_changes();
        }
    }
    assert!(passed, "integrated native acceptance; see both scene results");
}
