use hestia_core::{DEFAULT_SEED, Edit, StepReport, TerrainKind, WorkLimits, World, WorldConfig};

fn hall(active_limit: usize, work_budget_ms: f64) -> World {
    let mut world = World::new(WorldConfig {
        terrain: TerrainKind::Halle,
        seed: DEFAULT_SEED,
        haufen_count: 200,
    });
    assert!(world.configure_work(WorkLimits {
        active_limit,
        work_budget_ms,
        ..WorkLimits::for_terrain(TerrainKind::Halle)
    }));
    world.take_changes();
    world
}

fn assert_balance(r: &StepReport) {
    assert_eq!(
        r.initial_cells,
        r.terrain_cells + r.body_cells + r.particle_cells + r.direct_removed_cells_total
    );
    assert_eq!(
        r.initial_mass_kg,
        r.terrain_mass_kg + r.body_mass_kg + r.particle_mass_kg + r.direct_removed_mass_kg
    );
}

fn remote_cut(index: usize, y: i32) -> Edit {
    let xs = [0, 4, 8, 12, 16, 20, 140, 144, 148, 152, 156];
    Edit::Cut {
        cell: [xs[index / 36], y, (index % 36) as i32 * 4],
    }
}

#[test]
fn distant_cuts_and_empty_commands_allow_roof_release_and_impact() {
    let simulate = |cut_height: Option<i32>| {
        let mut world = hall(240, 6.0);
        world.submit(Edit::StructureBlast);
        let mut release = None;
        let mut fracture = None;
        let mut floor_damage = None;
        for step in 1..=241 {
            if step > 1
                && let Some(y) = cut_height
            {
                world.submit(remote_cut(step - 2, y));
            }
            let report = world.step();
            assert_balance(&report);
            if report.impact_terrain_cells > 0 {
                floor_damage.get_or_insert(step);
            }
            let changes = world.take_changes();
            if changes
                .new_bodies
                .iter()
                .any(|body| body.cells.len() == 100_352)
            {
                release.get_or_insert(step);
            }
            if changes.removed_ids.contains(&1)
                && changes.new_bodies.len() > 1
                && report.impact_body_cells > 0
            {
                fracture.get_or_insert(step);
            }
        }
        println!(
            "remote y={cut_height:?} release={release:?} fracture={fracture:?} hash={}",
            world.state_hash()
        );
        (release.unwrap(), fracture.unwrap(), floor_damage.unwrap())
    };
    let baseline = simulate(None);
    assert!(baseline.0 <= 20);
    assert_eq!(simulate(Some(64)), baseline);
    assert!(simulate(Some(0)).0 <= baseline.0 + 10);
}

#[test]
fn one_slot_replaces_the_broken_roof_with_a_smaller_child_and_debris() {
    let mut world = hall(1, 6.0);
    world.submit(Edit::StructureBlast);
    let mut roof = None;
    for step in 1..=900 {
        let report = world.step();
        assert_balance(&report);
        assert!(report.active_bodies <= 1);
        assert!(
            report.work_units <= report.work_available_units,
            "step {step}"
        );
        let changes = world.take_changes();
        if let Some((parent, parent_cells)) = roof {
            if !changes.removed_ids.contains(&parent) {
                continue;
            }
            assert_eq!(changes.new_bodies.len(), 1);
            let child = &changes.new_bodies[0];
            let particles: usize = changes
                .particles
                .iter()
                .map(|group| group.cell_count as usize)
                .sum();
            assert_ne!(child.id, parent);
            assert!(child.cells.len() < parent_cells && particles > 1);
            assert_eq!(
                child.cells.len() + particles,
                parent_cells + report.impact_terrain_cells
            );
            assert!(report.overload_particle_fragments > 0);
            println!(
                "limit=1 step={step} parent={parent_cells} child={} particles={particles} hash={}",
                child.cells.len(),
                world.state_hash()
            );
            return;
        }
        if let [body] = changes.new_bodies.as_slice() {
            assert_eq!(body.cells.len(), 100_352);
            roof = Some((body.id, body.cells.len()));
        }
    }
    panic!("roof never transferred to a smaller body and debris");
}

#[test]
fn large_fracture_finishes_without_borrowing_work_from_a_future_step() {
    // The initial 1,152-cell support cut fits. The many-child impact transfer
    // needs more than 1,250 units and has to earn those units over several steps.
    let mut world = hall(240, 1.25);
    world.submit(Edit::StructureBlast);
    let mut parent_id = None;
    for step in 1..=900 {
        let report = world.step();
        assert_balance(&report);
        assert!(report.work_units <= report.work_available_units,
            "step {step} spent {} of {} units", report.work_units, report.work_available_units);
        let changes = world.take_changes();
        if let Some(parent) = parent_id {
            if changes.removed_ids.contains(&parent) {
                assert!(changes.new_bodies.len() > 1 && report.impact_body_cells == 1);
                let cells: usize = changes.new_bodies.iter().map(|body| body.cells.len()).sum();
                let particles: usize = changes.particles.iter().map(|group| group.cell_count as usize).sum();
                assert_eq!(cells + particles, 100_352 + report.impact_terrain_cells);
                println!("budget=1250 step={step} children={} body_cells={cells} particle_cells={particles} hash={}", changes.new_bodies.len(), world.state_hash());
                return;
            }
        } else if let Some(body) = changes.new_bodies.iter().find(|body| body.cells.len() == 100_352) {
            parent_id = Some(body.id);
        }
    }
    panic!("large parent never completed its impact transfer");
}
