use super::*;

fn world_with(terrain: Terrain) -> World {
    World::landscape_loader(1, terrain, false, now_ms()).complete().unwrap()
}

const UNDERCUT_SUPPORTED: Cell = Cell([25, 2, 24]);

fn overload_edit_centers() -> impl Iterator<Item = Cell> {
    (0..20).map(|i| Cell([24 + i % 5 * 40, 0, 320 + i / 5 * 40]))
}

impl World {
    pub(crate) fn rubble_undercut_fixture() -> Self {
        let mut terrain = Terrain::default();
        for cell in crate::structure::cells(Cell([21, 0, 21]), Cell([7, 2, 7])) {
            terrain.insert_ground(Voxel { cell, material_id: 1 });
        }
        let mut world = world_with(terrain);
        world.rubble.ground.insert(UNDERCUT_SUPPORTED, 7);
        world.initial_stock.add(Stock::from_material(7, 1));
        world.loose_collision.project(
            &mut world.physics, &world.rubble.ground, [UNDERCUT_SUPPORTED], &mut WorkBudget::new(100),
        );
        world
    }

    pub(crate) fn submit_rubble_undercut_fixture_cut(&mut self) {
        self.submit(Edit::Sphere { center: [24, 1, 24], radius: 1, impulse: 0.0 });
    }

    pub(crate) fn undercut_source_cleared(&self) -> bool {
        self.rubble.ground.material(UNDERCUT_SUPPORTED).is_none()
    }

    pub(crate) fn rubble_overload_fixture() -> Self {
        let source: Vec<_> = crate::structure::cells(Cell([240, 25, 48]), Cell([80, 25, 50]))
            .map(|cell| Voxel { cell, material_id: if cell.0[1] % 2 == 0 { 1 } else { 7 } })
            .collect();
        let centers: Vec<_> = overload_edit_centers().collect();
        let mut terrain = Terrain::default();
        for cell in &centers {
            terrain.insert_ground(Voxel { cell: cell.offset(0, 1), material_id: 1 });
        }
        let mut world = world_with(terrain);
        // Stage the already detached cells after initial terrain validation.
        let mut source_blocks = BTreeSet::new();
        for &voxel in &source {
            world.terrain.insert(voxel);
            source_blocks.insert(voxel.cell.block());
        }
        world.initial_stock.add(Stock::from_voxels(&source));
        let shapes = source_blocks.iter().map(|&key| (key, terrain_shape(&world.terrain, key))).collect();
        world.dirty_blocks.extend(source_blocks);
        world.install_terrain_colliders(shapes);
        for &cell in &centers {
            world.rubble.ground.insert(cell, 7);
            world.submit(Edit::Sphere { center: cell.0, radius: 16, impulse: 2.0 });
        }
        world.initial_stock.add(Stock::from_material(7, centers.len()));
        world.loose_collision.project(
            &mut world.physics, &world.rubble.ground, centers, &mut WorkBudget::new(1_000),
        );
        // All cells are routed to the existing, incremental overload transfer at step 1.
        world.queue_fixture(QueuedFragment {
            members: source,
            detached_step: 0,
            distance_squared: 0,
            overload_started: true,
            geometry: None,
        });
        world
    }
}

#[test]
fn sphere_removes_loose_material_and_its_collider() {
    let loose = Cell([19, 0, 0]);
    let fixed = Cell([20, 0, 0]);
    let fixed_survivor = Cell([31, 0, 0]);
    let mut terrain = Terrain::default();
    for cell in [fixed, fixed_survivor] {
        terrain.insert_ground(Voxel { cell, material_id: 1 });
    }
    let mut world = world_with(terrain);
    world.rubble.ground.insert(loose, 7);
    world.loose_collision.project(
        &mut world.physics, &world.rubble.ground, [loose], &mut WorkBudget::new(100),
    );
    let colliders_before = world.physics.colliders.len();

    world.submit(Edit::Cut { cell: loose.0 });
    let mut report = StepReport::default();
    assert!(!world.apply_direct_edits(&mut WorkBudget::new(6_000), &mut report));
    assert_eq!(world.rubble.ground.material(loose), Some(7));

    world.submit(Edit::Sphere { center: fixed.0, radius: 1, impulse: 0.0 });
    assert!(world.apply_direct_edits(&mut WorkBudget::new(6_000), &mut report));
    assert_eq!(report.removed_cells, 2);
    assert_eq!(world.next_damage.applied.removed, [fixed]);
    assert_eq!(world.direct_removed.material_counts[1], 1);
    assert_eq!(world.direct_removed.material_counts[7], 1);
    assert!(!world.terrain.contains(fixed));
    assert!(world.terrain.contains(fixed_survivor));
    assert_eq!(world.rubble.ground.material(loose), None);
    assert_eq!(world.physics.colliders.len(), colliders_before - 1);
}

