use super::*;
use crate::structure::cells;

fn voxel(cell: Cell) -> Voxel {
    Voxel {
        cell,
        material_id: einsturz::MASONRY,
    }
}

fn fixture(terrain: Terrain) -> World {
    let mut world = World::new(WorldConfig {
        terrain: TerrainKind::Platte,
        seed: sprengplatz::DEFAULT_SEED,
        haufen_count: 0,
    });
    world.config.terrain = TerrainKind::Sprengplatz;
    world.physics = PhysicsWorld::new();
    world.terrain_colliders.clear();
    world.initial_stock = terrain.stock();
    world.terrain = terrain;
    world.rebuild_terrain_colliders(world.terrain.block_keys().into_iter().collect());
    world
}

#[test]
fn returned_pages_preserve_weld_order_support_roles_and_source_revisions() {
    let terrain = || {
        let mut terrain = Terrain::default();
        for y in 0..21 {
            terrain.insert_ground(voxel(Cell([2, y, 2])));
        }
        let cached_seam = Face { lower: Cell([15, 2, 2]), axis: 0 };
        terrain.insert(voxel(cached_seam.lower));
        terrain.insert(voxel(cached_seam.upper()));
        assert!(terrain.release_face(cached_seam));
        terrain.remove(cached_seam.upper());
        terrain
    };
    let inserted = voxel(Cell([16, 2, 2]));
    let released = Face { lower: Cell([2, 15, 2]), axis: 1 };
    let mut expected = terrain();
    expected.weld_insert(inserted);
    assert!(expected.release_face(released));

    let mut live = terrain();
    let mut pages = ReturnedTerrain::default();
    pages.stage_voxel(&live, inserted);
    pages.stage_face(&live, released);
    assert!(!pages.advance_column(&live, &mut WorkBudget::new(1)));
    assert!(!live.contains(inserted.cell));
    assert!(!live.face_released(released));
    assert!(pages.advance_column(&live, &mut WorkBudget::new(10)));
    assert!(pages.is_current(&live));
    pages.commit(&mut live, &BTreeSet::from([inserted.cell.block()]));
    let fingerprint = |terrain: &Terrain| {
        let mut hash = crate::checksum::Checksum::default();
        terrain.hash_into(|bytes| hash.bytes(bytes));
        hash.finish()
    };
    assert_eq!(fingerprint(&live), fingerprint(&expected));
    assert_eq!(live.stock().cells, expected.stock().cells);
    assert_eq!(live.stock().mass_kg, expected.stock().mass_kg);

    let mut live = terrain();
    let mut stale = ReturnedTerrain::default();
    stale.stage_voxel(&live, inserted);
    stale.stage_face(&live, released);
    assert!(live.release_face(Face { lower: Cell([2, 11, 2]), axis: 1 }));
    assert!(!stale.is_current(&live));
    assert!(!live.contains(inserted.cell));
}

#[test]
fn return_group_over_the_ceiling_keeps_its_owner_and_leaves_other_groups_runnable() {
    let large = Cell([32, 1, 32]);
    let small = Cell([144, 1, 32]);
    let positions = [(large, Cell([80, 1, 80])), (small, Cell([2, 1, 2]))];
    let mut terrain = Terrain::default();
    for (origin, dimensions) in positions {
        for cell in cells(origin.offset(1, -1), dimensions) {
            terrain.insert(voxel(cell));
        }
    }
    let mut world = fixture(terrain);
    world.step = RETURN_AFTER_STEPS + 1;
    for (origin, dimensions) in positions {
        let members: Vec<_> = cells(origin, dimensions).map(voxel).collect();
        world.initial_stock.add(Stock::from_voxels(&members));
        let handle = world.insert_fragment(
            PreparedFragment::new(&members),
            members,
            Pose::from_translation(local_meters(origin, WORLD_ORIGIN)),
            Vector::ZERO,
        );
        world.physics.bodies[handle].sleep();
        world.bodies.last_mut().unwrap().sleeping_since = Some(0);
    }
    let owners = [world.bodies[0].handle, world.bodies[1].handle];
    let mut rejected = false;
    for _ in 0..200 {
        let mut work = WorkBudget::new(250);
        let mut report = StepReport::default();
        world.advance_retirement(&mut work, 250, &mut report);
        assert!(work.used() <= 250);
        if report.return_commit_demand_units > 250 {
            assert!(world.bodies[0].return_budget_blocks(world.terrain_revision, 250));
            assert!(world.physics.bodies.contains(owners[0]));
            assert!(!world.terrain.contains(large));
            rejected = true;
        }
        if report.returned_bodies > 0 {
            assert!(rejected);
            assert_eq!(report.returned_bodies, 1);
            assert_eq!(report.return_transfer.unwrap().body_id, 2);
            assert!(world.physics.bodies.contains(owners[0]));
            assert!(!world.physics.bodies.contains(owners[1]));
            assert!(world.terrain.contains(small));
            assert_eq!(world.terrain.stock().cells + world.bodies[0].members.len(), world.initial_stock.cells);
            return;
        }
    }
    panic!("a group that cannot fit held up an unrelated group");
}

