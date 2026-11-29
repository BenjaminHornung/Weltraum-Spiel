use std::collections::HashMap;

use rapier3d::math::Vector;
use rapier3d::prelude::{ColliderHandle, PhysicsWorld, RigidBodyHandle};

use crate::material::material;
use crate::structure::Cell;

const MIN_CLOSING_SPEED: f32 = 0.75;

#[derive(Clone, Copy)]
pub struct Motion {
    pub center: Vector,
    pub linear: Vector,
    pub angular: Vector,
}

impl Motion {
    fn at(self, point: Vector) -> Vector {
        self.linear + self.angular.cross(point - self.center)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Target {
    Terrain { cell: Cell, material: u8 },
    Body { id: u32, cell: Cell },
}

#[derive(Clone, Copy)]
pub struct PendingImpact {
    pub target: Target,
    pub force_n: f32,
}

pub struct ContactLoad {
    pub collider: ColliderHandle,
    pub point: Vector,
    pub inward: Vector,
    pub force_n: f32,
}

struct ForceWitness {
    force_n: f32,
    normal: Vector,
    first: Vector,
    second: Vector,
}

pub fn breaks(material_id: u8, force_n: f32) -> bool {
    force_n > material(material_id).strength_n
}

pub fn sample(
    world: &PhysicsWorld,
    motions: &HashMap<RigidBodyHandle, Motion>,
) -> Vec<ContactLoad> {
    let mut loads = Vec::new();
    if motions.is_empty() {
        return loads;
    }
    let dt = world.integration_parameters.dt;
    for pair in world.contact_pairs() {
        let handles = [pair.collider1, pair.collider2];
        let previous = handles.map(|handle| {
            world.colliders[handle]
                .parent()
                .and_then(|parent| motions.get(&parent))
        });
        if previous.iter().all(|motion| motion.is_none()) || !pair.has_any_active_contact() {
            continue;
        }
        let mut strongest: Option<ForceWitness> = None;
        for manifold in pair.solver_manifolds() {
            let normal = manifold.data.normal;
            let mut force = 0.0_f32;
            let mut witness = None;
            let mut peak = 0.0_f32;
            for contact in &manifold.data.solver_contacts {
                let [index] = contact.contact_indices();
                let Some(point) = manifold.points.get(index as usize) else {
                    continue;
                };
                let impulse = point.data.impulse.max(0.0);
                force += impulse / dt;
                if impulse > peak {
                    peak = impulse;
                    witness = Some(
                        manifold
                            .data
                            .solver_contact_world_points(contact, &world.bodies),
                    );
                }
            }
            let Some((p1, p2)) = witness else { continue };
            let v1 = previous[0].map_or(Vector::ZERO, |motion| motion.at(p1));
            let v2 = previous[1].map_or(Vector::ZERO, |motion| motion.at(p2));
            if !(force.is_finite() && (v1 - v2).dot(normal) >= MIN_CLOSING_SPEED)
                || strongest.as_ref().is_some_and(|old| old.force_n >= force)
            {
                continue;
            }
            strongest = Some(ForceWitness {
                force_n: force,
                normal,
                first: p1,
                second: p2,
            });
        }
        if let Some(ForceWitness {
            force_n,
            normal,
            first,
            second,
        }) = strongest
        {
            loads.push(ContactLoad {
                collider: handles[0],
                point: first,
                inward: -normal,
                force_n,
            });
            loads.push(ContactLoad {
                collider: handles[1],
                point: second,
                inward: normal,
                force_n,
            });
        }
    }
    loads.sort_by(|a, b| {
        b.force_n.total_cmp(&a.force_n).then_with(|| {
            a.collider
                .into_raw_parts()
                .cmp(&b.collider.into_raw_parts())
        })
    });
    loads
}
