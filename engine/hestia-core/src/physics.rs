use std::collections::{BTreeSet, HashMap};

use rapier3d::math::{IVector, Matrix, Pose, Rotation, Vector};
use rapier3d::na::Matrix3;
use rapier3d::prelude::*;
use serde::Serialize;

use crate::fragment::{BoxCells, Mass, bounds, exact_boxes, mass_from_cells};
use crate::sprengplatz;
use crate::structure::{CELL_METERS, Cell, Status, Terrain, Voxel, WIDTH};

const CELL_SIZE: f32 = CELL_METERS as f32;
const WORLD_ORIGIN: Cell = Cell([0; 3]);

#[cfg(not(target_arch = "wasm32"))]
fn now_ms() -> f64 {
    static CLOCK: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    CLOCK
        .get_or_init(std::time::Instant::now)
        .elapsed()
        .as_secs_f64()
        * 1000.0
}

#[cfg(target_arch = "wasm32")]
use crate::wasm::now_ms;

#[derive(Clone, Copy, Debug)]
pub enum TerrainKind {
    Sprengplatz,
}

#[derive(Clone, Copy, Debug, Default, Serialize)]
pub enum FragmentShape {
    #[default]
    Compound,
    Voxels,
}

pub struct WorldConfig {
    pub terrain: TerrainKind,
    pub seed: u64,
    pub fragment_shape: FragmentShape,
}

#[derive(Clone, Copy, Debug)]
pub enum Edit {
    Cut { cell: [i32; 3] },
    Grenade { cell: [i32; 3] },
}

#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StepReport {
    pub step: u64,
    pub total_ms: f64,
    pub generate_ms: f64,
    pub apply_ms: f64,
    pub connectivity_ms: f64,
    pub formation_ms: f64,
    pub rapier_transfer_ms: f64,
    pub physics_ms: f64,
    pub removed_cells: usize,
    pub new_bodies: usize,
    pub moving_bodies: usize,
}

pub struct BodyState {
    pub id: u32,
    pub position: [f32; 3],
    pub rotation: [f32; 4],
    pub sleeping: bool,
}

pub type BodyStates = Vec<BodyState>;

pub struct BlockChange {
    pub key: [i32; 3],
    pub bits: [u8; 512],
}

#[derive(Debug, PartialEq, Eq)]
pub struct NewBody {
    pub id: u32,
    pub origin: [i32; 3],
    pub cells: Vec<[i32; 3]>,
}

#[derive(Default)]
pub struct WorldChanges {
    pub blocks: Vec<BlockChange>,
    pub new_bodies: Vec<NewBody>,
    pub removed_ids: Vec<u32>,
}

struct FragmentBody {
    id: u32,
    handle: RigidBodyHandle,
}

struct PreparedFragment {
    origin: Cell,
    mass: Mass,
    collider: ColliderBuilder,
}

impl PreparedFragment {
    fn new(cells: &[Voxel], shape: FragmentShape) -> Self {
        let origin = bounds(cells).min;
        let collider = match shape {
            FragmentShape::Voxels => ColliderBuilder::voxels(
                Vector::splat(CELL_SIZE),
                &cells
                    .iter()
                    .map(|voxel| grid_offset(voxel.cell, origin))
                    .collect::<Vec<_>>(),
            ),
            FragmentShape::Compound => ColliderBuilder::compound(
                exact_boxes(cells)
                    .into_iter()
                    .map(|BoxCells { min, max }| {
                        let min = local_meters(min, origin);
                        let max = local_meters(max, origin);
                        let half = (max - min) * 0.5;
                        (
                            Pose::from_translation((min + max) * 0.5),
                            SharedShape::cuboid(half.x, half.y, half.z),
                        )
                    })
                    .collect(),
            ),
        };
        Self {
            origin,
            mass: mass_from_cells(cells, origin),
            collider: collider.density(0.0).friction(0.8),
        }
    }
}

pub struct World {
    config: WorldConfig,
    terrain: Terrain,
    physics: PhysicsWorld,
    terrain_colliders: HashMap<Cell, ColliderHandle>,
    bodies: Vec<FragmentBody>,
    step: u64,
    pending_edits: Vec<Edit>,
    dirty_blocks: BTreeSet<Cell>,
    new_bodies: Vec<NewBody>,
}

impl World {
    pub fn new(config: WorldConfig) -> Self {
        let terrain = match config.terrain {
            TerrainKind::Sprengplatz => sprengplatz::terrain(),
        };
        let keys = terrain.block_keys();
        let mut physics = PhysicsWorld::new();
        physics.integration_parameters.dt = 1.0 / 60.0;
        let mut terrain_colliders = HashMap::with_capacity(keys.len());
        for &key in &keys {
            let collider = ColliderBuilder::new(terrain_shape(&terrain, key).unwrap())
                .translation(local_meters(key.origin(), WORLD_ORIGIN))
                .friction(0.8);
            terrain_colliders.insert(key, physics.colliders.insert(collider));
        }
        for &key in &keys {
            for axis in 0..3 {
                let neighbor = key.offset(axis, 1);
                join_terrain_colliders(&mut physics, &terrain_colliders, key, neighbor);
            }
        }
        physics.step();
        Self {
            config,
            terrain,
            physics,
            terrain_colliders,
            bodies: Vec::new(),
            step: 0,
            pending_edits: Vec::new(),
            dirty_blocks: keys.into_iter().collect(),
            new_bodies: Vec::new(),
        }
    }

