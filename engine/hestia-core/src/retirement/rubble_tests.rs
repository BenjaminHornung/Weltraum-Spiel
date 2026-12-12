use super::*;
use crate::material::{SAND, STONE};
use crate::rubble::{ReturnBatch, Rubble, RubbleChange};
use crate::structure::WIDTH;
use rapier3d::math::Rotation;
use std::time::Instant;

#[test]
fn passage_read_revalidates_new_local_landing_column_but_ignores_distant_one() {
    let target = Cell([8, 24, 8]);
    let terrain = Terrain::default();
    let staged = HashSet::new();
    let terrain_revision = |_| 0;
    let rubble_revision = |_| 0;

    let capture_passage = |ground: &Ground| {
        let mut dependencies = CellDependencies::default();
        let mut queries = CellQueries {
            terrain: &terrain,
            staged: &staged,
            loose: Some(ground),
            dependencies: &mut dependencies,
            revisions: Some(DependencyRevisionSources {
                terrain: &terrain_revision,
                rubble: &rubble_revision,
                body_global: 0,
            }),
        };
        assert!(!queries.protects_landing_passage(target));
        dependencies
    };
    let validate = |dependencies: &mut CellDependencies, ground: &Ground| {
        dependencies.validate_slice(
            &terrain,
            ground,
            |_| false,
            DependencyRevisionSources {
                terrain: &terrain_revision,
                rubble: &rubble_revision,
                body_global: 0,
            },
            &mut WorkBudget::new(128),
        )
    };
    let mut local = Rubble::default();
    let mut local_dependencies = capture_passage(&local.ground);
    assert_eq!(validate(&mut local_dependencies, &local.ground), DependencyValidation::Valid);
    local.ground.track_landing_changes = true;
    local.queue_deposit(SAND, 1, target, 0);
    while let Some((block, revision)) = local.ground.pop_landing_revision_change() {
        local_dependencies.mark_changed_block(
            ReadKind::Landing, block, revision, local.ground.landing_block_revision(block),
        );
    }
    assert_eq!(
        validate(&mut local_dependencies, &local.ground),
        DependencyValidation::Stale(ReadKind::Passage),
        "a newly reserved local landing column changes the previously free passage",
    );

    let mut distant = Rubble::default();
    let mut distant_dependencies = capture_passage(&distant.ground);
    assert_eq!(validate(&mut distant_dependencies, &distant.ground), DependencyValidation::Valid);
    distant.ground.track_landing_changes = true;
    distant.queue_deposit(SAND, 1, Cell([200, 24, 200]), 0);
    while let Some((block, revision)) = distant.ground.pop_landing_revision_change() {
        distant_dependencies.mark_changed_block(
            ReadKind::Landing, block, revision, distant.ground.landing_block_revision(block),
        );
    }
    assert_eq!(
        validate(&mut distant_dependencies, &distant.ground),
        DependencyValidation::Valid,
        "a landing column outside the passage revision neighborhood cannot invalidate it",
    );
}

#[test]
fn body_revision_cursor_includes_the_upper_corner_of_a_two_by_two_cube() {
    let terrain = Terrain::default();
    let ground = Ground::default();
    let min_block = Cell([1, 1, 1]);
    let max_block = Cell([2, 2, 2]);
    let changed_cell = Cell([2 * WIDTH, 2 * WIDTH, 2 * WIDTH]);
    let mut dependencies = CellDependencies::default();
    for x in 1..=2 {
        for y in 1..=2 {
            for z in 1..=2 {
                dependencies.read_body_cell_at(Cell([x * WIDTH, y * WIDTH, z * WIDTH]), false, 0);
            }
        }
    }
    let mut journal = RevisionChangeJournal::default();
    journal.record_body(7, min_block, max_block, 1);
    let mut cursor = RevisionChangeCursor::default();
    let mut work = WorkBudget::new(32);
    let mut visited = BTreeSet::new();
    loop {
        match cursor.next(&mut journal, &mut work, |change, after| {
            dependencies.next_body_read_block(change.min_block, change.max_block, after)
        }) {
            Ok(Some((change, block))) => {
                visited.insert(block);
                dependencies.mark_changed_block(change.kind, block, change.revision, 1);
            }
            Ok(None) => break,
            Err(()) => panic!("the 2x2x2 dependency set fits the test budget"),
        }
    }
    assert_eq!(visited.len(), 8);
    assert!(visited.contains(&max_block));
    let terrain_revision = |_| 0;
    let rubble_revision = |_| 0;
    assert_eq!(
        dependencies.validate_slice(
            &terrain,
            &ground,
            |cell| cell == changed_cell,
            DependencyRevisionSources {
                terrain: &terrain_revision,
                rubble: &rubble_revision,
                body_global: 1,
            },
            &mut work,
        ),
        DependencyValidation::Stale(ReadKind::Body),
        "the changed read at the high corner must be checked",
    );
}