#[test]
fn direct_edit_backlog_leaves_work_for_body_fracture_and_retirement() {
    let mut terrain = Terrain::default();
    for cell in cells(Cell([24, 0, 24]), Cell([24, 1, 24])) {
        terrain.insert(voxel(cell));
    }
    for cell in cells(Cell([204, 0, 224]), Cell([33, 33, 33])) {
        terrain.insert_ground(voxel(cell));
    }
    let mut world = fixture(terrain);
    world.limits.work_budget_ms = 0.25;
    world.step = 100;
    let retiring_origin = Cell([24, 1, 24]);
    let impacted_origin = Cell([112, 16, 24]);
    for (origin, dimensions) in [(retiring_origin, [16, 2, 16]), (impacted_origin, [16; 3])] {
        let members: Vec<_> = cells(origin, Cell(dimensions)).map(voxel).collect();
        world.initial_stock.add(Stock::from_voxels(&members));
        world.insert_fragment(
            PreparedFragment::new(&members),
            members,
            Pose::from_translation(local_meters(origin, WORLD_ORIGIN)),
            Vector::ZERO,
        );
    }
    world.physics.step();
    world.physics.bodies[world.bodies[0].handle].sleep();
    world.bodies[0].sleeping_since = Some(0);
    let impacted_id = world.bodies[1].id;
    world.impacts.push_back(PendingImpact {
        queued_step: 95,
        target: Target::Body {
            id: impacted_id,
            cell: impacted_origin.offset(0, 7).offset(1, 7).offset(2, 7),
        },
        force_n: 200_000.0,
        energy_j_kg: 8.0,
    });
    for (damage, queued_step) in [(&mut world.damage, 95), (&mut world.next_damage, 95)] {
        let mut edit = sprengplatz::FractureEdit::new(
            &world.terrain,
            Edit::Sphere {
                center: [36, 1, 36],
                radius: 16,
                impulse: 0.0,
            },
        ).unwrap();
        assert!(edit.advance(&world.terrain, &mut WorkBudget::new(usize::MAX)));
        damage.plans.push_back(edit.finish(world.config.seed, queued_step).unwrap());
    }
    for x in [220, 270, 320] {
        world.submit(Edit::Sphere {
            center: [x, 16, 240],
            radius: 16,
            impulse: 0.0,
        });
    }
    for (current_age, next_age, body_age) in [(80, 95, 95), (95, 80, 95), (95, 95, 80)] {
        world.damage.plans[0].queued_step = current_age;
        world.next_damage.plans[0].queued_step = next_age;
        world.impacts[0].queued_step = body_age;
        let report = world.step();
        assert!(report.edits_waiting + report.edits_in_progress > 0);
        assert!(report.edit_work_units > 0);
        assert!(report.body_plan_work_units > 0);
        assert!(report.return_work_units > 0);
        assert!(world.body_fracture.is_some());
        assert!(world.retirement_batch.is_some());
        assert_eq!(report.fracture_plans_pending, 2);
        assert_eq!(report.oldest_plan_wait_steps, report.step - 80);
        assert!(report.work_units <= report.work_available_units);
    }
}

#[test]
fn detached_ring_keeps_its_crack_when_a_second_hit_removes_the_other_path() {
    let mut terrain = Terrain::default();
    let x = 36;
    let y = 8;
    let z = 15;
    for cell in cells(Cell([x, y, z]), Cell([4, 14, 1])) {
        if cell.0[0] == x || cell.0[0] == x + 3 || cell.0[1] == y || cell.0[1] == y + 13 {
            terrain.insert(voxel(cell));
        }
    }
    for height in 0..y {
        terrain.insert(voxel(Cell([x, height, z])));
    }
    let tip = Cell([x, y + 19, z]);
    for height in y + 14..=tip.0[1] {
        terrain.insert(voxel(Cell([x, height, z])));
    }
    let crack = Face {
        lower: Cell([x + 1, y + 13, z]),
        axis: 0,
    };
    let applied = terrain.apply(&Changes {
        released_faces: vec![crack],
        ..Changes::default()
    });
    assert!(terrain.connected_fragments(&applied).fragments.is_empty());
    let mut world = fixture(terrain);
    world.submit(Edit::Cut {
        cell: [x, y - 5, z],
    });
    assert!((0..60).any(|_| world.step().released_bodies == 1));
    // The first chip removes the tip while the child retains the ring.
    // Cutting its bottom edge then tests the inherited crack outside the new damage radius.
    for hit in [tip, Cell([x + 1, y, z])] {
        let parent = world
            .bodies
            .iter()
            .find(|b| contains_member(&b.members, hit))
            .unwrap();
        assert!(parent.released_faces.contains(&crack));
        world.impacts.push_back(PendingImpact {
            queued_step: world.step,
            target: Target::Body {
                id: parent.id,
                cell: hit,
            },
            force_n: 200_000.0,
            energy_j_kg: 8.0,
        });
        let mut report = StepReport::default();
        for _ in 0..10 {
            world.apply_body_impact(&mut WorkBudget::new(10_000), 10_000, &mut report);
            if world.impacts.is_empty() {
                break;
            }
        }
        assert_eq!(report.impact_body_cells, 1);
    }
    let owner = |cell| {
        world
            .bodies
            .iter()
            .find(|body| contains_member(&body.members, cell))
            .map(|body| body.id)
    };
    let left = owner(crack.lower).expect("left ring end survives as a body");
    let right = owner(crack.upper()).expect("right ring end survives as a body");
    assert_ne!(left, right);
    eprintln!("ring: material crack={crack:?}, surviving bodies at its ends={left},{right}");
}

