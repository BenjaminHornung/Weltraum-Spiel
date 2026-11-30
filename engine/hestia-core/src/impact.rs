use std::collections::{BTreeSet, HashMap};

use rapier3d::math::{Pose, Vector};
use rapier3d::prelude::{ColliderHandle, PhysicsWorld, RigidBodyHandle};

use crate::material::material;
use crate::sprengplatz::{RegionBox, Voronoi};
use crate::structure::{CELL_METERS, Cell, Face, Voxel, neighbors};
use crate::work::WorkBudget;

const MIN_CLOSING_SPEED: f32 = 0.75;

#[derive(Clone, Copy)]
pub struct Motion {
    pub center: Vector,
    pub linear: Vector,
    pub angular: Vector,
    pub specific_kinetic_energy: f32,
}

impl Motion {
    fn at(self, point: Vector) -> Vector {
        self.linear + self.angular.cross(point - self.center)
    }
}

#[derive(serde::Serialize, Clone, Copy, Debug, Eq, PartialEq)]
pub enum Target {
    Terrain { cell: Cell, material: u8 },
    Body { id: u32, cell: Cell },
}

#[derive(serde::Serialize, Clone, Copy)]
pub struct PendingImpact {
    pub target: Target,
    pub force_n: f32,
    pub energy_j_kg: f32,
}

pub struct ContactLoad {
    pub collider: ColliderHandle,
    pub point: Vector,
    pub inward: Vector,
    pub force_n: f32,
    pub energy_j_kg: f32,
}

struct ForceWitness {
    force_n: f32,
    energy_j_kg: f32,
    normal: Vector,
    first: Vector,
    second: Vector,
}

pub fn breaks(material_id: u8, force_n: f32, energy_j_kg: f32) -> bool {
    let material = material(material_id);
    force_n > material.strength_n && energy_j_kg > material.fracture_energy_j_kg
}

pub(crate) fn body_force(
    material_id: u8,
    pose: Pose,
    size: Vector,
    occupied_cells: usize,
    load: &ContactLoad,
) -> f32 {
    let Some(compression_ratio) = material(material_id).compression_strength_ratio else {
        return load.force_n;
    };
    let axis = (0..3).max_by(|&a, &b| size[a].total_cmp(&size[b])).unwrap();
    let width = (0..3)
        .filter(|&a| a != axis)
        .map(|a| size[a])
        .fold(0.0, f32::max);
    if size[axis] < 2.0 * width {
        return load.force_n;
    }
    let local_inward = pose.rotation.inverse() * load.inward;
    let axial_share = local_inward[axis].abs();
    let local_point = pose.inverse() * load.point;
    let end_distance = if local_inward[axis] > 0.0 {
        local_point[axis]
    } else {
        size[axis] - local_point[axis]
    };
    if end_distance.abs() > CELL_METERS as f32 {
        return load.force_n;
    }
    // Axial end loading is shared across the cross section. Side impacts
    // still use the local fracture strength of the struck material.
    let section_cells = occupied_cells as f32 * CELL_METERS as f32 / size[axis];
    load.force_n / (1.0 + (section_cells - 1.0) * compression_ratio * axial_share.powi(2))
}