#[test]
fn body_revision_cursor_finishes_across_epochs_and_rechecks_scanned_prefixes() {
    let terrain = Terrain::default();
    let ground = Ground::default();
    let mut dependencies = CellDependencies::default();
    let min_block = Cell([0, 0, 0]);
    let max_block = Cell([63, 0, 0]);
    let changed_cell = Cell([0, 0, 0]);
    for block_x in 0..64 {
        for x in 0..WIDTH {
            dependencies.read_body_cell_at(
                Cell([block_x * WIDTH + x, 0, 0]),
                false,
                0,
            );
        }
    }

    let terrain_revision = |_| 0;
    let rubble_revision = |_| 0;
    let mut revisions_body = 0;
    let mut journal = RevisionChangeJournal::default();
    journal.record_body(7, min_block, max_block, 1);
    let mut cursor = RevisionChangeCursor::default();
    let mut changed_body_cell = None;
    let mut units = 0;
    let mut slices = 0;
    loop {
        let mut work = WorkBudget::new(4);
        let mut changes_done = false;
        loop {
            match cursor.next(&mut journal, &mut work, |change, after| {
                dependencies.next_body_read_block(change.min_block, change.max_block, after)
            }) {
                Ok(Some((change, block))) => dependencies.mark_changed_block(
                    change.kind,
                    block,
                    change.revision,
                    revisions_body,
                ),
                Ok(None) => {
                    changes_done = true;
                    break;
                }
                Err(()) => break,
            }
        }
        let result = dependencies.validate_slice(
            &terrain,
            &ground,
            |cell| changed_body_cell == Some(cell),
            DependencyRevisionSources {
                terrain: &terrain_revision,
                rubble: &rubble_revision,
                body_global: revisions_body,
            },
            &mut work,
        );
        units += work.used();
        slices += 1;
        if result == DependencyValidation::Valid
            && changes_done
            && journal.is_empty()
            && dependencies.pending_cells.is_empty()
        {
            break;
        }
        assert_eq!(result, DependencyValidation::Pending);
        assert!(slices < 300,
            "64 body blocks must finish with a four-unit slice: units={units}, pending_blocks={}, journal_empty={}, cursor_pending={:?}, after={:?}",
            dependencies.pending_cells.len(), journal.is_empty(), cursor.pending, cursor.after);
        revisions_body += 1;
    }
    assert_eq!(units, 1_089, "one journal event + 64 blocks + 1,024 exact reads");
    assert!(slices > 64 / 4, "small slices must carry the block cursor forward");

    changed_body_cell = Some(changed_cell);
    revisions_body += 1;
    journal.record_body(7, min_block, min_block, revisions_body);
    let mut stale = DependencyValidation::Pending;
    for _ in 0..8 {
        let mut work = WorkBudget::new(4);
        loop {
            match cursor.next(&mut journal, &mut work, |change, after| {
                dependencies.next_body_read_block(change.min_block, change.max_block, after)
            }) {
                Ok(Some((change, block))) => dependencies.mark_changed_block(
                    change.kind,
                    block,
                    change.revision,
                    revisions_body,
                ),
                Ok(None) | Err(()) => break,
            }
        }
        stale = dependencies.validate_slice(
            &terrain,
            &ground,
            |cell| changed_body_cell == Some(cell),
            DependencyRevisionSources {
                terrain: &terrain_revision,
                rubble: &rubble_revision,
                body_global: revisions_body,
            },
            &mut work,
        );
        if stale != DependencyValidation::Pending {
            break;
        }
        revisions_body += 1;
    }
    assert_eq!(stale, DependencyValidation::Stale(ReadKind::Body));
}

#[test]
fn raster_write_reservations_stay_with_the_budgeted_cell_slice() {
    let count = 128_usize;
    let origin = Cell([16, 1, 16]);
    let source: Vec<_> = (0..count)
        .map(|x| Voxel { cell: origin.offset(0, x as i32), material_id: SAND })
        .collect();
    let mut terrain = Terrain::default();
    for voxel in &source {
        terrain.insert_ground(Voxel { cell: voxel.cell.offset(1, -1), material_id: STONE });
    }
    let staged = HashSet::new();
    let ground = Ground::default();
    let terrain_revision = |_| 0;
    let rubble_revision = |_| 0;
    let revisions = DependencyRevisionSources {
        terrain: &terrain_revision,
        rubble: &rubble_revision,
        body_global: 0,
    };
    let mut raster = Rasterization::default();
    for voxel in &source {
        raster.source_at.insert(voxel.cell, voxel.cell);
        raster.proposed.push(*voxel);
        raster.supported.insert(voxel.cell);
    }
    raster.processed = source.len();
    raster.support_seed = source.len();

    let mut first_slice = WorkBudget::new(3 * (count - 1));
    assert!(raster.advance_with_rubble_revisions(
        &source,
        &BTreeSet::new(),
        origin,
        Pose::IDENTITY,
        &terrain,
        &staged,
        &ground,
        &[],
        revisions,
        &mut first_slice,
    ).is_none());
    assert_eq!(first_slice.used(), 3 * (count - 1));
    raster.take_reservation_delta();

    let mut last_slice = WorkBudget::new(3);
    assert!(raster.advance_with_rubble_revisions(
        &source,
        &BTreeSet::new(),
        origin,
        Pose::IDENTITY,
        &terrain,
        &staged,
        &ground,
        &[],
        revisions,
        &mut last_slice,
    ).is_some());
    assert_eq!(last_slice.used(), 3);
    let final_delta = raster.take_reservation_delta();
    assert!(final_delta.len() <= 16,
        "one final cell slice must not reserve all {count} placed cells: {} delta cells",
        final_delta.len());
}

