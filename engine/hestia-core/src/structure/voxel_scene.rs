//! HCIT v1 stores occupied X runs in (Z,Y,X) order on the game's 0.125 m grid.

use std::collections::BTreeSet;

use crate::checksum::Checksum;
use crate::material::{STONE, material_id};
use crate::structure::{Cell, Terrain, Voxel, WIDTH};
use crate::work::WorkBudget;

const HEADER: usize = 24;
const RECORD: usize = 11;
const S01_BYTES: usize = 858_629;
const UNKNOWN_CITY: &str = "unrecognized S01 geometry for the city material catalog";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct VoxelRun {
    pub y: u16,
    pub z: u16,
    pub x: u16,
    pub length: u16,
    pub group: u16,
    pub material: u8,
}

fn word(bytes: &[u8], offset: usize) -> u16 {
    u16::from_le_bytes([bytes[offset], bytes[offset + 1]])
}

pub struct VoxelScene<'a> {
    size: [u16; 3],
    records: &'a [u8],
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(js_name = validateVoxelScene)]
pub fn validate_voxel_scene(bytes: &[u8]) -> Result<bool, wasm_bindgen::JsError> {
    let scene = VoxelScene::read(bytes).map_err(wasm_bindgen::JsError::new)?;
    Ok(scene.is_floor_connected())
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen(js_name = validateCityStandingRule))]
pub fn validate_city_standing_rule(bytes: &[u8]) -> Result<bool, String> {
    let terrain = city_terrain(bytes)?;
    let (_, result) = crate::stability::initial_standing_check(&terrain, crate::DEFAULT_SEED, None);
    Ok(result.faces.is_empty() && result.unsupported_cells == 0)
}

