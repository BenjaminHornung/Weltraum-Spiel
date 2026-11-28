use std::time::{Duration, Instant};

use hestia_core::{
    CUT_CELL, DEFAULT_SEED, Edit, FLOOR_GRENADE_CELL, FragmentShape, GRENADE_CELL, TerrainKind,
    World, WorldConfig,
};

fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [class, shape, run] = args.as_slice() else {
        return Err(
            "usage: sprengplatz <S|M|M-floor> <compound|voxels> <smoke|steps, >= 61>".into(),
        );
    };
    let edit = match class.as_str() {
        "S" => Edit::Cut { cell: CUT_CELL },
        "M" => Edit::Grenade { cell: GRENADE_CELL },
        "M-floor" => Edit::Grenade {
            cell: FLOOR_GRENADE_CELL,
        },
        _ => return Err("class must be S, M, or M-floor".into()),
    };
    let fragment_shape = match shape.as_str() {
        "compound" => FragmentShape::Compound,
        "voxels" => FragmentShape::Voxels,
        _ => return Err("shape must be compound or voxels".into()),
    };
    let (steps, edit_step) = if run == "smoke" {
        (1, 0)
    } else {
        let steps = run.parse::<usize>().ok().filter(|&steps| steps >= 61);
        (
            steps.ok_or("a measurement run needs at least 61 steps")?,
            60,
        )
    };
    let start = Instant::now();
    let mut world = World::new(WorldConfig {
        terrain: TerrainKind::Sprengplatz,
        seed: DEFAULT_SEED,
        fragment_shape,
    });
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
    let mut changed_blocks = 0;
    let mut sizes = Vec::new();
    let start = Instant::now();
    for index in 0..steps {
        let due = start + Duration::from_secs_f64(index as f64 / 60.0);
        if let Some(wait) = due.checked_duration_since(Instant::now()) {
            std::thread::sleep(wait);
        }
        if index == edit_step {
            world.submit(edit);
        }
        reports.push(world.step());
        if index == edit_step {
            let changes = world.take_changes();
            changed_blocks = changes.blocks.len();
            sizes.extend(changes.new_bodies.into_iter().map(|body| body.cells.len()));
        }
    }
    sizes.sort_unstable();
    let chips = sizes.iter().filter(|&&size| size == 1).count();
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
            "changedBlocks": changed_blocks,
            "fragmentSizes": sizes,
            "fragments": sizes.len() - chips,
            "chips": chips,
            "elapsedMs": start.elapsed().as_secs_f64() * 1000.0,
            "stepTimes": reports,
        })
    );
    Ok(())
}