    pub fn submit(&mut self, edit: Edit) {
        self.pending_edits.push(edit);
    }

    pub fn step(&mut self) -> StepReport {
        let start = now_ms();
        self.step += 1;
        let mut report = StepReport {
            step: self.step,
            ..StepReport::default()
        };
        for edit in std::mem::take(&mut self.pending_edits) {
            self.apply_edit(edit, &mut report);
        }
        let before_physics = now_ms();
        self.physics.step();
        report.physics_ms = now_ms() - before_physics;
        report.moving_bodies = self
            .bodies
            .iter()
            .filter(|body| {
                let rigid = &self.physics.bodies[body.handle];
                !rigid.is_sleeping()
                    && (rigid.linvel().length() > 0.05 || rigid.angvel().length() > 0.1)
            })
            .count();
        report.total_ms = now_ms() - start;
        report
    }

    fn apply_edit(&mut self, edit: Edit, report: &mut StepReport) {
        let start = now_ms();
        let changes = sprengplatz::changes(&self.terrain, self.config.seed, edit);
        let after_generate = now_ms();
        let applied = self.terrain.apply(&changes);
        let after_apply = now_ms();
        let connectivity = self.terrain.connected_fragments(&applied);
        debug_assert_ne!(connectivity.status, Status::UnknownBoundary);
        let fragments = connectivity.fragments;
        let after_connectivity = now_ms();
        let prepared: Vec<_> = fragments
            .iter()
            .map(|cells| PreparedFragment::new(cells, self.config.fragment_shape))
            .collect();
        let after_formation = now_ms();
        report.removed_cells += applied.removed.len();
        report.new_bodies += prepared.len();

        for cells in &fragments {
            for voxel in cells {
                assert!(self.terrain.remove(voxel.cell));
            }
        }
        self.refresh_terrain_colliders(
            applied
                .removed
                .into_iter()
                .chain(fragments.iter().flatten().map(|voxel| voxel.cell)),
        );
        for (cells, fragment) in fragments.into_iter().zip(prepared) {
            self.insert_fragment(fragment, &cells);
        }
        let after_transfer = now_ms();
        report.generate_ms += after_generate - start;
        report.apply_ms += after_apply - after_generate;
        report.connectivity_ms += after_connectivity - after_apply;
        report.formation_ms += after_formation - after_connectivity;
        report.rapier_transfer_ms += after_transfer - after_formation;
    }

    pub fn bodies(&self) -> BodyStates {
        self.bodies
            .iter()
            .map(|body| {
                let rigid = &self.physics.bodies[body.handle];
                let pose = rigid.position();
                BodyState {
                    id: body.id,
                    position: pose.translation.to_array(),
                    rotation: pose.rotation.to_array(),
                    sleeping: rigid.is_sleeping(),
                }
            })
            .collect()
    }

    pub fn take_changes(&mut self) -> WorldChanges {
        let blocks = std::mem::take(&mut self.dirty_blocks)
            .into_iter()
            .map(|key| BlockChange {
                key: key.0,
                bits: self.terrain.block_bits(key),
            })
            .collect();
        WorldChanges {
            blocks,
            new_bodies: std::mem::take(&mut self.new_bodies),
            removed_ids: Vec::new(),
        }
    }

    fn refresh_terrain_colliders(&mut self, removed: impl Iterator<Item = Cell>) {
        let mut rebuild = BTreeSet::new();
        for cell in removed {
            let key = cell.block();
            self.dirty_blocks.insert(key);
            rebuild.insert(key);
            for (axis, value) in cell.local().0.into_iter().enumerate() {
                let neighbor = match value {
                    0 => key.offset(axis, -1),
                    v if v == WIDTH - 1 => key.offset(axis, 1),
                    _ => continue,
                };
                if self.terrain_colliders.contains_key(&neighbor) {
                    rebuild.insert(neighbor);
                }
            }
        }
        // In the pinned Parry build, deleting the last voxel in an internal
        // chunk can panic during BVH removal. Rebuild from final occupancy.
        for &key in &rebuild {
            let handle = self.terrain_colliders[&key];
            if let Some(shape) = terrain_shape(&self.terrain, key) {
                self.physics.colliders[handle].set_shape(shape);
            } else {
                self.physics.remove_collider(handle);
                self.terrain_colliders.remove(&key);
            }
        }
        // A changed boundary also needs fresh flags on its neighbor. All
        // other seams keep their occupancy and can be joined as at startup.
        for &key in &rebuild {
            for axis in 0..3 {
                for direction in [-1, 1] {
                    let neighbor = key.offset(axis, direction);
                    if direction == -1 && rebuild.contains(&neighbor) {
                        continue;
                    }
                    join_terrain_colliders(
                        &mut self.physics,
                        &self.terrain_colliders,
                        key,
                        neighbor,
                    );
                }
            }
        }
    }