pub(crate) fn city_terrain(bytes: &[u8]) -> Result<Terrain, String> {
    let mut load = CityTerrainLoad::new(bytes)?;
    while !load.advance(&mut WorkBudget::new(usize::MAX))? {}
    Ok(load.finish().0)
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct Catalog {
    materials: Vec<CatalogMaterial>,
    terrain_group_ids: Vec<u16>,
}

#[derive(serde::Deserialize)]
struct CatalogMaterial {
    id: usize,
    name: String,
}

struct CityRun {
    next_x: u16,
    end_x: u16,
    y: i32,
    z: i32,
    material: u8,
    ground: bool,
}

pub(crate) struct CityTerrainLoad<Bytes> {
    bytes: Bytes,
    checksum: Checksum,
    checksum_cursor: usize,
    size: Option<[u16; 3]>,
    palette: [u8; 8],
    terrain_groups: Vec<u16>,
    record_offset: usize,
    previous_end: Option<(u16, u16, u16)>,
    run: Option<CityRun>,
    terrain: Terrain,
    ordered_keys: BTreeSet<[i32; 3]>,
    keys: Vec<Cell>,
}

impl<Bytes: AsRef<[u8]>> CityTerrainLoad<Bytes> {
    pub(crate) fn new(bytes: Bytes) -> Result<Self, String> {
        if bytes.as_ref().len() != S01_BYTES {
            return Err(UNKNOWN_CITY.into());
        }
        let mut terrain = Terrain::default();
        terrain.track_material_changes();
        Ok(Self {
            bytes,
            checksum: Checksum::default(),
            checksum_cursor: 0,
            size: None,
            palette: [0; 8],
            terrain_groups: Vec::new(),
            record_offset: HEADER,
            previous_end: None,
            run: None,
            terrain,
            ordered_keys: BTreeSet::new(),
            keys: Vec::new(),
        })
    }

    pub(crate) fn advance(&mut self, work: &mut WorkBudget) -> Result<bool, String> {
        const CHECKSUM_BYTES_PER_UNIT: usize = 1024;
        const CELLS_OR_RUNS_PER_UNIT: usize = 16;
        const KEYS_PER_UNIT: usize = 32;
        let bytes = self.bytes.as_ref();
        // The catalog's material and ground roles only apply to the delivered S01 bytes.
        while self.checksum_cursor < bytes.len() {
            if !work.try_charge(1) {
                return Ok(false);
            }
            let end = (self.checksum_cursor + CHECKSUM_BYTES_PER_UNIT).min(bytes.len());
            self.checksum.bytes(&bytes[self.checksum_cursor..end]);
            self.checksum_cursor = end;
        }
        if self.size.is_none() {
            if !work.try_charge(1) {
                return Ok(false);
            }
            if self.checksum.finish() != "ec90b442c10cf1a5" {
                return Err(UNKNOWN_CITY.into());
            }
            self.size = Some(VoxelScene::header(bytes)?.size);
            let catalog: Catalog = serde_json::from_str(include_str!(
                "../../../../apps/weltraum-browser/src/engine-v2/city/city-block.json"
            ))
            .map_err(|error| error.to_string())?;
            for row in catalog.materials {
                let slot = self.palette.get_mut(row.id).ok_or("city material outside palette")?;
                *slot = if row.name == "Erde" {
                    STONE
                } else {
                    material_id(&row.name).ok_or("unknown city material")?
                };
            }
            self.terrain_groups = catalog.terrain_group_ids;
        }
        let size = self.size.unwrap();
        while self.record_offset < bytes.len() || self.run.is_some() {
            if !work.try_charge(1) {
                return Ok(false);
            }
            for _ in 0..CELLS_OR_RUNS_PER_UNIT {
                if let Some(run) = &mut self.run {
                    let cell = Cell([i32::from(run.next_x), run.y, run.z]);
                    let voxel = Voxel { cell, material_id: run.material };
                    if run.ground {
                        self.terrain.insert_ground(voxel);
                    } else {
                        self.terrain.insert(voxel);
                    }
                    run.next_x += 1;
                    if run.next_x == run.end_x {
                        self.run = None;
                    } else if i32::from(run.next_x) % WIDTH == 0 {
                        self.ordered_keys.insert(cell.offset(0, 1).block().order_zyx());
                    }
                } else if self.record_offset < bytes.len() {
                    let run = decode_run(&bytes[self.record_offset..self.record_offset + RECORD]);
                    self.previous_end = Some(validate_run(run, size, self.previous_end)?);
                    let material = self.palette[usize::from(run.material)];
                    if material == 0 {
                        return Err("unmapped city material".into());
                    }
                    let (y, z) = (i32::from(run.y), i32::from(run.z));
                    self.ordered_keys.insert(Cell([i32::from(run.x), y, z]).block().order_zyx());
                    self.run = Some(CityRun {
                        next_x: run.x,
                        end_x: run.x + run.length,
                        y,
                        z,
                        material,
                        ground: self.terrain_groups.contains(&run.group),
                    });
                    self.record_offset += RECORD;
                } else {
                    break;
                }
            }
        }
        // Match Terrain::block_keys ordering without collecting and sorting all keys at handoff.
        while !self.ordered_keys.is_empty() {
            if !work.try_charge(1) {
                return Ok(false);
            }
            for _ in 0..KEYS_PER_UNIT {
                let Some([z, y, x]) = self.ordered_keys.pop_first() else { break };
                self.keys.push(Cell([x, y, z]));
            }
        }
        Ok(true)
    }

    pub(crate) fn finish(self) -> (Terrain, Vec<Cell>) {
        (self.terrain, self.keys)
    }
}

fn decode_run(bytes: &[u8]) -> VoxelRun {
    VoxelRun {
        y: word(bytes, 0), z: word(bytes, 2), x: word(bytes, 4), length: word(bytes, 6),
        group: word(bytes, 8), material: bytes[10],
    }
}

fn validate_run(
    run: VoxelRun,
    size: [u16; 3],
    previous_end: Option<(u16, u16, u16)>,
) -> Result<(u16, u16, u16), &'static str> {
    if run.y >= size[1] || run.z >= size[2] || run.length == 0
        || u32::from(run.x) + u32::from(run.length) > u32::from(size[0]) {
        return Err("HCIT run outside grid");
    }
    if previous_end.is_some_and(|end| (run.z, run.y, run.x) < end) {
        return Err("overlapping or unordered HCIT runs");
    }
    if run.group == 0 || !(1..=7).contains(&run.material) {
        return Err("invalid HCIT group or material");
    }
    Ok((run.z, run.y, run.x + run.length))
}