#[test]
fn body_impact_uses_the_original_material_coordinates_at_the_audited_y_boundary() {
    let a = Cell([71, 36, 69]);
    let b = a.offset(0, 1);
    let chip = a.offset(2, 1);
    let members = [voxel(a), voxel(b), voxel(chip)];
    let seed = sprengplatz::DEFAULT_SEED;
    let region = |cell| sprengplatz::material_region(seed, voxel(cell), 1);
    assert_eq!(region(a), Cell([10, 5, 10]));
    assert_eq!(region(b), Cell([10, 6, 10]));
    assert_eq!(region(a.offset(1, 1)), region(b.offset(1, 1)));
    let mut fracture = BodyFracture::new(1, a, [2, 1, 2], &members, chip, 8.0, seed);
    let split = fracture
        .advance(&members, &BTreeSet::new(), &mut WorkBudget::new(100))
        .unwrap();
    assert_eq!(split.fragments, [vec![voxel(a)], vec![voxel(b)]]);
    eprintln!(
        "material cells={a:?},{b:?}; regions={:?},{:?}; historical shifted region={:?}; child sizes=1,1",
        region(a),
        region(b),
        region(a.offset(1, 1))
    );
}

#[test]
fn raised_rotated_support_under_sleeping_two_support_beam_survives_a_lost_contact_patch() {
    use std::f32::consts::{FRAC_PI_4, SQRT_2};

    let mut terrain = Terrain::default();
    for cell in cells(Cell([0; 3]), Cell([88, 1, 64])) {
        terrain.insert(voxel(cell));
    }
    let mut world = fixture(terrain);
    let mut support_cells = Vec::new();
    for z in 0..2 {
        for [x, y] in [[0, 2], [1, 2], [1, 1], [2, 1], [2, 0], [1, 3]] {
            support_cells.push(voxel(Cell([x, y, z])));
        }
    }
    let translation = Vector::new(8.375, CELL_SIZE * (1.0 - SQRT_2), 3.75);
    let pose = Pose::from_parts(translation, Rotation::from_rotation_z(FRAC_PI_4));
    let peak_y = (pose * Vector::new(2.0 * CELL_SIZE, 4.0 * CELL_SIZE, 0.0)).y;
    world.initial_stock.add(Stock::from_voxels(&support_cells));
    let right = world.insert_fragment(
        PreparedFragment::new(&support_cells),
        support_cells,
        pose,
        Vector::ZERO,
    );
    let left = world.physics.colliders.insert(
        ColliderBuilder::cuboid(CELL_SIZE, peak_y * 0.5, CELL_SIZE).translation(Vector::new(
            1.125,
            peak_y * 0.5,
            3.875,
        )),
    );
    let beam_cells: Vec<_> = cells(WORLD_ORIGIN, Cell([80, 2, 60])).map(voxel).collect();
    assert_eq!(beam_cells.len(), 9600);
    world.initial_stock.add(Stock::from_voxels(&beam_cells));
    let beam = world.insert_fragment(
        PreparedFragment::new(&beam_cells),
        beam_cells,
        Pose::from_translation(Vector::new(0.5, peak_y, CELL_SIZE)),
        Vector::ZERO,
    );
    // This is a partial return under a sleeping body outside the batch. The
    // current budget excludes the beam while still allowing its support to plan.
    let ceiling = (world.limits.work_budget_ms * 1_000.0).round() as usize;
    let beam_member = world.bodies.iter_mut().find(|body| body.handle == beam).unwrap();
    beam_member.return_budget_blocked_at = Some((world.terrain_revision, ceiling));
    // The audited fixture starts asleep in this exact pose. First solve under
    // gravity to establish loaded contacts, then initialize the sleeping island.
    world.physics.step();
    let collider = world.physics.bodies[beam].colliders()[0];
    let loaded: HashSet<_> = world
        .physics
        .contact_pairs_with(collider)
        .filter_map(|pair| {
            pair.solver_manifolds()
                .iter()
                .any(|manifold| manifold.points.iter().any(|point| point.data.impulse > 0.0))
                .then_some(if pair.collider1 == collider {
                    pair.collider2
                } else {
                    pair.collider1
                })
        })
        .collect();
    assert_eq!(
        loaded,
        HashSet::from([left, world.physics.bodies[right].colliders()[0]])
    );
    for handle in [right, beam] {
        world.physics.bodies[handle].sleep();
    }
    let advance = |world: &mut World| {
        let report = world.step();
        assert_eq!(
            report.initial_cells,
            report.terrain_cells
                + report.body_cells
                + report.particle_cells
                + report.direct_removed_cells_total
                + report.implicit_lost_cells_total
        );
        assert_eq!(
            report.initial_mass_kg,
            report.terrain_mass_kg
                + report.body_mass_kg
                + report.particle_mass_kg
                + report.direct_removed_mass_kg
                + report.implicit_lost_mass_kg
        );
    };
    for _ in 0..RETURN_AFTER_STEPS {
        advance(&mut world);
        assert!(world.physics.bodies[beam].is_sleeping());
        assert!(world.physics.bodies[right].is_sleeping());
    }
    let right_collider = world.physics.bodies[right].colliders()[0];
    let beam_collider = world.physics.bodies[beam].colliders()[0];
    let mut supports = HashSet::new();
    let mut right_witnesses = Vec::new();
    for pair in world
        .physics
        .contact_pairs_with(beam_collider)
        .filter(|p| p.has_any_active_contact())
    {
        let first = pair.collider1 == beam_collider;
        let (other, sign) = if first {
            (pair.collider2, -1.0)
        } else {
            (pair.collider1, 1.0)
        };
        for manifold in pair.solver_manifolds() {
            if sign * manifold.data.normal.y <= 0.25 {
                continue;
            }
            for contact in &manifold.data.solver_contacts {
                let (a, b) = manifold
                    .data
                    .solver_contact_world_points(contact, &world.physics.bodies);
                let point = if first { b } else { a };
                supports.insert(other);
                if other == right_collider {
                    right_witnesses.push(point);
                }
            }
        }
    }
    assert_eq!(supports, HashSet::from([left, right_collider]));
    let com_x = world.physics.bodies[beam].center_of_mass().x;
    assert!(com_x > 1.25 && right_witnesses.iter().all(|p| p.x > com_x));
    let placement = world.plan_retirement(0);
    assert_eq!(placement.terrain.len(), 10);
    let remaining = serde_json::to_string(&placement.rubble).unwrap();
    assert_eq!(placement.rubble.len(), 2, "{remaining}");
    let blockers = world.retirement_blockers(0, |_| false);
    for (index, remnant) in placement.rubble.iter().enumerate() {
        let retirement::RubbleReturn::Deposit(voxel) = remnant else {
            panic!("expected both tip cells to be blocked by the beam: {remaining}");
        };
        assert_eq!(*voxel, Voxel { cell: Cell([65, 3, 30 + index as i32]), material_id: einsturz::MASONRY });
        assert!(blockers.iter().any(|blocker| blocker.overlaps(voxel.cell)));
    }
    assert!(placement.particles.is_empty());
    let raster_top = placement
        .terrain
        .iter()
        .map(|v| v.cell.0[1] + 1)
        .max()
        .unwrap() as f32
        * CELL_SIZE;
    assert!(
        right_witnesses.iter().all(|p| p.y - raster_top > 0.02),
        "witnesses={right_witnesses:?} raster_top={raster_top}"
    );
    for _ in 0..5 {
        advance(&mut world);
        if !world.physics.bodies.contains(right) || world.bodies[0].raster_rejected_at.is_some() {
            break;
        }
    }
    assert!(world.retirement_batch.is_none());
    assert!(
        world.physics.bodies.contains(right),
        "right support removed despite the gap"
    );
    assert_eq!(
        world.bodies[0].raster_rejected_at,
        Some(world.terrain_revision)
    );
    assert!(world.physics.bodies[beam].is_sleeping());
    assert_eq!(world.rubble.packet_count(), 0, "the retained body still owns both tip cells");
    eprintln!(
        "partial support: loaded supports={}, sleeping steps={RETURN_AFTER_STEPS}, right witnesses={right_witnesses:?}, rasterTop={raster_top}, comX={com_x}, retained=true, decisionStep={}",
        loaded.len(),
        world.step
    );
}
