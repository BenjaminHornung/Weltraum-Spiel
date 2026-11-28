use wasm_bindgen::prelude::*;

use crate::{Edit, FragmentShape, TerrainKind, World, WorldChanges, WorldConfig};

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = performance, js_name = now)]
    pub(crate) fn now_ms() -> f64;
}

#[wasm_bindgen(js_name = World)]
pub struct WasmWorld(World);

#[wasm_bindgen(js_class = World)]
impl WasmWorld {
    #[wasm_bindgen(constructor)]
    pub fn new(seed: u64, shape: u32) -> Result<WasmWorld, JsError> {
        let fragment_shape = match shape {
            0 => FragmentShape::Compound,
            1 => FragmentShape::Voxels,
            _ => return Err(JsError::new("shape must be 0 (Compound) or 1 (Voxels)")),
        };
        Ok(Self(World::new(WorldConfig {
            terrain: TerrainKind::Sprengplatz,
            seed,
            fragment_shape,
        })))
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

    pub fn step(&mut self) -> String {
        serde_json::to_string(&self.0.step()).expect("serialize step report")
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
    body_ids: Vec<u32>,
    body_origins: Vec<i32>,
    body_offsets: Vec<u32>,
    body_cells: Vec<i32>,
    removed_ids: Vec<u32>,
}

impl From<WorldChanges> for ChangeSnapshot {
    fn from(changes: WorldChanges) -> Self {
        let body_count = changes.new_bodies.len();
        let mut snapshot = Self {
            block_keys: Vec::with_capacity(3 * changes.blocks.len()),
            block_bits: Vec::with_capacity(512 * changes.blocks.len()),
            body_ids: Vec::with_capacity(body_count),
            body_origins: Vec::with_capacity(3 * body_count),
            body_offsets: Vec::with_capacity(body_count + 1),
            body_cells: Vec::new(),
            removed_ids: changes.removed_ids,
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
}
