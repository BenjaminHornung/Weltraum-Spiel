use wasm_bindgen::prelude::*;

#[cfg(feature = "threads")]
#[allow(unused_imports)] // wasm-bindgen exports the Rayon entry point to JavaScript.
pub use wasm_bindgen_rayon::init_thread_pool;

use crate::physics::{MAX_SPHERE_RADIUS, WorldLoader};
use crate::{Edit, TerrainKind, WorkLimits, World, WorldChanges, WorldConfig};

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = performance, js_name = now)]
    pub(crate) fn now_ms() -> f64;
}

#[wasm_bindgen(js_name = World)]
pub struct WasmWorld(World);

fn builtin_config(
    seed: u64,
    terrain: Option<u32>,
    haufen_count: Option<u32>,
) -> Result<WorldConfig, JsError> {
    let haufen_count = haufen_count.unwrap_or(200) as usize;
    if ![200, 400, 800].contains(&haufen_count) {
        return Err(JsError::new("haufenCount must be 200, 400 or 800"));
    }
    let terrain = match terrain.unwrap_or(0) {
        0 => TerrainKind::Sprengplatz,
        1 => TerrainKind::Haufen,
        2 => TerrainKind::Halle,
        3 => TerrainKind::Turm,
        4 => TerrainKind::Haus,
        5 => TerrainKind::Platte,
        id @ 6..=15 => TerrainKind::Bauwerk(crate::BuildingScene::from_id(id).unwrap()),
        _ => return Err(JsError::new("terrain must be a scene id from 0 to 15")),
    };
    Ok(WorldConfig { terrain, seed, haufen_count })
}

fn heightfield_material(base_material: f64) -> Result<u8, JsError> {
    let id = base_material as u8;
    if f64::from(id) != base_material {
        return Err(JsError::new("expected an integer solid heightfield material ID"));
    }
    Ok(id)
}

#[wasm_bindgen(js_name = WorldLoader)]
pub struct WasmWorldLoader {
    loader: WorldLoader,
    source: &'static str,
}

#[wasm_bindgen(js_class = WorldLoader)]
impl WasmWorldLoader {
    pub fn builtin(seed: u64, terrain: Option<u32>, haufen_count: Option<u32>) -> Result<WasmWorldLoader, JsError> {
        let config = builtin_config(seed, terrain, haufen_count)?;
        Ok(Self { loader: World::builtin_loader(config), source: "built-in scene" })
    }

    pub fn heightfield(seed: u64, heights: &[u8], base_material: f64) -> Result<WasmWorldLoader, JsError> {
        let loader = World::heightfield_loader(seed, heights, heightfield_material(base_material)?)
            .map_err(JsError::new)?;
        Ok(Self { loader, source: "lagoon terrain" })
    }

    pub fn material_columns(seed: u64, offsets: &[u32], runs: &[u32], palette: &[u8]) -> Result<WasmWorldLoader, JsError> {
        let loader = World::material_columns_loader(seed, offsets, runs, palette)
            .map_err(|error| JsError::new(&error))?;
        Ok(Self { loader, source: "material columns" })
    }

    pub fn voxel_scene(seed: u64, bytes: Vec<u8>) -> Result<WasmWorldLoader, JsError> {
        let loader = World::city_loader(seed, bytes).map_err(|error| JsError::new(&error))?;
        Ok(Self { loader, source: "city" })
    }

    pub fn advance(&mut self, units: u32) -> Result<bool, JsError> {
        if !(1..=6000).contains(&units) {
            return Err(JsError::new("world load slice must use 1 to 6000 work units"));
        }
        self.loader.advance(units as usize)
            .map_err(|failure| JsError::new(&failure.describe(self.source)))
    }

    pub fn finish(self) -> Result<WasmWorld, JsError> {
        self.loader.finish().map(WasmWorld)
            .ok_or_else(|| JsError::new("world has not finished construction"))
    }
}

#[wasm_bindgen(js_class = World)]
impl WasmWorld {
    #[wasm_bindgen(constructor)]
    pub fn new(
        seed: u64,
        terrain: Option<u32>,
        haufen_count: Option<u32>,
    ) -> Result<WasmWorld, JsError> {
        Ok(Self(World::new(builtin_config(seed, terrain, haufen_count)?)))
    }

    pub fn lagoon(seed: u64, heights: &[u8]) -> Result<WasmWorld, JsError> {
        World::lagoon(seed, heights).map(Self).map_err(JsError::new)
    }

    pub fn heightfield(seed: u64, heights: &[u8], base_material: f64) -> Result<WasmWorld, JsError> {
        let id = heightfield_material(base_material)?;
        World::heightfield(seed, heights, id).map(Self).map_err(JsError::new)
    }

    pub fn terrain_material_at(&self, x: i32, y: i32, z: i32) -> u8 {
        self.0.terrain_material_at(x, y, z)
    }

    pub fn material_columns(seed: u64, offsets: &[u32], runs: &[u32], palette: &[u8]) -> Result<WasmWorld, JsError> {
        World::material_columns(seed, offsets, runs, palette).map(Self).map_err(|error| JsError::new(&error))
    }