impl<'a> VoxelScene<'a> {
    pub fn read(bytes: &'a [u8]) -> Result<Self, &'static str> {
        let scene = Self::header(bytes)?;
        let mut previous_end = None;
        for run in scene.runs() {
            previous_end = Some(validate_run(run, scene.size, previous_end)?);
        }
        Ok(scene)
    }

    fn header(bytes: &'a [u8]) -> Result<Self, &'static str> {
        if bytes.len() < HEADER || &bytes[..4] != b"HCIT" || word(bytes, 4) != 1 {
            return Err("unsupported HCIT header");
        }
        let size = [word(bytes, 6), word(bytes, 8), word(bytes, 10)];
        if size.iter().any(|&axis| !(1..=512).contains(&axis))
            || word(bytes, 12) != 8 || bytes[14..20] != [0; 6] {
            return Err("unsupported HCIT grid");
        }
        let records = &bytes[HEADER..];
        let count = u32::from_le_bytes(bytes[20..24].try_into().unwrap()) as usize;
        if count == 0 || count.checked_mul(RECORD) != Some(records.len()) {
            return Err("invalid HCIT record count");
        }
        Ok(Self { size, records })
    }

    pub fn size(&self) -> [u16; 3] {
        self.size
    }

    pub fn runs(&self) -> impl ExactSizeIterator<Item = VoxelRun> + '_ {
        self.records.chunks_exact(RECORD).map(decode_run)
    }

    /// True when each occupied component touches the playfield's Y=0 layer.
    pub fn is_floor_connected(&self) -> bool {
        let [width, height, depth] = self.size.map(usize::from);
        let layer = width * height;
        let mut unvisited = vec![0_u64; (layer * depth).div_ceil(64)];
        let mut stack = Vec::new();
        let mut remaining = 0;
        for run in self.runs() {
            let start = usize::from(run.z) * layer + usize::from(run.y) * width + usize::from(run.x);
            let end = start + usize::from(run.length);
            if run.y == 0 {
                stack.extend((start..end).map(|index| index as u32));
            } else {
                for index in start..end {
                    unvisited[index / 64] |= 1 << (index % 64);
                }
                remaining += end - start;
            }
        }
        while let Some(index) = stack.pop() {
            let index = index as usize;
            let mut visit = |other: usize| {
                let word = &mut unvisited[other / 64];
                let mask = 1 << (other % 64);
                if *word & mask != 0 {
                    *word &= !mask;
                    remaining -= 1;
                    stack.push(other as u32);
                }
            };
            let x = index % width;
            let y = index / width % height;
            if x > 0 { visit(index - 1); }
            if x + 1 < width { visit(index + 1); }
            if y > 0 { visit(index - width); }
            if y + 1 < height { visit(index + width); }
            if index >= layer { visit(index - layer); }
            if index + layer < layer * depth { visit(index + layer); }
        }
        remaining == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn original_s01_passes_the_unmodified_initial_standing_rule() {
        let scene = include_bytes!("../../../../apps/weltraum-browser/src/engine-v2/city/city-block.bin");
        assert!(VoxelScene::read(scene).unwrap().is_floor_connected());
        assert!(validate_city_standing_rule(scene).unwrap());
        assert!(validate_city_standing_rule(&scene[1..]).is_err());
    }

    #[test]
    fn original_s01_remains_idle_for_120_steps() {
        let bytes = include_bytes!("../../../../apps/weltraum-browser/src/engine-v2/city/city-block.bin");
        let run = || {
            let start = std::time::Instant::now();
            let mut world = crate::World::city_view(crate::DEFAULT_SEED, bytes).unwrap();
            let build_ms = start.elapsed().as_millis();
            drop(world.take_changes());
            for step in 1..=120 {
                let report = world.step();
                assert_eq!(report.step, step);
                assert_eq!((report.initial_cells, report.terrain_cells), (2_946_022, 2_946_022));
                assert_eq!((report.body_count, report.particles, report.stability_released_cells), (0, 0, 0));
                assert_eq!((report.body_cells, report.particle_cells, report.direct_removed_cells_total), (0, 0, 0));
                drop(world.take_changes());
            }
            let hash = world.state_hash();
            println!("S01 native: build_ms={build_ms}, idle_steps=120, cells=2946022, state_hash={hash}");
            hash
        };
        assert_eq!(run(), run());
    }

    #[test]
    #[ignore = "native S01 timing experiment; run explicitly in release mode"]
    fn measure_idle_snapshot_handoff() {
        use std::time::Instant;
        let bytes = include_bytes!("../../../../apps/weltraum-browser/src/engine-v2/city/city-block.bin");
        let mut delayed_hash = None;
        // Reverse the order in the second pair to reduce warm-up bias.
        for (run, publish_after) in [0, 60, 60, 0].into_iter().enumerate() {
            let mut world = crate::World::city_view(crate::DEFAULT_SEED, bytes).unwrap();
            let mut samples = Vec::new();
            let mut first_snapshot_ms = 0.0;
            let mut first_blocks = 0;
            for completed in 0..=120 {
                if completed >= publish_after {
                    let start = Instant::now();
                    let changes = world.take_changes();
                    if completed == publish_after {
                        first_snapshot_ms = start.elapsed().as_secs_f64() * 1000.0;
                        first_blocks = changes.blocks.len();
                        assert!(first_blocks > 0);
                    } else {
                        assert!(changes.blocks.is_empty());
                    }
                }
                if completed == 120 { break; }
                let start = Instant::now();
                let report = world.step();
                let wall_ms = start.elapsed().as_secs_f64() * 1000.0;
                assert_eq!((report.initial_cells, report.terrain_cells), (2_946_022, 2_946_022));
                assert_eq!((report.body_cells, report.particle_cells, report.stability_released_cells), (0, 0, 0));
                samples.push(serde_json::json!({
                    "step": report.step, "wallMs": wall_ms, "totalMs": report.total_ms,
                    "physicsMs": report.physics_ms, "physicsStepMs": report.physics_step_ms,
                    "pendingBlocks": report.changed_terrain_blocks,
                    "settledStep": report.rest_settled_step
                }));
            }
            let hash = world.state_hash();
            if publish_after == 0 {
                assert_eq!(hash, "4639df4734530c99");
            } else {
                assert_eq!(delayed_hash.get_or_insert_with(|| hash.clone()), &hash);
            }
            println!("{}", serde_json::json!({
                "run": run + 1, "publishAfter": publish_after, "firstBlocks": first_blocks,
                "firstSnapshotMs": first_snapshot_ms, "stateHash": hash, "samples": samples
            }));
        }
    }

    #[test]
    fn delivered_scene_preserves_occupied_cells_and_floor_connection() {
        let bytes = include_bytes!("../../../../apps/weltraum-browser/src/engine-v2/city/city-block.bin");
        let scene = VoxelScene::read(bytes).unwrap();
        assert_eq!(scene.size(), [512, 128, 512]);
        let occupied: usize = scene.runs().map(|r| usize::from(r.length)).sum();
        assert_eq!(occupied, 2_946_022);
        let materials: std::collections::BTreeSet<_> = scene.runs().map(|r| r.material).collect();
        let groups: std::collections::BTreeSet<_> = scene.runs().map(|r| r.group).collect();
        assert!(materials.into_iter().eq(1..=7));
        assert!(groups.into_iter().eq(1..=286));
        assert!(scene.is_floor_connected());
    }

    fn example(records: &[[u16; 6]]) -> Vec<u8> {
        let mut bytes = b"HCIT".to_vec();
        for n in [1u16, 3, 3, 3, 8, 0, 0, 0] {
            bytes.extend(n.to_le_bytes());
        }
        bytes.extend((records.len() as u32).to_le_bytes());
        for record in records {
            for value in &record[..5] { bytes.extend(value.to_le_bytes()); }
            bytes.push(record[5] as u8);
        }
        bytes
    }

    #[test]
    fn preserves_labels_and_requires_face_connection_to_floor() {
        let floor = [0, 0, 1, 1, 47, 7];
        let shelf = [1, 0, 0, 2, 1024, 3];
        let bytes = example(&[floor, shelf]);
        let scene = VoxelScene::read(&bytes).unwrap();
        assert!(scene.is_floor_connected());
        let shelf_run = scene.runs().nth(1).unwrap();
        assert_eq!((shelf_run.group, shelf_run.material, shelf_run.length), (1024, 3, 2));
        let floating = example(&[floor, [1, 0, 2, 1, 2, 3]]);
        assert!(!VoxelScene::read(&floating).unwrap().is_floor_connected());
    }

    #[test]
    fn rejects_overlaps_and_unassigned_labels() {
        let occupied = [0, 0, 0, 2, 3, 5];
        for invalid in [[0, 0, 1, 1, 3, 5], [0, 0, 2, 1, 0, 5],
                        [0, 0, 2, 1, 3, 0], [0, 0, 2, 2, 3, 5]] {
            assert!(VoxelScene::read(&example(&[occupied, invalid])).is_err());
        }
    }
}
