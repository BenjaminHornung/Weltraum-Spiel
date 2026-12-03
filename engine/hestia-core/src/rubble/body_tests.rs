use std::collections::BTreeSet;

use rapier3d::prelude::*;

use super::{Rubble, RubbleChange, fixed_acceleration};
use crate::{
    material::{STONE, cell_mass, material},
    structure::{CELL_METERS, Cell},
};

const CELL: f32 = CELL_METERS as f32;
const DT: f32 = 1.0 / 60.0;
const BODY_SIZE: [i32; 3] = [20, 5, 20];
const BODY_ORIGIN: [i32; 3] = [10, 1, 10];

struct ContactFixture {
    physics: PhysicsWorld,
    rigid: RigidBodyHandle,
    body_collider: ColliderHandle,
    terrain: ColliderHandle,
    floor: Vec<[i32; 3]>,
}

impl ContactFixture {
    fn new(loose: &BTreeSet<Cell>, base_y: i32) -> Self {
        let floor: Vec<_> = (0..60).flat_map(|x| (0..40).map(move |z| [x, 0, z])).collect();
        let body_cells: Vec<_> = (0..BODY_SIZE[0])
            .flat_map(|x| {
                (0..BODY_SIZE[1]).flat_map(move |y| (0..BODY_SIZE[2]).map(move |z| IVector::new(x, y, z)))
            })
            .collect();
        assert_eq!(body_cells.len(), 2_000);

        let mut physics = PhysicsWorld::new();
        physics.integration_parameters.dt = DT;
        let terrain = physics.insert_collider(
            ColliderBuilder::new(terrain_shape(&floor, loose)).friction(0.8),
            None,
        );
        let density = cell_mass(STONE) as f32 / CELL.powi(3);
        let body_shape = SharedShape::voxels(Vector::splat(CELL), &body_cells);
        let origin = Vector::new(BODY_ORIGIN[0] as f32, base_y as f32, BODY_ORIGIN[2] as f32);
        let (rigid, body_collider) = physics.insert(
            RigidBodyBuilder::dynamic()
                .translation(origin * CELL)
                .linear_damping(0.35)
                .gyroscopic_forces_enabled(false),
            ColliderBuilder::new(body_shape).density(density).friction(0.8),
        );
        physics.bodies[rigid].activation_mut().normalized_linear_threshold = CELL;
        for _ in 0..180 {
            physics.step();
        }
        assert!(physics.bodies[rigid].is_sleeping(), "fixture body never slept");
        assert!(physics.contact_pair(terrain, body_collider).is_some_and(|pair| pair.has_any_active_contact()));
        Self { physics, rigid, body_collider, terrain, floor }
    }

    fn publish(&mut self, loose: &BTreeSet<Cell>) {
        self.physics.colliders[self.terrain].set_shape(terrain_shape(&self.floor, loose));
    }

    fn step(&mut self) -> f32 {
        self.physics.step();
        self.physics.narrow_phase.finish_collider_change_wakes();
        let body = &self.physics.bodies[self.rigid];
        let pose = body.position();
        assert!(pose.translation.is_finite() && pose.rotation.is_finite());
        assert!(body.linvel().is_finite() && body.angvel().is_finite());
        body.linvel().length()
    }

    fn relative_cell_center(&self, cell: Cell) -> Vector {
        let world_center = Vector::from_array(cell.0.map(|axis| (axis as f32 + 0.5) * CELL));
        self.physics.bodies[self.rigid].position().inverse_transform_point(world_center) / CELL
    }

    fn body_occupies(&self, cell: Cell) -> bool {
        self.relative_cell_center(cell).to_array().into_iter().zip(BODY_SIZE)
            .all(|(coordinate, width)| coordinate > 0.0 && coordinate < width as f32)
    }
}

fn terrain_shape(floor: &[[i32; 3]], loose: &BTreeSet<Cell>) -> SharedShape {
    let cells: Vec<_> = floor.iter().copied().chain(loose.iter().map(|cell| cell.0))
        .map(IVector::from_array).collect();
    SharedShape::voxels(Vector::splat(CELL), &cells)
}

fn slope(id: u8) -> u32 {
    material(id).repose_slope_squared_ppm().unwrap()
}