#[test]
fn retirement_validation_resumes_block_cursor_and_checks_changed_read_cells_only() {
    let mut terrain = Terrain::default();
    let ground = Ground::default();
    let mut dependencies = CellDependencies::default();
    for block_x in 0..64 {
        for x in 0..8 {
            for y in 0..8 {
                for z in 0..8 {
                    let cell = Cell([block_x * WIDTH + x, y, z]);
                    dependencies.read_terrain_cell_at(cell, false, 0);
                }
            }
        }
    }

    let mut terrain_block_revisions = BTreeMap::new();
    let mut journal = RevisionChangeJournal::default();
    for block_x in 0..64 {
        let block = Cell([block_x, 0, 0]);
        // Change one real voxel in each observed block, outside the 8x8x8
        // dependency sample, so exact-read validation must finish and keep the
        // preparation valid after all 64 block deltas.
        terrain.insert_ground(Voxel {
            cell: Cell([block_x * WIDTH + 8, 8, 8]),
            material_id: STONE,
        });
        terrain_block_revisions.insert(block, 1);
        journal.record(ReadKind::Terrain, block, 1);
    }
    let terrain_revision = |block| terrain_block_revisions.get(&block).copied().unwrap_or(0);
    let rubble_revision = |_| 0;
    let mut cursor = RevisionChangeCursor::default();
    let incremental_started = Instant::now();
    let mut checked_units = 0;
    let mut slices = 0;
    loop {
        let mut work = WorkBudget::new(4);
        let mut changes_done = false;
        loop {
            match cursor.next(&mut journal, &mut work, |change, after| {
                dependencies.next_body_read_block(change.min_block, change.max_block, after)
            }) {
                Ok(Some((change, block))) => dependencies.mark_changed_block(
                    change.kind,
                    block,
                    change.revision,
                    terrain_revision(block),
                ),
                Ok(None) => {
                    changes_done = true;
                    break;
                }
                Err(()) => break,
            }
        }
        let result = dependencies.validate_slice(
            &terrain,
            &ground,
            |_| false,
            DependencyRevisionSources {
                terrain: &terrain_revision,
                rubble: &rubble_revision,
                body_global: 0,
            },
            &mut work,
        );
        checked_units += work.used();
        slices += 1;
        if result == DependencyValidation::Valid
            && changes_done
            && journal.is_empty()
            && dependencies.pending_cells.is_empty()
        {
            break;
        }
        assert_eq!(result, DependencyValidation::Pending);
        assert!(slices < 9_000, "validation cursor must progress across slices");
    }
    let incremental_ms = incremental_started.elapsed().as_secs_f64() * 1_000.0;
    assert_eq!(checked_units, 32_832, "64 block deltas plus their exact 32k read cells");
    assert_eq!(slices, 8_208, "bounded four-unit slices finish the exact reads");

    let full_started = Instant::now();
    assert!(dependencies.matches(&terrain, &ground, |_| false));
    let full_ms = full_started.elapsed().as_secs_f64() * 1_000.0;
    eprintln!(
        "retirement dependency validation: reads={}, blocks=64, changed_voxels=64, units={}, slices={}, incremental_ms={incremental_ms:.4}, full_scan_ms={full_ms:.4}",
        dependencies.read_count,
        checked_units,
        slices,
    );

    let mut exact = CellDependencies::default();
    let read = Cell([2, 2, 2]);
    let unrelated = read.offset(2, 1);
    exact.read_terrain_cell_at(read, false, 0);
    let mut terrain = Terrain::default();
    let mut block_revisions = BTreeMap::new();
    fn validate(
        dependencies: &mut CellDependencies,
        terrain: &Terrain,
        block_revisions: &BTreeMap<Cell, u64>,
        ground: &Ground,
    ) -> DependencyValidation {
        let terrain_revision = |block| block_revisions.get(&block).copied().unwrap_or(0);
        let rubble_revision = |_| 0;
        dependencies.validate_slice(
            terrain,
            ground,
            |_| false,
            DependencyRevisionSources {
                terrain: &terrain_revision,
                rubble: &rubble_revision,
                body_global: 0,
            },
            &mut WorkBudget::new(8),
        )
    }
    assert_eq!(validate(&mut exact, &terrain, &block_revisions, &ground), DependencyValidation::Valid);
    terrain.insert_ground(Voxel { cell: unrelated, material_id: STONE });
    block_revisions.insert(read.block(), 1);
    exact.mark_changed_block(ReadKind::Terrain, read.block(), 1, 1);
    assert_eq!(validate(&mut exact, &terrain, &block_revisions, &ground), DependencyValidation::Valid,
        "a revision change elsewhere in the block must not discard the batch");
    terrain.insert_ground(Voxel { cell: read, material_id: STONE });
    block_revisions.insert(read.block(), 2);
    exact.mark_changed_block(ReadKind::Terrain, read.block(), 2, 2);
    assert_eq!(validate(&mut exact, &terrain, &block_revisions, &ground), DependencyValidation::Stale(ReadKind::Terrain),
        "a changed exact read cell must discard the batch");
}

#[test]
fn return_on_loose_ground_falls_from_the_pose_and_fixed_ground_can_carry_it() {
    let origin = Cell([70, 21, 80]);
    let source = [
        Voxel { cell: origin, material_id: SAND },
        Voxel { cell: origin.offset(0, 1), material_id: STONE },
    ];
    let pose = Pose::from_parts(
        Vector::new(1.0, 0.5, 1.0),
        Rotation::from_rotation_y(std::f32::consts::FRAC_PI_2),
    );
    let centers = [Vector::new(1.0625, 0.5625, 0.9375), Vector::new(1.0625, 0.5625, 0.8125)];
    let floor = [Cell([8, 3, 7]), Cell([8, 3, 6])];
    let mut rubble = Ground::default();
    for cell in floor {
        rubble.insert(cell, STONE);
    }

    let raster = |terrain: &Terrain, ground: &Ground| {
        let mut raster = Rasterization::default();
        for _ in 0..20 {
            let mut work = WorkBudget::new(3);
            if let Some(result) = raster.advance_with_rubble(
                &source, &BTreeSet::new(), origin, pose, terrain, &HashSet::new(), ground, &[], &mut work,
            ) {
                return result;
            }
        }
        panic!("raster failed to finish with sliced work");
    };

    let result = raster(&Terrain::default(), &rubble);
    assert!(result.terrain.is_empty());
    assert!(result.particles.is_empty());
    assert_eq!(result.rubble.len(), source.len());
    for ((remnant, voxel), center) in result.rubble.iter().zip(source).zip(centers) {
        let RubbleReturn::Fall { material_id, position_m } = *remnant else {
            panic!("a free world cell should start falling");
        };
        assert_eq!(material_id, voxel.material_id);
        assert!((Vector::from_array(position_m) - center).length() < 1e-6);
    }
    assert_eq!(rubble.len(), 2);

    let mut fixed = Terrain::default();
    for cell in floor {
        for y in 0..=cell.0[1] {
            fixed.insert_ground(Voxel { cell: Cell([cell.0[0], y, cell.0[2]]), material_id: STONE });
        }
    }
    let result = raster(&fixed, &Ground::default());
    assert_eq!(result.terrain, [
        Voxel { cell: Cell([8, 4, 7]), material_id: SAND },
        Voxel { cell: Cell([8, 4, 6]), material_id: STONE },
    ]);
    assert!(result.rubble.is_empty());

    let occupied = Cell([8, 4, 7]);
    rubble.insert(occupied, STONE);
    let result = raster(&Terrain::default(), &rubble);
    assert!(result.terrain.is_empty());
    assert!(matches!(
        result.rubble.as_slice(),
        [RubbleReturn::Deposit(Voxel { cell, material_id: SAND }),
         RubbleReturn::Fall { material_id: STONE, .. }] if *cell == occupied
    ));
}