pub fn sample(
    world: &PhysicsWorld,
    motions: &HashMap<RigidBodyHandle, Motion>,
    step_dt: f32,
) -> Vec<ContactLoad> {
    let mut loads = Vec::new();
    if motions.is_empty() {
        return loads;
    }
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
                force += impulse / step_dt;
                if impulse > peak {
                    peak = impulse;
                    witness = Some(contact);
                }
            }
            let Some(witness) = witness else { continue };
            let (p1, p2) = manifold
                .data
                .solver_contact_world_points(witness, &world.bodies);
            let v1 = previous[0].map_or(Vector::ZERO, |motion| motion.at(p1));
            let v2 = previous[1].map_or(Vector::ZERO, |motion| motion.at(p2));
            let closing_speed = (v1 - v2).dot(normal);
            if !(force.is_finite() && closing_speed >= MIN_CLOSING_SPEED)
                || strongest.as_ref().is_some_and(|old| old.force_n >= force)
            {
                continue;
            }
            strongest = Some(ForceWitness {
                force_n: force,
                // A slender rotating body can first land close to its pivot;
                // its contact-point speed alone misses the energy in the shaft.
                energy_j_kg: previous
                    .iter()
                    .flatten()
                    .map(|motion| motion.specific_kinetic_energy)
                    .fold(0.5 * closing_speed.powi(2), f32::max),
                normal,
                first: p1,
                second: p2,
            });
        }
        if let Some(ForceWitness {
            force_n,
            energy_j_kg,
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
                energy_j_kg,
            });
            loads.push(ContactLoad {
                collider: handles[1],
                point: second,
                inward: normal,
                force_n,
                energy_j_kg,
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

#[derive(serde::Serialize)]
pub(crate) struct BodyFracture {
    pub body_id: u32,
    impact_cell: Cell,
    depth_squared: f32,
    seed: u64,
    region_box: RegionBox,
    scale: i32,
    patterns: [Option<Voronoi>; crate::material::COUNT],
    #[serde(serialize_with = "crate::checksum::sorted_map")]
    regions: HashMap<Cell, AssignedVoxel>,
    classified: usize,
    next_member: usize,
    current_region: usize,
    component: Vec<Voxel>,
    visited: usize,
    groups: Vec<Vec<Voxel>>,
    chip: Option<Voxel>,
}

#[derive(serde::Serialize)]
struct AssignedVoxel {
    material: u8,
    region: usize,
}

#[derive(serde::Serialize)]
pub(crate) struct BodySplit {
    pub body_id: u32,
    pub chip: Option<Voxel>,
    pub fragments: Vec<Vec<Voxel>>,
}

impl BodyFracture {
    pub(crate) fn new(
        body_id: u32,
        origin: Cell,
        size: [i32; 3],
        members: &[Voxel],
        impact_cell: Cell,
        energy_j_kg: f32,
        seed: u64,
    ) -> Self {
        let index = members
            .binary_search_by_key(&impact_cell.order_zyx(), |voxel| voxel.cell.order_zyx())
            .expect("impact cell belongs to the body");
        let chip = members[index];
        let material = material(chip.material_id);
        let excess = (energy_j_kg / material.fracture_energy_j_kg - 1.0).max(0.0);
        let span = material.fracture_cells.into_iter().max().unwrap() as f32;
        let diagonal = Vector::from_array(size.map(|axis| axis as f32)).length();
        let (scale, depth) = match members.len() {
            20_000.. => (4, diagonal * (0.55 + 0.7 * excess.sqrt())),
            3_000.. => (2, diagonal * (0.30 + 0.65 * excess.sqrt())),
            _ => (1, (span * excess.sqrt()).max(2.0)),
        };
        Self {
            body_id,
            impact_cell,
            depth_squared: depth.powi(2),
            seed,
            region_box: RegionBox::new(origin.0, size),
            scale,
            patterns: std::array::from_fn(|_| None),
            regions: HashMap::with_capacity(members.len()),
            classified: 0,
            next_member: 0,
            current_region: 0,
            component: Vec::new(),
            visited: 0,
            groups: Vec::new(),
            chip: Some(chip),
        }
    }

    pub(crate) fn advance(
        &mut self,
        members: &[Voxel],
        released_faces: &BTreeSet<Face>,
        work: &mut WorkBudget,
    ) -> Option<BodySplit> {
        while self.classified < members.len() {
            if !work.try_charge(1) {
                return None;
            }
            for &voxel in members[self.classified..].iter().take(4) {
                if voxel.cell == self.impact_cell {
                    continue;
                }
                let distance_squared: i32 = (0..3)
                    .map(|axis| (voxel.cell.0[axis] - self.impact_cell.0[axis]).pow(2))
                    .sum();
                let region = if distance_squared as f32 <= self.depth_squared {
                    let pattern =
                        self.patterns[voxel.material_id as usize].get_or_insert_with(|| {
                            let size = material(voxel.material_id)
                                .fracture_cells
                                .map(|n| n * self.scale);
                            Voronoi::new(self.seed, self.region_box, size)
                        });
                    1 + pattern.region(voxel.cell) * crate::material::COUNT
                        + voxel.material_id as usize
                } else {
                    0
                };
                self.regions.insert(
                    voxel.cell,
                    AssignedVoxel {
                        material: voxel.material_id,
                        region,
                    },
                );
            }
            self.classified += 4;
        }
        while work.try_charge(1) {
            for _ in 0..4 {
                if let Some(&voxel) = self.component.get(self.visited) {
                    self.visited += 1;
                    self.visit_neighbors(voxel.cell, released_faces);
                    continue;
                }
                if !self.component.is_empty() {
                    let mut component = std::mem::take(&mut self.component);
                    component.sort_unstable_by_key(|voxel| voxel.cell.order_zyx());
                    self.groups.push(component);
                    self.visited = 0;
                }
                let Some(&voxel) = members.get(self.next_member) else {
                    return Some(BodySplit {
                        body_id: self.body_id,
                        chip: self.chip.take(),
                        fragments: std::mem::take(&mut self.groups),
                    });
                };
                self.next_member += 1;
                if let Some(voxel_region) = self.regions.remove(&voxel.cell) {
                    self.current_region = voxel_region.region;
                    self.component.push(voxel);
                }
            }
        }
        None
    }

    fn visit_neighbors(&mut self, cell: Cell, released_faces: &BTreeSet<Face>) {
        for (neighbor, face) in neighbors(cell) {
            if self
                .regions
                .get(&neighbor)
                .is_some_and(|voxel| voxel.region == self.current_region)
                && !released_faces.contains(&face)
            {
                let voxel = self.regions.remove(&neighbor).unwrap();
                self.component.push(Voxel {
                    cell: neighbor,
                    material_id: voxel.material,
                });
            }
        }
    }
}