    fn insert_fragment(&mut self, fragment: PreparedFragment, cells: &[Voxel]) {
        let mass = precise_inertia(fragment.mass);
        let pose = Pose::from_translation(local_meters(fragment.origin, WORLD_ORIGIN));
        let body = RigidBodyBuilder::dynamic()
            .pose(pose)
            .gyroscopic_forces_enabled(false)
            .additional_mass_properties(mass);
        let (handle, _) = self.physics.insert(body, fragment.collider);
        let id = u32::try_from(self.bodies.len() + 1).expect("fragment ID range");
        self.bodies.push(FragmentBody { id, handle });
        self.new_bodies.push(NewBody {
            id,
            origin: fragment.origin.0,
            cells: cells
                .iter()
                .map(|voxel| grid_offset(voxel.cell, fragment.origin).to_array())
                .collect(),
        });
    }
}

fn terrain_shape(terrain: &Terrain, key: Cell) -> Option<SharedShape> {
    let origin = key.origin();
    let grid: Vec<_> = terrain
        .block_cells(key)
        .map(|cell| grid_offset(cell, origin))
        .collect();
    (!grid.is_empty()).then(|| SharedShape::voxels(Vector::splat(CELL_SIZE), &grid))
}

fn join_terrain_colliders(
    physics: &mut PhysicsWorld,
    colliders: &HashMap<Cell, ColliderHandle>,
    key: Cell,
    neighbor: Cell,
) {
    let (Some(&first), Some(&second)) = (colliders.get(&key), colliders.get(&neighbor)) else {
        return;
    };
    let (first, second) = physics.colliders.get_pair_mut(first, second);
    first
        .unwrap()
        .shape_mut()
        .as_voxels_mut()
        .unwrap()
        .combine_voxel_states(
            second.unwrap().shape_mut().as_voxels_mut().unwrap(),
            grid_offset(neighbor.origin(), key.origin()),
        );
}

fn precise_inertia(mass: Mass) -> MassProperties {
    let [xx, yy, zz, xy, xz, yz] = mass.inertia;
    let mut axes = Matrix3::new(xx, xy, xz, xy, yy, yz, xz, yz, zz).symmetric_eigen();
    if axes.eigenvectors.determinant() < 0.0 {
        axes.eigenvectors.swap_columns(1, 2);
        axes.eigenvalues.swap_rows(1, 2);
    }
    let basis = Matrix::from_cols_array(&std::array::from_fn(|i| {
        axes.eigenvectors.as_slice()[i] as f32
    }));
    MassProperties::with_principal_inertia_frame(
        Vector::from_array(mass.center.map(|v| v as f32)),
        mass.total_mass_kg as f32,
        Vector::from_array(std::array::from_fn(|i| axes.eigenvalues[i] as f32)),
        Rotation::from_mat3(&basis).normalize(),
    )
}

fn grid_offset(cell: Cell, origin: Cell) -> IVector {
    IVector::from_array(std::array::from_fn(|axis| cell.0[axis] - origin.0[axis]))
}

fn local_meters(cell: Cell, origin: Cell) -> Vector {
    Vector::from_array(
        grid_offset(cell, origin)
            .to_array()
            .map(|v| v as f32 * CELL_SIZE),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cut_transfers_the_overhang_mass_and_center_to_either_collider_shape() {
        for fragment_shape in [FragmentShape::Compound, FragmentShape::Voxels] {
            let mut world = World::new(WorldConfig {
                terrain: TerrainKind::Sprengplatz,
                seed: sprengplatz::DEFAULT_SEED,
                fragment_shape,
            });
            world.take_changes();
            world.submit(Edit::Cut {
                cell: sprengplatz::CUT_CELL,
            });
            assert!(world.take_changes().blocks.is_empty());
            assert!(world.bodies().is_empty());
            let report = world.step();
            assert_eq!((report.removed_cells, report.new_bodies), (64, 1));
            let changes = world.take_changes();
            let fragment = &changes.new_bodies[0];
            assert_eq!(fragment.cells.len(), 384);
            assert_eq!(fragment.origin, [35, 16, 35]);
            for local in &fragment.cells {
                let cell = Cell(std::array::from_fn(|axis| {
                    fragment.origin[axis] + local[axis]
                }));
                assert!(!world.terrain.contains(cell));
            }
            let rigid = &world.physics.bodies[world.bodies[0].handle];
            // A solid 1 x 0.75 x 1 m fragment at 2400 kg/m³.
            assert!((rigid.mass() - 1800.0).abs() < 0.001);
            let center = rigid.local_center_of_mass();
            assert!((center - Vector::new(0.5, 0.375, 0.5)).length() < 1e-6);

            for _ in 0..14 {
                world.step();
            }
            assert!(world.bodies()[0].position[1] < 1.75);
            for _ in 15..90 {
                if world.bodies()[0].sleeping {
                    break;
                }
                world.step();
            }
            let settled = &world.bodies()[0];
            assert!(settled.sleeping);
            assert!((1.47..=1.53).contains(&settled.position[1]));
        }
    }
}