#[test]
fn a_shared_raster_cell_returns_once_and_passes_the_other_material_to_rule_three() {
    let origin = Cell([0, 0, 0]);
    let source = [
        Voxel { cell: origin, material_id: STONE },
        Voxel { cell: origin.offset(0, 1), material_id: SAND },
    ];
    let pose = Pose::from_parts(
        Vector::new(8.4, 1.0, 8.8) * CELL_SIZE,
        Rotation::from_rotation_y(std::f32::consts::FRAC_PI_4),
    );
    let target = Cell([9, 1, 8]);
    let mut terrain = Terrain::default();
    for x in 7..=11 {
        for z in 6..=10 {
            terrain.insert_ground(Voxel { cell: Cell([x, 0, z]), material_id: STONE });
        }
    }
    let mut rubble = Rubble::default();
    let result = Rasterization::default().advance_with_rubble(
        &source, &BTreeSet::new(), origin, pose, &terrain, &HashSet::new(),
        &rubble.ground, &[], &mut WorkBudget::new(25),
    ).unwrap();

    assert_eq!(result.terrain, [Voxel { cell: target, material_id: STONE }]);
    assert!(result.particles.is_empty());
    let [RubbleReturn::Deposit(voxel)] = result.rubble.as_slice() else {
        panic!("the overlapping cell must be passed to the deposit search");
    };
    assert_eq!(*voxel, Voxel { cell: target, material_id: SAND });
    terrain.insert(result.terrain[0]);
    rubble.queue_deposit(voxel.material_id, 1, voxel.cell, 0);
    let mut deposits = Vec::new();
    rubble.advance(1, 0, [0; 3], |cell| terrain.contains(cell), |_| 1_000_000, 32, |change| {
        if let RubbleChange::Deposited { cell, material_id } = change {
            deposits.push(Voxel { cell, material_id });
        }
    });
    assert_eq!(deposits.len(), 1);
    assert_eq!(deposits[0].material_id, SAND);
    assert!(!terrain.contains(deposits[0].cell));
    assert_eq!(rubble.ground.material(deposits[0].cell), Some(SAND));
    assert_eq!(rubble.particle_cells(), 0);
    assert_eq!(result.terrain.len() + rubble.ground.len(), source.len());
}

#[test]
fn fixed_return_cannot_seal_a_pending_deposit_column() {
    let origin = Cell([0, 0, 0]);
    let anchor = Cell([8, 1, 8]);
    let source = [origin, origin.offset(1, 1)].map(|cell| Voxel { cell, material_id: SAND });
    let pose = Pose::from_translation(local_meters(anchor, origin));
    let mut terrain = Terrain::default();
    for cell in [anchor.offset(1, -1), anchor.offset(0, -1), anchor.offset(0, 1),
        anchor.offset(2, -1), anchor.offset(2, 1)]
    {
        terrain.insert_ground(Voxel { cell, material_id: STONE });
    }
    let raster = |ground: &Ground| Rasterization::default().advance_with_rubble(
        &source, &BTreeSet::new(), origin, pose, &terrain, &HashSet::new(),
        ground, &[], &mut WorkBudget::new(32),
    ).unwrap();
    let mut rubble = Rubble::default();
    assert_eq!(raster(&rubble.ground).terrain.len(), 2);

    rubble.queue_deposit(STONE, 2, anchor, 0);
    let pending = raster(&rubble.ground);
    assert!(pending.terrain.is_empty());
    assert_eq!(pending.rubble.len(), 2);
    let mut returned = crate::rubble::ReturnBatch::default();
    for remnant in pending.rubble {
        assert!(matches!(remnant, RubbleReturn::Deposit(_)));
        returned.push(remnant);
    }
    rubble.accept_return_batch(returned, 0);
    let gravity = crate::rubble::fixed_acceleration([0., -9.81, 0.], 1. / 60.);
    for step in 1..=120 {
        let used = rubble.advance(step, 0, gravity, |cell| terrain.contains(cell), |_| 1_000_000, 32, |_| {});
        assert!(used <= 32);
    }
    assert_eq!(rubble.particle_cells(), 0);
    assert_eq!(rubble.ground.material_counts()[STONE as usize], 2);
    assert_eq!(rubble.ground.material_counts()[SAND as usize], 2);
    assert!(!rubble.ground.protects_landing_passage(anchor, &terrain));
}

#[test]
fn pending_deposit_leaves_returns_above_an_existing_ceiling_unaffected() {
    let anchor = Cell([8, 1, 8]);
    let mut terrain = Terrain::default();
    terrain.insert_ground(Voxel { cell: anchor.offset(1, 1), material_id: STONE });
    let mut rubble = Rubble::default();
    rubble.queue_deposit(SAND, 1, anchor, 0);
    let receiver = anchor.offset(1, 2);
    assert!(!rubble.ground.protects_landing_passage(receiver, &terrain));

    let origin = Cell([0; 3]);
    let result = Rasterization::default().advance_with_rubble(
        &[Voxel { cell: origin, material_id: STONE }], &BTreeSet::new(),
        origin, Pose::from_translation(local_meters(receiver, origin)),
        &terrain, &HashSet::new(), &rubble.ground, &[], &mut WorkBudget::new(32),
    ).unwrap();
    assert_eq!(result.terrain, [Voxel { cell: receiver, material_id: STONE }]);
    assert!(result.rubble.is_empty());
}