    /// Loads a voxel scene file with the unchanged standing rule. Only the floor group is ground.
    pub fn voxel_scene(seed: u64, bytes: &[u8]) -> Result<WasmWorld, JsError> {
        World::city_view(seed, bytes).map(Self).map_err(|error| JsError::new(&error))
    }

    pub fn material_id(name: &str) -> Result<u8, JsError> {
        crate::material::material_id(name).ok_or_else(|| JsError::new("unknown material name"))
    }

    pub fn submit_remove_supports(&mut self) {
        self.submit_structure_blast();
    }

    pub fn submit_structure_blast(&mut self) {
        self.0.submit(Edit::StructureBlast);
    }

    pub fn submit_house_side_blast(&mut self) {
        self.0.submit(Edit::HouseSideBlast);
    }

    pub fn submit_house_wall_hole(&mut self) {
        self.0.submit(Edit::HouseWallHole);
    }

    pub fn submit_support_group(&mut self, index: u32) -> Result<(), JsError> {
        if !self.0.has_support_group(index) {
            return Err(JsError::new("no such support group in the current scene"));
        }
        self.0.submit(Edit::SupportGroup { index });
        Ok(())
    }

    pub fn state_hash(&self) -> String {
        self.0.state_hash()
    }

    pub fn work_limits(&self) -> String {
        serde_json::to_string(&self.0.work_limits()).expect("serialize effective limits")
    }

    pub fn material_version(&self) -> String {
        let mut hash = crate::checksum::Checksum::default();
        hash.bytes(include_bytes!("../materials.json"));
        hash.finish()
    }

    pub fn scene_version(&self) -> String {
        "2.3d.1".into()
    }

    pub fn submit(&mut self, kind: u32, x: i32, y: i32, z: i32) -> Result<(), JsError> {
        let cell = [x, y, z];
        let edit = match kind {
            0 => Edit::Cut { cell },
            1 => Edit::Grenade { cell },
            _ => return Err(JsError::new("kind must be 0 (Cut) or 1 (Grenade)")),
        };
        self.0.submit(edit);
        Ok(())
    }

    pub fn submit_sphere(
        &mut self,
        x: i32,
        y: i32,
        z: i32,
        radius: u32,
        impulse: f32,
    ) -> Result<(), JsError> {
        if !(1..=MAX_SPHERE_RADIUS).contains(&radius) || !impulse.is_finite() || impulse < 0.0 {
            return Err(JsError::new(
                "expected radius in 1..=16 cells and a finite nonnegative impulse",
            ));
        }
        self.0.submit(Edit::Sphere {
            center: [x, y, z],
            radius,
            impulse,
        });
        Ok(())
    }

    pub fn configure_work(
        &mut self,
        work_budget_ms: f64,
        particle_threshold: u32,
        active_limit: u32,
    ) -> Result<(), JsError> {
        if !self.0.configure_work(WorkLimits {
            work_budget_ms,
            particle_threshold: particle_threshold as usize,
            active_limit: active_limit as usize,
        }) {
            return Err(JsError::new("invalid work limits or world already stepped"));
        }
        Ok(())
    }

    pub fn step(&mut self) -> String {
        serde_json::to_string(&self.0.step()).expect("serialize step report")
    }

    pub fn construction_timings(&self) -> String {
        serde_json::to_string(&self.0.construction_timings()).expect("serialize construction timings")
    }

    pub fn retirement_diagnostics(&self) -> String {
        serde_json::to_string(&self.0.retirement_diagnostics())
            .expect("serialize retirement diagnostics")
    }

    pub fn bodies(&self) -> BodySnapshot {
        let states = self.0.bodies();
        let mut snapshot = BodySnapshot {
            ids: Vec::with_capacity(states.len()),
            poses: Vec::with_capacity(7 * states.len()),
            sleeping: Vec::with_capacity(states.len()),
        };
        for state in states {
            snapshot.ids.push(state.id);
            snapshot.poses.extend(state.position);
            snapshot.poses.extend(state.rotation);
            snapshot.sleeping.push(u8::from(state.sleeping));
        }
        snapshot
    }

    pub fn take_changes(&mut self) -> ChangeSnapshot {
        self.0.take_changes().into()
    }

    pub fn take_display_changes(&mut self, include_material_blocks: bool) -> ChangeSnapshot {
        self.project_changes(include_material_blocks, false)
    }

    pub fn take_render_changes(&mut self, include_material_blocks: bool) -> ChangeSnapshot {
        self.project_changes(include_material_blocks, true)
    }
}

impl WasmWorld {
    fn project_changes(&mut self, include_material_blocks: bool, hide_returns: bool) -> ChangeSnapshot {
        let mut changes = self.0.take_projection_changes(include_material_blocks);
        changes.particles.clear();
        let mut snapshot = ChangeSnapshot::from(changes);
        let packets = self.0.projected_flight_particles(hide_returns);
        let count = packets.size_hint().0;
        snapshot.particle_positions.reserve(count * 3);
        snapshot.particle_velocities.reserve(count * 3);
        snapshot.particle_cell_counts.reserve(count);
        snapshot.particle_material_ids.reserve(count);
        for packet in packets {
            snapshot.particle_positions.extend(packet.position);
            snapshot.particle_velocities.extend(packet.velocity);
            snapshot.particle_cell_counts.push(packet.cell_count);
            snapshot.particle_material_ids.push(packet.material_id);
        }
        snapshot
    }
}

