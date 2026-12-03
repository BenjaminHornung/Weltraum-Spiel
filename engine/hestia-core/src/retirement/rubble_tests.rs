use super::*;
use crate::material::{SAND, STONE};
use crate::rubble::{Rubble, RubbleChange};
use rapier3d::math::Rotation;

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