#[test]
fn pending_deposit_preserves_the_only_side_exit_at_the_foot_of_a_shaft() {
    let anchor = Cell([8, 1, 8]);
    let exit = anchor.offset(0, 1);
    let source_origin = Cell([0; 3]);
    let source = [Voxel { cell: source_origin, material_id: SAND }];
    let pose = Pose::from_translation(local_meters(exit, source_origin));
    for (height, count) in [(3, 8), (18, 32)] {
        let mut terrain = Terrain::default();
        for cell in [anchor.offset(1, -1), anchor.offset(1, height)] {
            terrain.insert_ground(Voxel { cell, material_id: STONE });
        }
        for dy in 0..height {
            let level = anchor.offset(1, dy);
            for wall in [level.offset(0, -1), level.offset(0, 1), level.offset(2, -1), level.offset(2, 1)] {
                if wall != exit {
                    terrain.insert_ground(Voxel { cell: wall, material_id: STONE });
                }
            }
        }
        let raster = |ground: &Ground, terrain: &Terrain| {
            let mut work = Rasterization::default();
            (0..256).find_map(|_| work.advance_with_rubble(
                &source, &BTreeSet::new(), source_origin, pose, terrain, &HashSet::new(),
                ground, &[], &mut WorkBudget::new(3),
            )).expect("shaft proof and raster must finish even with three units per slice")
        };
        let mut rubble = Rubble::default();
        assert_eq!(raster(&rubble.ground, &terrain).terrain.len(), 1);
        rubble.queue_deposit(STONE, count, anchor, 0);
        let protected = raster(&rubble.ground, &terrain);
        assert!(protected.terrain.is_empty());
        assert!(matches!(protected.rubble.as_slice(), [RubbleReturn::Deposit(v)] if v.cell == exit));
        let mut returned = crate::rubble::ReturnBatch::default();
        returned.push(protected.rubble[0]);
        rubble.accept_return_batch(returned, 0);
        let gravity = crate::rubble::fixed_acceleration([0., -9.81, 0.], 1. / 60.);
        for step in 1..=120 {
            let used = rubble.advance(step, 0, gravity, |cell| terrain.contains(cell), |_| 1_000_000, 6_000, |_| {});
            assert!(used <= 6_000);
        }
        assert_eq!(rubble.particle_cells(), 0);
        assert_eq!(rubble.ground.material_counts()[STONE as usize], count as usize);
        assert_eq!(rubble.ground.material_counts()[SAND as usize], 1);
        let mut rubble = Rubble::default();
        rubble.queue_deposit(STONE, count, anchor, 0);
        let roof = anchor.offset(1, height);
        assert!(terrain.remove(roof));
        assert_eq!(raster(&rubble.ground, &terrain).terrain.len(), 1);
        terrain.insert_ground(Voxel { cell: roof, material_id: STONE });
        assert!(terrain.remove(anchor.offset(1, 1).offset(2, 1)));
        assert_eq!(raster(&rubble.ground, &terrain).terrain.len(), 1);
    }
}

