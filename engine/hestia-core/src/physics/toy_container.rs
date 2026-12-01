use super::{now_ms, CELL_SIZE};
use crate::checksum::Checksum;
use crate::structure::voxel_scene::VoxelScene;
use rapier3d::math::Vector;
use rapier3d::prelude::*;
use std::collections::BTreeMap;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

struct Container {
    body: RigidBodyHandle,
    half_size: Vector,
    local_cells: Vec<u8>,
    materials: Vec<u8>,
}

/// Isolated P03 play prop. Each source group keeps its full render geometry and one cuboid collider.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen)]
pub struct ToyContainer {
    physics: PhysicsWorld,
    containers: Vec<Container>,
    released: bool,
    settled: bool,
    moving: bool,
    steps: u32,
    step_ms: f64,
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen)]
impl ToyContainer {
    #[cfg_attr(target_arch = "wasm32", wasm_bindgen(constructor))]
    pub fn new(bytes: &[u8]) -> Result<ToyContainer, String> {
        let scene = VoxelScene::read(bytes)?;
        let mut checksum = Checksum::default();
        checksum.bytes(bytes);
        if scene.size() != [104, 64, 48] || checksum.finish() != "3b2f53d972356fcc" {
            return Err("expected the delivered P03 container prop".into());
        }

        let mut groups = BTreeMap::<u16, Vec<([u8; 3], u8)>>::new();
        for run in scene.runs() {
            let group = groups.entry(run.group).or_default();
            for x in run.x..run.x + run.length {
                group.push(([x as u8, run.y as u8, run.z as u8], run.material));
            }
        }
        let mut physics = PhysicsWorld::new();
        physics.integration_parameters.dt = 1.0 / 60.0;
        // S01 has a two-cell plinth under the full, rectangular P03 footprint.
        let floor_y = -2.0 * CELL_SIZE;
        physics.colliders.insert(ColliderBuilder::cuboid(64.0, 0.5, 64.0)
            .translation(Vector::new(0.0, floor_y - 0.5, 0.0)));
        let mut min_x = u16::MAX;
        let mut min_z = u16::MAX;
        let mut end_x = 0;
        let mut end_z = 0;
        let mut surface_cells = 0;
        for r in scene.runs().filter(|r| r.y == 0) {
            min_x = min_x.min(r.x);
            min_z = min_z.min(r.z);
            end_x = end_x.max(r.x + r.length);
            end_z = end_z.max(r.z + 1);
            surface_cells += usize::from(r.length);
        }
        let [width, depth] = [end_x - min_x, end_z - min_z];
        if usize::from(width) * usize::from(depth) != surface_cells {
            return Err("unsupported P03 plinth footprint".into());
        }
        let half_x = f32::from(width) * CELL_SIZE * 0.5;
        let half_z = f32::from(depth) * CELL_SIZE * 0.5;
        physics.colliders.insert(ColliderBuilder::cuboid(half_x, -floor_y * 0.5, half_z)
            .translation(Vector::new(f32::from(min_x) * CELL_SIZE + half_x,
                floor_y * 0.5, f32::from(min_z) * CELL_SIZE + half_z)));
        let mut containers = Vec::new();
        for group in groups.into_values() {
            let mut min = [u8::MAX; 3];
            let mut max = [0; 3];
            for (p, _) in &group {
                for axis in 0..3 {
                    min[axis] = min[axis].min(p[axis]);
                    max[axis] = max[axis].max(p[axis]);
                }
            }
            let size = std::array::from_fn(|i| f32::from(max[i] - min[i] + 1) * CELL_SIZE);
            let half_size = Vector::from_array(size) * 0.5;
            let origin = Vector::from_array(min.map(f32::from)) * CELL_SIZE;
            let rigid = RigidBodyBuilder::dynamic()
                .translation(origin + half_size)
                .linear_damping(0.5)
                .angular_damping(0.4);
            let collider = ColliderBuilder::cuboid(half_size.x, half_size.y, half_size.z).mass(1.0);
            let (body, _) = physics.insert(rigid, collider);
            let mut local_cells = Vec::with_capacity(group.len() * 3);
            let mut materials = Vec::with_capacity(group.len());
            for (p, material) in group {
                local_cells.extend((0..3).map(|i| p[i] - min[i]));
                materials.push(material);
            }
            containers.push(Container { body, half_size, local_cells, materials });
        }
        Ok(Self {
            physics, containers, released: false, settled: false,
            moving: false, steps: 0, step_ms: 0.0,
        })
    }

    pub fn release(&mut self) {
        if self.released {
            return;
        }
        // Every play piece receives the same fixed arcade movement.
        for container in &self.containers {
            let body = &mut self.physics.bodies[container.body];
            body.set_linvel(Vector::Z * 1.5, true);
            body.set_angvel(Vector::X * 4.0, true);
        }
        self.released = true;
    }

