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
        r.terrain_cells + r.loose_cells + r.body_cells + r.particle_cells + r.direct_removed_cells_total
            + r.implicit_lost_cells_total + r.unspawned_cells
    );
    assert_eq!(
        r.initial_mass_kg,
        r.terrain_mass_kg + r.loose_mass_kg + r.body_mass_kg + r.particle_mass_kg + r.direct_removed_mass_kg
            + r.implicit_lost_mass_kg + r.unspawned_mass_kg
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
    const LAST_OFFER_STEP: usize = 241;
    const LAST_OBSERVATION_STEP: usize = 480;
    let simulate = |cut_height: Option<i32>| {
        let mut world = hall(240, 6.0);
        world.submit(Edit::StructureBlast);
        let mut release = None;
        let mut fracture = None;
        let mut floor_damage = None;
        for step in 1..=LAST_OBSERVATION_STEP {
            if (2..=LAST_OFFER_STEP).contains(&step)
                && let Some(y) = cut_height
            {
                world.submit(remote_cut(step - 2, y));
            }
            let report = world.step();
            assert_balance(&report);
            assert!(report.work_units <= report.work_available_units, "step {step}");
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
                if cut_height != Some(0) {
                    assert_eq!(report.direct_removed_cells_total, 1_152);
                }
            }
            if changes.removed_ids.contains(&1)
                && changes.new_bodies.len() > 1
                && report.impact_body_cells > 0
            {
                fracture.get_or_insert(step);
            }
            if step >= LAST_OFFER_STEP && release.is_some() && fracture.is_some() && floor_damage.is_some() {
                break;
            }
        }
        println!(
            "remote y={cut_height:?} release={release:?} fracture={fracture:?} floor={floor_damage:?} hash={}",
            world.state_hash()
        );
        let release = release.expect("the complete roof must detach");
        let floor_damage = floor_damage.expect("the detached roof must chip the floor");
        let fracture = fracture.expect("the roof impact must finish its queued fracture");
        assert!(release <= LAST_OFFER_STEP && floor_damage <= LAST_OFFER_STEP);
        assert!(release < floor_damage && floor_damage <= fracture);
        (release, floor_damage)
    };
    let baseline = simulate(None);
    // Empty commands leave the detach and contact timing unchanged.
    assert_eq!(simulate(Some(64)), baseline);
    simulate(Some(0));
}

#[test]
fn one_slot_replaces_the_broken_roof_with_a_smaller_child_and_debris() {
    let mut world = hall(1, 6.0);
    world.submit(Edit::StructureBlast);
    let mut roof = None;
    let mut first_transfer_step = None;
    let mut pending = 0;
    let mut child = None;
    let mut debris = 0;
    let mut overloaded = false;
    for step in 1..=900 {
        let report = world.step();
        assert_balance(&report);
        assert!(report.active_bodies_before_physics <= 1 && report.active_bodies <= 1);
        assert!(report.body_count <= 1);
        assert!(
            report.work_units <= report.work_available_units,
            "step {step}"
        );
        let changes = world.take_changes();
        if let Some((parent, parent_cells)) = roof {
            if first_transfer_step.is_none() {
                if !changes.removed_ids.contains(&parent) {
                    assert_eq!(report.pending_impact_cells, 0);
                    continue;
                }
                assert_eq!(changes.removed_ids, [parent]);
                first_transfer_step = Some(step);
                pending = parent_cells;
                assert!(report.pending_impact_cells > 0, "expected a staged parent transfer");
            } else {
                assert!(changes.removed_ids.is_empty(), "another body was removed during the roof transfer");
            }
            let mut cells_in_child = 0;
            for body in &changes.new_bodies {
                assert!(child.is_none(), "more than one replacement used the single slot");
                assert_ne!(body.id, parent);
                assert!((1..parent_cells).contains(&body.cells.len()));
                cells_in_child = body.cells.len();
                child = Some((body.id, cells_in_child));
            }
            let particles = changes
                .particles
                .iter()
                .map(|group| group.cell_count as usize)
                .sum::<usize>();
            let roof_debris = particles.checked_sub(report.impact_terrain_cells)
                .expect("terrain chips must be included among this step's published particles");
            assert_eq!(
                cells_in_child + roof_debris + report.pending_impact_cells,
                pending,
                "step {step} of parent {parent}'s transfer"
            );
            debris += roof_debris;
            overloaded |= report.overload_particle_fragments > 0;
            pending = report.pending_impact_cells;
            println!(
                "limit=1 step={step} parent={parent} child_cells={cells_in_child} roof_debris={roof_debris} terrain_chips={} pending={pending}",
                report.impact_terrain_cells
            );
            if pending == 0 {
                let (child_id, child_cells) = child.expect("one slot must produce a replacement child");
                assert!(debris > 1 && overloaded);
                assert_eq!(report.body_count, 1);
                assert_eq!(child_cells + debris, parent_cells);
                println!(
                    "limit=1 transfer={}..={step} parent={parent}/{parent_cells} child={child_id}/{child_cells} debris={debris} hash={}",
                    first_transfer_step.unwrap(), world.state_hash()
                );
                return;
            }
            continue;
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
    // Both the support cut and the many-child impact transfer span steps.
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