#[test]
fn underfloor_return_uses_budgeted_deposit_only_above_a_closed_floor() {
    let source_origin = Cell([0; 3]);
    let source = [Voxel { cell: source_origin, material_id: SAND }];
    let surface_cell = Cell([8, 3, 8]);
    let underfloor_center = Vector::new(8.5 * CELL_SIZE, -0.5 * CELL_SIZE, 8.5 * CELL_SIZE);
    let underfloor_pose = Pose::from_translation(underfloor_center - Vector::splat(0.5 * CELL_SIZE));
    let terrain_revision = |_| 7;
    let rubble_revision = |_| 0;
    let revisions = DependencyRevisionSources {
        terrain: &terrain_revision,
        rubble: &rubble_revision,
        body_global: 0,
    };

    let mut floor = Terrain::default();
    for x in 4..=12 {
        for z in 4..=12 {
            for y in 0..=2 {
                floor.insert_ground(Voxel { cell: Cell([x, y, z]), material_id: STONE });
            }
        }
    }
    let mut raster = Rasterization::default();
    assert!(raster.advance_with_rubble_revisions_and_floor(
        &source,
        &BTreeSet::new(),
        source_origin,
        underfloor_pose,
        &floor,
        &HashSet::new(),
        &Ground::default(),
        &[],
        revisions,
        |cell| floor.contains(Cell([cell.0[0], 0, cell.0[2]])),
        &mut WorkBudget::new(3),
    ).is_none(), "the column scan must pause at the work-slice boundary");
    let mut slice_count = 1;
    let placement = loop {
        let placement = raster.advance_with_rubble_revisions_and_floor(
            &source,
            &BTreeSet::new(),
            source_origin,
            underfloor_pose,
            &floor,
            &HashSet::new(),
            &Ground::default(),
            &[],
            revisions,
            |cell| floor.contains(Cell([cell.0[0], 0, cell.0[2]])),
            &mut WorkBudget::new(3),
        );
        slice_count += 1;
        if let Some(placement) = placement {
            break placement;
        }
        assert!(slice_count < 4, "the resumed scan must finish within two more slices");
    };
    assert_eq!(slice_count, 2, "three layers plus the free surface cell use four scan units");
    assert!(placement.terrain.is_empty());
    assert!(matches!(
        placement.rubble.as_slice(),
        [RubbleReturn::Deposit(Voxel { cell, material_id: SAND })] if *cell == surface_cell
    ));
    let dependencies = raster.take_dependencies();
    for y in 0..=2 {
        assert_eq!(dependencies.terrain_reads.get(&Cell([8, y, 8])), Some(&true));
    }
    assert_eq!(dependencies.terrain_reads.get(&surface_cell), Some(&false));
    assert_eq!(dependencies.terrain_revisions.get(&surface_cell.block()), Some(&7));

    let mut returned = crate::rubble::ReturnBatch::default();
    returned.push(placement.rubble[0]);
    let mut rubble = Rubble::default();
    rubble.accept_return_batch(returned, 0);
    let mut deposited = None;
    let mut deposit_step = None;
    let mut emergency_deposit = false;
    let mut below_floor = false;
    for step in 1..=119 {
        let used = rubble.advance(
            step,
            0,
            [0; 3],
            |cell| floor.contains(cell),
            |_| 1_000_000,
            8,
            |change| match change {
                RubbleChange::Deposited { cell, material_id } => {
                    deposited = Some((cell, material_id));
                    deposit_step = Some(step);
                }
                RubbleChange::EmergencyDeposit { .. } => emergency_deposit = true,
                RubbleChange::BelowFloor { .. } => below_floor = true,
                _ => {}
            },
        );
        assert!(used <= 8);
        if deposited.is_some() {
            break;
        }
    }
    let (cell, material_id) = deposited.expect("return path should preserve the material");
    eprintln!(
        "N10 closed-floor fallback: depositStep={deposit_step:?} cell={cell:?} emergency={emergency_deposit} discarded={} discardedUnits={}",
        rubble.search_work.discarded,
        rubble.search_work.discarded_units,
    );
    assert_eq!(material_id, SAND);
    assert_eq!((cell.0[0], cell.0[2]), (8, 8));
    assert_eq!(cell.0[1], 3, "deposit belongs above all three fixed floor layers");
    assert!(!emergency_deposit, "closed-column BFS must not need the step-120 emergency fallback");
    assert!(!below_floor);
    assert_eq!(rubble.search_work.discarded, 0);
    assert_eq!(rubble.packet_count(), 0);
    assert_eq!(rubble.particle_cells(), 0);
    assert_eq!(rubble.ground.material_counts()[SAND as usize], 1);

    let mut floor_with_hole = Terrain::default();
    for x in 4..=12 {
        for z in 4..=12 {
            if (x, z) == (8, 8) {
                continue;
            }
            for y in 0..=2 {
                floor_with_hole.insert_ground(Voxel { cell: Cell([x, y, z]), material_id: STONE });
            }
        }
    }
    let mut hole_raster = Rasterization::default();
    let hole = hole_raster.advance_with_rubble_revisions_and_floor(
        &source,
        &BTreeSet::new(),
        source_origin,
        underfloor_pose,
        &floor_with_hole,
        &HashSet::new(),
        &Ground::default(),
        &[],
        revisions,
        |cell| floor_with_hole.contains(Cell([cell.0[0], 0, cell.0[2]])),
        &mut WorkBudget::new(64),
    ).unwrap();
    assert!(matches!(hole.rubble.as_slice(), [RubbleReturn::Fall { material_id: SAND, .. }]));
    let hole_dependencies = hole_raster.take_dependencies();
    assert_eq!(hole_dependencies.terrain_reads.get(&Cell([8, 0, 8])), Some(&false));

    let edge_center = Vector::new(
        (SIZE_CELLS[0] as f32 + 0.5) * CELL_SIZE,
        -0.5 * CELL_SIZE,
        8.5 * CELL_SIZE,
    );
    let edge_pose = Pose::from_translation(edge_center - Vector::splat(0.5 * CELL_SIZE));
    let mut edge_raster = Rasterization::default();
    let edge = edge_raster.advance_with_rubble_revisions_and_floor(
        &source,
        &BTreeSet::new(),
        source_origin,
        edge_pose,
        &floor,
        &HashSet::new(),
        &Ground::default(),
        &[],
        revisions,
        |cell| floor.contains(Cell([cell.0[0], 0, cell.0[2]])),
        &mut WorkBudget::new(64),
    ).unwrap();
    assert!(matches!(edge.rubble.as_slice(), [RubbleReturn::Fall { material_id: SAND, .. }]));
    let edge_dependencies = edge_raster.take_dependencies();
    assert_eq!(edge_dependencies.terrain_reads.get(&Cell([SIZE_CELLS[0], 0, 8])), Some(&false));
}