    pub fn step(&mut self) {
        if !self.released || self.settled {
            return;
        }
        let start = now_ms();
        self.physics.step();
        self.steps += 1;
        self.settled = self.containers.iter().all(|c| self.physics.bodies[c.body].is_sleeping());
        self.moving = self.containers.iter().any(|c| {
            let b = &self.physics.bodies[c.body];
            b.linvel().length() > super::MOVING_LINEAR_MPS || b.angvel().length() > super::MOVING_ANGULAR_RADPS
        });
        self.step_ms = now_ms() - start;
    }

    pub fn pose(&self, index: usize) -> Vec<f32> {
        let Some(container) = self.containers.get(index) else { return Vec::new() };
        let rigid = self.physics.bodies[container.body].position();
        let origin = rigid * -container.half_size;
        let [qx, qy, qz, qw] = rigid.rotation.to_array();
        vec![origin.x, origin.y, origin.z, qx, qy, qz, qw]
    }

    pub fn cells(&self, index: usize) -> Vec<u8> {
        self.containers.get(index).map(|c| c.local_cells.clone()).unwrap_or_default()
    }

    pub fn materials(&self, index: usize) -> Vec<u8> {
        self.containers.get(index).map(|c| c.materials.clone()).unwrap_or_default()
    }

    #[cfg_attr(target_arch = "wasm32", wasm_bindgen(getter, js_name = instanceCount))]
    pub fn instance_count(&self) -> usize { self.containers.len() }

    #[cfg_attr(target_arch = "wasm32", wasm_bindgen(getter))]
    pub fn released(&self) -> bool { self.released }

    #[cfg_attr(target_arch = "wasm32", wasm_bindgen(getter))]
    pub fn settled(&self) -> bool { self.settled }

    #[cfg_attr(target_arch = "wasm32", wasm_bindgen(getter))]
    pub fn moving(&self) -> bool { self.moving }

    #[cfg_attr(target_arch = "wasm32", wasm_bindgen(getter, js_name = stepMs))]
    pub fn step_ms(&self) -> f64 { self.step_ms }

    #[cfg_attr(target_arch = "wasm32", wasm_bindgen(getter, js_name = stepCount))]
    pub fn step_count(&self) -> u32 { self.steps }

    // Rigid play pieces have no particle representation.
    #[cfg_attr(target_arch = "wasm32", wasm_bindgen(getter, js_name = particleCells))]
    pub fn particle_cells(&self) -> usize { 0 }

    #[cfg_attr(target_arch = "wasm32", wasm_bindgen(getter, js_name = cellCount))]
    pub fn cell_count(&self) -> usize { self.containers.iter().map(|c| c.materials.len()).sum() }
}

#[cfg(test)]
mod tests {
    use super::*;
    const P03: &[u8] = include_bytes!("../../../../apps/weltraum-browser/src/engine-v2/city/container-stack.bin");

    #[test]
    fn delivered_groups_preserve_source_cells_and_settle_after_the_game_action() {
        let mut toy = ToyContainer::new(P03).unwrap();
        assert_eq!(toy.instance_count(), 5);
        assert_eq!(toy.cell_count(), 74_240);
        let source = VoxelScene::read(P03).unwrap();
        for i in 0..toy.instance_count() {
            let pose = toy.pose(i);
            assert_eq!(pose[3..], [0.0, 0.0, 0.0, 1.0]);
            let cells = toy.cells(i);
            let materials = toy.materials(i);
            assert_eq!(materials.len(), 14_848);
            let actual = cells.chunks_exact(3).zip(materials).map(|(p, material)| {
                let position: [u16; 3] = std::array::from_fn(|a| u16::from(p[a]) + (pose[a] / CELL_SIZE) as u16);
                (position, material)
            });
            let expected = source.runs().filter(|r| r.group as usize == i + 1)
                .flat_map(|r| (r.x..r.x + r.length).map(move |x| ([x, r.y, r.z], r.material)));
            assert!(actual.eq(expected));
        }
        toy.step();
        assert_eq!(toy.step_count(), 0);
        toy.release();
        let mut max_turn = 0.0_f32;
        let mut moving_steps = 0;
        for _ in 0..1200 {
            toy.step();
            moving_steps += usize::from(toy.moving());
            for c in &toy.containers {
                let up = toy.physics.bodies[c.body].rotation() * Vector::Y;
                max_turn = max_turn.max(up.y.clamp(-1.0, 1.0).acos().to_degrees());
            }
            if toy.settled() { break; }
        }
        assert!(toy.settled());
        let tipped = toy.containers.iter().filter(|c| {
            let up = toy.physics.bodies[c.body].rotation() * Vector::Y;
            up.y < 0.3
        }).count();
        eprintln!("P03: {tipped}/5 tipped, {moving_steps}/{} moving, max turn {max_turn}, {} occupied cells", toy.step_count(), toy.cell_count());
        assert!(moving_steps > 0 && max_turn > 1.0, "the stack must visibly move");
        assert_eq!(tipped, 0);
        let last = toy.pose(0);
        toy.release();
        toy.step();
        assert_eq!(last, toy.pose(0));
    }
}
