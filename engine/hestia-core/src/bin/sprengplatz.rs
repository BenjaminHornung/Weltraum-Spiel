use std::time::{Duration, Instant};

use hestia_core::replay::Case;
use hestia_core::{
    CUT_CELL, DEFAULT_SEED, Edit, FLOOR_GRENADE_CELL, GRENADE_CELL, REPEAT_SPHERE_CENTERS,
    REPEAT_SPHERE_INTERVAL_STEPS, REPEAT_SPHERE_REST_STEPS, SPHERE_CENTER, SPHERE_IMPULSE,
    SPHERE_RADIUS, TerrainKind, WorkLimits, World, WorldConfig,
};

fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [case, run, options @ ..] = args.as_slice() else {
        return Err("usage: sprengplatz <S|M|M-floor|sphere|repeat-sphere|halle|turm|haus|haus-hole|haus-static|platte|haufen|haufen400|haufen800> <probe|repeat|steps> [--budgets=2,4,6,8,10] [--active-limit=N]".into());
    };
    if run == "repeat" {
        let scenario = match case.as_str() {
            "halle" => Case::Halle,
            "turm" => Case::Turm,
            "haus" => Case::Haus,
            "repeat-sphere" => Case::RepeatSphere,
            _ => return Err("repeat expects halle, turm, haus or repeat-sphere".into()),
        };
        if !options.is_empty() {
            return Err("repeat uses the default work limits".into());
        }
        let digest = scenario.verify()?;
        println!(
            "{}",
            serde_json::json!({ "case": case, "identicalRuns": 2, "digest": digest })
        );
        return Ok(());
    }
    let (terrain, edit, haufen_count) = match case.as_str() {
        "S" => (
            TerrainKind::Sprengplatz,
            Some(Edit::Cut { cell: CUT_CELL }),
            200,
        ),
        "M" => (
            TerrainKind::Sprengplatz,
            Some(Edit::Grenade { cell: GRENADE_CELL }),
            200,
        ),
        "M-floor" => (
            TerrainKind::Sprengplatz,
            Some(Edit::Grenade {
                cell: FLOOR_GRENADE_CELL,
            }),
            200,
        ),
        "sphere" => (
            TerrainKind::Sprengplatz,
            Some(Edit::Sphere {
                center: SPHERE_CENTER,
                radius: SPHERE_RADIUS,
                impulse: SPHERE_IMPULSE,
            }),
            200,
        ),
        "repeat-sphere" => (TerrainKind::Sprengplatz, None, 200),
        "halle"
        | "einsturz"
        | "hall-continuous"
        | "hall-empty-commands"
        | "hall-impact-pressure" => (TerrainKind::Halle, Some(Edit::StructureBlast), 200),
        "hall-roof-cuts" | "hall-spheres" => (TerrainKind::Halle, None, 200),
        "turm" => (TerrainKind::Turm, Some(Edit::StructureBlast), 200),
        "haus" => (TerrainKind::Haus, Some(Edit::HouseSideBlast), 200),
        "haus-hole" => (TerrainKind::Haus, Some(Edit::HouseWallHole), 200),
        "haus-static" => (TerrainKind::Haus, None, 200),
        "platte" => (TerrainKind::Platte, Some(Edit::StructureBlast), 200),
        "haufen" => (TerrainKind::Haufen, None, 200),
        "haufen400" => (TerrainKind::Haufen, None, 400),
        "haufen800" => (TerrainKind::Haufen, None, 800),
        _ => return Err("unknown case".into()),
    };
    let probe = run == "probe";
    let repeated = case == "repeat-sphere";
    let edit_step = if probe { 1 } else { 61 };
    let repeat_end = edit_step
        + (REPEAT_SPHERE_CENTERS.len() - 1) * REPEAT_SPHERE_INTERVAL_STEPS
        + REPEAT_SPHERE_REST_STEPS;
    let steps = if probe {
        if case == "hall-spheres" {
            // 20 seconds of input plus ten seconds to drain pending work.
            1800
        } else if case == "hall-impact-pressure" {
            900
        } else if matches!(
            case.as_str(),
            "hall-continuous" | "hall-empty-commands" | "hall-roof-cuts"
        ) {
            600
        } else if repeated {
            repeat_end
        } else if matches!(terrain, TerrainKind::Haus) {
            3600
        } else {
            240
        }
    } else {
        run.parse::<usize>()
            .ok()
            .filter(|&steps| steps >= 61)
            .ok_or("steps must be >= 61")?
    };
    if repeated && steps < repeat_end {
        return Err(format!("repeat-sphere needs at least {repeat_end} steps"));
    }
    let defaults = WorkLimits::for_terrain(terrain);
    let mut active_limit = if matches!(terrain, TerrainKind::Haufen) {
        haufen_count
    } else {
        defaults.active_limit
    };
    let mut budgets = vec![defaults.work_budget_ms];
    for option in options {
        if let Some(value) = option.strip_prefix("--budgets=") {
            budgets = value
                .split(',')
                .map(|v| v.parse::<f64>().map_err(|_| "invalid budget"))
                .collect::<Result<_, _>>()?;
        } else if let Some(value) = option.strip_prefix("--active-limit=") {
            active_limit = value.parse().map_err(|_| "invalid body limit")?;
        } else {
            return Err("unknown option".into());
        }
    }
    for budget in budgets {
        let mut world = World::new(WorldConfig {
            terrain,
            seed: DEFAULT_SEED,
            haufen_count,
        });
        if !world.configure_work(WorkLimits {
            work_budget_ms: budget,
            active_limit,
            ..defaults
        }) {
            return Err("world rejected the budget or body limit".into());
        }
        world.take_changes();
        let interval = Duration::from_secs_f64(1.0 / 60.0);
        let start = Instant::now();
        let mut due = start;
        let mut reports = Vec::with_capacity(steps);
        let mut edits_awaiting_release = Vec::new();
        let mut release_wave_steps = Vec::new();
        for step in 1..=steps {
            if !probe && let Some(wait) = due.checked_duration_since(Instant::now()) {
                std::thread::sleep(wait);
            }
            let entered_at = Instant::now();
            if let Some(index) = step.checked_sub(edit_step) {
                let remote = match case.as_str() {
                    "hall-continuous" | "hall-empty-commands" if (1..=240).contains(&index) => {
                        Some(index - 1)
                    }
                    "hall-impact-pressure" if (79..=360).contains(&index) => Some(index - 79),
                    _ => None,
                };
                if let Some(i) = remote {
                    let xs = [0, 4, 8, 12, 16, 20, 140, 144, 148, 152, 156];
                    let y = if case == "hall-empty-commands" { 64 } else { 0 };
                    world.submit(Edit::Cut {
                        cell: [xs[i / 36], y, (i % 36) as i32 * 4],
                    });
                } else if case == "hall-roof-cuts" && index < 600 {
                    // Two passes cut through both halves of the eight-cell roof.
                    world.submit(Edit::Cut {
                        cell: [
                            24 + 4 * (index % 28) as i32,
                            34 + 4 * ((index / 28) % 2) as i32,
                            8 + 8 * (index / 56) as i32,
                        ],
                    });
                } else if case == "hall-spheres" && index < 1200 && index % 10 == 0 {
                    let i = index / 10;
                    world.submit(Edit::Sphere {
                        center: [28 + 9 * (i % 12) as i32, 37, 12 + 10 * (i / 12) as i32],
                        radius: 5,
                        impulse: 2.0,
                    });
                }
            }
            if step == edit_step
                && let Some(edit) = edit
            {
                world.submit(edit);
                edits_awaiting_release.push(step);
            }
            if repeated
                && let Some(elapsed) = step.checked_sub(edit_step)
                && elapsed % REPEAT_SPHERE_INTERVAL_STEPS == 0
                && let Some(&center) =
                    REPEAT_SPHERE_CENTERS.get(elapsed / REPEAT_SPHERE_INTERVAL_STEPS)
            {
                world.submit(Edit::Sphere {
                    center,
                    radius: SPHERE_RADIUS,
                    impulse: SPHERE_IMPULSE,
                });
                edits_awaiting_release.push(step);
            }
            let report = world.step();
            if report.release_queue_length == 0
                && report.generation_pending == 0
                && report.connectivity_pending == 0
            {
                release_wave_steps.extend(
                    edits_awaiting_release
                        .drain(..)
                        .map(|start| step - start + 1),
                );
            }
            reports.push(report);
            world.take_changes();
            due = (due + interval).max(entered_at);
        }
        let longest_ms = reports
            .iter()
            .map(|report| report.total_ms)
            .fold(0.0_f64, f64::max);
        let peak_body_count = reports
            .iter()
            .map(|report| report.body_count)
            .max()
            .unwrap();
        let last = reports.last().unwrap();
        let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;
        let retirement_diagnostics = repeated.then(|| world.retirement_diagnostics());
        let balance_error_steps = reports
            .iter()
            .filter(|report| {
                report.initial_cells
                    != report.terrain_cells
                        + report.loose_cells
                        + report.body_cells
                        + report.particle_cells
                        + report.direct_removed_cells_total
                        + report.implicit_lost_cells_total
                        + report.unspawned_cells
                    || report.initial_mass_kg
                        != report.terrain_mass_kg
                            + report.loose_mass_kg
                            + report.body_mass_kg
                            + report.particle_mass_kg
                            + report.direct_removed_mass_kg
                            + report.implicit_lost_mass_kg
                            + report.unspawned_mass_kg
            })
            .count();
        println!(
            "{}",
            serde_json::json!({
                "case": case, "seed": DEFAULT_SEED, "editStep": edit_step, "workBudgetMs": budget,
                "activeLimit": active_limit, "elapsedMs": elapsed_ms,
                "achievedTimeScale": (steps as f64 * 1000.0 / 60.0) / elapsed_ms,
                "movingPeak": reports.iter().map(|report| report.moving_bodies).max(),
                "impactBodyFragments": reports.iter().map(|report| report.impact_body_fragments).sum::<usize>(),
                "impactBodyCells": reports.iter().map(|report| report.impact_body_cells).sum::<usize>(),
                "impactTerrainCells": reports.iter().map(|report| report.impact_terrain_cells).sum::<usize>(),
                "firstReleaseWaveSteps": release_wave_steps.first(), "releaseWaveSteps": release_wave_steps,
                "firstMovingStep": reports.iter().find(|r| r.moving_bodies > 0).map(|r|r.step),
                "firstReturnStep": reports.iter().find(|r| r.returned_bodies > 0).map(|r|r.step),
                "stepsOverWorkBudget": reports.iter().filter(|r|r.work_units > r.work_available_units).count(),
                "longestMs": longest_ms,
                "stepsAbove25Ms": reports.iter().filter(|report| report.total_ms > 25.0).count(),
                "restQuietWindowEndStep": last.rest_quiet_window_end_step,
                "restSettledStep": last.rest_settled_step,
                "restStableSteps": last.rest_stable_steps,
                "retirementWakeWaves": last.retirement_wake_waves,
                "restRetainedLargeBodies": last.rest_retained_large_bodies,
                "restRetainedGeometryBodies": last.rest_retained_geometry_bodies,
                "peakBodyCount": peak_body_count, "bodyCount": last.body_count,
                "releaseQueueLength": last.release_queue_length, "returnStats": last.return_stats,
                "releaseWaitMaxSteps": last.release_wait_max_steps,
                "overloadParticleFragments": reports.iter().map(|report| report.overload_particle_fragments).sum::<usize>(),
                "overloadParticleSteps": reports.iter().filter(|report| report.overload_particle_fragments > 0).count(),
                "escapedDebrisBodies": reports.iter().map(|report| report.escaped_debris_bodies).sum::<usize>(),
                "escapedDebrisCells": reports.iter().map(|report| report.escaped_debris_cells).sum::<usize>(),
                "retirementDiagnostics": retirement_diagnostics,
                "balanceErrorSteps": balance_error_steps,
                "stateHash": world.state_hash(),
                "fragmentCellsTotal": last.fragment_cells_total,
                "fragmentParticleCellsTotal": last.fragment_particle_cells_total,
                "stabilityReleasedCells": reports.iter().map(|report| report.stability_released_cells).sum::<usize>(),
                "stepTimes": reports,
            })
        );
    }
    Ok(())
}
