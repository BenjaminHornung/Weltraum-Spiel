use rapier3d::parry::math::{IVector, Pose, Rotation, Vector};
use rapier3d::parry::query::{ContactManifold, DefaultQueryDispatcher, PersistentQueryDispatcher};
use rapier3d::parry::shape::Voxels;
use serde_json::{Value, json};

fn pose_bits(pose: &Pose) -> Value {
    json!([
        pose.translation.to_array().map(f32::to_bits),
        pose.rotation.to_array().map(f32::to_bits),
    ])
}

// Emit the real manifolds in dispatcher order, including warm-start identity across poses.
fn main() {
    let size = Vector::splat(0.125);
    let mut floor = Vec::new();
    for x in -9..=10 {
        for z in -3..=3 {
            floor.push(IVector::new(x, -1, z));
        }
    }
    let terrain = Voxels::new(size, &floor);
    let debris = Voxels::new(size, &[IVector::ZERO, IVector::X, IVector::Y, IVector::Z]);
    for x in [-1.02, 0.0, 0.97] {
        let mut workspace = None;
        let mut manifolds: Vec<ContactManifold<(), u32>> = Vec::new();
        for (frame, (y, angle)) in [(-0.012, 0.0), (-0.011, 0.0), (-0.009, 0.12), (0.5, 0.0)]
            .into_iter()
            .enumerate()
        {
            let pose = Pose::from_parts(Vector::new(x, y, -0.04), Rotation::from_rotation_z(angle));
            DefaultQueryDispatcher
                .contact_manifolds(
                    &pose,
                    &terrain,
                    &debris,
                    0.02,
                    &mut manifolds,
                    &mut workspace,
                )
                .unwrap();
            let mut contact_count = 0;
            let mut snapshot = Vec::new();
            for manifold in &mut manifolds {
                let mut points = Vec::new();
                for pt in &mut manifold.points {
                    points.push(json!([
                        pt.local_p1.to_array().map(f32::to_bits),
                        pt.local_p2.to_array().map(f32::to_bits),
                        pt.dist.to_bits(),
                        pt.fid1.0,
                        pt.fid2.0,
                        pt.data
                    ]));
                    contact_count += 1;
                    pt.data = contact_count;
                }
                snapshot.push(json!([
                    manifold.subshape1,
                    manifold.subshape2,
                    manifold.subshape_pos1().map(pose_bits),
                    manifold.subshape_pos2().map(pose_bits),
                    manifold.local_n1.to_array().map(f32::to_bits),
                    manifold.local_n2.to_array().map(f32::to_bits),
                    points
                ]));
            }
            assert_eq!(
                contact_count > 0,
                frame < 3,
                "unexpected contacts at x={x}, frame={frame}"
            );
            println!("{}", json!([x, frame, contact_count, snapshot]));
        }
    }
}