#[test]
fn sphere_undercut_reactivates_loose_cells_outside_the_sphere() {
    let mut world = World::rubble_undercut_fixture();
    let support = UNDERCUT_SUPPORTED.offset(1, -1);
    assert_eq!(world.rubble.ground.material(UNDERCUT_SUPPORTED), Some(7));
    assert!(world.terrain.contains(support), "the initial G probe must have fixed support below the loose cell");
    assert!(world.terrain.contains(support.offset(1, -1)), "the landing cell must start on terrain");

    let report = world.step();
    crate::physics::material_balance::assert_conserved(&report);
    assert_eq!(report.loose_active_cells, 0);
    assert_eq!(world.rubble.ground.material(UNDERCUT_SUPPORTED), Some(7));
    assert!(world.terrain.contains(support), "initial settling must preserve the supporting terrain");
    world.submit_rubble_undercut_fixture_cut();

    for step in 2..=121 {
        let report = world.step();
        crate::physics::material_balance::assert_conserved(&report);
        assert_eq!(report.material_balance[7].direct_removed.cells, 0);
        assert_eq!(report.flight_packets, 0, "one-cell sag must remain in the column");
        if world.undercut_source_cleared() && report.loose_active_cells == 0 {
            assert_eq!(report.material_balance[7].loose.cells, 1);
            assert!(!world.terrain.contains(support));
            let resting_cells: Vec<_> = world.rubble.ground.block_materials(UNDERCUT_SUPPORTED.block()).collect();
            assert_eq!(resting_cells.len(), 1);
            assert_eq!(resting_cells[0].1, 7);
            println!("G undercut rest={step} initial_source={UNDERCUT_SUPPORTED:?} resting={resting_cells:?}");
            println!("G: undercut cell sagged and settled by step {step}, no packets or direct removal");
            return;
        }
    }
    panic!("the undercut loose cell did not fall and come to rest");
}

#[test]
fn twenty_radius_sixteen_edits_share_the_world_budget_with_100000_overload_cells() {
    let mut world = World::rubble_overload_fixture();

    let mut overload_cells = 0;
    let mut peak_work = 0;
    let mut concurrent = false;
    let mut lost_edit_markers = BTreeSet::new();
    for step in 1..=4_000 {
        let report = world.step();
        assert_eq!(report.work_budget_units, 6_000);
        assert!(report.work_units <= report.work_available_units);
        assert!(report.work_units <= 6_000);
        assert_eq!(report.edits_offered, if step == 1 { 20 } else { 0 });
        crate::physics::material_balance::assert_conserved(&report);
        for event in &report.implicit_losses {
            let [x, _, z] = grid_cell_at(Vector::from_array(event.position_m)).0;
            if event.material_id == 7 && (320..=440).contains(&z) {
                assert_eq!(event.reason, ImplicitLossReason::OutsideWorldSide);
                assert_eq!(event.body_id, 0);
                assert_eq!(event.cell_count, 1);
                assert!(lost_edit_markers.insert((x, z)), "duplicate marker loss at {x},{z}");
            }
        }
        overload_cells += report.overload_particle_cells;
        peak_work = peak_work.max(report.work_units);
        concurrent |= report.overload_particle_cells != 0 && report.edits_waiting + report.edits_in_progress != 0;
        world.take_changes();

        if world.release_queue_count() == 0 && report.edits_waiting + report.edits_in_progress == 0 {
            assert!(concurrent, "overload transfer did not overlap the pending sphere edits");
            assert_eq!(overload_cells, 100_000);
            eprintln!("F completed in step {step}, peak work {peak_work}, loose markers directly removed {}, lateral loss sites {lost_edit_markers:?}", report.material_balance[7].direct_removed.cells);
            assert_eq!(report.material_balance[1].direct_removed.cells, 20);
            // Only the adjacent stone cells have an initial floor under them.
            // The loose markers fall over the edge before the queued edits reach them.
            assert_eq!(report.material_balance[7].direct_removed.cells, 0);
            let expected_sites = overload_edit_centers().map(|Cell([x, _, z])| (x, z)).collect::<BTreeSet<_>>();
            assert_eq!(lost_edit_markers, expected_sites);
            println!("20 radius-16 spheres and {overload_cells} overload cells: drained at step {step}, peak work {peak_work}/6000");
            return;
        }
    }
    panic!("sphere edits or overload transfer did not drain: {overload_cells} transferred, peak work {peak_work}/6000");
}