#[test]
fn body_wakes_and_falls_when_its_loose_support_is_removed() {
    let mut rubble = Rubble::default();
    let mut loose = BTreeSet::new();
    for x in 10..30 {
        for y in 1..5 {
            for z in 10..30 {
                let cell = Cell([x, y, z]);
                rubble.ground.insert(cell, STONE);
                loose.insert(cell);
            }
        }
    }
    let mut fixture = ContactFixture::new(&loose, 5);
    let start_y = fixture.physics.bodies[fixture.rigid].translation().y;
    assert!(start_y > 4.9 * CELL, "body did not rest on the loose pile: {start_y}");

    for &cell in &loose {
        assert_eq!(rubble.ground.remove(cell), Some(STONE));
    }
    let removed = loose.len();
    loose.clear();
    assert_eq!(rubble.ground.len(), 0);
    fixture.publish(&loose);

    let mut first_awake = None;
    let mut peak_speed = 0.0_f32;
    for step in 1..=90 {
        peak_speed = peak_speed.max(fixture.step());
        if !fixture.physics.bodies[fixture.rigid].is_sleeping() {
            first_awake.get_or_insert(step);
        }
    }
    let drop = start_y - fixture.physics.bodies[fixture.rigid].translation().y;
    println!("H undercut: removed={removed}, first_awake={first_awake:?}, drop_m={drop:.6}, peak_mps={peak_speed:.6}");
    assert!(first_awake.is_some_and(|step| step <= 2));
    assert!((3.5 * CELL..4.5 * CELL).contains(&drop));
    assert!(fixture.physics.contact_pair(fixture.terrain, fixture.body_collider)
        .is_some_and(|pair| pair.has_any_active_contact()));
}

#[test]
fn five_thousand_loose_cells_do_not_launch_a_sleeping_body() {
    let mut rubble = Rubble::default();
    let mut loose = BTreeSet::new();
    let mut fixture = ContactFixture::new(&loose, BODY_ORIGIN[1]);
    let gravity = fixed_acceleration(fixture.physics.gravity.to_array(), DT);
    for x in 10..40 {
        for z in 10..30 {
            let cells = if x < 30 { 10 } else { 5 };
            let position = [(x as f32 + 0.5) * CELL, 5.0, (z as f32 + 0.5) * CELL];
            rubble.launch(STONE, cells, position, [0.0; 3], DT, 0);
        }
    }
    assert_eq!(rubble.particle_cells(), 5_000);

    let mut overlapping_deposits = 0;
    let mut first_overlap = None;
    let mut peak = (0, 0.0_f32);
    let mut rest = None;
    // H specifies a speed limit during deposition. Allow queued packets
    // to find their way around the sleeper before evaluating the resting pile.
    for step in 1..=6_000 {
        let mut changed = false;
        rubble.advance_with_body_occupancy(step, 0, gravity, |Cell([x, y, z])| {
            y == 0 && (0..60).contains(&x) && (0..40).contains(&z)
        }, |cell| fixture.body_occupies(cell), slope, 6_000, |change| {
            changed = true;
            let added = match change {
                RubbleChange::Deposited { cell, .. } => Some(cell),
                RubbleChange::Moved { from, to, .. } => {
                    assert!(loose.remove(&from));
                    Some(to)
                }
                RubbleChange::Falling { cell, .. } => {
                    assert!(loose.remove(&cell));
                    None
                }
                RubbleChange::BelowFloor { .. } => panic!("a launch above the floor lost cells"),
                RubbleChange::EmergencyDeposit { .. } => None,
            };
            if let Some(cell) = added {
                if fixture.body_occupies(cell) {
                    overlapping_deposits += 1;
                    first_overlap.get_or_insert(step);
                }
                assert!(loose.insert(cell));
            }
        });
        assert_eq!(loose.len() + rubble.particle_cells(), 5_000, "step {step}");
        assert_eq!(loose.len(), rubble.ground.len());
        if changed {
            fixture.publish(&loose);
        }
        let speed = fixture.step();
        if speed > peak.1 {
            peak = (step, speed);
        }
        if rubble.particle_cells() == 0 && rubble.ground.active_len() == 0 {
            rest = Some(step);
            break;
        }
    }
    let (mut above, mut alongside) = (0, 0);
    for &cell in &loose {
        let [x, y, z] = fixture.relative_cell_center(cell).to_array();
        if (0.0..BODY_SIZE[0] as f32).contains(&x) && (0.0..BODY_SIZE[2] as f32).contains(&z) {
            above += usize::from(y >= BODY_SIZE[1] as f32);
        } else {
            alongside += 1;
        }
    }
    println!("H deposition: rest={rest:?}, loose={}, above={above}, alongside={alongside}, overlaps={overlapping_deposits}, first_overlap={first_overlap:?}, peak_at={}, peak_mps={:.6}", loose.len(), peak.0, peak.1);
    assert!(rest.is_some(), "loose material did not settle");
    assert!(peak.1 <= 1.0, "body exceeded 1 m/s while material settled");
    assert_eq!(overlapping_deposits, 0, "loose cells became terrain inside the body");
    assert!(above > 0 && alongside > 0, "the fixture requires material above and beside the body");
}
