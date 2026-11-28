use std::time::{Duration, Instant};

use hestia_core::{
    CUT_CELL, DEFAULT_SEED, Edit, FLOOR_GRENADE_CELL, FragmentShape, GRENADE_CELL, SPHERE_CENTER,
    SPHERE_IMPULSE, SPHERE_RADIUS, TerrainKind, WorkLimits, World, WorldConfig,
};

fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [class, shape, run, options @ ..] = args.as_slice() else {
        return Err(
            "usage: sprengplatz <S|M|M-floor|sphere|haufen> <compound|voxels> <smoke|steps, >= 61> [active-limit]".into(),
        );
    };
    let edit = match class.as_str() {
        "S" => Some(Edit::Cut { cell: CUT_CELL }),
        "M" => Some(Edit::Grenade { cell: GRENADE_CELL }),
        "M-floor" => Some(Edit::Grenade {
            cell: FLOOR_GRENADE_CELL,
        }),
        "sphere" => Some(Edit::Sphere {
            center: SPHERE_CENTER,
            radius: SPHERE_RADIUS,
            impulse: SPHERE_IMPULSE,
        }),
        "haufen" => None,
        _ => return Err("class must be S, M, M-floor, sphere, or haufen".into()),
    };
    let fragment_shape = match shape.as_str() {
        "compound" => FragmentShape::Compound,
        "voxels" => FragmentShape::Voxels,
        _ => return Err("shape must be compound or voxels".into()),
    };
    let smoke = run == "smoke";
    let (steps, edit_step) = if smoke {
        (24, 0)
    } else {
        let steps = run.parse::<usize>().ok().filter(|&steps| steps >= 61);
        (
            steps.ok_or("a measurement run needs at least 61 steps")?,
            60,
        )
    };
    let terrain = if edit.is_some() {
        TerrainKind::Sprengplatz
    } else {
        TerrainKind::Haufen
    };
    let mut limits = WorkLimits::for_terrain(terrain);
    match options {
        [] => {}
        [limit] => limits.active_limit = limit.parse().map_err(|_| "invalid active limit")?,
        _ => return Err("expected at most one active limit".into()),
    }
    let active_limit = limits.active_limit;
    let start = Instant::now();
    let mut world = World::new(WorldConfig {
        terrain,
        seed: DEFAULT_SEED,
        fragment_shape,
    });
    if !world.configure_work(limits) {
        return Err("active limit must be 1..=200".into());
    }
    let setup_ms = start.elapsed().as_secs_f64() * 1000.0;
    let initial = world.take_changes();
    let initial_blocks = initial.blocks.len();
    let occupied_cells: u32 = initial
        .blocks
        .iter()
        .flat_map(|block| block.bits)
        .map(u8::count_ones)
        .sum();
    drop(initial);

    let mut reports = Vec::with_capacity(steps);
    let mut touched_blocks = std::collections::BTreeSet::new();
    let mut sizes = Vec::new();
    let mut particle_sizes = Vec::new();
    let start = Instant::now();
    let interval = Duration::from_secs_f64(1.0 / 60.0);
    let mut due = start;
    for index in 0..steps {
        if !smoke && let Some(wait) = due.checked_duration_since(Instant::now()) {
            std::thread::sleep(wait);
        }
        let entered_at = Instant::now();
        if index == edit_step
            && let Some(edit) = edit
        {
            world.submit(edit);
        }
        reports.push(world.step());
        let changes = world.take_changes();
        touched_blocks.extend(changes.blocks.into_iter().map(|block| block.key));
        sizes.extend(changes.new_bodies.into_iter().map(|body| body.cells.len()));
        particle_sizes.extend(
            changes
                .particles
                .into_iter()
                .map(|particle| particle.cell_count),
        );
        due = (due + interval).max(entered_at);
    }
    sizes.sort_unstable();
    println!(
        "{}",
        serde_json::json!({
            "class": class,
            "shape": fragment_shape,
            "seed": DEFAULT_SEED,
            "edit": format!("{edit:?}"),
            "setupMs": setup_ms,
            "initialBlocks": initial_blocks,
            "occupiedCells": occupied_cells,
            "changedBlocks": touched_blocks.len(),
            "activeLimit": active_limit,
            "fragmentSizes": sizes,
            "fragments": sizes.len(),
            "particleSizes": particle_sizes,
            "elapsedMs": start.elapsed().as_secs_f64() * 1000.0,
            "stepTimes": reports,
        })
    );
    Ok(())
}