#[test]
fn embedded_three_hundred_fifty_cell_body_return_conserves_material_without_floor_overlap() {
    let mut floor = Terrain::default();
    // The thin floor extends well beyond the embedded body, like the city trench.
    for x in 280..344 {
        for z in 240..292 {
            for y in 0..2 {
                floor.insert_ground(Voxel { cell: Cell([x, y, z]), material_id: STONE });
            }
        }
    }
    let source_origin = Cell([0; 3]);
    let source: Vec<_> = (0..14).flat_map(|z| (0..25).map(move |x| {
        Voxel { cell: Cell([x, 0, z]), material_id: SAND }
    })).collect();
    assert_eq!(source.len(), 350);
    let pose = Pose::from_translation(Vector::new(300.0 * CELL_SIZE, -CELL_SIZE, 250.0 * CELL_SIZE));
    let terrain_revision = |_| 7;
    let rubble_revision = |_| 0;
    let revisions = DependencyRevisionSources {
        terrain: &terrain_revision,
        rubble: &rubble_revision,
        body_global: 0,
    };

    let mut raster = Rasterization::default();
    let mut placement_slices = 0;
    let placement = loop {
        let mut work = WorkBudget::new(37);
        let placement = raster.advance_with_rubble_revisions_and_floor(
            &source,
            &BTreeSet::new(),
            source_origin,
            pose,
            &floor,
            &HashSet::new(),
            &Ground::default(),
            &[],
            revisions,
            |cell| floor.contains(Cell([cell.0[0], 0, cell.0[2]])),
            &mut work,
        );
        assert!(work.used() <= 37);
        placement_slices += 1;
        if let Some(placement) = placement {
            break placement;
        }
        assert!(placement_slices < 200, "350 underfloor cells must resume within paid slices");
    };
    assert!(placement.terrain.is_empty());
    assert!(placement.particles.is_empty());
    assert_eq!(placement.rubble.len(), 350);
    let returned_cells: BTreeSet<_> = placement.rubble.iter().map(|remnant| match remnant {
        RubbleReturn::Deposit(voxel) => {
            assert_eq!(voxel.cell.0[1], 2);
            voxel.cell
        }
        RubbleReturn::Fall { .. } => panic!("a supported underfloor column must return above its floor"),
    }).collect();
    let expected_cells: BTreeSet<_> = (0..14).flat_map(|z| (0..25).map(move |x| Cell([300 + x, 2, 250 + z]))).collect();
    assert_eq!(returned_cells, expected_cells, "each remnant starts above its original supported column");

    let mut batch = ReturnBatch::default();
    for remnant in placement.rubble.iter().copied() {
        batch.push(remnant);
    }
    let mut rubble = Rubble::default();
    rubble.accept_return_batch(batch, 0);
    assert_eq!(rubble.particle_cells(), 350);
    let mut deposited = BTreeSet::new();
    let mut below_floor = false;
    let mut emergency = false;
    let sand_slope = crate::material::material(SAND).repose_slope_squared_ppm().unwrap();
    for step in 1..=8 {
        let used = rubble.advance_with_floor_columns(
            step,
            0,
            [0; 3],
            |cell| floor.contains(cell),
            |_| false,
            |cell| floor.contains(Cell([cell.0[0], 0, cell.0[2]])),
            |_| sand_slope,
            6_000,
            |change| match change {
                RubbleChange::Deposited { cell, material_id } => {
                    assert_eq!(material_id, SAND);
                    deposited.insert(cell);
                }
                RubbleChange::BelowFloor { .. } => below_floor = true,
                RubbleChange::EmergencyDeposit { .. } => emergency = true,
                _ => {}
            },
        );
        assert!(used <= 6_000);
        if rubble.particle_cells() == 0 {
            break;
        }
    }
    assert_eq!(deposited.len(), 350);
    let deposited_levels: BTreeMap<_, usize> = deposited.iter().fold(BTreeMap::new(), |mut levels, cell| {
        *levels.entry(cell.0[1]).or_default() += 1;
        levels
    });
    assert!(deposited.iter().all(|cell| cell.0[1] >= 0),
        "every returned cell must remain within the world; y levels={deposited_levels:?}");
    let overlapping_destinations: Vec<_> = deposited.iter().copied()
        .filter(|cell| floor.contains(*cell)).take(8).collect();
    assert!(overlapping_destinations.is_empty(),
        "normal returns must not duplicate fixed terrain; overlaps={overlapping_destinations:?}");
    assert!(deposited.iter().all(|cell| {
        let supported_column = floor.contains(Cell([cell.0[0], 0, cell.0[2]]));
        supported_column && cell.0[1] >= 2
    }), "every returned cell must remain above the two fixed layers, not at an open edge");
    assert!(!below_floor && !emergency);
    assert_eq!(rubble.particle_cells(), 0);
    assert_eq!(rubble.packet_count(), 0);
    assert_eq!(rubble.ground.material_counts()[SAND as usize], 350);
    assert_eq!(rubble.ground.material_counts()[SAND as usize] + rubble.particle_cells(), source.len());
}