#[wasm_bindgen]
pub struct BodySnapshot {
    ids: Vec<u32>,
    poses: Vec<f32>,
    sleeping: Vec<u8>,
}

#[wasm_bindgen]
impl BodySnapshot {
    pub fn ids(&mut self) -> Vec<u32> {
        std::mem::take(&mut self.ids)
    }

    pub fn poses(&mut self) -> Vec<f32> {
        std::mem::take(&mut self.poses)
    }

    pub fn sleeping(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.sleeping)
    }
}

#[wasm_bindgen]
pub struct ChangeSnapshot {
    block_keys: Vec<i32>,
    block_bits: Vec<u8>,
    material_blocks: crate::structure::MaterialBlocks,
    body_materials: Vec<u8>,
    body_ids: Vec<u32>,
    body_origins: Vec<i32>,
    body_offsets: Vec<u32>,
    body_cells: Vec<i32>,
    removed_ids: Vec<u32>,
    particle_positions: Vec<f32>,
    particle_velocities: Vec<f32>,
    particle_cell_counts: Vec<u32>,
    particle_material_ids: Vec<u8>,
}

impl From<WorldChanges> for ChangeSnapshot {
    fn from(changes: WorldChanges) -> Self {
        let body_count = changes.new_bodies.len();
        let mut snapshot = Self {
            block_keys: Vec::with_capacity(3 * changes.blocks.len()),
            block_bits: Vec::with_capacity(512 * changes.blocks.len()),
            material_blocks: changes.material_blocks,
            body_materials: changes.body_materials,
            body_ids: Vec::with_capacity(body_count),
            body_origins: Vec::with_capacity(3 * body_count),
            body_offsets: Vec::with_capacity(body_count + 1),
            body_cells: Vec::new(),
            removed_ids: changes.removed_ids,
            particle_positions: Vec::with_capacity(3 * changes.particles.len()),
            particle_velocities: Vec::with_capacity(3 * changes.particles.len()),
            particle_cell_counts: Vec::with_capacity(changes.particles.len()),
            particle_material_ids: Vec::with_capacity(changes.particles.len()),
        };
        snapshot.body_offsets.push(0);
        for block in changes.blocks {
            snapshot.block_keys.extend(block.key);
            snapshot.block_bits.extend(block.bits);
        }
        for body in changes.new_bodies {
            snapshot.body_ids.push(body.id);
            snapshot.body_origins.extend(body.origin);
            snapshot.body_cells.extend(body.cells.into_iter().flatten());
            snapshot
                .body_offsets
                .push((snapshot.body_cells.len() / 3) as u32);
        }
        for particle in changes.particles {
            snapshot.particle_positions.extend(particle.position);
            snapshot.particle_velocities.extend(particle.velocity);
            snapshot.particle_cell_counts.push(particle.cell_count);
            snapshot.particle_material_ids.push(particle.material_id);
        }
        snapshot
    }
}

#[wasm_bindgen]
impl ChangeSnapshot {
    pub fn block_keys(&mut self) -> Vec<i32> {
        std::mem::take(&mut self.block_keys)
    }

    pub fn block_bits(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.block_bits)
    }

    pub fn material_block_keys(&mut self) -> Vec<i32> {
        std::mem::take(&mut self.material_blocks.keys)
    }

    pub fn material_block_offsets(&mut self) -> Vec<u32> {
        std::mem::take(&mut self.material_blocks.offsets)
    }

    pub fn material_block_values(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.material_blocks.values)
    }

    pub fn body_materials(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.body_materials)
    }

    pub fn body_ids(&mut self) -> Vec<u32> {
        std::mem::take(&mut self.body_ids)
    }

    pub fn body_origins(&mut self) -> Vec<i32> {
        std::mem::take(&mut self.body_origins)
    }

    pub fn body_offsets(&mut self) -> Vec<u32> {
        std::mem::take(&mut self.body_offsets)
    }

    pub fn body_cells(&mut self) -> Vec<i32> {
        std::mem::take(&mut self.body_cells)
    }

    pub fn removed_ids(&mut self) -> Vec<u32> {
        std::mem::take(&mut self.removed_ids)
    }

    pub fn particle_positions(&mut self) -> Vec<f32> {
        std::mem::take(&mut self.particle_positions)
    }

    pub fn particle_velocities(&mut self) -> Vec<f32> {
        std::mem::take(&mut self.particle_velocities)
    }

    pub fn particle_cell_counts(&mut self) -> Vec<u32> {
        std::mem::take(&mut self.particle_cell_counts)
    }

    pub fn particle_material_ids(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.particle_material_ids)
    }
}