#[test]
fn cell_range_body_and_rubble_revalidation_avoids_block_livelock() {
    let terrain = Terrain::default();
    let mut ground = Ground::default();
    let mut dependencies = CellDependencies::default();
    let block = Cell([0, 0, 0]);
    for x in 0..12 {
        for y in 0..12 {
            for z in 0..13 {
                let cell = Cell([x, y, z]);
                dependencies.read_body_cell_at(cell, false, 0);
                dependencies.read_rubble_at(cell, None, 0);
            }
        }
    }

    let terrain_revision = |_| 0;
    let mut rubble_rev = 0u64;
    let mut body_rev = 0u64;
    let mut journal = RevisionChangeJournal::default();
    let mut cursor = RevisionChangeCursor::default();
    let mut total_units = 0usize;

    // 1. Repeated unrelated rubble changes and tiny neighbor body changes in the
    //    same 16³ block must validate in < 32 units/step instead of livelocking
    //    over all 1,800 read cells.
    let small_box_min = Cell([14, 0, 0]);
    let small_box_max = Cell([15, 1, 1]);
    let overlap_box_min = Cell([11, 11, 12]);
    let overlap_box_max = Cell([12, 12, 13]);
    for step in 1..=10 {
        rubble_rev += 1;
        let unrelated_rubble = Cell([15, 15, (step % 16) as i32]);
        if dependencies.tracks_rubble_cell(unrelated_rubble) {
            journal.record_cell_range(ReadKind::Rubble, block, unrelated_rubble, unrelated_rubble, rubble_rev);
        }
        body_rev += 1;
        // Alternate a zero-read-overlap neighbor box and a tiny 4-cell corner box.
        if step % 2 == 0 {
            if dependencies.tracks_body_cells(small_box_min, small_box_max) {
                journal.record_body_cells(1, small_box_min, small_box_max, body_rev);
            }
        } else {
            if dependencies.tracks_body_cells(overlap_box_min, overlap_box_max) {
                journal.record_body_cells(2, overlap_box_min, overlap_box_max, body_rev);
            }
        }
        let mut work = WorkBudget::new(32);
        while let Ok(Some((change, changed_block))) = cursor.next(&mut journal, &mut work, |c, after| {
            dependencies.next_body_read_block(c.min_block, c.max_block, after)
        }) {
            let current = match change.kind {
                ReadKind::Rubble => rubble_rev,
                ReadKind::Body => body_rev,
                _ => 0,
            };
            dependencies.mark_changed_block_cells(
                change.kind,
                changed_block,
                change.revision,
                current,
                change.cell_range,
            );
        }
        let res = dependencies.validate_slice(
            &terrain,
            &ground,
            |_| false,
            DependencyRevisionSources {
                terrain: &terrain_revision,
                rubble: &|_| rubble_rev,
                body_global: body_rev,
            },
            &mut work,
        );
        assert_eq!(res, DependencyValidation::Valid, "step {step}");
        assert!(work.used() < 32, "step {step} spent {} units", work.used());
        total_units += work.used();
    }
    assert!(total_units < 100, "unexpected total units {total_units}");

    // 2. Real change inside the tracked body corner box immediately returns Stale(Body).
    body_rev += 1;
    let hit_body = Cell([11, 11, 12]);
    assert!(dependencies.tracks_body_cells(hit_body, overlap_box_max));
    journal.record_body_cells(2, hit_body, overlap_box_max, body_rev);
    let mut work = WorkBudget::new(32);
    while let Ok(Some((change, changed_block))) = cursor.next(&mut journal, &mut work, |c, after| {
        dependencies.next_body_read_block(c.min_block, c.max_block, after)
    }) {
        dependencies.mark_changed_block_cells(change.kind, changed_block, change.revision, body_rev, change.cell_range);
    }
    assert_eq!(
        dependencies.validate_slice(
            &terrain,
            &ground,
            |c| c == hit_body,
            DependencyRevisionSources { terrain: &terrain_revision, rubble: &|_| rubble_rev, body_global: body_rev },
            &mut work,
        ),
        DependencyValidation::Stale(ReadKind::Body),
    );

    // 3. Real change on an exact read rubble cell immediately returns Stale(Rubble).
    let mut deps_rubble = CellDependencies::default();
    let hit_rubble = Cell([1, 1, 1]);
    deps_rubble.read_rubble_at(hit_rubble, None, 0);
    ground.insert_settled(hit_rubble, SAND);
    rubble_rev += 1;
    assert!(deps_rubble.tracks_rubble_cell(hit_rubble));
    deps_rubble.mark_changed_block_cells(
        ReadKind::Rubble,
        hit_rubble.block(),
        rubble_rev,
        rubble_rev,
        Some((hit_rubble, hit_rubble)),
    );
    assert_eq!(
        deps_rubble.validate_slice(
            &terrain,
            &ground,
            |_| false,
            DependencyRevisionSources { terrain: &terrain_revision, rubble: &|_| rubble_rev, body_global: body_rev },
            &mut WorkBudget::new(8),
        ),
        DependencyValidation::Stale(ReadKind::Rubble),
    );
}

#[test]
fn landing_cell_range_revalidation_ignores_unrelated_block_cells() {
    let target = Cell([4, 2, 4]);
    let unrelated = Cell([12, 2, 12]);
    let in_corridor = Cell([4, 1, 4]);
    assert_eq!(target.block(), unrelated.block());
    assert_eq!(target.block(), in_corridor.block());

    let terrain = Terrain::default();
    let staged = HashSet::new();
    let terrain_revision = |_| 0;
    let rubble_revision = |_| 0;
    let mut local = Rubble::default();
    local.ground.track_landing_changes = true;

    let mut dependencies = CellDependencies::default();
    {
        let mut queries = CellQueries {
            terrain: &terrain,
            staged: &staged,
            loose: Some(&local.ground),
            dependencies: &mut dependencies,
            revisions: Some(DependencyRevisionSources {
                terrain: &terrain_revision,
                rubble: &rubble_revision,
                body_global: 0,
            }),
        };
        assert!(!queries.protects_landing_passage(target));
    }

    // Landing column at [12, 2, 12] is in the same block (0,0,0) but its 3x17x3
    // box does not overlap passage_reads at [4, 2, 4]. Must check 0 cells.
    local.queue_deposit(SAND, 1, unrelated, 0);
    while let Some((block, min_cell, max_cell, revision)) = local.ground.pop_landing_revision_change_cells() {
        if dependencies.tracks_landing_cells(block, min_cell, max_cell) {
            dependencies.mark_changed_block_cells(
                ReadKind::Landing,
                block,
                revision,
                local.ground.landing_block_revision(block),
                Some((min_cell, max_cell)),
            );
        }
    }
    let mut work = WorkBudget::new(8);
    assert_eq!(
        dependencies.validate_slice(
            &terrain,
            &local.ground,
            |_| false,
            DependencyRevisionSources { terrain: &terrain_revision, rubble: &rubble_revision, body_global: 0 },
            &mut work,
        ),
        DependencyValidation::Valid,
    );
    assert_eq!(work.used(), 0);

    // Landing column inside the 3x17x3 corridor overlaps and invalidates immediately.
    local.queue_deposit(SAND, 1, in_corridor, 1);
    while let Some((block, min_cell, max_cell, revision)) = local.ground.pop_landing_revision_change_cells() {
        if dependencies.tracks_landing_cells(block, min_cell, max_cell) {
            dependencies.mark_changed_block_cells(
                ReadKind::Landing,
                block,
                revision,
                local.ground.landing_block_revision(block),
                Some((min_cell, max_cell)),
            );
        }
    }
    assert_eq!(
        dependencies.validate_slice(
            &terrain,
            &local.ground,
            |_| false,
            DependencyRevisionSources { terrain: &terrain_revision, rubble: &rubble_revision, body_global: 0 },
            &mut WorkBudget::new(8),
        ),
        DependencyValidation::Stale(ReadKind::Passage),
    );
}
