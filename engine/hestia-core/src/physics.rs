use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
use std::sync::Arc;

use rapier3d::math::{IVector, Matrix, Pose, Rotation, Vector};
use rapier3d::na::Matrix3;
use rapier3d::parry::bounding_volume::Aabb;
use rapier3d::parry::shape::Voxels;
use rapier3d::prelude::*;
use serde::Serialize;

use crate::einsturz;
use crate::fragment::{BoxCells, Mass, bounds, mass_from_cells};
use crate::haufen::{self, Exit, Haufen};
use crate::impact::{self, BodyFracture, BodySplit, Motion, PendingImpact, Target};
use crate::material::Stock;
use crate::retirement::{self, BodyRetirementStatus, Placement, Stats, Transfer};
use crate::sprengplatz;
use crate::stability::{StabilitySearch, StructureRegions};
#[cfg(test)]
use crate::structure::Changes;
use crate::structure::{
    AppliedChanges, BlockCellSet, CELL_METERS, Cell, Connectivity, ConnectivitySearch, ConnectivitySlices,
    Face, ReleasedBlock, ReturnedTerrain, Status, Terrain, Voxel, WIDTH, neighbors,
};
use crate::work::{WorkBudget, WorkByKind, WorkMeasure, WorkPrice};

mod collider_work;
mod edits;
mod loading;
mod material_balance;
mod rubble_collision;
mod rubble_display;
mod rubble_step;
pub use material_balance::{MaterialBalanceRow, MaterialQuantity};
use rubble_collision::LooseCollision;
pub(crate) use loading::WorldLoader;
#[cfg(test)]
mod progress_tests;
mod state_hash;
pub mod toy_container;

use collider_work::{COLLIDER_CHUNK_UNITS, ColliderSeamWork, ColliderShapeWork};

const CELL_SIZE: f32 = CELL_METERS as f32;
const WORLD_ORIGIN: Cell = Cell([0; 3]);
const RETURN_AFTER_STEPS: u64 = 12;
const QUIET_RETIRE_AFTER_STEPS: u64 = 18;
const QUIET_RETIRE_ANCHOR_DRIFT_MM_PER_SEC: f32 = 1_500.0;
const QUIET_RETIRE_STANDALONE_DELTA_MM_PER_SEC: f32 = 120.0;
const RETIREMENT_BATCH_MAX_BODIES: usize = 6;
const RETIREMENT_BATCH_MAX_CELLS: usize = 1_024;
const RETIREMENT_PACK_MAX_BODIES: usize = 4;
const RETIREMENT_PACK_MAX_CELLS: usize = 512;
const RETIREMENT_DISCARD_BACKOFF_STEPS: u64 = 8;
const RETIREMENT_URGENT_AGE_STEPS: u64 = 30;
const RETIREMENT_RUBBLE_RESERVATION_STEPS: u64 = 120;
const DAMAGE_CHECKPOINT_RESTARTS: u8 = 16;
const DAMAGE_CHECKPOINT_MAX_AGE: u64 = 14;
const QUIET_CONTACT_STEPS: u32 = 8;
const QUIET_CONTACT_GRACE_STEPS: u64 = 30;
const QUIET_SLEEP_SECONDS: f32 = 0.125;
const MOVING_LINEAR_MPS: f32 = 0.05;
const MOVING_ANGULAR_RADPS: f32 = 0.1;
const MAX_COLLISION_SUBSTEPS: usize = 8;
const MAX_ATTACHED_WAIT_STEPS: u64 = 60;
const LARGE_FALLBACK_CELLS: usize = 64;
const LARGE_FALLBACK_WAIT_STEPS: u64 = 180;
const RELEASE_PRESSURE_AGE: u64 = MAX_ATTACHED_WAIT_STEPS / 2;
const RELEASE_BACKLOG_TARGET: usize = 200;
const DEADLINE_SERVICE_AGE: u64 = 120;
const DEADLINE_FALLBACK_AGE: u64 = 225;
const LARGE_STRUCTURE_CELLS: usize = 20_000;
const LARGE_STRUCTURE_PLAN_UNITS: usize = 3_000;
const STAGED_RELEASE_CELLS: usize = 1_024;
const RELEASE_COMMIT_UNITS: usize = 64;
const STEP_TARGET_MS: f64 = 1000.0 / 60.0;
const PHYSICS_RESERVE_DECAY_MS: f64 = 0.55;
const COLLIDER_BLOCK_UNITS: usize = 70;
const PREVIEW_COLLIDER_INSTALL_UNITS: usize = 31;
const STAGED_COLLIDER_BLOCK_UNITS: usize = 488;
const RETURN_COLLIDER_BLOCK_UNITS: usize = 128;
const RETURN_COLLIDER_FULL_PATH_CEILING: usize = 164;
const SEARCH_SETUP_PRICE: WorkPrice = WorkPrice::new(2, 3);
const STABILITY_SETUP_PRICE: WorkPrice = WorkPrice::new(1, 5);
const CONNECTIVITY_PRICE: WorkPrice = WorkPrice::new(7, 5);
const CONNECTIVITY_STEP_UNITS: usize = 2_650;
const CONNECTIVITY_STEP_UNITS_WITH_EDITS: usize = 2_500;
const TOPOLOGY_STEP_UNITS: usize = 3_200;
const ENQUEUE_MEMBER_VISITS: usize = 25_600;
const ENQUEUE_GEOMETRY_WITHOUT_DISTANCE: usize = 16_384;
const ENQUEUE_ORDER_VISITS: usize = 4_096;
const EDIT_AND_TOPOLOGY_STEP_UNITS: usize = 5_200;
const CONNECTIVITY_LABEL_OPERATIONS: usize = 4_000;
const CONNECTIVITY_LABEL_OPERATIONS_WITH_EDITS: usize = 2_400;
const CONNECTIVITY_ORDER_OPERATIONS: usize = 4_500;
const CONNECTIVITY_SEAM_OPERATIONS: usize = 18_000;
const QUIET_STABILITY_PRICE: WorkPrice = WorkPrice::new(2, 5);
const STABILITY_PRICE: WorkPrice = WorkPrice::new(2, 7);
const AWAKE_STABILITY_STEP_UNITS: usize = 2_400;
const TERRAIN_FRACTURE_PRICE: WorkPrice = WorkPrice::new(2, 9);
const SMALL_IMPACT_SPLIT_PRICE: WorkPrice = WorkPrice::new(5, 8);
const BODY_MASS_PASS_PRICE: WorkPrice = WorkPrice::new(1, 16);
const BODY_VOXEL_PRICE: WorkPrice = WorkPrice::new(1, 3);
const PRECOMPUTED_BODY_VOXEL_PRICE: WorkPrice = WorkPrice::new(1, 8);
const LARGE_BODY_VOXEL_PRICE: WorkPrice = WorkPrice::new(3, 8);
const IMPACT_FORMATION_FACTOR: WorkPrice = WorkPrice::new(1, 3);
const RELEASE_FORMATION_FACTOR: WorkPrice = WorkPrice::new(15, 8);
const SMALL_BODY_FORMATION_PRICE: WorkPrice = WorkPrice::new(3, 16);
const RELEASE_BODY_FORECAST_PRICE: WorkPrice = WorkPrice::new(5, 4);
const RELEASE_PARTICLE_PLAN_PRICE: WorkPrice = WorkPrice::new(1, 2);
const RELEASE_AGE_CARRY_PRICE: WorkPrice = WorkPrice::new(1, 2);
// One tick per distance comparison. Large metadata, ordinary metadata and
// ordering share the same paid unit but retain distinct raw ceilings.
const ENQUEUE_DISTANCE_COMPARISONS_PER_UNIT: usize = 192;
const ENQUEUE_GEOMETRY_TICKS: usize = 12;
const ENQUEUE_MEMBER_TICKS: usize = 6;
const ENQUEUE_ORDER_TICKS: usize = 12;
const IMPACT_PARTICLE_PLAN_PRICE: WorkPrice = WorkPrice::new(1, 8);
const RELEASE_OWNERSHIP_BASE_UNITS: usize = 16;
const RETIREMENT_RASTER_PRICE: WorkPrice = WorkPrice::new(2, 5);
const AWAKE_RETIREMENT_RASTER_PRICE: WorkPrice = WorkPrice::new(2, 25);
const RETIREMENT_BLOCKED_RASTER_PRICE: WorkPrice = WorkPrice::new(4, 3);
const RETIREMENT_STAGE_PRICE: WorkPrice = WorkPrice::new(1, 4);
const AWAKE_RETIREMENT_REMAINDER_PRICE: WorkPrice = WorkPrice::new(1, 20);
const RETIREMENT_PAGE_PRICE: WorkPrice = WorkPrice::new(4, 5);
const AWAKE_RETIREMENT_PAGE_PRICE: WorkPrice = WorkPrice::new(1, 5);
const RETIREMENT_COMMIT_PRICE: WorkPrice = WorkPrice::new(3, 2);
const MAX_RETURN_DIAGNOSTIC_CELLS: usize = 8_192;
const RETURN_PREPARATION_STEP_UNITS: usize = 5_000;
const MAX_ESCAPED_DEBRIS_PER_STEP: usize = 4;
const DEFAULT_WORK_BUDGET_MS: f64 = 6.0;
const DEFAULT_PARTICLE_THRESHOLD: usize = 8;
const SPRENGPLATZ_BODY_LIMIT: usize = 150;
const MAX_PENDING_IMPACTS: usize = 96;
const RELEASE_BODIES_PER_STEP: usize = 3;
const LOW_LOAD_RELEASE_BODIES_PER_STEP: usize = 5;
const RELEASE_STEP_LOAD_LIMIT: usize = 17_000;
const MAX_FORECAST_WAIT_STEPS: u64 = 12;
const WORLD_FLOOR_DEPTH_M: f32 = 64.0;

#[derive(Default)]
struct FloorColumns {
    // One 16x16 bit tile per terrain block column. The origin is encoded by
    // the signed tile keys, so initial ground outside the old Sprengplatz
    // window (including negative X/Z) remains part of the physical floor.
    bits: HashMap<(i32, i32), [u64; 4]>,
    bounds: Option<[i32; 4]>,
    occupied: usize,
}

#[derive(Clone, Copy)]
struct FloorRectangle {
    min_x: i32,
    max_x: i32,
    min_z: i32,
    max_z: i32,
}

impl FloorColumns {
    fn new() -> Self {
        Self::default()
    }

    fn insert(&mut self, x: i32, z: i32) {
        let tile_size = WIDTH;
        let tile = (x.div_euclid(tile_size), z.div_euclid(tile_size));
        let local_x = x.rem_euclid(tile_size) as usize;
        let local_z = z.rem_euclid(tile_size) as usize;
        let index = local_z * tile_size as usize + local_x;
        let bit = 1_u64 << (index % u64::BITS as usize);
        let words = self.bits.entry(tile).or_default();
        if words[index / u64::BITS as usize] & bit == 0 {
            words[index / u64::BITS as usize] |= bit;
            self.occupied += 1;
            self.bounds = Some(self.bounds.map_or([x, z, x + 1, z + 1], |[min_x, min_z, max_x, max_z]| [
                min_x.min(x), min_z.min(z), max_x.max(x + 1), max_z.max(z + 1),
            ]));
        }
    }

    fn contains(&self, cell: Cell) -> bool {
        let [x, _, z] = cell.0;
        let tile_size = WIDTH;
        let tile = (x.div_euclid(tile_size), z.div_euclid(tile_size));
        let local_x = x.rem_euclid(tile_size) as usize;
        let local_z = z.rem_euclid(tile_size) as usize;
        let index = local_z * tile_size as usize + local_x;
        self.bits.get(&tile)
            .is_some_and(|words| words[index / u64::BITS as usize] & (1_u64 << (index % u64::BITS as usize)) != 0)
    }

    fn contains_position(&self, position: Vector) -> bool {
        if !position.x.is_finite() || !position.z.is_finite() {
            return false;
        }
        self.contains(Cell([
            (position.x / CELL_SIZE).floor() as i32,
            0,
            (position.z / CELL_SIZE).floor() as i32,
        ]))
    }

    fn row_runs(&self, z: i32, min_x: i32, max_x: i32) -> Vec<(i32, i32)> {
        let mut runs = Vec::new();
        let mut start = None;
        for x in min_x..=max_x {
            let occupied = x < max_x && self.contains(Cell([x, 0, z]));
            match (start, occupied) {
                (None, true) => start = Some(x),
                (Some(run_start), false) => {
                    runs.push((run_start, x));
                    start = None;
                }
                _ => {}
            }
        }
        runs
    }

    fn is_full_rectangle(&self) -> bool {
        self.bounds.is_some_and(|[min_x, min_z, max_x, max_z]| {
            self.occupied == (max_x - min_x) as usize * (max_z - min_z) as usize
        })
    }

    fn hash_into(&self, hash: &mut crate::checksum::Checksum) {
        hash.bytes(b"initial-floor-columns/2\n");
        hash.value(&self.bounds);
        let mut tiles: Vec<_> = self.bits.iter().collect();
        tiles.sort_unstable_by_key(|(tile, _)| **tile);
        for ((tile_x, tile_z), words) in tiles {
            hash.bytes(&tile_x.to_le_bytes());
            hash.bytes(&tile_z.to_le_bytes());
            for word in words {
                hash.bytes(&word.to_le_bytes());
            }
        }
    }
}

impl FloorRectangle {
    fn install(self, physics: &mut PhysicsWorld) {
        let width = (self.max_x - self.min_x) as f32 * CELL_SIZE;
        let depth = (self.max_z - self.min_z) as f32 * CELL_SIZE;
        let collider = ColliderBuilder::cuboid(width / 2.0, WORLD_FLOOR_DEPTH_M / 2.0, depth / 2.0)
            .translation(Vector::new(
                (self.min_x + self.max_x) as f32 * CELL_SIZE / 2.0,
                -WORLD_FLOOR_DEPTH_M / 2.0,
                (self.min_z + self.max_z) as f32 * CELL_SIZE / 2.0,
            ))
            .friction(0.8);
        physics.colliders.insert(collider);
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn now_ms() -> f64 {
    static CLOCK: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    CLOCK
        .get_or_init(std::time::Instant::now)
        .elapsed()
        .as_secs_f64()
        * 1000.0
}

#[cfg(target_arch = "wasm32")]
pub(crate) use crate::wasm::now_ms;

#[derive(serde::Serialize, Clone, Copy, Debug)]
pub enum TerrainKind {
    Sprengplatz,
    Haufen,
    Halle,
    Turm,
    Haus,
    Platte,
    Bauwerk(crate::BuildingScene),
}

#[derive(serde::Serialize)]
pub struct WorldConfig {
    pub terrain: TerrainKind,
    pub seed: u64,
    pub haufen_count: usize,
}

#[derive(serde::Serialize, Clone, Copy, Debug)]
pub enum Edit {
    SupportGroup {
        index: u32,
    },
    StructureBlast,
    HouseSideBlast,
    HouseWallHole,
    Impact {
        cell: [i32; 3],
        force_n: f32,
        energy_j_kg: f32,
    },
    Cut {
        cell: [i32; 3],
    },
    Grenade {
        cell: [i32; 3],
    },
    Sphere {
        center: [i32; 3],
        radius: u32,
        impulse: f32,
    },
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EmergencyDeposit {
    pub cell: [i32; 3],
    pub material_id: u8,
    pub cell_count: u32,
}

#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StepPhases {
    pub scheduling: f64,
    pub loose: f64,
    pub edits: f64,
    pub escaped: f64,
    pub impact: f64,
    pub retirement: f64,
    pub damage: f64,
    pub release: f64,
    pub physics: f64,
    pub rest_and_report: f64,
    pub display_changes: f64,
}

#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RetirementDiscardReasons {
    pub terrain: usize,
    pub rubble: usize,
    pub landing_surface: usize,
    pub neighbor_moved_or_woken: usize,
    pub other: usize,
}

impl RetirementDiscardReasons {
    fn record(&mut self, reason: RetirementDiscardReason) {
        match reason {
            RetirementDiscardReason::Terrain => self.terrain += 1,
            RetirementDiscardReason::Rubble => self.rubble += 1,
            RetirementDiscardReason::LandingSurface => self.landing_surface += 1,
            RetirementDiscardReason::NeighborMovedOrWoken => self.neighbor_moved_or_woken += 1,
            RetirementDiscardReason::Other => self.other += 1,
        }
    }
}

#[derive(Clone, Copy)]
enum RetirementDiscardReason {
    Terrain,
    Rubble,
    LandingSurface,
    NeighborMovedOrWoken,
    Other,
}

enum RetirementValidation {
    Valid,
    Pending,
    Stale(RetirementDiscardReason),
}

impl From<retirement::ReadKind> for RetirementDiscardReason {
    fn from(kind: retirement::ReadKind) -> Self {
        match kind {
            retirement::ReadKind::Terrain => Self::Terrain,
            retirement::ReadKind::Rubble => Self::Rubble,
            retirement::ReadKind::Landing | retirement::ReadKind::Passage => Self::LandingSurface,
            retirement::ReadKind::Body => Self::NeighborMovedOrWoken,
        }
    }
}

fn end_phase(start: &mut f64) -> f64 {
    let end = now_ms();
    let elapsed = end - *start;
    *start = end;
    elapsed
}

#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StepReport {
    #[serde(rename = "phaseTimings")]
    pub phases_ms: StepPhases,
    pub step: u64,
    pub total_ms: f64,
    pub generate_ms: f64,
    pub apply_ms: f64,
    pub connectivity_ms: f64,
    pub stability_ms: f64,
    pub stability_work_units: usize,
    pub connectivity_work_units: usize,
    pub connectivity_label_operations: usize,
    pub connectivity_order_operations: usize,
    pub connectivity_seam_operations: usize,
    pub enqueue_member_visits: usize,
    pub enqueue_geometry_visits: usize,
    pub enqueue_order_visits: usize,
    pub enqueue_distance_visits: usize,
    pub formation_ms: f64,
    pub rapier_transfer_ms: f64,
    pub physics_ms: f64,
    pub physics_substeps: usize,
    pub active_bodies_before_physics: usize,
    pub contact_pairs: usize,
    pub awake_contact_pairs: usize,
    pub awake_contact_points: usize,
    pub max_terrain_penetration_m: f32,
    pub physics_reserve_ms: f64,
    pub removed_cells: usize,
    pub new_bodies: usize,
    pub moving_bodies: usize,
    pub released_bodies: usize,
    pub release_queue_length: usize,
    pub release_wait_max_steps: u64,
    pub release_wait_mean_steps: f64,
    pub oldest_queued_wait_steps: u64,
    pub oldest_plan_wait_steps: u64,
    pub completed_plan_age_steps: u64,
    pub oldest_detached_wait_steps: u64,
    pub detached_waiting_cells: usize,
    pub detached_waiting_parts: usize,
    pub detached_waiting_counts_exact: bool,
    pub oldest_body_impact_wait_steps: u64,
    pub body_plan_work_units: usize,
    pub return_work_units: usize,
    pub return_collider_work_units: usize,
    pub return_collider_operations: usize,
    pub return_collider_full_operations: usize,
    pub return_commit_demand_units: usize,
    pub return_commit_splits: usize,
    pub return_budget_blocked_bodies: usize,
    pub retirement_preparations_started: usize,
    pub retirement_preparations_discarded: usize,
    pub retirement_discards_by_reason: RetirementDiscardReasons,
    pub retirement_discarded_work_units: usize,
    pub retirement_batch_age_steps: u64,
    pub max_sleeping_body_age_steps: u64,
    pub retirement_validation_ms: f64,
    pub overload_particle_fragments: usize,
    pub overload_particle_cells: usize,
    #[cfg(test)]
    #[serde(skip)]
    large_terrain_overload_cells: usize,
    #[cfg(test)]
    #[serde(skip)]
    large_terrain_body_cells: usize,
    pub reused_awake_parent_slots: usize,
    pub connectivity_pending: usize,
    pub generation_pending: usize,
    pub fracture_plans_accepted: usize,
    pub fracture_plans_completed: usize,
    pub fracture_plans_pending: usize,
    pub edit_search_restarts: usize,
    pub edits_offered: usize,
    pub edits_accepted: usize,
    pub edits_waiting: usize,
    pub edits_in_progress: usize,
    pub oldest_edit_wait_steps: u64,
    pub edit_work_units: usize,
    pub stability_passes_completed: usize,
    pub direct_edits_ms: f64,
    pub damage_ms: f64,
    pub search_setup_ms: f64,
    pub queue_disconnected_ms: f64,
    #[serde(skip)]
    release_invalidation_visit_units: usize,
    pub invalidate_releases_ms: f64,
    pub physics_step_ms: f64,
    pub physics_sweep_ms: f64,
    pub impact_observation_ms: f64,
    pub penetration_check_ms: f64,
    pub active_bodies: usize,
    pub body_count: usize,
    pub particles: usize,
    pub returned_bodies: usize,
    pub return_transfer: Option<Transfer>,
    pub return_transfers: Vec<Transfer>,
    pub return_stats: Stats,
    pub release_ms: f64,
    pub release_collider_ms: f64,
    pub release_prepare_ms: f64,
    pub release_prepared_blocks: usize,
    pub release_predicted_physics_units: usize,
    pub release_deferred_steps: usize,
    pub return_ms: f64,
    pub return_collider_ms: f64,
    pub escaped_debris_bodies: usize,
    pub escaped_debris_cells: usize,
    pub spawned_haufen_bodies: usize,
    pub escaped_over_wall: usize,
    pub escaped_through_wall: usize,
    pub escaped_through_floor: usize,
    pub haufen_height_m: f32,
    pub initial_cells: usize,
    pub terrain_cells: usize,
    pub body_cells: usize,
    pub pending_impact_cells: usize,
    pub particle_cells: usize,
    pub loose_cells: usize,
    pub loose_active_cells: usize,
    pub flight_packets: usize,
    pub deposited_cells_total: usize,
    pub emergency_deposits: Vec<EmergencyDeposit>,
    pub deposit_searches_started: usize,
    pub deposit_searches_discarded: usize,
    pub deposit_discarded_work_units: usize,
    pub loose_work_units: usize,
    /// Loose collider insertions, shape replacements, and removals committed this step.
    pub loose_collider_tile_changes: usize,
    /// Bodies directly changed from sleeping to awake after the exact changed-cell query; excludes island members.
    pub loose_sleeping_bodies_woken: usize,
    /// Exact changed-cell bodies already awake before physics whose timer reset during that physics step.
    pub loose_awake_sleep_timers_reset: usize,
    pub oldest_packet_wait_steps: u64,
    pub completed_packet_age_steps: u64,
    pub loose_history_pending: bool,
    pub return_rubble_cells: usize,
    pub return_rubble_bodies: usize,
    pub loose_mass_kg: f64,
    pub material_balance: [MaterialBalanceRow; crate::material::COUNT],
    pub direct_removed_cells_total: usize,
    pub implicit_lost_cells_total: usize,
    pub implicit_losses: Vec<ImplicitLoss>,
    pub unspawned_cells: usize,
    pub initial_mass_kg: f64,
    pub terrain_mass_kg: f64,
    pub body_mass_kg: f64,
    pub pending_impact_mass_kg: f64,
    pub particle_mass_kg: f64,
    pub direct_removed_mass_kg: f64,
    pub implicit_lost_mass_kg: f64,
    pub unspawned_mass_kg: f64,
    pub impact_terrain_cells: usize,
    pub impact_body_cells: usize,
    pub impact_body_fragments: usize,
    pub impact_body_planning_ms: f64,
    pub impact_body_transfer_ms: f64,
    pub impact_pending: usize,
    pub work_units: usize,
    pub work_by_kind: WorkByKind,
    pub unclassified_work_units: usize,
    pub work_budget_units: usize,
    pub work_available_units: usize,
    pub fragment_cells_total: usize,
    pub fragment_particle_cells_total: usize,
    pub stability_released_cells: usize,
    pub quiet_awake_bodies: usize,
    pub max_quiet_pose_delta_mm_per_second: f32,
    pub max_pose_delta_mm_per_second: f32,
    pub rest_quiet_window_end_step: Option<u64>,
    pub rest_settled_step: Option<u64>,
    pub rest_stable_steps: u64,
    pub retirement_wake_waves: u64,
    pub rest_retained_large_bodies: usize,
    pub rest_retained_geometry_bodies: usize,
    pub changed_terrain_blocks: usize,
    pub unchanged_dirty_blocks_suppressed: usize,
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

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct NewBody {
    pub id: u32,
    pub origin: [i32; 3],
    pub cells: Vec<[i32; 3]>,
}

#[derive(Default)]
pub struct WorldChanges {
    pub blocks: Vec<BlockChange>,
    pub material_blocks: crate::structure::MaterialBlocks,
    pub body_materials: Vec<u8>,
    pub new_bodies: Vec<NewBody>,
    pub removed_ids: Vec<u32>,
    pub particles: Vec<Particle>,
}

#[derive(serde::Serialize)]
pub struct Particle {
    pub position: [f32; 3],
    pub velocity: [f32; 3],
    pub cell_count: u32,
    pub material_id: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ImplicitLossReason {
    BelowFloor,
    OutsideWorldSide,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImplicitLoss {
    pub reason: ImplicitLossReason,
    pub body_id: u32,
    pub position_m: [f32; 3],
    pub material_id: u8,
    pub cell_count: u32,
    pub mass_kg: f64,
}

pub(crate) const MAX_SPHERE_RADIUS: u32 = 16;

#[derive(serde::Serialize, Clone, Copy)]
#[serde(rename_all = "camelCase")]
pub struct WorkLimits {
    pub work_budget_ms: f64,
    pub particle_threshold: usize,
    pub active_limit: usize,
}

impl WorkLimits {
    pub fn for_terrain(terrain: TerrainKind) -> Self {
        Self {
            work_budget_ms: DEFAULT_WORK_BUDGET_MS,
            particle_threshold: DEFAULT_PARTICLE_THRESHOLD,
            active_limit: match terrain {
                TerrainKind::Sprengplatz => SPRENGPLATZ_BODY_LIMIT,
                TerrainKind::Haufen => haufen::POPULATION,
                TerrainKind::Halle
                | TerrainKind::Turm
                | TerrainKind::Haus
                | TerrainKind::Platte
                | TerrainKind::Bauwerk(_) => 240,
            },
        }
    }
}

struct FragmentBody {
    id: u32,
    handle: RigidBodyHandle,
    origin: Cell,
    members: Vec<Voxel>,
    released_faces: BTreeSet<Face>,
    stock: Stock,
    sleeping_since: Option<u64>,
    quiet_rest_since: Option<u64>,
    quiet_rest_anchor: Option<Pose>,
    quiet_rest_step_delta: f32,
    retirement_retry_after: u64,
    retirement_discard_streak: u8,
    return_attempts: u32,
    raster_rejected_at: Option<u64>,
    return_budget_blocked_at: Option<(u64, usize)>,
    size: Vector,
    previous_pose: Pose,
    previous_center: Vector,
    center_drift_per_step: Vector,
    quiet_contact_steps: u32,
    last_active_contact: Option<u64>,
    contact_drift_mm_per_second: f32,
    escaped: bool,
}

impl FragmentBody {
    fn quiet_rest_ready(&self, step: u64) -> bool {
        self.quiet_rest_since
            .is_some_and(|since| step - since >= QUIET_RETIRE_AFTER_STEPS)
    }

    fn ready_for_return(&self, physics: &PhysicsWorld, step: u64) -> bool {
        if physics.bodies[self.handle].is_sleeping() {
            self.sleeping_since
                .is_some_and(|since| step - since >= RETURN_AFTER_STEPS)
        } else {
            self.quiet_rest_ready(step)
        }
    }

    fn return_budget_blocks(&self, revision: u64, ceiling: usize) -> bool {
        self.return_budget_blocked_at.is_some_and(|(blocked_revision, blocked_ceiling)| {
            revision == blocked_revision && ceiling <= blocked_ceiling
        })
    }

    fn quiet_in_contact(&self, step: u64, linear: f32, angular: f32) -> bool {
        self.quiet_contact_steps >= QUIET_CONTACT_STEPS
            && self.last_active_contact == Some(step)
            && linear <= MOVING_LINEAR_MPS
            && angular <= MOVING_ANGULAR_RADPS
            && self.center_drift_per_step.length() * 60.0 <= MOVING_LINEAR_MPS
    }

    fn update_sleep_threshold(
        &mut self,
        physics: &mut PhysicsWorld,
        step: u64,
        center_rate: f32,
        envelope_rate: f32,
    ) {
        let rigid = &physics.bodies[self.handle];
        let linear = rigid.linvel().length();
        let angular = rigid.angvel().length();
        let settling = !rigid.is_sleeping() && linear <= 0.25 && angular <= 0.6;
        if settling
            && physics
                .contact_pairs_with(rigid.colliders()[0])
                .any(|pair| pair.has_any_active_contact())
        {
            self.last_active_contact = Some(step);
        }
        let supported = settling
            && self
                .last_active_contact
                .is_some_and(|contact| step - contact <= QUIET_CONTACT_GRACE_STEPS);
        if supported {
            if linear <= 0.075 && angular <= 0.20 {
                self.quiet_contact_steps = (self.quiet_contact_steps + 1).min(32);
            } else {
                self.quiet_contact_steps = self.quiet_contact_steps.saturating_sub(1);
            }
            // The solver tests motion across the whole hull. Follow its peak
            // correction only when the center also stays within the quiet range.
            // The measured pose rate remains independent of sleep eligibility.
            let correction_rate = if linear <= 0.025
                && angular <= 0.08
                && self.center_drift_per_step.length() * 60.0 <= 0.15
            {
                envelope_rate
            } else {
                center_rate
            };
            self.contact_drift_mm_per_second =
                (self.contact_drift_mm_per_second * 0.99).max(correction_rate);
        } else {
            self.quiet_contact_steps = self.quiet_contact_steps.saturating_sub(4);
        }
        if self.quiet_contact_steps == 0 {
            self.contact_drift_mm_per_second = 0.0;
        }
        // Rapier's island timer measures pose drift. In persistently quiet
        // voxel contacts, this includes the solver's overlap correction.
        let allowance = if self.quiet_contact_steps >= QUIET_CONTACT_STEPS {
            (self.contact_drift_mm_per_second * 0.0006).min(3.0)
        } else {
            0.0
        };
        let threshold = CELL_SIZE + allowance;
        if !rigid.is_sleeping() {
            let sleep_time = if self.quiet_in_contact(step, linear, angular) {
                QUIET_SLEEP_SECONDS
            } else {
                RigidBodyActivation::default_time_until_sleep()
            };
            let damping = if supported {
                (1.0 - (linear / 0.16).max(angular / 0.45)).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let linear_damping = 0.35 + 5.0 * damping;
            let angular_damping = debris_angular_damping(self.members.len()) + 8.0 * damping;
            let retune_sleep = rigid.activation().normalized_linear_threshold != threshold
                || rigid.activation().time_until_sleep != sleep_time;
            if retune_sleep
                || rigid.linear_damping() != linear_damping
                || rigid.angular_damping() != angular_damping
            {
                let rigid = &mut physics.bodies[self.handle];
                if retune_sleep {
                    let activation = rigid.activation_mut();
                    activation.normalized_linear_threshold = threshold;
                    activation.time_until_sleep = sleep_time;
                }
                rigid.set_linear_damping(linear_damping);
                rigid.set_angular_damping(angular_damping);
            }
        }
    }
}

#[derive(serde::Serialize, Default)]
struct DamageWork {
    plans: VecDeque<sprengplatz::FracturePlan>,
    #[serde(serialize_with = "crate::checksum::sorted_set")]
    affected_blocks: HashSet<Cell>,
    applied: AppliedChanges,
    seeds: Vec<Cell>,
    search: Option<ConnectivitySearch>,
    preliminary: Option<Connectivity>,
    preliminary_found_at: Option<u64>,
    stability: Option<StabilitySearch>,
    stability_complete: bool,
    search_restarts: u8,
    first_search_restart: Option<u64>,
    face_batch: Option<DamageFaces>,
    enqueue: Option<EnqueueFragments>,
    enqueue_age: Option<EnqueueAgeCarry>,
    #[serde(serialize_with = "crate::checksum::sorted_map")]
    waiting_since: HashMap<Cell, u64>,
    #[serde(serialize_with = "crate::checksum::sorted_set")]
    waiting_removed: HashSet<Cell>,
    waiting_order: BTreeSet<(u64, Cell, [i32; 3])>,
    #[serde(serialize_with = "serialize_block_counts")]
    waiting_blocks: BTreeMap<Cell, usize>,
    waiting_cells: BlockCellSet,
    oldest_waiting_since: Option<u64>,
}

impl DamageWork {
    fn remember_waiting(&mut self, cell: Cell, since: u64) {
        if self.waiting_since.get(&cell).is_some_and(|&old| old <= since)
            && !self.waiting_removed.contains(&cell)
        {
            return;
        }
        if let Some(old) = self.waiting_since.insert(cell, since)
            && !self.waiting_removed.remove(&cell)
        {
            self.remove_waiting_age(old, cell);
        }
        self.waiting_order.insert((since, cell.block(), cell.order_zyx()));
        *self.waiting_blocks.entry(cell.block()).or_default() += 1;
        self.waiting_cells.insert(cell);
        self.oldest_waiting_since = self.waiting_order.first().map(|&(age, _, _)| age);
    }

    fn mark_waiting_removed(&mut self, cell: Cell) {
        if let Some(&since) = self.waiting_since.get(&cell)
            && self.waiting_removed.insert(cell)
        {
            // Until regrouping, a removed member can still be the oldest age
            // witness for the surviving members of its former component.
            self.remove_waiting_age(since, cell);
        }
    }

    fn remove_waiting_age(&mut self, since: u64, cell: Cell) {
        if self.waiting_order.remove(&(since, cell.block(), cell.order_zyx())) {
            let key = cell.block();
            let count = self.waiting_blocks.get_mut(&key).unwrap();
            *count -= 1;
            if *count == 0 {
                self.waiting_blocks.remove(&key);
            }
            self.waiting_cells.remove(&cell);
            self.oldest_waiting_since = self.waiting_order.first().map(|&(age, _, _)| age);
        }
    }

    fn take_waiting_cell(&mut self, since: u64, cell: Cell) {
        self.waiting_since.remove(&cell);
        self.remove_waiting_age(since, cell);
    }

    fn has_detached_near(
        &self,
        min_cell: Cell,
        max_cell: Cell,
        block_overlaps: impl Fn(&Cell) -> bool,
    ) -> bool {
        self.waiting_cells.intersects_box(min_cell, max_cell)
            || self.search.as_ref().is_some_and(|search| {
                search.protects_detached_near(min_cell, max_cell, &block_overlaps)
            })
            || self.preliminary.as_ref().is_some_and(|proof| {
                proof.detached_cell_set.intersects_box(min_cell, max_cell)
            })
            || self.enqueue.as_ref().is_some_and(|job| {
                job.detached_cell_set.intersects_box(min_cell, max_cell)
            })
            || self.enqueue_age.as_ref().is_some_and(|job| {
                job.discarded.detached_cell_set.intersects_box(min_cell, max_cell)
            })
    }

    fn detached_counts_exact(&self) -> bool {
        self.enqueue_age.is_none() && self.waiting_order.is_empty()
            && self.search.as_ref().is_none_or(|search| !search.materializing_detached_walk())
    }
    fn detached_waiting(&self) -> (usize, Option<u64>) {
        if let Some(proof) = &self.preliminary
            && proof.detached_cells > 0
        {
            return (proof.detached_cells, self.oldest_waiting_since
                .into_iter().chain(self.preliminary_found_at).min());
        }
        let Some(proof) = &self.enqueue else {
            let (cells, _, proof_step) = self.search.as_ref()
                .map_or((0, 0, None), ConnectivitySearch::detached_inventory);
            return (cells.max(self.waiting_since.len() - self.waiting_removed.len()), self.oldest_waiting_since
                .into_iter().chain(proof_step)
                .chain(self.enqueue_age.as_ref().map(|carry| carry.discarded.found_at)).min());
        };
        // A completed graph proof consumes the same surviving members its
        // invalidation carry used as seeds. Count that inventory only once.
        (
            proof.detached_cells,
            self.oldest_waiting_since.into_iter().chain(Some(proof.found_at)).min(),
        )
    }

    fn proven_waiting_parts(&self) -> usize {
        if let Some(proof) = &self.enqueue {
            return proof.remaining.len() + proof.ordered.len() + proof.ready.len();
        }
        self.preliminary.as_ref().map_or_else(
            || self.search.as_ref().map_or(0, |search| search.detached_inventory().1),
            |proof| proof.fragments.len(),
        )
    }

    fn oldest_plan_step(&self) -> Option<u64> {
        self.plans.iter().map(|plan| plan.queued_step)
            .chain(self.face_batch.as_ref().and_then(|batch| batch.plan_queued_step))
            .min()
    }

    fn pending(&self) -> bool {
        !self.plans.is_empty()
            || self.face_batch.is_some()
            || self.enqueue.is_some()
            || self.enqueue_age.is_some()
            || !self.applied.removed.is_empty()
            || !self.applied.released_faces.is_empty()
            || !self.seeds.is_empty()
    }

    fn invalidate(&mut self, step: u64, cells: &[Cell], blocks: &HashSet<Cell>) -> bool {
        if self.enqueue.as_ref().is_some_and(|enqueue| {
            blocks.iter().all(|block| !enqueue.blocks.contains(block))
        }) {
            // A removal elsewhere cannot reconnect or modify a proven detached part.
            return false;
        }
        if self
            .search
            .as_ref()
            .is_some_and(|search| search.touches_blocks(blocks))
            || self
                .stability
                .as_ref()
                .is_some_and(|search| cells.iter().any(|&cell| search.touches(cell)))
        {
            self.restart_search();
            self.search_restarts = self.search_restarts.saturating_add(1);
            self.first_search_restart.get_or_insert(step);
            return true;
        }
        false
    }

    fn restart_search(&mut self) {
        let search = self.search.take();
        self.preliminary = None;
        self.preliminary_found_at = None;
        self.stability = None;
        self.stability_complete = false;
        if let Some(enqueue) = self.enqueue.take() {
            self.enqueue_age = Some(EnqueueAgeCarry::new(enqueue));
        } else if let Some(mut search) = search {
            let (cells, _, found_at) = search.detached_inventory();
            if cells > 0 {
                let proved = search.take_completed_proof();
                self.enqueue_age = Some(EnqueueAgeCarry::new(
                    EnqueueFragments::new(proved, found_at.unwrap_or_default(), 0, false),
                ));
            }
        }
        if self.face_batch.as_ref().is_some_and(|batch| batch.stability.is_some()) {
            self.face_batch = None;
        }
    }

    fn protects_checkpoint(&self, step: u64) -> bool {
        // A proved component still borrows its member lists from terrain labels
        // until materialization. Keep that proof and its age across overlapping edits.
        if self.search.as_ref().is_some_and(ConnectivitySearch::materializing_detached_walk) {
            return true;
        }
        let overdue = self.search_restarts > 1 && self.first_search_restart
            .is_some_and(|first| step - first >= DAMAGE_CHECKPOINT_MAX_AGE);
        (overdue || self.search_restarts >= DAMAGE_CHECKPOINT_RESTARTS)
            && (self.search.is_some() || self.stability.is_some())
    }

    fn checkpoint_touches_block(&self, block: Cell) -> bool {
        if let Some(enqueue) = &self.enqueue {
            return enqueue.blocks.contains(&block);
        }
        self.search.as_ref().is_some_and(|search| search.touches_block(block))
    }

    fn append(&mut self, mut other: Self) {
        self.plans.append(&mut other.plans);
        self.affected_blocks.extend(other.affected_blocks);
        self.applied.removed.append(&mut other.applied.removed);
        self.applied
            .released_faces
            .append(&mut other.applied.released_faces);
        self.seeds.append(&mut other.seeds);
        for (cell, since) in other.waiting_since {
            self.remember_waiting(cell, since);
            if other.waiting_removed.contains(&cell) {
                self.mark_waiting_removed(cell);
            }
        }
        self.oldest_waiting_since = self
            .oldest_waiting_since
            .into_iter()
            .chain(other.oldest_waiting_since)
            .min();
    }
}

fn serialize_block_counts<S: serde::Serializer>(
    counts: &BTreeMap<Cell, usize>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.collect_seq(counts)
}

#[derive(Serialize, Default)]
struct DamageFaces {
    faces: Vec<Face>,
    cursor: usize,
    applied: bool,
    plan_queued_step: Option<u64>,
    stability: Option<(usize, Vec<Cell>)>,
}

type FragmentPriority = (u64, i32, [i32; 3]);

#[derive(Serialize)]
struct EnqueueFragments {
    remaining: VecDeque<Vec<Voxel>>,
    proof_steps: VecDeque<Option<u64>>,
    detached_cells: usize,
    member: usize,
    center: usize,
    distance: Option<i32>,
    detached_step: Option<u64>,
    geometry: Option<ReleaseGeometry>,
    found_at: u64,
    center_count: usize,
    blocks: BTreeSet<Cell>,
    detached_cell_set: BlockCellSet,
    cells: BlockCellSet,
    overlaps_next_damage: bool,
    #[serde(serialize_with = "serialize_fragment_priorities")]
    ordered: BTreeMap<FragmentPriority, QueuedFragment>,
    ready: VecDeque<QueuedFragment>,
    ages: BTreeMap<u64, usize>,
    final_search: bool,
}

#[derive(Default)]
struct EnqueueVisits {
    members: usize,
    geometry: usize,
    ordering: usize,
    distance: usize,
    raw: usize,
    credit: usize,
}

impl EnqueueVisits {
    fn pay(&mut self, ticks: usize, work: &mut WorkBudget) -> bool {
        let units = ticks.saturating_sub(self.credit).div_ceil(ENQUEUE_DISTANCE_COMPARISONS_PER_UNIT);
        if !work.try_charge(units) {
            return false;
        }
        self.credit += units * ENQUEUE_DISTANCE_COMPARISONS_PER_UNIT;
        self.credit -= ticks;
        true
    }
}

#[derive(Serialize)]
struct EnqueueAgeCarry {
    discarded: EnqueueFragments,
    members: Vec<Voxel>,
    member: usize,
    age: Option<u64>,
    finding_age: bool,
    seeded: bool,
}

impl EnqueueAgeCarry {
    fn new(discarded: EnqueueFragments) -> Self {
        Self { discarded, members: Vec::new(), member: 0, age: None, finding_age: false, seeded: false }
    }

    fn advance(
        &mut self,
        terrain: &Terrain,
        damage: &mut DamageWork,
        work: &mut WorkBudget,
    ) -> bool {
        while work.try_charge(1) {
            for _ in 0..16 {
                let Some(voxel) = self.members.get(self.member) else {
                    if self.finding_age {
                        self.age = Some(self.age.unwrap_or(self.discarded.found_at));
                        self.finding_age = false;
                        self.member = 0;
                        continue;
                    }
                    let fragment = self.discarded.ready.pop_front()
                        .or_else(|| self.discarded.ordered.pop_first().map(|(_, fragment)| fragment));
                    if let Some(fragment) = fragment {
                        self.members = fragment.members;
                        self.age = Some(fragment.detached_step);
                    } else if let Some(members) = self.discarded.remaining.pop_front() {
                        self.members = members;
                        self.age = self.discarded.proof_steps.pop_front().flatten()
                            .or(Some(self.discarded.found_at));
                        self.finding_age = true;
                    } else {
                        return true;
                    }
                    self.member = 0;
                    self.seeded = false;
                    continue;
                };
                self.member += 1;
                if self.finding_age {
                    if let Some(&age) = damage.waiting_since.get(&voxel.cell) {
                        self.age = Some(self.age.map_or(age, |old| old.min(age)));
                    }
                } else if terrain.contains(voxel.cell) {
                    let age = self.age.unwrap();
                    damage.remember_waiting(voxel.cell, age);
                    if !self.seeded {
                        damage.seeds.push(voxel.cell);
                        self.seeded = true;
                    }
                }
            }
        }
        false
    }
}

fn serialize_fragment_priorities<S: serde::Serializer>(
    ordered: &BTreeMap<FragmentPriority, QueuedFragment>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.collect_seq(ordered)
}

struct SphereImpulse {
    center: Vector,
    reach: f32,
    speed: f32,
}

struct Release {
    members: Vec<Voxel>,
    body: Option<PreparedFragment>,
    velocity: Vector,
    waited_steps: u64,
    overload_particle: bool,
    local_packets: bool,
}

#[derive(serde::Serialize)]
struct QueuedFragment {
    members: Vec<Voxel>,
    detached_step: u64,
    distance_squared: i32,
    overload_started: bool,
    geometry: Option<ReleaseGeometry>,
}

#[derive(Clone, Copy, Serialize)]
struct ReleaseGeometry {
    reference: Cell,
    bounds: BoxCells,
    mass: Mass,
    #[serde(skip)]
    last_material_mass: Option<(u8, f64)>,
}

impl ReleaseGeometry {
    fn new(first: Cell) -> Self {
        Self {
            reference: first,
            bounds: BoxCells::at(first),
            mass: Mass::default(),
            last_material_mass: None,
        }
    }

    fn record(&mut self, voxel: &Voxel) {
        self.bounds.include(voxel.cell);
        let position = std::array::from_fn(|axis| {
            (f64::from(voxel.cell.0[axis] - self.reference.0[axis]) + 0.5) * CELL_METERS
        });
        let [x, y, z] = position;
        let mass = match self.last_material_mass {
            Some((id, mass)) if id == voxel.material_id => mass,
            _ => {
                let mass = crate::material::cell_mass(voxel.material_id);
                self.last_material_mass = Some((voxel.material_id, mass));
                mass
            }
        };
        self.mass.total_mass_kg += mass;
        for (sum, coordinate) in self.mass.center.iter_mut().zip(position) {
            *sum += mass * coordinate;
        }
        let self_inertia = CELL_METERS * CELL_METERS / 6.0;
        for (sum, term) in self.mass.inertia.iter_mut().zip([
            self_inertia + y * y + z * z, self_inertia + x * x + z * z,
            self_inertia + x * x + y * y, -x * y, -x * z, -y * z,
        ]) {
            *sum += mass * term;
        }
    }

    fn finish(mut self) -> Self {
        self.mass.finish_center();
        let [x, y, z] = self.mass.center;
        for (sum, term) in self.mass.inertia.iter_mut().zip([
            y * y + z * z, x * x + z * z, x * x + y * y, -x * y, -x * z, -y * z,
        ]) {
            *sum -= self.mass.total_mass_kg * term;
        }
        for axis in 0..3 {
            self.mass.center[axis] += f64::from(self.reference.0[axis] - self.bounds.min.0[axis]) * CELL_METERS;
        }
        self
    }
}

impl EnqueueFragments {
    fn new(result: Connectivity, found_at: u64, center_count: usize, final_search: bool) -> Self {
        let oldest = result.proof_steps.front().copied().flatten()
            .map_or(found_at, |proved| proved.min(found_at));
        Self {
            remaining: result.fragments.into(),
            proof_steps: result.proof_steps,
            detached_cells: result.detached_cells,
            member: 0,
            center: 0,
            distance: None,
            detached_step: None,
            geometry: None,
            found_at: oldest,
            center_count,
            blocks: result.detached_blocks,
            detached_cell_set: result.detached_cell_set,
            cells: BlockCellSet::default(),
            overlaps_next_damage: false,
            ordered: BTreeMap::new(),
            ready: VecDeque::new(),
            ages: BTreeMap::new(),
            final_search,
        }
    }

    fn advance(
        &mut self,
        waiting_since: &HashMap<Cell, u64>,
        centers: &[Cell],
        next_damage_blocks: &HashSet<Cell>,
        work: &mut WorkBudget,
        visits: &mut EnqueueVisits,
    ) -> bool {
        let geometry_limit = if centers.is_empty() {
            ENQUEUE_GEOMETRY_WITHOUT_DISTANCE
        } else {
            ENQUEUE_MEMBER_VISITS
        };
        // The old slice admitted at most sixteen queue events per remaining
        // nominal unit. Discounted comparisons cannot enlarge that raw slice.
        let raw_limit = work.remaining().saturating_mul(16);
        while !self.remaining.is_empty() || !self.ordered.is_empty() {
            if visits.raw == raw_limit {
                return false;
            }
            if self.center > 0
                && let Some(&voxel) = self.remaining.front().and_then(|members| members.get(self.member))
                && self.center < centers.len()
            {
                let funded = work.remaining().saturating_mul(ENQUEUE_DISTANCE_COMPARISONS_PER_UNIT)
                    .saturating_add(visits.credit);
                let count = (centers.len() - self.center).min(raw_limit - visits.raw).min(funded);
                if count == 0 {
                    return false;
                }
                let paid = visits.pay(count, work);
                debug_assert!(paid);
                let best = centers[self.center..self.center + count].iter().fold(
                    self.distance.unwrap_or(i32::MAX),
                    |best, &center| best.min(cell_distance_squared(voxel.cell, center)),
                );
                self.distance = Some(best);
                self.center += count;
                visits.distance += count;
                visits.raw += count;
                continue;
            }
            let members = self.remaining.front();
            let voxel = members.and_then(|members| members.get(self.member));
            let recording = voxel.is_some() && self.center == 0;
            let forming = recording && members.is_some_and(|members| members.len() >= STAGED_RELEASE_CELLS);
            let compares = voxel.is_some() && self.center < centers.len();
            let metadata = if forming { ENQUEUE_GEOMETRY_TICKS }
                else if recording { ENQUEUE_MEMBER_TICKS }
                else if voxel.is_none() { ENQUEUE_ORDER_TICKS }
                else { 0 };
            if (recording && visits.members >= ENQUEUE_MEMBER_VISITS)
                || (forming && visits.geometry >= geometry_limit)
                || (voxel.is_none() && visits.ordering >= ENQUEUE_ORDER_VISITS)
                || !visits.pay(metadata + usize::from(compares), work)
            {
                return false;
            }
            visits.raw += 1;
            let Some(members) = members else {
                if let Some((_, fragment)) = self.ordered.pop_first() {
                    visits.ordering += 1;
                    self.ready.push_back(fragment);
                    continue;
                }
                return true;
            };
            let Some(voxel) = voxel else {
                visits.ordering += 1;
                let members = self.remaining.pop_front().unwrap();
                let proof_step = self.proof_steps.pop_front().flatten().unwrap_or(self.found_at);
                let carried_step = self.detached_step.take();
                let detached_step = carried_step
                    .map_or(proof_step, |earlier| earlier.min(proof_step));
                let distance_squared = self.distance.take().unwrap_or(0);
                // This proof cohort belongs to one search. Its internal
                // work slices must not take precedence over edit distance.
                let priority = (
                    carried_step.map_or(self.found_at, |earlier| earlier.min(self.found_at)),
                    distance_squared,
                    members[0].cell.order_zyx(),
                );
                *self.ages.entry(detached_step).or_default() += 1;
                self.ordered.insert(priority, QueuedFragment {
                    members,
                    distance_squared,
                    detached_step,
                    overload_started: false,
                    geometry: self.geometry.take().map(ReleaseGeometry::finish),
                });
                self.member = 0;
                continue;
            };
            if recording {
                visits.members += 1;
                let block = voxel.cell.block();
                self.cells.insert(voxel.cell);
                if forming {
                    visits.geometry += 1;
                    self.geometry.get_or_insert_with(|| ReleaseGeometry::new(members[0].cell))
                        .record(voxel);
                }
                self.overlaps_next_damage |= next_damage_blocks.contains(&block);
                if let Some(&step) = waiting_since.get(&voxel.cell) {
                    self.detached_step = Some(self.detached_step.map_or(step, |old| old.min(step)));
                }
            }
            if let Some(&center) = centers.get(self.center) {
                let distance = cell_distance_squared(voxel.cell, center);
                self.distance = Some(self.distance.map_or(distance, |best| best.min(distance)));
                self.center += 1;
                visits.distance += 1;
            } else {
                self.center = 0;
                self.member += 1;
            }
        }
        true
    }
}

struct ReleaseColliderPreview {
    revision: u64,
    removed: Vec<Cell>,
    shape: Option<SharedShape>,
}

struct ReleasePhysicsLoad {
    awake: usize,
    substeps: usize,
    contact_points: usize,
    admitted_faces: usize,
}

impl ReleasePhysicsLoad {
    fn with_new_body(&self, faces: usize) -> usize {
        // Browser traces separate the awake-set baseline from contact work.
        // The table leaves headroom for the high cost of a newly touching pair.
        const AWAKE_COST: [(usize, usize); 6] = [
            (0, 0),
            (32, 2_400),
            (64, 6_400),
            (96, 11_200),
            (128, 16_800),
            (160, 23_000),
        ];
        let awake = self.awake + 1;
        let per_step = AWAKE_COST
            .windows(2)
            .find_map(|pair| {
                let [(lo, lo_cost), (hi, hi_cost)] = [pair[0], pair[1]];
                (awake <= hi).then(|| lo_cost + (awake - lo) * (hi_cost - lo_cost) / (hi - lo))
            })
            .unwrap_or_else(|| 23_000 + (awake - 160) * 200);
        self.substeps * (per_step + 4 * self.contact_points + 5 * (self.admitted_faces + faces))
    }

    fn admit(&mut self, faces: usize) {
        self.awake += 1;
        self.admitted_faces += faces;
    }
}

impl ReleaseColliderPreview {
    fn matches(&self, revision: u64, removed: &[Cell]) -> bool {
        self.revision == revision && self.removed == removed
    }
}

#[derive(serde::Serialize, Default)]
struct ReleaseWait {
    fragments: u64,
    sum_steps: u64,
    max_steps: u64,
}

impl ReleaseWait {
    fn record(&mut self, waited_steps: u64) {
        self.fragments += 1;
        self.sum_steps += waited_steps;
        self.max_steps = self.max_steps.max(waited_steps);
    }
}

struct PreparedFragment {
    origin: Cell,
    size: Vector,
    mass: Mass,
    stock: Stock,
    collider: ColliderBuilder,
    released_faces: BTreeSet<Face>,
}

struct BodyFormation {
    next_bound: usize,
    next_cell: usize,
    next_inertia: usize,
    bounds: BoxCells,
    mass: Mass,
    material_counts: [usize; crate::material::COUNT],
    mass_ready: bool,
    shape: Voxels,
    released_faces: BTreeSet<Face>,
    body_cells: Vec<[i32; 3]>,
    body_materials: Vec<u8>,
}

impl BodyFormation {
    fn new(first: Cell, count: usize, track_materials: bool) -> Self {
        Self {
            next_bound: 0,
            next_cell: 0,
            next_inertia: 0,
            bounds: BoxCells::at(first),
            mass: Mass::default(),
            material_counts: [0; crate::material::COUNT],
            mass_ready: false,
            shape: Voxels::new(Vector::splat(CELL_SIZE), &[]),
            released_faces: BTreeSet::new(),
            body_cells: Vec::with_capacity(count),
            body_materials: Vec::with_capacity(if track_materials { count } else { 0 }),
        }
    }

    fn use_prepared_mass(&mut self, geometry: ReleaseGeometry, cells: usize) {
        self.bounds = geometry.bounds;
        self.mass = geometry.mass;
        self.mass_ready = true;
        self.next_bound = cells;
        self.next_inertia = cells;
    }

    fn advance(
        &mut self,
        members: &[Voxel],
        work: &mut WorkBudget,
        factor: WorkPrice,
        mut visit: impl FnMut(&Voxel, &mut BTreeSet<Face>),
    ) -> bool {
        // Keep the existing maximum visits per slice even when cheap passes
        // leave more of the shared budget available to other phases.
        let visit_limit = work.remaining();
        let mass_price = BODY_MASS_PASS_PRICE.scaled(factor);
        let (ready, bounds_visited) = work.with_price_limit(mass_price, visit_limit, |work| {
            while let Some(voxel) = members.get(self.next_bound) {
                if !work.try_charge(1) {
                    return false;
                }
                self.bounds.include(voxel.cell);
                self.next_bound += 1;
            }
            true
        });
        if !ready {
            return false;
        }
        let origin = self.bounds.min;
        let price = if members.len() >= LARGE_STRUCTURE_CELLS {
            LARGE_BODY_VOXEL_PRICE
        } else if self.mass_ready {
            PRECOMPUTED_BODY_VOXEL_PRICE
        } else {
            BODY_VOXEL_PRICE
        };
        let remaining_visits = visit_limit - bounds_visited;
        let (ready, voxels_visited) = work.with_price_limit(price.scaled(factor), remaining_visits, |work| {
            while let Some(voxel) = members.get(self.next_cell) {
                if !work.try_charge(1) {
                    return false;
                }
                let offset = grid_offset(voxel.cell, origin);
                self.shape.set_voxel(offset, true);
                self.material_counts[usize::from(voxel.material_id)] += 1;
                self.body_cells.push(offset.to_array());
                if self.body_materials.capacity() != 0 {
                    self.body_materials.push(voxel.material_id);
                }
                if !self.mass_ready {
                    self.mass.add_moment(voxel, origin);
                }
                visit(voxel, &mut self.released_faces);
                self.next_cell += 1;
                if !self.mass_ready && self.next_cell == members.len() {
                    self.mass.finish_center();
                }
            }
            true
        });
        if !ready {
            return false;
        }
        work.with_price_limit(mass_price, remaining_visits - voxels_visited, |work| {
            while let Some(voxel) = members.get(self.next_inertia) {
                if !work.try_charge(1) {
                    return false;
                }
                self.mass.add_inertia(voxel, origin);
                self.next_inertia += 1;
            }
            true
        }).0
    }

    fn finish(self) -> (PreparedFragment, Vec<[i32; 3]>, Vec<u8>) {
        let origin = self.bounds.min;
        let fragment = PreparedFragment {
            origin,
            size: local_meters(self.bounds.max, origin),
            mass: self.mass,
            stock: Stock::from_counts(self.material_counts),
            released_faces: self.released_faces,
            collider: ColliderBuilder::new(SharedShape::new(self.shape)).density(0.0).friction(0.8),
        };
        (fragment, self.body_cells, self.body_materials)
    }

    fn hash_state(&self) -> impl Serialize + '_ {
        (
            self.next_bound,
            self.next_cell,
            self.next_inertia,
            &self.bounds,
            &self.mass,
            self.mass_ready,
            &self.released_faces,
        )
    }
}

struct PreparedImpact {
    split: BodySplit,
    parts: Vec<ImpactPart>,
    priorities: BTreeSet<(Reverse<usize>, usize)>,
    body_count: usize,
    particle_count: usize,
    formation: Option<BodyFormation>,
    geometry: Option<ReleaseGeometry>,
    particles: Vec<PreparedParticle>,
    next_particle: usize,
    processed_cells: usize,
}

struct ImpactPart {
    body: Option<(PreparedFragment, Vec<[i32; 3]>, Vec<u8>)>,
    particles: Vec<PreparedParticle>,
}

struct ImpactMotion {
    pose: Pose,
    origin: Cell,
    center: Vector,
    linear: Vector,
    angular: Vector,
}

impl ImpactMotion {
    fn velocity_at(&self, point: Vector) -> Vector {
        self.linear + self.angular.cross(point - self.center)
    }
}

struct ImpactTransfer {
    prepared: PreparedImpact,
    motion: ImpactMotion,
    stock: Stock,
    queued_step: u64,
    bodies_remaining: usize,
    count_child_fragments: bool,
    admission_limit: usize,
    ordered_by_size: bool,
    part_count: usize,
    next_part: usize,
    active_part: Option<usize>,
    active_part_overloaded: bool,
    no_slot_since: Option<u64>,
    next_particle: usize,
}

struct DeadlineImpact {
    members: Vec<Voxel>,
    motion: ImpactMotion,
    stock: Stock,
    queued_step: u64,
    next_cell: usize,
}

#[derive(Serialize)]
struct PreparedParticle {
    local_position: [f32; 3],
    material_id: u8,
    cell_count: u32,
}

impl PreparedImpact {
    fn new(split: BodySplit) -> Self {
        let processed_cells = usize::from(split.chip.is_some());
        Self {
            split,
            parts: Vec::new(),
            priorities: BTreeSet::new(),
            body_count: 0,
            particle_count: 0,
            formation: None,
            geometry: None,
            particles: Vec::new(),
            next_particle: 0,
            processed_cells,
        }
    }

    fn advance(
        &mut self,
        parent: &FragmentBody,
        particle_threshold: usize,
        track_materials: bool,
        work: &mut WorkBudget,
        formation_measure: &mut WorkMeasure,
        fuse_mass: bool,
    ) -> bool {
        while let Some(members) = self.split.fragments.get(self.parts.len()) {
            let makes_body = members.len() >= particle_threshold;
            while self.next_particle < members.len() {
                let end = (self.next_particle + LARGE_FALLBACK_CELLS).min(members.len());
                let chunk = &members[self.next_particle..end];
                let mass_units = if fuse_mass && makes_body {
                    BODY_MASS_PASS_PRICE.units(chunk.len())
                } else {
                    0
                };
                if !work.try_charge(IMPACT_PARTICLE_PLAN_PRICE.units(chunk.len().div_ceil(4)) + mass_units) {
                    return false;
                }
                if mass_units != 0 {
                    let geometry = self.geometry.get_or_insert_with(|| ReleaseGeometry::new(members[0].cell));
                    for voxel in chunk {
                        geometry.record(voxel);
                    }
                }
                let prepare = |(material_id, cell_count, position): (u8, u32, Vector)| PreparedParticle {
                    local_position: position.to_array(),
                    material_id,
                    cell_count,
                };
                if members.len() > LARGE_FALLBACK_CELLS {
                    self.particles.extend(local_particle_groups(chunk, parent.origin, Pose::IDENTITY).map(prepare));
                } else {
                    self.particles.extend(material_centers(chunk, parent.origin, Pose::IDENTITY).map(prepare));
                }
                self.next_particle = end;
            }
            if makes_body {
                let started = now_ms();
                let before = work.used();
                let formation = self.formation.get_or_insert_with(|| {
                    BodyFormation::new(members[0].cell, members.len(), track_materials)
                });
                if let Some(geometry) = self.geometry.take() {
                    formation.use_prepared_mass(geometry.finish(), members.len());
                }
                let formed = formation.advance(members, work, IMPACT_FORMATION_FACTOR, |voxel, released_faces| {
                    let lower = voxel.cell;
                    for &face in parent.released_faces.range(Face { lower, axis: 0 }..=Face { lower, axis: 2 }) {
                        if contains_member(members, face.upper()) {
                            released_faces.insert(face);
                        }
                    }
                });
                formation_measure.record(work.used() - before, now_ms() - started);
                if !formed {
                    return false;
                }
            }
            if !work.try_charge(1) {
                return false;
            }
            self.priorities.insert((Reverse(members.len()), self.parts.len()));
            self.body_count += usize::from(makes_body);
            self.particle_count += self.particles.len();
            self.processed_cells += members.len();
            self.next_particle = 0;
            self.parts.push(ImpactPart {
                body: self.formation.take().map(BodyFormation::finish),
                particles: std::mem::take(&mut self.particles),
            });
        }
        assert_eq!(
            self.processed_cells, parent.members.len(),
            "body fracture must preserve every source cell",
        );
        true
    }

    fn commit_units(&self, children: usize) -> usize {
        3 + 4 * children + self.parts.len().div_ceil(4) + self.particle_count
    }
}

struct EscapedLoss {
    body_id: u32,
    body_index: usize,
    next_cell: usize,
    pose: Pose,
    centers: [MaterialCenters; 2],
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize)]
struct ReleasePacket {
    member_start: usize,
    makes_body: bool,
    overload_particle: bool,
    local_packets: bool,
}

struct LargeRelease {
    packet: ReleasePacket,
    formation: Option<BodyFormation>,
    next_particle_cell: usize,
    blocks: BTreeSet<Cell>,
    boundary_blocks: BTreeSet<Cell>,
    removed_by_block: BTreeMap<Cell, Vec<Cell>>,
    terrain_changes: BTreeMap<Cell, ReleasedBlock>,
    terrain_shapes: BTreeMap<Cell, Option<SharedShape>>,
    shape_work: Option<(Cell, ReleaseBlockWork)>,
    pending_seams: BTreeSet<Cell>,
    joined_shapes: BTreeMap<Cell, Option<SharedShape>>,
    seam_work: Option<(Cell, ColliderSeamWork)>,
}

#[derive(Default)]
struct ReleaseBlockWork {
    collider: ColliderShapeWork,
    terrain: Option<ReleasedBlock>,
    removed_cursor: usize,
}

impl LargeRelease {
    fn new(packet: ReleasePacket, first: Cell, count: usize, track_materials: bool) -> Self {
        Self {
            packet,
            formation: packet.makes_body.then(|| BodyFormation::new(first, count, track_materials)),
            next_particle_cell: 0,
            blocks: BTreeSet::new(),
            boundary_blocks: BTreeSet::new(),
            removed_by_block: BTreeMap::new(),
            terrain_changes: BTreeMap::new(),
            terrain_shapes: BTreeMap::new(),
            shape_work: None,
            pending_seams: BTreeSet::new(),
            joined_shapes: BTreeMap::new(),
            seam_work: None,
        }
    }

    fn invalidate_shapes(&mut self, keys: &BTreeSet<Cell>) {
        for &key in keys {
            if self.shape_work.as_ref().is_some_and(|(active, _)| *active == key) {
                self.shape_work = None;
            }
            if self.seam_work.as_ref().is_some_and(|(active, _)| {
                *active == key || neighbors(key).any(|(neighbor, _)| neighbor == *active)
            }) {
                self.seam_work = None;
            }
            if self.terrain_shapes.remove(&key).is_some() || self.boundary_blocks.contains(&key) {
                self.terrain_changes.remove(&key);
                self.joined_shapes.remove(&key);
                self.blocks.insert(key);
                self.pending_seams.insert(key);
            }
            for (neighbor, _) in neighbors(key) {
                if self.joined_shapes.remove(&neighbor).is_some() {
                    self.pending_seams.insert(neighbor);
                }
            }
        }
    }

    fn commit_units(&self, cells: usize) -> usize {
        RELEASE_OWNERSHIP_BASE_UNITS
            + self.terrain_changes.len()
            + self.joined_shapes.len()
            + if self.packet.makes_body {
                16
            } else if self.packet.local_packets {
                2 * cells
            } else {
                cells + cells.div_ceil(4)
            }
    }
}

#[derive(Clone, Copy)]
struct SleepingMember {
    id: u32,
    handle: RigidBodyHandle,
    pose: Pose,
    size: Vector,
    sleeping: bool,
}

struct PreparingReturn {
    placement: Placement,
    next_cell: usize,
    next_face: usize,
    next_remnant: usize,
    terrain_stock: Stock,
    rubble: crate::rubble::ReturnBatch,
    deposits: VecDeque<Voxel>,
}

impl PreparingReturn {
    fn new(placement: Placement) -> Self {
        Self {
            placement,
            next_cell: 0,
            next_face: 0,
            next_remnant: 0,
            terrain_stock: Stock::default(),
            rubble: crate::rubble::ReturnBatch::default(),
            deposits: VecDeque::new(),
        }
    }

    fn advance_remainder(
        &mut self,
        member: SleepingMember,
        pages: &mut ReturnedTerrain,
        terrain: &Terrain,
        dependencies: &mut retirement::CellDependencies,
        work: &mut WorkBudget,
    ) -> Option<PreparedReturn> {
        while pages.advance_column(terrain, work) {
            let Some(&face) = self.placement.released_faces.get(self.next_face) else { break };
            if !work.try_charge(1) {
                return None;
            }
            self.next_face += 1;
            dependencies.write(face.lower);
            dependencies.write(face.upper());
            pages.stage_face(terrain, face);
        }
        if !pages.advance_column(terrain, work) {
            return None;
        }
        while let Some(&remnant) = self.placement.rubble.get(self.next_remnant) {
            if !work.try_charge(1) {
                return None;
            }
            match remnant {
                retirement::RubbleReturn::Deposit(voxel) => self.deposits.push_back(voxel),
                _ => self.rubble.push(remnant),
            }
            self.next_remnant += 1;
        }
        Some(PreparedReturn {
            member,
            terrain_stock: self.terrain_stock,
            rubble: std::mem::take(&mut self.rubble),
            deposits: std::mem::take(&mut self.deposits),
        })
    }
}

struct PreparedReturn {
    member: SleepingMember,
    terrain_stock: Stock,
    rubble: crate::rubble::ReturnBatch,
    deposits: VecDeque<Voxel>,
}

#[derive(Default)]
struct ReturnDepositPlan {
    body: usize,
    search: Option<crate::rubble::ground::DepositSearch>,
    reserved: BTreeSet<Cell>,
}

#[derive(Default)]
struct ReturnPages {
    terrain: ReturnedTerrain,
    dirty: BTreeSet<Cell>,
    connectivity: HashSet<Cell>,
    returned: BlockCellSet,
    adjacent: BlockCellSet,
}

impl ReturnPages {
    fn stage_voxel(&mut self, terrain: &Terrain, voxel: Voxel) {
        self.terrain.stage_voxel(terrain, voxel);
        self.dirty.insert(voxel.cell.block());
        self.returned.insert(voxel.cell);
        self.adjacent.insert(voxel.cell);
        self.connectivity.insert(voxel.cell.block());
        for (neighbor, _) in neighbors(voxel.cell) {
            self.adjacent.insert(neighbor);
            self.connectivity.insert(neighbor.block());
        }
    }
}

struct RetirementBatch {
    seed: SleepingMember,
    members: Vec<SleepingMember>,
    member_handles: HashSet<RigidBodyHandle>,
    prefixes: Option<RetirementPrefixes>,
    nearby: Vec<SleepingMember>,
    bounds: Aabb,
    started_step: u64,
    work_units: usize,
    dependencies: retirement::CellDependencies,
    raster_dependencies: Vec<retirement::CellDependencies>,
    revision_changes: retirement::RevisionChangeJournal,
    revision_cursor: retirement::RevisionChangeCursor,
    rubble_reservations: Arc<BlockCellSet>,
    current: usize,
    raster: retirement::Rasterization,
    staging: Option<PreparingReturn>,
    staged_cells: HashSet<Cell>,
    staged_handles: HashMap<RigidBodyHandle, usize>,
    placements: Vec<PreparedReturn>,
    deposit_plan: ReturnDepositPlan,
    rejected: Vec<SleepingMember>,
    changed_blocks: BTreeMap<Cell, Vec<Cell>>,
    unjoined_shapes: BTreeMap<Cell, Option<SharedShape>>,
    pending_seams: BTreeSet<Cell>,
    prepared_shapes: Vec<(Cell, Option<SharedShape>)>,
    shape_work: Option<collider_work::ColliderShapeWork>,
    seam_work: Option<collider_work::ColliderSeamWork>,
    collider_sources: BTreeMap<Cell, u64>,
    wakes: Option<Vec<RigidBodyHandle>>,
    contact_scan: RetirementContacts,
    retained_supports: Vec<SleepingMember>,
    pages: ReturnPages,
}

fn staged_body_excluded(
    handle: RigidBodyHandle,
    context: Option<((u32, u32), usize)>,
    staged_handles: &HashMap<RigidBodyHandle, usize>,
) -> bool {
    let Some((owner, staged_prefix)) = context else {
        return staged_handles.contains_key(&handle);
    };
    handle.into_raw_parts() == owner
        || staged_handles.get(&handle).is_some_and(|&ordinal| ordinal < staged_prefix)
}

struct RetirementPrefixes {
    members: Vec<SleepingMember>,
    next_len: usize,
}

impl RetirementBatch {
    fn commit_units(&self, live_bodies: usize, new_bodies: usize) -> usize {
        RETIREMENT_COMMIT_PRICE.units(RELEASE_COMMIT_UNITS
            + self.pages.terrain.commit_units()
            + self.pages.connectivity.len()
            + 4 * (self.pages.dirty.len() + self.changed_blocks.len() + self.unjoined_shapes.len())
            + 8 * self.placements.len()
            + self.deposit_plan.reserved.len()
            + self.rejected.len()
            + self.retained_supports.len()
            + self.wakes.as_ref().map_or(0, Vec::len)
            + live_bodies.div_ceil(16)
            + new_bodies.div_ceil(16))
    }

    fn restart(&mut self) {
        self.member_handles = self.members.iter().map(|member| member.handle).collect();
        self.current = 0;
        self.raster = retirement::Rasterization::default();
        self.staging = None;
        self.staged_cells.clear();
        self.staged_handles.clear();
        self.placements.clear();
        self.deposit_plan = ReturnDepositPlan::default();
        self.rejected.clear();
        self.changed_blocks.clear();
        self.unjoined_shapes.clear();
        self.pending_seams.clear();
        self.prepared_shapes.clear();
        self.shape_work = None;
        self.seam_work = None;
        self.collider_sources.clear();
        self.wakes = None;
        self.contact_scan = RetirementContacts::default();
        self.pages = ReturnPages::default();
        self.dependencies = retirement::CellDependencies::default();
        self.raster_dependencies.clear();
        self.revision_changes = retirement::RevisionChangeJournal::default();
        self.revision_cursor = retirement::RevisionChangeCursor::default();
        self.rubble_reservations = Arc::new(BlockCellSet::default());
    }

    fn next_prefix(&mut self) -> bool {
        let prefixes = self.prefixes.get_or_insert_with(|| RetirementPrefixes {
            members: self.members.clone(),
            next_len: 1,
        });
        if prefixes.next_len >= prefixes.members.len() {
            return false;
        }
        self.members = prefixes.members[..prefixes.next_len].to_vec();
        prefixes.next_len += 1;
        self.retained_supports.clear();
        self.restart();
        true
    }

    fn refresh_rubble_reservations(&mut self) {
        let reservations = Arc::get_mut(&mut self.rubble_reservations)
            .expect("rubble reservation is released before retirement advances");
        reservations.extend(self.dependencies.take_reservation_delta());
        reservations.extend(self.raster.take_reservation_delta());
    }

    fn record_revision_change(&mut self, kind: retirement::ReadKind, block: Cell, revision: u64) {
        let tracks = self.dependencies.tracks_block(kind, block)
            || self.raster_dependencies.iter().any(|dependencies| dependencies.tracks_block(kind, block))
            || self.raster.dependencies().tracks_block(kind, block);
        if tracks {
            self.revision_changes.record(kind, block, revision);
        }
    }

    #[cfg(test)]
    fn record_body_change(&mut self, body_id: u32, min_block: Cell, max_block: Cell, revision: u64) {
        let tracks = self.dependencies.tracks_body_range(min_block, max_block)
            || self.raster_dependencies.iter().any(|dependencies| {
                dependencies.tracks_body_range(min_block, max_block)
            })
            || self.raster.dependencies().tracks_body_range(min_block, max_block);
        if tracks {
            self.revision_changes.record_body(body_id, min_block, max_block, revision);
        }
    }

    fn dependency_sets(&self) -> impl Iterator<Item = &retirement::CellDependencies> + '_ {
        std::iter::once(&self.dependencies)
            .chain(self.raster_dependencies.iter())
            .chain(std::iter::once(self.raster.dependencies()))
    }

    fn record_rubble_cell_change(&mut self, cell: Cell, revision: u64) {
        if self.dependency_sets().any(|dependencies| dependencies.tracks_rubble_cell(cell)) {
            self.revision_changes.record_cell_range(
                retirement::ReadKind::Rubble,
                cell.block(),
                cell,
                cell,
                revision,
            );
        }
    }

    fn record_landing_cells(&mut self, block: Cell, min_cell: Cell, max_cell: Cell, revision: u64) {
        if self.dependency_sets().any(|dependencies| dependencies.tracks_landing_cells(block, min_cell, max_cell)) {
            self.revision_changes.record_cell_range(
                retirement::ReadKind::Landing,
                block,
                min_cell,
                max_cell,
                revision,
            );
        }
    }

    fn record_body_cells(&mut self, body_id: u32, min_cell: Cell, max_cell: Cell, revision: u64) {
        if self.dependency_sets().any(|dependencies| dependencies.tracks_body_cells(min_cell, max_cell)) {
            self.revision_changes.record_body_cells(body_id, min_cell, max_cell, revision);
        }
    }

}

fn retirement_rubble_reservations<'a>(
    batch: Option<&'a RetirementBatch>,
    step: u64,
) -> Option<&'a Arc<BlockCellSet>> {
    batch
        .filter(|batch| step.saturating_sub(batch.started_step) < RETIREMENT_RUBBLE_RESERVATION_STEPS)
        .map(|batch| &batch.rubble_reservations)
}

fn record_retirement_discard(
    report: &mut StepReport,
    batch: &RetirementBatch,
    units: usize,
    step: u64,
    reason: RetirementDiscardReason,
) {
    report.retirement_preparations_discarded += 1;
    report.retirement_discards_by_reason.record(reason);
    report.retirement_discarded_work_units += units;
    report.retirement_batch_age_steps = report.retirement_batch_age_steps
        .max(step.saturating_sub(batch.started_step));
}

#[derive(Default)]
struct RetirementContacts {
    next_nearby: usize,
    support_chain: Vec<ColliderHandle>,
    wakes: Vec<RigidBodyHandle>,
    supports_to_keep: HashSet<RigidBodyHandle>,
}

#[derive(serde::Serialize, Default)]
struct RestObservation {
    quiet_steps: u64,
    quiet_window_end: Option<u64>,
    settled_step: Option<u64>,
    stable_steps: u64,
    wake_waves: u64,
    previous_awake: usize,
}

impl RestObservation {
    fn observe(&mut self, report: &mut StepReport, pending: bool, preparing_return: bool) {
        if report.new_bodies > 0 || report.removed_cells > 0 || report.impact_terrain_cells > 0 {
            self.quiet_steps = 0;
            self.quiet_window_end = None;
        }
        if !pending && report.max_pose_delta_mm_per_second <= 10.0 {
            self.quiet_steps += 1;
            if self.quiet_steps == 30 {
                self.quiet_window_end.get_or_insert(report.step);
            }
        } else {
            self.quiet_steps = 0;
        }
        if self.previous_awake == 0 && report.active_bodies > 0 && report.returned_bodies > 0 {
            self.wake_waves += 1;
        }
        self.previous_awake = report.active_bodies;
        if self.quiet_window_end.is_some()
            && !pending
            && !preparing_return
            && report.active_bodies == 0
            && report.max_pose_delta_mm_per_second <= 1.0
            && report.returned_bodies == 0
            && report.changed_terrain_blocks == 0
        {
            self.settled_step.get_or_insert(report.step);
            self.stable_steps += 1;
        } else {
            self.settled_step = None;
            self.stable_steps = 0;
        }
        report.rest_quiet_window_end_step = self.quiet_window_end;
        report.rest_settled_step = self.settled_step;
        report.rest_stable_steps = self.stable_steps;
        report.retirement_wake_waves = self.wake_waves;
    }
}

impl PreparedFragment {
    fn new(cells: &[Voxel]) -> Self {
        let bounds = bounds(cells);
        let origin = bounds.min;
        let mut material_counts = [0; crate::material::COUNT];
        let collider = ColliderBuilder::voxels(
            Vector::splat(CELL_SIZE),
            &cells
                .iter()
                .map(|voxel| {
                    material_counts[usize::from(voxel.material_id)] += 1;
                    grid_offset(voxel.cell, origin)
                })
                .collect::<Vec<_>>(),
        );
        Self {
            origin,
            size: local_meters(bounds.max, origin),
            mass: mass_from_cells(cells, origin),
            stock: Stock::from_counts(material_counts),
            collider: collider.density(0.0).friction(0.8),
            released_faces: BTreeSet::new(),
        }
    }

}

fn contains_member(members: &[Voxel], cell: Cell) -> bool {
    members
        .binary_search_by_key(&cell.order_zyx(), |v| v.cell.order_zyx())
        .is_ok()
}

fn collect_inner_faces(
    terrain: &Terrain,
    members: &[Voxel],
    lower: Cell,
    faces: &mut BTreeSet<Face>,
) {
    let mask = terrain.released_mask(lower);
    if mask != 0 {
        for axis in 0..3 {
            let face = Face { lower, axis };
            if mask & (1 << axis) != 0 && contains_member(members, face.upper()) {
                faces.insert(face);
            }
        }
    }
}

#[derive(Clone, Copy, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConstructionTimings {
    pub input_preparation_ms: f64,
    pub input_preparation_peak_slice_ms: f64,
    pub input_preparation_slice_count: usize,
    pub structure_preparation_ms: f64,
    pub standing_validation_ms: f64,
    pub settlement_preparation_ms: f64,
    pub collider_preparation_ms: f64,
    pub initial_physics_ms: f64,
    pub physics_warmup_ms: f64,
    pub physics_warmup_free_flight_ms: f64,
    pub physics_warmup_contacts_ms: f64,
    pub physics_warmup_contact_points: usize,
    pub physics_warmup_body_contact_points: usize,
    pub retirement_warmup_ms: f64,
    pub retirement_warmup_contact_points: usize,
    pub retirement_warmup_blocked_cells: usize,
    pub retirement_warmup_terrain_cells: usize,
    pub retirement_warmup_balanced: bool,
    pub slice_count: usize,
    pub peak_slice_work_units: usize,
    pub peak_slice_ms: f64,
}

#[cfg(any(test, target_arch = "wasm32"))]
struct PhysicsWarmup {
    free_flight_ms: f64,
    contacts_ms: f64,
    contact_points: usize,
    body_contact_points: usize,
}

#[cfg(any(test, target_arch = "wasm32"))]
fn warm_rapier() -> PhysicsWarmup {
    let mut probe = PhysicsWorld::new();
    probe.integration_parameters.dt = 1.0 / 60.0;
    let floor = terrain_shape_from_cells(
        WORLD_ORIGIN,
        crate::structure::cells(WORLD_ORIGIN, Cell([8, 1, 8])),
    ).unwrap();
    probe.colliders.insert(ColliderBuilder::new(floor).friction(0.8));

    let members: Vec<_> = crate::structure::cells(WORLD_ORIGIN, Cell([2, 2, 2]))
        .map(|cell| Voxel { cell, material_id: crate::material::STONE })
        .collect();
    let insert = |probe: &mut PhysicsWorld, meters| {
        let fragment = PreparedFragment::new(&members);
        probe.insert(
            RigidBodyBuilder::dynamic().translation(meters)
                .gyroscopic_forces_enabled(false)
                .additional_mass_properties(precise_inertia(fragment.mass))
                .linear_damping(0.35)
                .angular_damping(debris_angular_damping(members.len())),
            fragment.collider,
        );
    };

    insert(&mut probe, Vector::Y * 16.0);
    let started = now_ms();
    probe.step();
    probe.narrow_phase.finish_collider_change_wakes();
    let free_flight_ms = now_ms() - started;
    debug_assert!(!probe.contact_pairs().any(|pair| pair.has_any_active_contact()));

    insert(&mut probe, Vector::new(0.25, CELL_SIZE, 0.25));
    insert(&mut probe, Vector::new(0.25, 3.0 * CELL_SIZE, 0.25));
    let started = now_ms();
    probe.step();
    probe.narrow_phase.finish_collider_change_wakes();
    let contacts_ms = now_ms() - started;
    let mut contact_points = 0;
    let mut body_contact_points = 0;
    for pair in probe.contact_pairs().filter(|pair| pair.has_any_active_contact()) {
        let points = pair.solver_manifolds().iter()
            .map(|manifold| manifold.data.solver_contacts.len())
            .sum::<usize>();
        contact_points += points;
        if probe.colliders[pair.collider1].parent().is_some()
            && probe.colliders[pair.collider2].parent().is_some()
        {
            body_contact_points += points;
        }
    }
    PhysicsWarmup { free_flight_ms, contacts_ms, contact_points, body_contact_points }
}

#[cfg(any(test, target_arch = "wasm32"))]
struct RetirementWarmup {
    contact_points: usize,
    blocked_cells: usize,
    terrain_cells: usize,
    balanced: bool,
}

#[cfg(any(test, target_arch = "wasm32"))]
fn warm_retirement() -> RetirementWarmup {
    let voxel = |cell| Voxel { cell, material_id: crate::material::STONE };
    let mut terrain = Terrain::default();
    for cell in crate::structure::cells(Cell([14, 0, 2]), Cell([6, 1, 6])) {
        terrain.insert_ground(voxel(cell));
    }
    // The disposable floor and two bodies straddle a real terrain block seam.
    let loader = WorldLoader::new(
        WorldConfig { terrain: TerrainKind::Sprengplatz, seed: 1, haufen_count: 0 },
        terrain, None, false, now_ms(),
    );
    let mut probe = World::from_loader(loader);
    let shapes = probe.terrain.block_keys().into_iter()
        .map(|key| (key, terrain_shape(&probe.terrain, key))).collect();
    probe.install_terrain_colliders(shapes);
    let [retiring, blocker] = [Cell([15, 1, 4]), Cell([17, 1, 4])].map(|origin| {
        let members: Vec<_> = crate::structure::cells(origin, Cell([2, 1, 2])).map(voxel).collect();
        probe.initial_stock.add(Stock::from_voxels(&members));
        probe.insert_fragment(
            PreparedFragment::new(&members), members,
            Pose::from_translation(local_meters(origin, WORLD_ORIGIN)), Vector::ZERO,
        )
    });
    probe.physics.step();
    let contact_points = probe.physics.contact_pairs().filter(|pair| pair.has_any_active_contact())
        .flat_map(|pair| pair.solver_manifolds().iter())
        .map(|manifold| manifold.data.solver_contacts.len())
        .sum();

    // Exercise the exact overlap and fallback search against the neighboring
    // voxel collider with the same rasterizer, without moving either body.
    let body = &probe.bodies[0];
    let blocked_pose = *probe.physics.bodies[blocker].position();
    let rasterize = |blockers| retirement::rasterize(
        &body.members, &body.released_faces, body.origin, blocked_pose, &probe.terrain, blockers,
    );
    let clear = rasterize(&[]);
    let blocked = rasterize(&probe.retirement_blockers(0, |_| false));
    let blocked_cells = clear.terrain.iter()
        .filter(|cell| !blocked.terrain.iter().any(|other| other.cell == cell.cell))
        .count();

    probe.physics.bodies[retiring].sleep();
    probe.physics.bodies[blocker].sleep();
    probe.step = RETURN_AFTER_STEPS;
    probe.bodies[0].sleeping_since = Some(0);
    probe.bodies[1].raster_rejected_at = Some(probe.terrain_revision);
    let mut report = StepReport::default();
    probe.return_debris(&mut WorkBudget::new(6_000), 6_000, &mut report);
    probe.report_balance(&mut report);
    RetirementWarmup {
        contact_points,
        blocked_cells,
        terrain_cells: report.return_transfers.iter().map(|transfer| transfer.terrain_cells).sum(),
        balanced: report.initial_cells == report.terrain_cells + report.loose_cells + report.body_cells + report.particle_cells
            + report.implicit_lost_cells_total
            && report.initial_mass_kg == report.terrain_mass_kg + report.loose_mass_kg + report.body_mass_kg + report.particle_mass_kg
                + report.implicit_lost_mass_kg,
    }
}

pub struct World {
    construction_timings: ConstructionTimings,
    config: WorldConfig,
    terrain: Terrain,
    floor_columns: FloorColumns,
    structure_regions: Option<StructureRegions>,
    physics: PhysicsWorld,
    rubble: crate::rubble::Rubble,
    loose_collision: LooseCollision,
    loose_revision: u64,
    loose_block_revisions: HashMap<Cell, u64>,
    body_stock: Stock,
    terrain_colliders: HashMap<Cell, ColliderHandle>,
    bodies: Vec<FragmentBody>,
    body_revision: u64,
    step: u64,
    pending_edits: VecDeque<edits::EditOffer>,
    active_edit: Option<edits::DirectEdit>,
    edits_offered: usize,
    release_invalidation: Option<edits::ReleaseInvalidation>,
    dirty_blocks: BTreeSet<Cell>,
    published_block_bits: HashMap<Cell, [u8; 512]>,
    published_block_materials: HashMap<Cell, u64>,
    new_bodies: Vec<NewBody>,
    new_body_materials: Vec<Vec<u8>>,
    particles: Vec<Particle>,
    particle_history: crate::checksum::Checksum,
    removed_ids: Vec<u32>,
    next_body_id: u32,
    damage: DamageWork,
    next_damage: DamageWork,
    release_queue: VecDeque<QueuedFragment>,
    queued_detached_cells: usize,
    queued_detached_ages: BTreeMap<u64, usize>,
    queued_partition_exact: bool,
    queued_detached_members: BlockCellSet,
    large_release: Option<LargeRelease>,
    release_collider_previews: BTreeMap<Cell, ReleaseColliderPreview>,
    terrain_block_revisions: HashMap<Cell, u64>,
    queued_blocks: BTreeSet<Cell>,
    release_wait: ReleaseWait,
    return_stats: Stats,
    retirement_batch: Option<RetirementBatch>,
    rest: RestObservation,
    terrain_revision: u64,
    first_release_pending: bool,
    impulses: Vec<SphereImpulse>,
    structure_launch: Option<einsturz::Blast>,
    edit_centers: Vec<Cell>,
    limits: WorkLimits,
    haufen: Option<Haufen>,
    physics_reserve_ms: f64,
    previous_awake_contact_points: usize,
    previous_physics_substeps: usize,
    initial_stock: Stock,
    unspawned_stock: Stock,
    direct_removed: Stock,
    implicit_lost: Stock,
    escaped_loss: Option<EscapedLoss>,
    escaped_scan: usize,
    particle_stock: Stock,
    fragment_cells_total: usize,
    fragment_particle_cells_total: usize,
    impacts: VecDeque<PendingImpact>,
    structure_yields_to_body: bool,
    body_fracture: Option<BodyFracture>,
    prepared_body_impact: Option<PreparedImpact>,
    body_impact_transfer: Option<ImpactTransfer>,
    deadline_impact: Option<DeadlineImpact>,
}

impl World {
    pub fn has_support_group(&self, index: u32) -> bool {
        matches!(self.config.terrain, TerrainKind::Bauwerk(scene) if index < scene.group_count())
    }

    pub fn new(config: WorldConfig) -> Self {
        Self::builtin_loader(config).complete()
            .expect("built-in scene must have stable initial geometry (scene, released faces, unsupported cells)")
    }

    pub(crate) fn builtin_loader(config: WorldConfig) -> WorldLoader {
        let started = now_ms();
        let haufen = matches!(config.terrain, TerrainKind::Haufen)
            .then(|| Haufen::new(config.seed, config.haufen_count));
        let terrain = match config.terrain {
            TerrainKind::Sprengplatz => sprengplatz::terrain(),
            TerrainKind::Haufen => haufen.as_ref().unwrap().basin.terrain(),
            TerrainKind::Halle => einsturz::hall(),
            TerrainKind::Turm => einsturz::tower(),
            TerrainKind::Haus => einsturz::house(),
            TerrainKind::Platte => einsturz::plate(),
            TerrainKind::Bauwerk(scene) => scene.terrain(),
        };
        WorldLoader::new(config, terrain, haufen, false, started)
    }

    pub fn lagoon(seed: u64, heights: &[u8]) -> Result<Self, &'static str> {
        Self::heightfield(seed, heights, crate::material::STONE)
    }

    pub fn terrain_material_at(&self, x: i32, y: i32, z: i32) -> u8 {
        let cell = Cell([x, y, z]);
        self.terrain.material_at(cell).or_else(|| self.rubble.ground.material(cell)).unwrap_or(0)
    }

    pub fn heightfield(seed: u64, heights: &[u8], base: u8) -> Result<Self, &'static str> {
        Self::heightfield_loader(seed, heights, base)?.complete()
            .map_err(|_| "lagoon terrain has unstable initial geometry")
    }

    pub fn material_columns(seed: u64, offsets: &[u32], runs: &[u32], palette: &[u8]) -> Result<Self, String> {
        Self::material_columns_loader(seed, offsets, runs, palette)?.complete()
            .map_err(|failure| failure.describe("material columns"))
    }

    pub(crate) fn city_view(seed: u64, bytes: &[u8]) -> Result<Self, String> {
        Self::city_loader(seed, bytes.to_vec())?.complete().map_err(|failure| failure.describe("city"))
    }

    pub(crate) fn heightfield_loader(seed: u64, heights: &[u8], base: u8) -> Result<WorldLoader, &'static str> {
        let started = now_ms();
        let terrain = Terrain::heightfield(heights, base)?;
        Ok(Self::landscape_loader(seed, terrain, false, started))
    }

    pub(crate) fn material_columns_loader(
        seed: u64, offsets: &[u32], runs: &[u32], palette: &[u8],
    ) -> Result<WorldLoader, String> {
        let started = now_ms();
        let mut terrain = Terrain::material_columns(offsets, runs, palette)?;
        terrain.track_material_changes();
        Ok(Self::landscape_loader(seed, terrain, true, started))
    }

    pub(crate) fn city_loader(seed: u64, bytes: Vec<u8>) -> Result<WorldLoader, String> {
        let config = WorldConfig { terrain: TerrainKind::Sprengplatz, seed, haufen_count: 0 };
        WorldLoader::city(config, bytes)
    }

    fn landscape_loader(seed: u64, terrain: Terrain, settle: bool, started: f64) -> WorldLoader {
        let config = WorldConfig { terrain: TerrainKind::Sprengplatz, seed, haufen_count: 0 };
        WorldLoader::new(config, terrain, None, settle, started)
    }

    #[cfg(test)]
    fn from_terrain(
        config: WorldConfig,
        terrain: Terrain,
        haufen: Option<Haufen>,
    ) -> Result<Self, loading::LoadFailure> {
        WorldLoader::new(config, terrain, haufen, false, now_ms()).complete()
    }

    fn from_loader(loader: WorldLoader) -> Self {
        let WorldLoader {
            config,
            terrain,
            floor_columns,
            haufen,
            structure_regions,
            physics,
            terrain_colliders,
            dirty_blocks,
            damage,
            timings,
            unspawned_stock,
            ..
        } = loader;
        let mut limits = WorkLimits::for_terrain(config.terrain);
        if let Some(haufen) = &haufen {
            limits.active_limit = haufen.stock.len();
        }
        let mut initial_stock = terrain.stock();
        initial_stock.add(unspawned_stock);
        Self {
            construction_timings: timings,
            rubble: Default::default(),
            loose_collision: Default::default(),
            loose_revision: 0,
            loose_block_revisions: Default::default(),
            body_stock: Stock::default(),
            config,
            terrain,
            floor_columns,
            structure_regions,
            physics,
            terrain_colliders,
            bodies: Vec::new(),
            body_revision: 0,
            step: 0,
            pending_edits: VecDeque::new(),
            active_edit: None,
            edits_offered: 0,
            release_invalidation: None,
            dirty_blocks,
            published_block_bits: HashMap::new(),
            published_block_materials: HashMap::new(),
            new_bodies: Vec::new(),
            new_body_materials: Vec::new(),
            particles: Vec::new(),
            particle_history: Default::default(),
            removed_ids: Vec::new(),
            next_body_id: 1,
            damage,
            next_damage: DamageWork::default(),
            release_queue: VecDeque::new(),
            queued_detached_cells: 0,
            queued_detached_ages: BTreeMap::new(),
            queued_partition_exact: true,
            queued_detached_members: BlockCellSet::default(),
            large_release: None,
            release_collider_previews: BTreeMap::new(),
            terrain_block_revisions: HashMap::new(),
            queued_blocks: BTreeSet::new(),
            release_wait: ReleaseWait::default(),
            return_stats: Stats::default(),
            retirement_batch: None,
            rest: RestObservation::default(),
            terrain_revision: 0,
            first_release_pending: false,
            impulses: Vec::new(),
            structure_launch: None,
            edit_centers: Vec::new(),
            limits,
            haufen,
            physics_reserve_ms: 0.0,
            previous_awake_contact_points: 0,
            previous_physics_substeps: 1,
            initial_stock,
            unspawned_stock,
            direct_removed: Stock::default(),
            implicit_lost: Stock::default(),
            escaped_loss: None,
            escaped_scan: 0,
            particle_stock: Stock::default(),
            fragment_cells_total: 0,
            fragment_particle_cells_total: 0,
            impacts: VecDeque::new(),
            structure_yields_to_body: false,
            body_fracture: None,
            prepared_body_impact: None,
            body_impact_transfer: None,
            deadline_impact: None,
        }
    }

    pub fn submit(&mut self, edit: Edit) {
        self.offer_edit(edit, None);
    }

    fn offer_edit(&mut self, edit: Edit, expected_material: Option<u8>) {
        self.offer_edit_at(edit, expected_material, self.step);
    }

    fn offer_edit_at(&mut self, edit: Edit, expected_material: Option<u8>, step: u64) {
        self.pending_edits.push_back(edits::EditOffer { edit, step, expected_material });
        self.edits_offered += 1;
    }

    pub fn configure_work(&mut self, limits: WorkLimits) -> bool {
        if self.step != 0
            || !limits.work_budget_ms.is_finite()
            || !(0.25..=12.0).contains(&limits.work_budget_ms)
            || limits.particle_threshold != DEFAULT_PARTICLE_THRESHOLD
            || !(1..=haufen::MAX_POPULATION).contains(&limits.active_limit)
        {
            return false;
        }
        self.limits = limits;
        true
    }

    pub fn work_limits(&self) -> WorkLimits {
        self.limits
    }

    pub fn construction_timings(&self) -> ConstructionTimings {
        self.construction_timings
    }

    pub fn step(&mut self) -> StepReport {
        self.loose_collision.begin_step();
        let start = now_ms();
        let mut phase = start;
        self.step += 1;
        let work_budget_units = (self.limits.work_budget_ms * 1_000.0).round() as usize;
        // Contact solving gets half the step allowance in dense debris.
        // Admission depends on the current state and never on measured time.
        let work_available_units = if self.haufen.is_none() && self.rest.previous_awake >= 80 {
            work_budget_units.div_ceil(2)
        } else {
            work_budget_units
        };
        let mut work = WorkBudget::new(work_available_units);
        let mut report = StepReport {
            step: self.step,
            physics_reserve_ms: self.physics_reserve_ms,
            work_budget_units,
            work_available_units,
            ..StepReport::default()
        };
        report.max_sleeping_body_age_steps = self.bodies.iter()
            .filter_map(|body| body.sleeping_since)
            .map(|since| self.step.saturating_sub(since))
            .max()
            .unwrap_or_default();
        let before = work.used();
        let loose_started = now_ms();
        report.phases_ms.scheduling = end_phase(&mut phase);
        // Keep a deterministic share even when structural or direct work is queued.
        let oldest_packet_wait = self.rubble.oldest_packet_wait_steps(self.step);
        let batch_ready_to_commit = self.retirement_batch_ready_to_commit();
        let has_return_work = self.haufen.is_none()
            && (self.retirement_batch.is_some()
                || self.has_grounded_retirement_candidate(work_available_units, &HashSet::new()));
        let rubble_floor = if oldest_packet_wait >= 60 {
            if batch_ready_to_commit {
                work_available_units / 3
            } else {
                work_available_units / 2
            }
        } else if self.rubble.packet_count() > 0 {
            if has_return_work {
                work_available_units / 4
            } else {
                work_available_units / 3
            }
        } else {
            work_available_units / 6
        };
        work.with_allowance(rubble_floor, |slice| self.advance_rubble(slice, &mut report));
        report.work_by_kind.loose.record(work.used() - before, now_ms() - loose_started);
        report.phases_ms.loose = end_phase(&mut phase);
        let work_available_units = work.remaining();
        self.enqueue_terrain_impact();
        let structure = self.is_structure_scene();
        let competing_damage = self.damage.pending()
            || self.next_damage.pending()
            || self.release_queue_count() > 0
            || !self.pending_edits.is_empty()
            || self.active_edit.is_some();
        let guaranteed = work_available_units / 6;
        let wants_impact = self.body_impact_transfer.is_some() || self.deadline_impact.is_some()
            || self.impacts.iter().any(|i| matches!(i.target, Target::Body { .. }));
        let return_ceiling = work_available_units - if wants_impact { guaranteed } else { 0 };
        let waiting_plan = self.damage.oldest_plan_step().into_iter()
            .chain(self.next_damage.oldest_plan_step()).min();
        let deadline_release = self.release_invalidation.is_none()
            && !self.release_queue.is_empty() && self.oldest_detached_step()
            .is_some_and(|step| self.prefer_deadline_release(self.step - step, self.release_queue.len()));
        let urgent_damage_deadline = deadline_release
            || waiting_plan.is_some_and(|since| self.step - since >= DEADLINE_SERVICE_AGE);
        let (wants_return, max_ready_return_age) = if self.haufen.is_none() {
            let impacted = self.impacted_body_ids();
            let mut eligible = false;
            let mut max_age = self.retirement_batch.as_ref()
                .map_or(0, |batch| self.step.saturating_sub(batch.started_step));
            for body in &self.bodies {
                if self.body_eligible_for_retirement(body, return_ceiling, &impacted) {
                    eligible = true;
                    max_age = max_age.max(self.step.saturating_sub(self.body_ready_since(body)));
                }
            }
            (self.retirement_batch.is_some() || eligible, max_age)
        } else {
            (false, 0)
        };
        let next_return_work = if wants_return { self.retirement_next_work(return_ceiling) } else { 0 };
        let return_floor = if urgent_damage_deadline {
            work_available_units / 3
        } else if max_ready_return_age >= 24 {
            work_available_units / 2
        } else {
            work_available_units / 3
        };
        let return_reserve = if wants_return {
            return_floor.max(next_return_work).min(return_ceiling)
        } else {
            0
        };
        let maximum_impact_units = work_available_units - if wants_return { guaranteed } else { 0 };
        let impact_share = work_available_units - return_reserve;
        let impact_minimum = guaranteed.min(impact_share);
        let impact_reserve = if wants_impact {
            let quote = self.impact_commit_units();
            let deadline = self.oldest_body_impact_step()
                .is_some_and(|step| self.step - step >= DEADLINE_SERVICE_AGE);
            let reserve = if deadline { (work_available_units / 3).min(impact_share) } else { impact_minimum };
            if quote <= maximum_impact_units { reserve.max(quote.min(impact_share)) } else { reserve }
        } else {
            0
        };
        let shared = work_available_units - return_reserve - impact_reserve;
        let plan_reserve = waiting_plan.map_or(0, |since| {
            if self.step - since >= DEADLINE_SERVICE_AGE {
                (work_available_units / 3).min(shared)
            } else if !self.release_queue.is_empty() {
                guaranteed.min(shared)
            } else {
                0
            }
        });
        let staged_release = self.minimum_release_work(work_available_units);
        let release_reserve = staged_release
            .max(if deadline_release { work_available_units / 2 } else { 0 })
            .min(shared - plan_reserve);
        // The two reservations are offered every step. Unspent work returns to
        // the shared budget. All limits depend only on the simulation state.
        let edit_capacity = shared - release_reserve - plan_reserve;
        let topology_waits = self.damage.pending() || self.next_damage.pending()
            || self.release_queue_count() > 0;
        let finishing_only_edit = self.active_edit.is_some() && self.pending_edits.is_empty();
        // A cold edit can rebuild several colliders before topology work begins.
        let edit_allowance = if topology_waits && !finishing_only_edit {
            edit_capacity.min(work_available_units / 2)
        } else {
            edit_capacity
        }
        .min(3_000);
        report.phases_ms.scheduling += end_phase(&mut phase);
        let started = now_ms();
        let before = work.used();
        let prior = report.work_by_kind.total();
        let had_direct_changes = work.with_allowance(edit_allowance, |slice| {
            self.apply_direct_edits(slice, &mut report)
        });
        report.direct_edits_ms = now_ms() - started;
        let nested = report.work_by_kind.total().since(prior);
        report.work_by_kind.edit.record_exclusive(work.used() - before, report.direct_edits_ms, nested);
        report.phases_ms.edits = end_phase(&mut phase);
        if self.haufen.is_none() {
            let before = work.used();
            let started = now_ms();
            let allowance = work.remaining().saturating_sub(return_reserve + impact_reserve + release_reserve);
            work.with_allowance(allowance.min(guaranteed), |slice| self.retire_escaped_debris(slice, &mut report));
            report.work_by_kind.retirement.record(work.used() - before, now_ms() - started);
        }
        report.phases_ms.escaped = end_phase(&mut phase);
        if wants_impact {
            let allowance = if competing_damage { impact_reserve }
                else { work.remaining().saturating_sub(return_reserve) };
            let before = work.used();
            let started = now_ms();
            let prior = report.work_by_kind.total();
            work.with_allowance(allowance, |slice| self.apply_body_impact(slice, maximum_impact_units, &mut report));
            report.body_plan_work_units = work.used() - before;
            let nested = report.work_by_kind.total().since(prior);
            report.work_by_kind.impact_fracture.record_exclusive(report.body_plan_work_units, now_ms() - started, nested);
        }
        report.phases_ms.impact = end_phase(&mut phase);
        if wants_return {
            // Keep returning geometry within a separate work slice. A larger
            // ready atomic commit can still use its full advertised capacity.
            let allowance = if competing_damage { return_reserve } else {
                work.remaining().min(return_ceiling)
                    .min(RETURN_PREPARATION_STEP_UNITS.max(next_return_work))
            };
            let before = work.used();
            let prior = report.work_by_kind.collider_build;
            work.with_allowance(allowance, |slice| self.return_debris(slice, return_ceiling, &mut report));
            report.return_work_units = work.used() - before;
            let nested = report.work_by_kind.collider_build.since(prior);
            report.work_by_kind.retirement.record_exclusive(report.return_work_units, report.return_ms, nested);
        }
        report.phases_ms.retirement = end_phase(&mut phase);
        let release_already_waiting = !self.release_queue.is_empty();
        let started = now_ms();
        if self.release_invalidation.is_none() {
            let allowance = work.remaining().saturating_sub(release_reserve);
            work.with_allowance(allowance, |slice| self.advance_damage(slice, &mut report));
        }
        report.damage_ms = now_ms() - started;
        report.phases_ms.damage = end_phase(&mut phase);
        let expires_now = self.oldest_release_step()
            .is_some_and(|since| self.step - since >= MAX_ATTACHED_WAIT_STEPS);
        if self.release_invalidation.is_none() && !self.release_queue.is_empty()
            && (release_already_waiting || structure)
            && (expires_now || work.remaining() > 0)
        {
            self.release_fragments(&mut work, &mut report);
        }
        if !had_direct_changes && work.remaining() > 0 {
            if let Some(haufen) = &self.haufen {
                if report.released_bodies == 0 {
                    for before in 0..haufen.spawn_per_step {
                        if self.awake_bodies() >= self.limits.active_limit
                            || self.haufen.as_ref().unwrap().stock.is_empty()
                            || !work.try_charge(400)
                        {
                            break;
                        }
                        let started = now_ms();
                        self.spawn_haufen_body(&mut report);
                        if report.released_bodies == before {
                            report.work_by_kind.body_planning.record(400, now_ms() - started);
                            break;
                        }
                        report.work_by_kind.body_formation.record(400, now_ms() - started);
                    }
                }
            }
        }
        if self.release_invalidation.is_none() {
            self.prepare_queued_release_colliders(&mut work, &mut report);
        }
        report.phases_ms.release = end_phase(&mut phase);
        if self.haufen.is_none()
            && report.new_bodies == 0
            && work.remaining() > 0
            && (self.rubble.oldest_packet_wait_steps(self.step) < 60
                || self.retirement_batch_ready_to_commit())
        {
            let leftover_ceiling = work.remaining().min(return_ceiling);
            let has_more_return = self.retirement_batch.is_some()
                || self.has_grounded_retirement_candidate(leftover_ceiling, &HashSet::new());
            if has_more_return {
                let before = work.used();
                let return_ms_before = report.return_ms;
                let prior = report.work_by_kind.collider_build;
                let allowance = leftover_ceiling.min(
                    RETURN_PREPARATION_STEP_UNITS.max(self.retirement_next_work(leftover_ceiling)),
                );
                work.with_allowance(allowance, |slice| {
                    self.return_debris(slice, return_ceiling, &mut report)
                });
                let used = work.used() - before;
                report.return_work_units += used;
                let nested = report.work_by_kind.collider_build.since(prior);
                report.work_by_kind.retirement.record_exclusive(
                    used,
                    report.return_ms - return_ms_before,
                    nested,
                );
                report.phases_ms.retirement += end_phase(&mut phase);
            }
        }
        let loose_started = now_ms();
        let before = work.used();
        // Rapier exposes new body geometry to shape queries after the physics step.
        if report.new_bodies == 0 {
            self.advance_rubble(&mut work, &mut report);
        }
        report.work_by_kind.loose.record(work.used() - before, now_ms() - loose_started);
        report.phases_ms.loose += end_phase(&mut phase);
        report.active_bodies_before_physics = self.awake_bodies();
        let started = now_ms();
        self.step_physics(structure, &mut report);
        self.loose_collision.observe_wake_effects(
            &self.physics,
            self.physics.integration_parameters.dt,
        );
        report.physics_step_ms = now_ms() - started;
        report.phases_ms.physics = end_phase(&mut phase);
        self.physics_reserve_ms = report
            .physics_ms
            .min(STEP_TARGET_MS)
            .max(self.physics_reserve_ms - PHYSICS_RESERVE_DECAY_MS);
        let mut body_pose_changed = false;
        for body in &mut self.bodies {
            let rigid = &self.physics.bodies[body.handle];
            let pose = *rigid.position();
            if pose != body.previous_pose {
                body_pose_changed = true;
                if let Some(batch) = &mut self.retirement_batch {
                    let sole_member = batch.members.len() == 1 && batch.members[0].handle == body.handle;
                    if !sole_member {
                        let (min_cell, max_cell) = body_change_cells(body.previous_pose, pose, body.size);
                        batch.record_body_cells(
                            body.id,
                            min_cell,
                            max_cell,
                            self.body_revision.saturating_add(1),
                        );
                    }
                }
                self.loose_collision.body_changed(body.handle);
                self.loose_collision.body_bounds_changed(&self.rubble.ground, pose, body.size);
            }
            let pose_delta = pose_delta_mm_per_second(body.previous_pose, pose, body.size);
            report.max_pose_delta_mm_per_second =
                report.max_pose_delta_mm_per_second.max(pose_delta);
            let sleeping = rigid.is_sleeping();
            let quiet = rigid.linvel().length() <= MOVING_LINEAR_MPS
                && rigid.angvel().length() <= MOVING_ANGULAR_RADPS;
            if sleeping {
                if body.sleeping_since.is_none() {
                    body.retirement_discard_streak = 0;
                    body.retirement_retry_after = 0;
                }
                body.sleeping_since.get_or_insert(self.step);
                body.quiet_rest_since = None;
                body.quiet_rest_anchor = None;
                body.quiet_rest_step_delta = 0.0;
                report.max_sleeping_body_age_steps = report.max_sleeping_body_age_steps
                    .max(self.step.saturating_sub(body.sleeping_since.unwrap_or(self.step)));
            } else {
                body.sleeping_since = None;
                let has_support = support_contacts(&self.physics, rigid.colliders()[0])
                    .any(|other| self.physics.colliders.contains(other));
                if self.haufen.is_none() && quiet && has_support {
                    let anchor_ok = body.quiet_rest_anchor.is_some_and(|anchor| {
                        pose_delta_mm_per_second(anchor, pose, body.size)
                            <= QUIET_RETIRE_ANCHOR_DRIFT_MM_PER_SEC
                    });
                    if anchor_ok {
                        body.quiet_rest_since.get_or_insert(self.step);
                    } else {
                        body.quiet_rest_anchor = Some(pose);
                        body.quiet_rest_since = Some(self.step);
                        body.raster_rejected_at = None;
                        body.return_budget_blocked_at = None;
                    }
                    body.quiet_rest_step_delta = pose_delta;
                } else {
                    body.quiet_rest_since = None;
                    body.quiet_rest_anchor = None;
                    body.quiet_rest_step_delta = 0.0;
                    body.retirement_retry_after = 0;
                    body.retirement_discard_streak = 0;
                    body.raster_rejected_at = None;
                    body.return_budget_blocked_at = None;
                }
                report.active_bodies += 1;
                if quiet {
                    report.quiet_awake_bodies += 1;
                } else {
                    report.moving_bodies += 1;
                }
            }
            if sleeping || body.quiet_rest_ready(self.step) {
                report.return_budget_blocked_bodies +=
                    usize::from(body.return_budget_blocks(self.terrain_revision, return_ceiling));
                report.rest_retained_geometry_bodies +=
                    usize::from(body.raster_rejected_at == Some(self.terrain_revision));
            }
            if sleeping || quiet {
                report.max_quiet_pose_delta_mm_per_second =
                    report.max_quiet_pose_delta_mm_per_second.max(pose_delta);
            }
            if self.haufen.is_none() {
                let center = rigid.center_of_mass();
                let center_delta = center - body.previous_center;
                let center_rate = center_delta.length() * 60_000.0;
                body.center_drift_per_step = body.center_drift_per_step.lerp(center_delta, 0.125);
                body.previous_center = center;
                body.previous_pose = pose;
                body.update_sleep_threshold(&mut self.physics, self.step, center_rate, pose_delta);
            }
        }
        self.body_revision += u64::from(body_pose_changed);
        self.observe_haufen_exits(&mut report);
        self.report_contacts(&mut report);
        report.body_count = self.bodies.len();
        report.release_queue_length = self.release_queue_count();
        report.release_wait_max_steps = self.release_wait.max_steps;
        if self.release_wait.fragments > 0 {
            report.release_wait_mean_steps =
                self.release_wait.sum_steps as f64 / self.release_wait.fragments as f64;
        }
        let oldest_plan = self.damage.oldest_plan_step().into_iter()
            .chain(self.next_damage.oldest_plan_step())
            .chain(self.impacts.iter().map(|impact| impact.queued_step))
            .chain(self.oldest_terrain_impact_offer_step())
            .chain(self.oldest_body_impact_step())
            .min();
        report.oldest_plan_wait_steps = oldest_plan.map_or(0, |since| self.step - since);
        report.oldest_body_impact_wait_steps = self.oldest_body_impact_step()
            .map_or(0, |since| self.step - since);
        let detached = [&self.damage, &self.next_damage].map(DamageWork::detached_waiting);
        report.detached_waiting_cells = self.queued_detached_cells + detached.iter().map(|(cells, _)| cells).sum::<usize>();
        report.detached_waiting_parts = report.release_queue_length
            + self.damage.proven_waiting_parts() + self.next_damage.proven_waiting_parts();
        let detached_cells_exact = self.release_invalidation.is_none()
            && self.damage.detached_counts_exact() && self.next_damage.detached_counts_exact();
        report.detached_waiting_counts_exact = detached_cells_exact && self.queued_partition_exact;
        report.oldest_detached_wait_steps = self.oldest_release_step().into_iter()
            .chain(detached.iter().filter_map(|&(_, since)| since))
            .min()
            .map_or(0, |since| self.step - since);
        report.oldest_queued_wait_steps = self.oldest_release_step().into_iter()
            .chain(self.oldest_edit_step())
            .chain(self.damage.oldest_waiting_since)
            .chain(self.next_damage.oldest_waiting_since)
            .chain(self.damage.enqueue.as_ref().map(|job| job.found_at))
            .chain(self.damage.enqueue_age.as_ref().map(|job| job.discarded.found_at))
            .chain(oldest_plan)
            .min()
            .map_or(0, |detached_step| self.step - detached_step);
        report.return_stats = self.return_stats;
        report.fracture_plans_pending = [&self.damage, &self.next_damage].into_iter()
            .map(|damage| damage.plans.len() + usize::from(
                damage.face_batch.as_ref().is_some_and(|batch| batch.plan_queued_step.is_some()),
            ))
            .sum();
        report.generation_pending = usize::from(report.fracture_plans_pending > 0);
        report.connectivity_pending = usize::from(
            self.damage.pending() || self.next_damage.pending(),
        );
        report.impact_pending = self.impacts.len() + usize::from(self.body_impact_transfer.is_some())
            + usize::from(self.deadline_impact.is_some());
        report.work_units = work.used();
        report.loose_work_units = report.work_by_kind.loose.units;
        let searches = std::mem::take(&mut self.rubble.search_work);
        report.completed_packet_age_steps = searches.completed_packet_age_max;
        report.loose_history_pending = self.rubble.has_pending_history();
        report.deposit_searches_started = searches.started;
        report.deposit_searches_discarded = searches.discarded;
        report.deposit_discarded_work_units = searches.discarded_units;
        report.loose_active_cells = self.rubble.ground.active_len();
        report.flight_packets = self.rubble.packet_count();
        report.oldest_packet_wait_steps = self.rubble.oldest_packet_wait_steps(self.step);
        report.deposited_cells_total = self.rubble.deposited_cells_total();
        report.unclassified_work_units = report.work_units - report.work_by_kind.total().units;
        self.report_balance(&mut report);
        if !report.detached_waiting_counts_exact {
            // Each connected part owns at least one occupied cell. An
            // incomplete proof or a material parcel cannot lower this bound.
            report.detached_waiting_parts = if detached_cells_exact {
                report.detached_waiting_cells
            } else {
                report.terrain_cells
            };
        }
        self.dirty_blocks.extend(self.terrain.take_material_change_keys());
        report.phases_ms.rest_and_report = end_phase(&mut phase);
        let dirty_before = self.dirty_blocks.len();
        self.dirty_blocks.retain(|&key| {
            let bits = rubble_display::block_bits(&self.terrain, &self.rubble.ground, key);
            if bits != *self.published_block_bits.get(&key).unwrap_or(&[0; 512]) {
                return true;
            }
            self.published_block_materials.get(&key).is_some_and(|&published| {
                rubble_display::material_digest(&self.terrain, &self.rubble.ground, key) != published
            })
        });
        report.changed_terrain_blocks = self.dirty_blocks.len();
        report.unchanged_dirty_blocks_suppressed = dirty_before - report.changed_terrain_blocks;
        let pending = report.edits_waiting + report.edits_in_progress + report.generation_pending
            + report.connectivity_pending
            + report.release_queue_length
            + report.impact_pending + report.flight_packets + report.loose_active_cells
            + usize::from(self.loose_collision.has_pending_reactivation() || self.rubble.ground.has_pending_removals())
            > 0;
        self.rest
            .observe(&mut report, pending, self.retirement_batch.is_some());
        report.phases_ms.display_changes = end_phase(&mut phase);
        let wake_metrics = self.loose_collision.take_step_wake_metrics();
        report.loose_collider_tile_changes = wake_metrics.collider_tile_changes;
        report.loose_sleeping_bodies_woken = wake_metrics.sleeping_bodies_woken;
        report.loose_awake_sleep_timers_reset = wake_metrics.awake_sleep_timers_reset;
        report.total_ms = now_ms() - start;
        report
    }

    fn is_structure_scene(&self) -> bool {
        matches!(
            self.config.terrain,
            TerrainKind::Halle
                | TerrainKind::Turm
                | TerrainKind::Haus
                | TerrainKind::Platte
                | TerrainKind::Bauwerk(_)
        )
    }

    fn step_physics(&mut self, structure: bool, report: &mut StepReport) {
        let dt = self.physics.integration_parameters.dt;
        let mut remaining = dt;
        for remaining_slots in (1..=MAX_COLLISION_SUBSTEPS).rev() {
            let started = now_ms();
            let parts = self
                .physics_substeps(structure, remaining)
                .min(remaining_slots);
            let slice = remaining / parts as f32;
            self.physics.integration_parameters.dt = slice;
            let previous_motion = self.impact_motion();
            report.physics_sweep_ms += now_ms() - started;
            let start = now_ms();
            self.physics.step();
            self.physics.narrow_phase.finish_collider_change_wakes();
            report.physics_ms += now_ms() - start;
            report.physics_substeps += 1;
            let started = now_ms();
            self.observe_impacts(&previous_motion, dt);
            report.impact_observation_ms += now_ms() - started;
            if structure {
                let started = now_ms();
                report.max_terrain_penetration_m = report
                    .max_terrain_penetration_m
                    .max(self.measure_terrain_penetration());
                report.penetration_check_ms += now_ms() - started;
            }
            if parts == 1 {
                break;
            }
            // A contact can stop the fast body in this slice. Check the
            // remaining path before repeating the collision pass.
            remaining -= slice;
        }
        self.physics.integration_parameters.dt = dt;
    }

    fn physics_substeps(&self, structure: bool, dt: f32) -> usize {
        if !structure {
            return 1;
        }
        let angular_surface_speed = |rigid: &RigidBody, size: Vector| {
            // Rapier bounds voxel chunks including empty slots. The body's
            // occupied box runs from zero to size in its own coordinates.
            let center = rigid.local_center_of_mass();
            let farthest_corner = center.abs().max((size - center).abs());
            rigid.angvel().length() * farthest_corner.length()
        };
        if self.bodies.iter().all(|body| {
            let rigid = &self.physics.bodies[body.handle];
            rigid.is_sleeping()
                || (rigid.linvel().length() + angular_surface_speed(rigid, body.size)) * dt
                    <= CELL_SIZE * 0.5
        }) {
            return 1;
        }
        let sweeps: Vec<_> = self
            .bodies
            .iter()
            .map(|body| {
                let rigid = &self.physics.bodies[body.handle];
                let (min, max) = box_envelope(*rigid.position(), body.size);
                let motion = if rigid.is_sleeping() {
                    Vector::ZERO
                } else {
                    rigid.linvel() * dt
                };
                let angular_speed = angular_surface_speed(rigid, body.size);
                let turn = angular_speed * dt;
                let margin = Vector::splat(turn + 0.01) + self.physics.gravity.abs() * dt * dt;
                let swept = Aabb::new(
                    min.min(min + motion) - margin,
                    max.max(max + motion) + margin,
                );
                let needed = if rigid.is_sleeping() {
                    1
                } else {
                    ((rigid.linvel().length() + angular_speed) * dt / (CELL_SIZE * 0.5)).ceil()
                        as usize
                };
                (needed.clamp(1, MAX_COLLISION_SUBSTEPS), swept)
            })
            .collect();
        sweeps
            .iter()
            .enumerate()
            .filter_map(|(index, (needed, swept))| {
                if *needed == 1 {
                    return None;
                }
                let min = grid_cell_at(swept.mins);
                let max = grid_cell_at(swept.maxs);
                let near_terrain = self.terrain.occupied_in_box(min, max);
                let near_body = !near_terrain
                    && sweeps.iter().enumerate().any(|(other, (_, bounds))| {
                        index != other
                            && (0..3).all(|axis| {
                                swept.mins[axis] <= bounds.maxs[axis]
                                    && bounds.mins[axis] <= swept.maxs[axis]
                            })
                    });
                (near_terrain || near_body).then_some(*needed)
            })
            .max()
            .unwrap_or(1)
    }

    fn report_contacts(&mut self, report: &mut StepReport) {
        for pair in self
            .physics
            .contact_pairs()
            .filter(|pair| pair.has_any_active_contact())
        {
            report.contact_pairs += 1;
            let awake = [pair.collider1, pair.collider2].into_iter().any(|handle| {
                self.physics
                    .colliders
                    .get(handle)
                    .and_then(Collider::parent)
                    .and_then(|parent| self.physics.bodies.get(parent))
                    .is_some_and(|body| body.is_dynamic() && !body.is_sleeping())
            });
            if awake {
                report.awake_contact_pairs += 1;
                report.awake_contact_points += pair
                    .solver_manifolds()
                    .iter()
                    .map(|manifold| manifold.data.solver_contacts.len())
                    .sum::<usize>();
            }
        }
        self.previous_awake_contact_points = report.awake_contact_points;
        self.previous_physics_substeps = report.physics_substeps;
    }

    fn measure_terrain_penetration(&self) -> f32 {
        let mut depth = 0.0_f32;
        for pair in self
            .physics
            .contact_pairs()
            .filter(|pair| pair.has_any_active_contact())
        {
            let first_body = self.physics.colliders[pair.collider1].parent().is_some();
            let second_body = self.physics.colliders[pair.collider2].parent().is_some();
            if first_body == second_body {
                continue;
            }
            for manifold in pair.solver_manifolds() {
                for contact in manifold.data.solver_contacts.iter() {
                    let [index] = contact.contact_indices();
                    if let Some(point) = manifold.points.get(index as usize) {
                        depth = depth.max(-point.dist);
                    }
                }
            }
        }
        // Voxel contact manifolds track surfaces. They can lose a fast body
        // that has traversed the thin foundation, so check the occupied
        // geometry against the foundation independently of active contacts.
        for body in &self.bodies {
            let rigid = &self.physics.bodies[body.handle];
            let pose = *rigid.position();
            let voxels = self.physics.colliders[rigid.colliders()[0]]
                .shape()
                .as_voxels()
                .unwrap();
            depth = floor_penetration(&self.terrain, voxels, pose, body.size, depth);
        }
        depth
    }

    fn report_balance(&self, report: &mut StepReport) {
        let terrain = self.terrain.stock();
        let loose = Stock::from_counts(*self.rubble.ground.material_counts());
        let flight = Stock::from_counts(*self.rubble.flight_stock());
        // The body balance includes prepared remnants that have left Rapier and
        // retain fragment ownership until their individual publication.
        let mut pending = self.body_impact_transfer.as_ref().map_or_else(Stock::default, |transfer| transfer.stock);
        if let Some(transfer) = &self.deadline_impact {
            pending.add(transfer.stock);
        }
        let mut bodies = self.body_stock;
        bodies.add(pending);
        report.initial_cells = self.initial_stock.cells;
        report.initial_mass_kg = self.initial_stock.mass_kg;
        report.terrain_cells = terrain.cells;
        report.terrain_mass_kg = terrain.mass_kg;
        report.loose_cells = loose.cells;
        report.loose_mass_kg = loose.mass_kg;
        report.body_cells = bodies.cells;
        report.body_mass_kg = bodies.mass_kg;
        report.pending_impact_cells = pending.cells;
        report.pending_impact_mass_kg = pending.mass_kg;
        report.particle_cells = flight.cells;
        report.particle_mass_kg = flight.mass_kg;
        report.direct_removed_cells_total = self.direct_removed.cells;
        report.direct_removed_mass_kg = self.direct_removed.mass_kg;
        report.implicit_lost_cells_total = self.implicit_lost.cells;
        report.implicit_lost_mass_kg = self.implicit_lost.mass_kg;
        report.unspawned_cells = self.unspawned_stock.cells;
        report.unspawned_mass_kg = self.unspawned_stock.mass_kg;
        report.material_balance = material_balance::rows(
            &self.initial_stock,
            &terrain,
            &loose,
            &bodies,
            &flight,
            &self.direct_removed,
            &self.unspawned_stock,
            &self.implicit_lost,
        );
        report.fragment_cells_total = self.fragment_cells_total;
        report.fragment_particle_cells_total = self.fragment_particle_cells_total;
    }

    fn advance_damage(&mut self, work: &mut WorkBudget, report: &mut StepReport) {
        if !self.release_queue.is_empty() {
            // Direct-edit overlap invalidation completes before this lane can run.
            let before = self.next_damage.applied.released_faces.len();
            Self::advance_damage_plans(&mut self.terrain, &mut self.next_damage, self.config.seed, work, report);
            if self.next_damage.applied.released_faces.len() != before
                && (self.damage.search.is_some() || self.damage.stability.is_some())
            {
                self.damage.restart_search();
            }
            return;
        }
        if !self.damage.pending() {
            // Proving support on the partial result of this isolated edit
            // would repeat the search once its complete geometry lands.
            if self.direct_edit_defers_topology() {
                return;
            }
            self.damage = std::mem::take(&mut self.next_damage);
        }
        if let Some(mut carry) = self.damage.enqueue_age.take() {
            let started = now_ms();
            let before = work.used();
            let visit_limit = topology_allowance(report).min(work.remaining());
            let (ready, _) = work.with_price_limit(RELEASE_AGE_CARRY_PRICE, visit_limit, |work| {
                carry.advance(&self.terrain, &mut self.damage, work)
            });
            let elapsed = now_ms() - started;
            report.work_by_kind.release.record(work.used() - before, elapsed);
            report.queue_disconnected_ms += elapsed;
            report.connectivity_work_units += work.used() - before;
            if !ready {
                self.damage.enqueue_age = Some(carry);
                return;
            }
        }
        if self.damage.enqueue.is_some() && !self.advance_enqueue(work, report) {
            return;
        }
        if self.queue_deadline_survivors(work, report) {
            return;
        }
        if !Self::advance_damage_plans(&mut self.terrain, &mut self.damage, self.config.seed, work, report) {
            return;
        }
        if !self.damage.pending() || work.remaining() == 0 {
            return;
        }
        // With no awake bodies, more visits can use the budget otherwise
        // needed for contacts. The rates remain fixed for a given state.
        let quiet = self.awake_bodies() == 0;
        let (stability_rate, connectivity_rate) = if quiet {
            match self.config.terrain {
                // Connectivity follows local slot indices when rebuilding labels.
                TerrainKind::Sprengplatz => (2, 4),
                TerrainKind::Haus => (3, 2),
                _ => (1, 1),
            }
        } else {
            (1, 1)
        };
        // Resolve the block graph first for buildings. A component without
        // any path to ground needs no center-of-mass or overhang calculation.
        let precheck = self.is_structure_scene();
        if precheck && !self.damage.stability_complete && self.damage.preliminary.is_none() {
            self.damage.preliminary = self.advance_connectivity(work, 4, report);
            if self.damage.preliminary.is_none() {
                return;
            }
            self.damage.preliminary_found_at = Some(self.step);
        }
        if let Some(result) = &mut self.damage.preliminary
            && !result.fragments.is_empty()
        {
            let detached = Connectivity {
                status: result.status,
                fragments: std::mem::take(&mut result.fragments),
                detached_cells: std::mem::take(&mut result.detached_cells),
                detached_blocks: std::mem::take(&mut result.detached_blocks),
                detached_cell_set: std::mem::take(&mut result.detached_cell_set),
                proof_steps: std::mem::take(&mut result.proof_steps),
            };
            let proven_at = self.damage.preliminary_found_at.take().unwrap();
            self.queue_disconnected(detached, proven_at, false);
            self.advance_enqueue(work, report);
            return;
        }
        if !self.damage.stability_complete {
            let search = self.damage.stability.get_or_insert_with(|| StabilitySearch::pending(self.config.seed));
            let started = now_ms();
            let before = work.used();
            let visit_limit = SEARCH_SETUP_PRICE.operations(work.remaining());
            let (prepared, _) = work.with_price_limit(STABILITY_SETUP_PRICE, visit_limit, |work| {
                work.advance_at_rate(stability_rate, |budget| search.prepare(&self.damage.applied, budget, |_| true))
            });
            let elapsed = now_ms() - started;
            report.work_by_kind.search_setup.record(work.used() - before, elapsed);
            report.search_setup_ms += elapsed;
            report.stability_work_units += work.used() - before;
            if !prepared {
                return;
            }
            let search = self.damage.stability.as_mut().unwrap();
            let start = now_ms();
            let before = work.used();
            let price = if quiet { QUIET_STABILITY_PRICE } else { STABILITY_PRICE };
            let visit_price = if quiet { WorkPrice::new(5, 4) } else { WorkPrice::new(1, 2) };
            let allowance = if quiet { work.remaining() } else { AWAKE_STABILITY_STEP_UNITS };
            let separation = work.with_allowance(allowance, |work| {
                let visit_limit = visit_price.operations(work.remaining());
                work.with_price_limit(price, visit_limit, |work| {
                    work.advance_at_rate(stability_rate, |budget| {
                        search.advance(&self.terrain, budget, self.structure_regions.as_ref())
                    })
                }).0
            });
            report.stability_work_units += work.used() - before;
            let elapsed = now_ms() - start;
            report.work_by_kind.stability.record(work.used() - before, elapsed);
            report.stability_ms += elapsed;
            let Some(separation) = separation else {
                return;
            };
            self.damage.face_batch = Some(DamageFaces {
                faces: separation.faces,
                stability: Some((separation.cells, separation.remainder)),
                ..DamageFaces::default()
            });
            if !Self::advance_damage_faces(&mut self.terrain, &mut self.damage, self.config.seed, work, report) {
                return;
            }
        }
        let result = self.damage.preliminary.take()
            .or_else(|| self.advance_connectivity(work, connectivity_rate, report));
        let Some(result) = result else { return };
        assert_ne!(result.status, Status::UnknownBoundary);
        let proven_at = self.damage.preliminary_found_at.take().unwrap_or(self.step);
        self.queue_disconnected(result, proven_at, true);
        self.advance_enqueue(work, report);
    }

    fn advance_connectivity(
        &mut self,
        work: &mut WorkBudget,
        rate: usize,
        report: &mut StepReport,
    ) -> Option<Connectivity> {
        // Empty offers still pay admission. Reserve the tighter graph lanes
        // for actual edit scanning, collider work or a committed change.
        let edits_busy = report.edit_work_units > report.edits_accepted * edits::EDIT_ADMISSION_UNITS;
        let graph_limit = if edits_busy {
            CONNECTIVITY_STEP_UNITS_WITH_EDITS
        } else {
            CONNECTIVITY_STEP_UNITS
        };
        let allowance = topology_allowance(report)
            .min(graph_limit.saturating_sub(
                CONNECTIVITY_PRICE.operations(report.work_by_kind.connectivity.units),
            ));
        let search = self.damage.search.get_or_insert_with(ConnectivitySearch::default);
        let started = now_ms();
        let before = work.used();
        let prepared = work.with_allowance(allowance, |work| {
            work.with_price(SEARCH_SETUP_PRICE, |work| {
                work.advance_at_rate(rate, |budget| search.prepare(&self.damage.applied, &self.damage.seeds, budget))
            })
        });
        report.connectivity_work_units += work.used() - before;
        let elapsed = now_ms() - started;
        report.work_by_kind.search_setup.record(work.used() - before, elapsed);
        report.search_setup_ms += elapsed;
        if !prepared {
            return None;
        }
        let started = now_ms();
        let before = work.used();
        let label_limit = if edits_busy {
            CONNECTIVITY_LABEL_OPERATIONS_WITH_EDITS
        } else {
            CONNECTIVITY_LABEL_OPERATIONS
        };
        let mut slices = ConnectivitySlices {
            labels: WorkBudget::new(
                label_limit.saturating_sub(report.connectivity_label_operations),
            ),
            members: WorkBudget::new(
                CONNECTIVITY_ORDER_OPERATIONS.saturating_sub(report.connectivity_order_operations),
            ),
            seams: WorkBudget::new(
                CONNECTIVITY_SEAM_OPERATIONS.saturating_sub(report.connectivity_seam_operations),
            ),
        };
        let allowance = topology_allowance(report)
            .min(CONNECTIVITY_PRICE.units(graph_limit).saturating_sub(report.work_by_kind.connectivity.units));
        let result = work.with_allowance(allowance, |work| {
            work.with_price(CONNECTIVITY_PRICE, |work| {
                work.advance_at_rate(rate, |budget| {
                    search.advance_at(&mut self.terrain, budget, Some(self.step), &mut slices)
                })
            })
        });
        report.connectivity_label_operations += slices.labels.used();
        report.connectivity_order_operations += slices.members.used();
        report.connectivity_seam_operations += slices.seams.used();
        report.connectivity_work_units += work.used() - before;
        let elapsed = now_ms() - started;
        report.work_by_kind.connectivity.record(work.used() - before, elapsed);
        report.connectivity_ms += elapsed;
        result
    }

    fn advance_damage_plans(
        terrain: &mut Terrain,
        damage: &mut DamageWork,
        seed: u64,
        work: &mut WorkBudget,
        report: &mut StepReport,
    ) -> bool {
        if !Self::advance_damage_faces(terrain, damage, seed, work, report) {
            return false;
        }
        while let Some(plan) = damage.plans.front_mut() {
            let start = now_ms();
            let before = work.used();
            let visit_limit = work.remaining().saturating_mul(2);
            let (faces, _) = work.with_price_limit(TERRAIN_FRACTURE_PRICE, visit_limit, |work| plan.advance(terrain, work));
            let elapsed = now_ms() - start;
            report.work_by_kind.edit.record(work.used() - before, elapsed);
            report.generate_ms += elapsed;
            let Some(released_faces) = faces else { return false };
            let queued_step = damage.plans.pop_front().unwrap().queued_step;
            damage.face_batch = Some(DamageFaces {
                faces: released_faces,
                plan_queued_step: Some(queued_step),
                ..DamageFaces::default()
            });
            if !Self::advance_damage_faces(terrain, damage, seed, work, report) {
                return false;
            }
        }
        true
    }

    fn advance_damage_faces(
        terrain: &mut Terrain,
        damage: &mut DamageWork,
        seed: u64,
        work: &mut WorkBudget,
        report: &mut StepReport,
    ) -> bool {
        let Some(batch) = &mut damage.face_batch else { return true };
        let started = now_ms();
        let before = work.used();
        while let Some(&face) = batch.faces.get(batch.cursor) {
            if !work.try_charge(1) {
                break;
            }
            batch.cursor += 1;
            if terrain.release_face(face) {
                damage.applied.released_faces.push(face);
                batch.applied = true;
            }
        }
        let elapsed = now_ms() - started;
        report.apply_ms += elapsed;
        if batch.stability.is_some() {
            report.stability_work_units += work.used() - before;
            report.work_by_kind.stability.record(work.used() - before, elapsed);
        } else {
            report.work_by_kind.edit.record(work.used() - before, elapsed);
        }
        if batch.cursor < batch.faces.len() {
            return false;
        }
        let batch = damage.face_batch.take().unwrap();
        if let Some(since) = batch.plan_queued_step {
            report.fracture_plans_completed += 1;
            report.completed_plan_age_steps = report.completed_plan_age_steps
                .max(report.step.saturating_sub(since));
        }
        if let Some((cells, remainder)) = batch.stability {
            report.stability_passes_completed += 1;
            report.stability_released_cells += cells;
            if batch.applied {
                damage.preliminary = None;
                damage.preliminary_found_at = None;
                damage.search = None;
            }
            let recheck = batch.applied && !remainder.is_empty();
            damage.stability_complete = !recheck;
            damage.stability = recheck.then(|| StabilitySearch::from_seeds(remainder, seed));
            return !recheck;
        }
        true
    }

    fn queue_disconnected(&mut self, result: Connectivity, proven_at: u64, final_search: bool) {
        self.damage.enqueue = Some(EnqueueFragments::new(
            result, proven_at, self.edit_centers.len(), final_search,
        ));
    }

    fn advance_enqueue(&mut self, work: &mut WorkBudget, report: &mut StepReport) -> bool {
        let started = now_ms();
        let before = work.used();
        let oldest = self.oldest_detached_step().unwrap_or(self.step);
        let enqueue = self.damage.enqueue.as_mut().unwrap();
        let mut visits = EnqueueVisits::default();
        if self.step - oldest >= DEADLINE_SERVICE_AGE {
            // Age remains the primary order. Squared distance is optional when
            // its member × edit-center scan would postpone material transfer.
            enqueue.center_count = 0;
        }
        let ready = work.with_allowance(topology_allowance(report), |work| {
            enqueue.advance(
                &self.damage.waiting_since,
                &self.edit_centers[..enqueue.center_count],
                &self.next_damage.affected_blocks,
                work,
                &mut visits,
            )
        });
        let elapsed = now_ms() - started;
        report.enqueue_member_visits += visits.members;
        report.enqueue_geometry_visits += visits.geometry;
        report.enqueue_order_visits += visits.ordering;
        report.enqueue_distance_visits += visits.distance;
        report.work_by_kind.release.record(work.used() - before, elapsed);
        report.queue_disconnected_ms += elapsed;
        report.connectivity_work_units += work.used() - before;
        if !ready {
            return false;
        }
        let enqueue = self.damage.enqueue.take().unwrap();
        let queued = !enqueue.ready.is_empty();
        if queued {
            self.queued_blocks = enqueue.blocks;
            self.queued_partition_exact = true;
            self.queued_detached_cells = enqueue.detached_cells;
            self.queued_detached_ages = enqueue.ages;
            self.queued_detached_members = enqueue.cells;
            self.release_queue = enqueue.ready;
            self.damage.waiting_since.clear();
            self.damage.waiting_removed.clear();
            self.damage.waiting_order.clear();
            self.damage.waiting_blocks.clear();
            self.damage.waiting_cells.clear();
            self.damage.oldest_waiting_since = None;
            if enqueue.overlaps_next_damage {
                self.start_release_invalidation();
            }
            self.first_release_pending = true;
        }
        if enqueue.final_search {
            self.damage = DamageWork::default();
            if !queued && !self.next_damage.pending() && self.active_edit.is_none() {
                self.impulses.clear();
                self.edit_centers.clear();
                self.structure_launch = None;
            }
            return false;
        }
        if queued {
            // After handoff, terrain release may evict and relabel these blocks.
            // The follow-up standing pass reads current cells instead.
            self.damage.search = None;
        }
        !queued
    }

    fn prefer_deadline_release(&self, age: u64, pending_parts: usize) -> bool {
        age >= DEADLINE_FALLBACK_AGE
            || (age >= DEADLINE_SERVICE_AGE && pending_parts > RELEASE_BACKLOG_TARGET)
    }

    fn oldest_detached_step(&self) -> Option<u64> {
        self.oldest_release_step().into_iter()
            .chain(self.damage.detached_waiting().1)
            .chain(self.next_damage.detached_waiting().1)
            .min()
    }

    fn queue_deadline_survivors(&mut self, work: &mut WorkBudget, report: &mut StepReport) -> bool {
        if self.damage.search.as_ref().is_some_and(ConnectivitySearch::materializing_detached_walk) {
            return false;
        }
        let start = now_ms();
        let before = work.used();
        let use_next = self.next_damage.oldest_waiting_since.is_some_and(|next| {
            self.damage.oldest_waiting_since.is_none_or(|current| next < current)
        });
        let damage = if use_next { &mut self.next_damage } else { &mut self.damage };
        let cutoff = self.step.saturating_sub(DEADLINE_SERVICE_AGE);
        // The carried members were already proved disconnected. Removals can
        // split them again, so publish material parcels instead of new bodies.
        for _ in 0..24 {
            let Some(&(since, block, _)) = damage.waiting_order.first() else { break };
            if self.step < DEADLINE_SERVICE_AGE || since > cutoff {
                break;
            }
            let mut members = Vec::new();
            for _ in 0..LARGE_FALLBACK_CELLS {
                let Some(&(age, key, [z, y, x])) = damage.waiting_order.first() else { break };
                if age != since || key != block || !work.try_charge(1) {
                    break;
                }
                let cell = Cell([x, y, z]);
                damage.take_waiting_cell(since, cell);
                if let Some(material_id) = self.terrain.material_at(cell) {
                    members.push(Voxel { cell, material_id });
                }
            }
            if members.is_empty() {
                break;
            }
            self.queued_blocks.insert(block);
            self.queued_partition_exact = false;
            self.queued_detached_cells += members.len();
            *self.queued_detached_ages.entry(since).or_default() += 1;
            self.queued_detached_members.extend(members.iter().map(|voxel| voxel.cell));
            self.release_queue.push_back(QueuedFragment {
                members,
                detached_step: since,
                distance_squared: 0,
                overload_started: true,
                geometry: None,
            });
        }
        let elapsed = now_ms() - start;
        report.queue_disconnected_ms += elapsed;
        report.connectivity_work_units += work.used() - before;
        report.work_by_kind.release.record(work.used() - before, elapsed);
        if !self.release_queue.is_empty() {
            self.damage.restart_search();
        }
        !self.release_queue.is_empty()
    }

    fn release_fragments(&mut self, work: &mut WorkBudget, report: &mut StepReport) {
        let started = now_ms();
        let before = work.used();
        let prior = report.work_by_kind.total();
        self.advance_release_fragments(work, report);
        let nested = report.work_by_kind.total().since(prior);
        report.work_by_kind.release.record_exclusive(work.used() - before, now_ms() - started, nested);
    }

    fn advance_release_fragments(&mut self, work: &mut WorkBudget, report: &mut StepReport) {
        let start = now_ms();
        let mut batch = Vec::new();
        let oldest_age = self.oldest_detached_step().map_or(0, |since| self.step - since);
        let deadline_blocked = oldest_age >= DEADLINE_FALLBACK_AGE;
        let awake_at_start = self.awake_for_admission();
        let reserved_slots = (self.limits.active_limit / 4).max(1);
        let pressure_threshold = self.limits.active_limit.saturating_sub(reserved_slots).max(1);
        let mut admitted_bodies = 0;
        let mut rebuild = BTreeSet::new();
        let mut load = self.release_physics_load(awake_at_start);
        let mut reserved_collider_units = 0;
        while let Some(first) = self.release_queue.front() {
            let awake = awake_at_start + admitted_bodies;
            let at_limit = awake >= self.limits.active_limit;
            let large = first.members.len() > LARGE_FALLBACK_CELLS;
            let wait_limit = if large {
                LARGE_FALLBACK_WAIT_STEPS
            } else {
                MAX_ATTACHED_WAIT_STEPS
            };
            let fragment = first;
            let waited_steps = self.step - fragment.detached_step;
            let wants_body = fragment.members.len() >= self.limits.particle_threshold;
            // Hold headroom for coherent pieces once a release backlog persists.
            let reserve_for_large = !large && oldest_age >= RELEASE_PRESSURE_AGE
                && awake >= pressure_threshold;
            // A large piece can still become a body when there is an actual slot
            // and its own age leaves time before the fallback deadline.
            let large_has_slot = large && !at_limit && waited_steps < DEADLINE_FALLBACK_AGE;
            let overload_particle = fragment.overload_started
                || (wants_body && (reserve_for_large
                    || (!large_has_slot && (deadline_blocked
                        || self.prefer_deadline_release(waited_steps, self.release_queue.len())))
                    || (at_limit && waited_steps >= wait_limit)));
            let makes_body = wants_body && !overload_particle;
            if makes_body && at_limit {
                break;
            }
            let member_start = if overload_particle {
                // A corner cell can affect four collider blocks in addition to stock and output.
                let packet_limit = (work.limit().saturating_sub(RELEASE_COMMIT_UNITS) / 6)
                    .clamp(1, LARGE_FALLBACK_CELLS);
                fragment.members.len().saturating_sub(packet_limit)
            } else {
                0
            };
            let release_members = &fragment.members[member_start..];
            let batch_limit = self.release_batch_limit();
            if makes_body && admitted_bodies >= batch_limit {
                break;
            }
            let local_packets = overload_particle && (large || fragment.overload_started);
            let packet = ReleasePacket { member_start, makes_body, overload_particle, local_packets };
            #[cfg(test)]
            let large_source = fragment.members.len() > LARGE_FALLBACK_CELLS;
            let planning_start = now_ms();
            let planning_before = work.used();
            let planning_units = release_planning_units(makes_body, release_members.len());
            if self.large_release.as_ref().is_some_and(|plan| plan.packet == packet)
                || (makes_body && fragment.members.len() >= STAGED_RELEASE_CELLS)
                || work.limit() < STAGED_COLLIDER_BLOCK_UNITS
                || planning_units > work.remaining() - reserved_collider_units
            {
                if !batch.is_empty() {
                    break;
                }
                self.advance_large_release(packet, work, report);
                report.release_ms = now_ms() - start;
                return;
            }
            work.charge(planning_units);
            let mut fragment_blocks = BTreeSet::new();
            for voxel in release_members {
                self.collect_collider_blocks(voxel.cell, &mut fragment_blocks);
            }
            let additional_blocks = fragment_blocks.difference(&rebuild).count();
            // New contacts grow with the current awake set. The block cost
            // also includes neighbors whose voxel faces have to be rejoined.
            let fragment_units = release_work_charge(makes_body, release_members.len(), 0)
                + release_members.len() * usize::from(local_packets);
            let next_collider_units = reserved_collider_units + additional_blocks * COLLIDER_BLOCK_UNITS;
            let faces = if makes_body {
                release_contact_faces(&self.terrain, &fragment.members)
            } else {
                0
            };
            report.work_by_kind.body_planning.record(work.used() - planning_before, now_ms() - planning_start);
            if makes_body {
                let forecast = load.with_new_body(faces);
                report.release_predicted_physics_units = forecast;
                if !self.is_structure_scene()
                    && load.awake > 0
                    && forecast + release_load_allowance(awake, release_members.len(), additional_blocks)
                        > RELEASE_STEP_LOAD_LIMIT
                    && (waited_steps < MAX_FORECAST_WAIT_STEPS || admitted_bodies > 0)
                {
                    report.release_deferred_steps += 1;
                    break;
                }
            }
            if fragment_units + next_collider_units > work.remaining() {
                if batch.is_empty() {
                    self.advance_large_release(packet, work, report);
                    report.release_ms = now_ms() - start;
                    return;
                }
                break;
            }
            work.charge(fragment_units);
            reserved_collider_units = next_collider_units;
            rebuild.append(&mut fragment_blocks);
            admitted_bodies += usize::from(makes_body);
            if makes_body {
                load.admit(faces);
            }
            let members = self.take_release_packet(packet);
            #[cfg(test)]
            report.measure_terrain_release(packet, large_source, members.len());
            self.large_release = None;
            let formation_start = now_ms();
            let velocity = if overload_particle { Vector::ZERO } else { fragment_velocity(&members, &self.impulses) };
            let body = makes_body.then(|| {
                let mut body = PreparedFragment::new(&members);
                for voxel in &members {
                    collect_inner_faces(
                        &self.terrain,
                        &members,
                        voxel.cell,
                        &mut body.released_faces,
                    );
                }
                body
            });
            if makes_body {
                report.work_by_kind.body_formation.record(SMALL_BODY_FORMATION_PRICE.units(members.len()), now_ms() - formation_start);
            }
            batch.push(Release {
                members,
                body,
                velocity,
                waited_steps,
                overload_particle,
                local_packets,
            });
        }
        let after_prepare = now_ms();
        report.formation_ms += after_prepare - start;
        for voxel in batch.iter().flat_map(|release| &release.members) {
            assert!(self.terrain.remove(voxel.cell));
            self.rubble.ground.terrain_changed(voxel.cell);
        }
        let collider_started = now_ms();
        let collider_before = work.used();
        self.dirty_blocks.extend(
            batch
                .iter()
                .flat_map(|release| release.members.iter().map(|voxel| voxel.cell.block())),
        );
        if !batch.is_empty() {
            let mut removed = cells_by_block(
                batch
                    .iter()
                    .flat_map(|release| release.members.iter().map(|voxel| voxel.cell)),
            );
            let shapes = rebuild
                .into_iter()
                .map(|key| {
                    let mut removed = removed.remove(&key).unwrap_or_default();
                    removed.sort_unstable();
                    let revision = self.terrain_block_revision(key);
                    let shape = match self.release_collider_previews.remove(&key) {
                        Some(preview) if preview.matches(revision, &removed) => {
                            work.charge(PREVIEW_COLLIDER_INSTALL_UNITS);
                            report.release_prepared_blocks += 1;
                            preview.shape
                        }
                        _ => {
                            work.charge(COLLIDER_BLOCK_UNITS);
                            terrain_shape(&self.terrain, key)
                        }
                    };
                    (key, shape)
                })
                .collect();
            self.install_terrain_colliders(shapes);
        }
        let elapsed = now_ms() - collider_started;
        report.work_by_kind.collider_build.record(work.used() - collider_before, elapsed);
        report.release_collider_ms += elapsed;
        for release in batch {
            self.release_wait.record(release.waited_steps);
            self.fragment_cells_total += release.members.len();
            report.overload_particle_fragments += usize::from(release.overload_particle);
            if release.overload_particle {
                report.overload_particle_cells += release.members.len();
            }
            if let Some(body) = release.body {
                let pose = Pose::from_translation(local_meters(body.origin, WORLD_ORIGIN));
                self.insert_fragment(body, release.members, pose, release.velocity);
                report.new_bodies += 1;
                report.released_bodies += 1;
                self.first_release_pending = false;
            } else {
                self.fragment_particle_cells_total += release.members.len();
                if release.local_packets {
                    self.publish_overload_packets(&release.members, WORLD_ORIGIN, Pose::IDENTITY, report);
                } else {
                    self.publish_particle(
                        &release.members, WORLD_ORIGIN, Pose::IDENTITY, |_| release.velocity, report,
                    );
                }
            }
        }
        self.finish_release_batch();
        report.rapier_transfer_ms += now_ms() - after_prepare;
        report.release_ms = now_ms() - start;
    }

    fn finish_release_batch(&mut self) {
        if self.release_queue.is_empty() {
            self.queued_blocks.clear();
            self.queued_partition_exact = true;
            self.queued_detached_members.clear();
            if self.active_edit.is_none() && !self.next_damage.pending() && !self.damage.pending()
            {
                self.impulses.clear();
                self.edit_centers.clear();
                self.structure_launch = None;
            }
        }
    }

    fn take_release_packet(&mut self, packet: ReleasePacket) -> Vec<Voxel> {
        let released = if packet.member_start == 0 {
            let fragment = self.release_queue.pop_front().unwrap();
            untrack_release_age(&mut self.queued_detached_ages, fragment.detached_step);
            fragment.members
        } else {
            let fragment = self.release_queue.front_mut().unwrap();
            fragment.overload_started = true;
            self.queued_partition_exact = false;
            fragment.members.split_off(packet.member_start)
        };
        self.queued_detached_cells -= released.len();
        for voxel in &released {
            self.queued_detached_members.remove(&voxel.cell);
        }
        released
    }

    #[cfg(any(test, target_arch = "wasm32"))]
    fn queue_fixture(&mut self, fragment: QueuedFragment) {
        self.queued_detached_cells += fragment.members.len();
        *self.queued_detached_ages.entry(fragment.detached_step).or_default() += 1;
        self.queued_detached_members.extend(fragment.members.iter().map(|voxel| voxel.cell));
        self.release_queue.push_back(fragment);
    }

    fn minimum_release_work(&self, step_limit: usize) -> usize {
        let (Some(plan), Some(fragment), None) = (
            &self.large_release,
            self.release_queue.front(),
            &self.release_invalidation,
        ) else {
            return 0;
        };
        if plan.packet.makes_body && self.awake_for_admission() >= self.limits.active_limit {
            return 0;
        }
        let cells = fragment.members.len() - plan.packet.member_start;
        let formed = plan.formation.as_ref().map_or_else(
            || plan.next_particle_cell == cells,
            |formation| formation.next_inertia == cells,
        );
        if !formed {
            1
        } else if !plan.blocks.is_empty() {
            if plan.shape_work.is_some() || step_limit < STAGED_COLLIDER_BLOCK_UNITS {
                COLLIDER_CHUNK_UNITS
            } else {
                STAGED_COLLIDER_BLOCK_UNITS
            }
        } else if !plan.pending_seams.is_empty() {
            if plan.pending_seams.first().is_some_and(|key| plan.terrain_shapes[key].is_none()) {
                collider_work::COLLIDER_EMPTY_SEAM_UNITS
            } else if plan.seam_work.is_some() || step_limit < STAGED_COLLIDER_BLOCK_UNITS {
                COLLIDER_CHUNK_UNITS
            } else {
                STAGED_COLLIDER_BLOCK_UNITS
            }
        } else {
            let commit = plan.commit_units(cells);
            if commit > step_limit { 1 } else { commit }
        }
    }

    fn advance_large_release(
        &mut self,
        packet: ReleasePacket,
        work: &mut WorkBudget,
        report: &mut StepReport,
    ) {
        if work.remaining() == 0 {
            return;
        }
        let started = now_ms();
        let before = work.used();
        let queued = self.release_queue.front().unwrap();
        let members = &queued.members[packet.member_start..];
        let waited_steps = self.step - queued.detached_step;
        let track_materials = self.terrain.tracks_material_changes();
        let mut plan = self.large_release.take()
            .filter(|plan| plan.packet == packet)
            .unwrap_or_else(|| {
                let mut plan = LargeRelease::new(packet, members[0].cell, members.len(), track_materials);
                if let (Some(formation), Some(geometry)) = (&mut plan.formation, queued.geometry) {
                    formation.use_prepared_mass(geometry, members.len());
                }
                plan
            });
        let mut record_cell = |voxel: &Voxel| {
            let key = voxel.cell.block();
            plan.blocks.insert(key);
            plan.removed_by_block.entry(key).or_default().push(voxel.cell);
            for neighbor in collider_seam_neighbors(voxel.cell) {
                let key = neighbor.block();
                plan.boundary_blocks.insert(key);
                if self.terrain.contains(neighbor) {
                    plan.blocks.insert(key);
                }
            }
        };
        let formed = if let Some(formation) = &mut plan.formation {
            let rate = if formation.mass_ready && self.bodies.is_empty() {
                4
            } else if formation.mass_ready && members.len() < LARGE_STRUCTURE_CELLS
                && self.awake_for_admission() < 8
            {
                2
            } else {
                1
            };
            work.advance_at_rate(rate, |slice| {
                formation.advance(members, slice, RELEASE_FORMATION_FACTOR, |voxel, faces| {
                    record_cell(voxel);
                    collect_inner_faces(&self.terrain, members, voxel.cell, faces);
                })
            })
        } else {
            while let Some(voxel) = members.get(plan.next_particle_cell) {
                if !work.try_charge(1) {
                    break;
                }
                record_cell(voxel);
                plan.next_particle_cell += 1;
            }
            plan.next_particle_cell == members.len()
        };
        let elapsed = now_ms() - started;
        if plan.formation.is_some() {
            report.work_by_kind.body_formation.record(work.used() - before, elapsed);
        } else {
            report.work_by_kind.body_planning.record(work.used() - before, elapsed);
        }
        report.formation_ms += elapsed;
        if !formed {
            self.large_release = Some(plan);
            return;
        }
        let prepare_started = now_ms();
        let prepare_before = work.used();
        while let Some(key) = plan.shape_work.as_ref().map(|(key, _)| *key)
            .or_else(|| plan.blocks.first().copied())
        {
            let Some((shape, change)) = self.prepare_release_shape(&mut plan, key, work) else {
                self.large_release = Some(plan);
                let elapsed = now_ms() - prepare_started;
                report.work_by_kind.collider_build.record(work.used() - prepare_before, elapsed);
                report.release_prepare_ms += elapsed;
                return;
            };
            plan.blocks.remove(&key);
            if let Some(change) = change {
                plan.terrain_changes.insert(key, change);
            }
            plan.terrain_shapes.insert(key, shape);
            plan.pending_seams.insert(key);
        }
        while let Some(key) = plan.seam_work.as_ref().map(|(key, _)| *key)
            .or_else(|| plan.pending_seams.first().copied())
        {
            let mut seam = plan.seam_work.take().map(|(_, seam)| seam).unwrap_or_default();
            let Some(shape) = seam.advance(self, key, &plan.terrain_shapes, work) else {
                if seam.started() {
                    plan.seam_work = Some((key, seam));
                }
                self.large_release = Some(plan);
                let elapsed = now_ms() - prepare_started;
                report.work_by_kind.collider_build.record(work.used() - prepare_before, elapsed);
                report.release_prepare_ms += elapsed;
                return;
            };
            plan.pending_seams.remove(&key);
            plan.joined_shapes.insert(key, shape);
        }
        let elapsed = now_ms() - prepare_started;
        report.work_by_kind.collider_build.record(work.used() - prepare_before, elapsed);
        report.release_prepare_ms += elapsed;
        let commit_units = plan.commit_units(members.len());
        let configured_units = (self.limits.work_budget_ms * 1_000.0).round() as usize;
        if packet.makes_body
            && commit_units > configured_units
            && waited_steps >= LARGE_FALLBACK_WAIT_STEPS
        {
            // Even a full step cannot activate this many affected blocks atomically.
            self.release_queue.front_mut().unwrap().overload_started = true;
            report.release_deferred_steps += 1;
            return;
        }
        if work.remaining() < commit_units {
            self.large_release = Some(plan);
            report.release_deferred_steps += 1;
            return;
        }
        // A nearby edit can change the support role of a column above its own collider.
        for (&key, change) in &plan.terrain_changes {
            if !self.terrain.release_block_current(change) {
                plan.blocks.insert(key);
            }
        }
        if !plan.blocks.is_empty() {
            self.large_release = Some(plan);
            return;
        }
        work.charge(commit_units);
        let commit_started = now_ms();
        #[cfg(test)]
        let large_source = queued.members.len() > LARGE_FALLBACK_CELLS;
        let members = self.take_release_packet(packet);
        #[cfg(test)]
        report.measure_terrain_release(packet, large_source, members.len());
        for (key, change) in plan.terrain_changes {
            self.terrain.commit_release_block(change);
            self.dirty_blocks.insert(key);
        }
        if packet.makes_body {
            self.rubble.ground.terrain_removed_blocks(plan.removed_by_block);
        } else {
            for voxel in &members {
                self.rubble.ground.terrain_changed(voxel.cell);
            }
        }
        self.terrain_revision += 1;
        for (key, shape) in plan.joined_shapes {
            self.set_terrain_collider(key, shape);
            report.release_prepared_blocks += 1;
        }
        report.release_collider_ms += now_ms() - commit_started;
        self.release_wait.record(waited_steps);
        self.fragment_cells_total += members.len();
        if !packet.makes_body {
            if packet.overload_particle {
                report.overload_particle_fragments += 1;
                report.overload_particle_cells += members.len();
            }
            self.fragment_particle_cells_total += members.len();
            if packet.local_packets {
                self.publish_overload_packets(&members, WORLD_ORIGIN, Pose::IDENTITY, report);
            } else {
                let velocity = if packet.overload_particle { Vector::ZERO } else { fragment_velocity(&members, &self.impulses) };
                self.publish_particle(&members, WORLD_ORIGIN, Pose::IDENTITY, |_| velocity, report);
            }
            self.finish_release_batch();
            report.rapier_transfer_ms += now_ms() - commit_started;
            return;
        }
        let (body, body_cells, body_materials) = plan.formation.unwrap().finish();
        let pose = Pose::from_translation(local_meters(body.origin, WORLD_ORIGIN));
        let velocity = velocity_at_center(
            pose.translation + Vector::from_array(body.mass.center.map(|m| m as f32)),
            &self.impulses,
        );
        let body_count = members.len();
        let handle = self.insert_prepared_fragment(
            body, members, body_cells, body_materials, pose, velocity,
        );
        if body_count >= LARGE_STRUCTURE_CELLS {
            self.launch_released_structure(handle, pose);
        }
        self.first_release_pending = false;
        self.finish_release_batch();
        report.new_bodies += 1;
        report.released_bodies += 1;
        report.rapier_transfer_ms += now_ms() - commit_started;
    }

    fn prepare_release_shape(
        &self,
        plan: &mut LargeRelease,
        key: Cell,
        work: &mut WorkBudget,
    ) -> Option<(Option<SharedShape>, Option<ReleasedBlock>)> {
        let removed = plan.removed_by_block.get(&key);
        let mut partial = plan.shape_work.take().map(|(_, progress)| progress).unwrap_or_default();
        if partial.terrain.as_ref().is_some_and(|change| !self.terrain.release_block_current(change)) {
            partial = ReleaseBlockWork::default();
        }
        if !partial.collider.started() && work.limit() >= STAGED_COLLIDER_BLOCK_UNITS {
            if !work.try_charge(STAGED_COLLIDER_BLOCK_UNITS) {
                return None;
            }
            return Some(if let Some(removed) = removed {
                let change = self.terrain.prepare_release_block(key, removed);
                (terrain_shape_from_cells(key, change.cells()), Some(change))
            } else {
                (terrain_shape(&self.terrain, key), None)
            });
        }
        let result = partial.collider.advance(key, |range| {
            if let Some(removed) = removed {
                let change = partial.terrain.get_or_insert_with(|| self.terrain.begin_release_block(key));
                partial.removed_cursor += change.remove_before(&removed[partial.removed_cursor..], range.end);
                change.cells_in(range).collect()
            } else {
                self.terrain.block_cells_in(key, range).collect()
            }
        }, &[], work);
        if let Some(shape) = result {
            debug_assert_eq!(partial.removed_cursor, removed.map_or(0, Vec::len));
            Some((shape, partial.terrain))
        } else {
            if partial.collider.started() {
                plan.shape_work = Some((key, partial));
            }
            None
        }
    }

    fn launch_released_structure(&mut self, handle: RigidBodyHandle, pose: Pose) {
        if let Some(blast) = self.structure_launch.take()
            && blast.base_velocity > 0.0
        {
            let rigid = &mut self.physics.bodies[handle];
            rigid.recompute_mass_properties_from_colliders(&self.physics.colliders);
            let foot = Vector::new(
                blast.center.0[0] as f32 * CELL_SIZE,
                pose.translation.y + CELL_SIZE * 0.5,
                blast.center.0[2] as f32 * CELL_SIZE,
            );
            rigid.apply_impulse_at_point(
                Vector::X * (rigid.mass() * blast.base_velocity), foot, true,
            );
        }
    }

    fn terrain_block_revision(&self, key: Cell) -> u64 {
        self.terrain_block_revisions.get(&key).copied().unwrap_or(0)
    }

    fn record_retirement_revision_change(
        &mut self,
        kind: retirement::ReadKind,
        block: Cell,
        revision: u64,
    ) {
        if let Some(batch) = &mut self.retirement_batch {
            batch.record_revision_change(kind, block, revision);
        }
    }

    fn record_retirement_body_change(
        &mut self,
        body_id: u32,
        before: Pose,
        after: Pose,
        size: Vector,
    ) {
        let Some(batch) = &mut self.retirement_batch else { return; };
        let revision = self.body_revision.saturating_add(1);
        let (min_cell, max_cell) = body_change_cells(before, after, size);
        batch.record_body_cells(body_id, min_cell, max_cell, revision);
    }

    fn release_batch_limit(&self) -> usize {
        if self.first_release_pending {
            // Dense landscape colliders need a smaller first batch while Rapier builds contact pairs.
            if self.is_structure_scene() { 2 } else { 1 }
        } else if self.is_structure_scene() {
            RELEASE_BODIES_PER_STEP
        } else {
            LOW_LOAD_RELEASE_BODIES_PER_STEP
        }
    }

    fn release_physics_load(&self, awake: usize) -> ReleasePhysicsLoad {
        ReleasePhysicsLoad {
            awake,
            substeps: self.previous_physics_substeps,
            contact_points: self.previous_awake_contact_points,
            admitted_faces: 0,
        }
    }

    fn prepare_queued_release_colliders(&mut self, work: &mut WorkBudget, report: &mut StepReport) {
        if self.release_queue.is_empty() {
            self.release_collider_previews.clear();
            return;
        }
        let block_cost = STAGED_COLLIDER_BLOCK_UNITS;
        if work.remaining() < block_cost || self.large_release.is_some() {
            return;
        }
        let start = now_ms();
        let before = work.used();
        let already_awake = self.awake_for_admission();
        let mut admitted = 0;
        let mut next_step = WorkBudget::new(work.limit());
        let mut blocks = BTreeSet::new();
        let mut selected = Vec::new();
        let batch_limit = self.release_batch_limit();
        let mut load = self.release_physics_load(already_awake);
        for fragment in self.release_queue.iter().take(64) {
            if fragment.members.len() >= STAGED_RELEASE_CELLS || fragment.overload_started {
                break;
            }
            let makes_body = fragment.members.len() >= self.limits.particle_threshold;
            if makes_body
                && (admitted == batch_limit || already_awake + admitted >= self.limits.active_limit)
            {
                break;
            }
            if !work.try_charge(release_planning_units(makes_body, fragment.members.len())) {
                break;
            }
            let mut fragment_blocks = BTreeSet::new();
            for voxel in &fragment.members {
                self.collect_collider_blocks(voxel.cell, &mut fragment_blocks);
            }
            let additional_blocks = fragment_blocks.difference(&blocks).count();
            let charge = release_work_charge(makes_body, fragment.members.len(), additional_blocks);
            if makes_body {
                let faces = release_contact_faces(&self.terrain, &fragment.members);
                if !self.is_structure_scene()
                    && load.awake > 0
                    && load.with_new_body(faces)
                        + release_load_allowance(already_awake + admitted, fragment.members.len(), additional_blocks)
                        > RELEASE_STEP_LOAD_LIMIT
                    && (self.step + 1 - fragment.detached_step < MAX_FORECAST_WAIT_STEPS
                        || admitted > 0)
                {
                    break;
                }
                load.admit(faces);
            }
            if !next_step.try_charge(charge) && !selected.is_empty() {
                break;
            }
            blocks.append(&mut fragment_blocks);
            selected.push(fragment);
            admitted += usize::from(makes_body);
        }
        let mut removed = cells_by_block(
            selected
                .into_iter()
                .flat_map(|fragment| fragment.members.iter().map(|voxel| voxel.cell)),
        );
        self.release_collider_previews
            .retain(|key, _| blocks.contains(key));
        let collider_started = now_ms();
        let collider_before = work.used();
        report.work_by_kind.body_planning.record(collider_before - before, collider_started - start);
        for key in blocks {
            let mut removed = removed.remove(&key).unwrap_or_default();
            removed.sort_unstable();
            let revision = self.terrain_block_revision(key);
            if self
                .release_collider_previews
                .get(&key)
                .is_some_and(|shape| shape.matches(revision, &removed))
            {
                continue;
            }
            if !work.try_charge(block_cost) {
                break;
            }
            let shape = terrain_shape_from_cells(
                key,
                self.terrain
                    .block_cells(key)
                    .filter(|cell| removed.binary_search(cell).is_err()),
            );
            self.release_collider_previews.insert(
                key,
                ReleaseColliderPreview {
                    revision,
                    removed,
                    shape,
                },
            );
        }
        let finished = now_ms();
        report.work_by_kind.collider_build.record(work.used() - collider_before, finished - collider_started);
        report.release_prepare_ms += finished - start;
    }

    fn awake_bodies(&self) -> usize {
        self.bodies
            .iter()
            .filter(|body| !self.physics.bodies[body.handle].is_sleeping())
            .count()
    }

    fn awake_for_admission(&self) -> usize {
        self.awake_bodies() + self.body_impact_transfer.as_ref().map_or(0, |transfer| transfer.bodies_remaining)
    }

    fn retire_escaped_debris(&mut self, work: &mut WorkBudget, report: &mut StepReport) {
        for _ in 0..MAX_ESCAPED_DEBRIS_PER_STEP {
            let Some(index) = self.next_escaped_body(work) else {
                break;
            };
            let body = &self.bodies[index];
            let pose = *self.physics.bodies[body.handle].position();
            let job = self.escaped_loss.get_or_insert_with(|| EscapedLoss {
                body_id: body.id,
                body_index: index,
                next_cell: 0,
                pose,
                centers: Default::default(),
            });
            while job.next_cell < body.members.len() {
                if !work.try_charge(1) {
                    return;
                }
                let end = (job.next_cell + 16).min(body.members.len());
                for voxel in &body.members[job.next_cell..end] {
                    let center = job.pose * (local_meters(voxel.cell, body.origin) + Vector::splat(0.5 * CELL_SIZE));
                    let reason = usize::from(!self.floor_columns.contains_position(center));
                    job.centers[reason].add_voxel(voxel, body.origin);
                }
                job.next_cell = end;
            }
            if !work.try_charge(1) {
                return;
            }
            let job = self.escaped_loss.take().unwrap();
            let body = self.bodies.swap_remove(index);
            self.escaped_scan = index;
            self.remove_fragment(&body);
            for (reason, centers) in job.centers.into_iter().enumerate() {
                let reason = if reason == 0 {
                    ImplicitLossReason::BelowFloor
                } else {
                    ImplicitLossReason::OutsideWorldSide
                };
                self.record_implicit_groups(body.id, centers.into_world(job.pose), reason, report);
            }
            report.escaped_debris_bodies += 1;
            report.escaped_debris_cells += body.members.len();
        }
    }

    fn next_escaped_body(&mut self, work: &mut WorkBudget) -> Option<usize> {
        let below_floor = |body: &FragmentBody| {
            let rigid = &self.physics.bodies[body.handle];
            let pose = *rigid.position();
            pose.translation.y < -1.0
                && rigid.linvel().y < 0.0
                && box_envelope(pose, body.size).1.y < -1.0
        };
        if let Some(job) = &self.escaped_loss {
            if self.bodies.get(job.body_index).is_some_and(|body| body.id == job.body_id && below_floor(body)) {
                return Some(job.body_index);
            }
            self.escaped_loss = None;
        }
        let len = self.bodies.len();
        let mut checked = 0;
        while checked < len && work.try_charge(1) {
            for _ in 0..(len - checked).min(16) {
                let index = self.escaped_scan % len;
                self.escaped_scan = index + 1;
                checked += 1;
                if below_floor(&self.bodies[index]) {
                    return Some(index);
                }
            }
        }
        None
    }

    fn publish_particle(
        &mut self,
        members: &[Voxel],
        origin: Cell,
        pose: Pose,
        velocity_at: impl Fn(Vector) -> Vector,
        report: &mut StepReport,
    ) {
        let groups = members
            .chunks(LARGE_FALLBACK_CELLS)
            .flat_map(|chunk| material_centers(chunk, origin, pose));
        for (material_id, cell_count, center) in groups {
            self.record_particle(material_id, cell_count, center, velocity_at(center), report);
        }
    }

    fn publish_overload_packets(&mut self, members: &[Voxel], origin: Cell, pose: Pose, report: &mut StepReport) {
        for (material_id, count, position) in local_particle_groups(members, origin, pose) {
            self.record_particle(material_id, count, position, Vector::ZERO, report);
        }
    }

    fn record_particle(
        &mut self,
        material_id: u8,
        cell_count: u32,
        position: Vector,
        velocity: Vector,
        report: &mut StepReport,
    ) {
        self.rubble.launch(material_id, cell_count, position.to_array(), velocity.to_array(),
            self.physics.integration_parameters.dt, self.step);
        let particle = Particle {
            position: position.to_array(),
            velocity: velocity.to_array(),
            cell_count,
            material_id,
        };
        self.particle_history.bytes(&self.step.to_le_bytes());
        self.particle_history.bytes(&particle.cell_count.to_le_bytes());
        self.particle_history.bytes(&[particle.material_id]);
        for value in particle.position.into_iter().chain(particle.velocity) {
            self.particle_history.bytes(&value.to_le_bytes());
        }
        self.particles.push(particle);
        self.particle_stock.add(Stock::from_material(material_id, cell_count as usize));
        report.particles += 1;
    }

    fn record_implicit_groups(
        &mut self,
        body_id: u32,
        groups: impl Iterator<Item = (u8, u32, Vector)>,
        reason: ImplicitLossReason,
        report: &mut StepReport,
    ) -> Stock {
        let mut lost = Stock::default();
        for (material_id, cell_count, position) in groups {
            let material = Stock::from_material(material_id, cell_count as usize);
            lost.add(material);
            report.implicit_losses.push(ImplicitLoss {
                reason,
                body_id,
                position_m: position.to_array(),
                material_id,
                cell_count,
                mass_kg: material.mass_kg,
            });
        }
        self.implicit_lost.add(lost);
        lost
    }

    fn impact_motion(&self) -> HashMap<RigidBodyHandle, Motion> {
        if self.haufen.is_some() || self.impacts.len() >= MAX_PENDING_IMPACTS {
            return HashMap::new();
        }
        self.bodies
            .iter()
            .filter_map(|body| {
                let rigid = &self.physics.bodies[body.handle];
                (!rigid.is_sleeping()).then(|| (
                    body.handle,
                    Motion {
                        center: rigid.center_of_mass(),
                        linear: rigid.linvel(),
                        angular: rigid.angvel(),
                        specific_kinetic_energy: rigid.kinetic_energy() / rigid.mass(),
                    },
                ))
            })
            .collect()
    }

    fn observe_impacts(&mut self, motion: &HashMap<RigidBodyHandle, Motion>, step_dt: f32) {
        for load in impact::sample(&self.physics, motion, step_dt) {
            if self.impacts.len() >= MAX_PENDING_IMPACTS {
                break;
            }
            let surface = load.point + load.inward * (CELL_SIZE * 0.35);
            let collider = &self.physics.colliders[load.collider];
            let (target, force_n) = if let Some(handle) = collider.parent() {
                let Some(body) = self.bodies.iter().find(|body| body.handle == handle) else {
                    continue;
                };
                let pose = *self.physics.bodies[handle].position();
                let position = pose.inverse() * surface + local_meters(body.origin, WORLD_ORIGIN);
                let Some((cell, material)) = surface_voxel(position, |cell| {
                    body.members
                        .binary_search_by_key(&cell.order_zyx(), |voxel| voxel.cell.order_zyx())
                        .ok()
                        .map(|i| body.members[i].material_id)
                }) else {
                    continue;
                };
                let force_n =
                    impact::body_force(material, pose, body.size, body.members.len(), &load);
                if !impact::breaks(material, force_n, load.energy_j_kg) {
                    continue;
                }
                (Target::Body { id: body.id, cell }, force_n)
            } else {
                let Some((cell, material)) = surface_voxel(surface, |cell| {
                    (self.terrain_colliders.get(&cell.block()) == Some(&load.collider))
                        .then(|| self.terrain.material_at(cell))
                        .flatten()
                }) else {
                    continue;
                };
                if !impact::breaks(material, load.force_n, load.energy_j_kg) {
                    continue;
                }
                (Target::Terrain { cell, material }, load.force_n)
            };
            let already_pending =
                self.impacts
                    .iter()
                    .any(|pending| match (pending.target, target) {
                        (Target::Body { id: a, .. }, Target::Body { id: b, .. }) => a == b,
                        _ => pending.target == target,
                    });
            if !already_pending {
                self.impacts.push_back(PendingImpact {
                    queued_step: self.step,
                    target,
                    force_n,
                    energy_j_kg: load.energy_j_kg,
                });
            }
        }
    }

    fn enqueue_terrain_impact(&mut self) {
        let body_waiting = self
            .impacts
            .iter()
            .any(|impact| matches!(impact.target, Target::Body { .. }));
        let structure = self.is_structure_scene();
        let yield_to_body = if structure {
            self.structure_yields_to_body
        } else {
            self.step % 2 == 0
        };
        if yield_to_body && body_waiting {
            return;
        }
        let Some(index) = self
            .impacts
            .iter()
            .position(|impact| matches!(impact.target, Target::Terrain { .. }))
        else {
            return;
        };
        let impact = self.impacts.remove(index).unwrap();
        if let Target::Terrain { cell, material } = impact.target
            && self.terrain.material_at(cell) == Some(material)
        {
            self.structure_yields_to_body = structure && body_waiting;
            self.offer_edit_at(
                Edit::Impact {
                    cell: cell.0,
                    force_n: impact.force_n,
                    energy_j_kg: impact.energy_j_kg,
                },
                Some(material),
                impact.queued_step,
            );
        }
    }

    fn oldest_body_impact_step(&self) -> Option<u64> {
        self.impacts.iter()
            .filter(|impact| matches!(impact.target, Target::Body { .. }))
            .map(|impact| impact.queued_step)
            .chain(self.body_impact_transfer.as_ref()
                .filter(|transfer| transfer.stock.cells > 0)
                .map(|transfer| transfer.queued_step))
            .chain(self.deadline_impact.as_ref().map(|transfer| transfer.queued_step))
            .min()
    }

    fn apply_body_impact(&mut self, work: &mut WorkBudget, maximum_atomic_units: usize, report: &mut StepReport) {
        if self.deadline_impact.is_some() {
            let start = now_ms();
            self.advance_deadline_impact(work, report);
            report.impact_body_transfer_ms += now_ms() - start;
            return;
        }
        if self.body_impact_transfer.is_some() {
            let start = now_ms();
            self.advance_body_impact_transfer(work, report);
            report.impact_body_transfer_ms += now_ms() - start;
            return;
        }
        let Some(index) = self
            .impacts
            .iter()
            .position(|impact| matches!(impact.target, Target::Body { .. }))
        else {
            return;
        };
        self.structure_yields_to_body = false;
        let impact = self.impacts[index];
        let Target::Body { id, cell } = impact.target else {
            unreachable!()
        };
        let Some(body_index) = self.bodies.iter().position(|body| body.id == id) else {
            self.impacts.remove(index);
            return;
        };
        if self.step - impact.queued_step >= DEADLINE_FALLBACK_AGE {
            if !work.try_charge(4) {
                return;
            }
            let start = now_ms();
            let body = self.bodies.swap_remove(body_index);
            let rigid = &self.physics.bodies[body.handle];
            let motion = ImpactMotion {
                pose: *rigid.position(),
                origin: body.origin,
                center: rigid.center_of_mass(),
                linear: rigid.linvel(),
                angular: rigid.angvel(),
            };
            self.remove_fragment(&body);
            self.impacts.remove(index);
            self.fragment_cells_total += body.members.len();
            report.overload_particle_fragments += 1;
            self.deadline_impact = Some(DeadlineImpact {
                stock: body.stock,
                members: body.members,
                motion,
                queued_step: impact.queued_step,
                next_cell: 0,
            });
            self.advance_deadline_impact(work, report);
            report.impact_body_transfer_ms += now_ms() - start;
            return;
        }
        let body = &self.bodies[body_index];
        // A whole structure can spend the entire step classifying voxels.
        // Bound its planning slices while keeping the ready atomic transfer independent.
        let planning_units = if body.members.len() >= LARGE_STRUCTURE_CELLS {
            work.remaining().min(LARGE_STRUCTURE_PLAN_UNITS)
        } else {
            work.remaining()
        };
        if self
            .prepared_body_impact
            .as_ref()
            .is_none_or(|impact| impact.split.body_id != id)
        {
            let start = now_ms();
            let fracture = self.body_fracture.get_or_insert_with(|| {
                BodyFracture::new(
                    id,
                    body.origin,
                    body.size
                        .to_array()
                        .map(|dimension| (dimension / CELL_SIZE).round() as i32),
                    &body.members,
                    cell,
                    impact.energy_j_kg,
                    self.config.seed,
                )
            });
            assert_eq!(fracture.body_id, id);
            self.prepared_body_impact = work.with_allowance(planning_units, |slice| {
                if body.members.len() >= LARGE_STRUCTURE_CELLS {
                    fracture.advance(&body.members, &body.released_faces, slice)
                } else {
                    slice.with_price(SMALL_IMPACT_SPLIT_PRICE, |work| {
                        fracture.advance(&body.members, &body.released_faces, work)
                    })
                }
            }).map(PreparedImpact::new);
            report.impact_body_planning_ms += now_ms() - start;
            if self.prepared_body_impact.is_some() {
                self.body_fracture = None;
            }
            // Keep the parent in Rapier while planning and transfer on a fresh budget.
            return;
        }
        let start = now_ms();
        let before = work.used();
        let prior = report.work_by_kind.body_formation;
        let prepared = self.prepared_body_impact.as_mut().unwrap();
        let configured_units = (self.limits.work_budget_ms * 1_000.0).round() as usize;
        // Avoid three separately capped visits when a small budget makes
        // that workload exceed one planning slice per step before fallback.
        let fuse_mass = configured_units < LARGE_STRUCTURE_PLAN_UNITS
            && body.members.len() >= LARGE_STRUCTURE_CELLS
            && body.members.len() * 3 > configured_units * DEADLINE_FALLBACK_AGE as usize;
        let ready = work.with_allowance(planning_units, |slice| {
            prepared.advance(
                body, self.limits.particle_threshold, self.terrain.tracks_material_changes(), slice,
                &mut report.work_by_kind.body_formation, fuse_mass,
            )
        });
        let elapsed = now_ms() - start;
        let nested = report.work_by_kind.body_formation.since(prior);
        report.work_by_kind.body_planning.record_exclusive(work.used() - before, elapsed, nested);
        report.impact_body_planning_ms += elapsed;
        if !ready {
            return;
        }
        let prepared = self.prepared_body_impact.as_ref().unwrap();
        let child_count = prepared.body_count;
        let rigid = &self.physics.bodies[body.handle];
        let replaced_awake = usize::from(!rigid.is_sleeping());
        let awake = self.awake_bodies();
        let free = self.limits.active_limit.saturating_sub(awake);
        let allowed = child_count.min(free + replaced_awake);
        let quote = prepared.commit_units(allowed);
        let staged = quote > maximum_atomic_units;
        if !work.try_charge(if staged { 3 } else { quote }) {
            return;
        }
        let prepared = self.prepared_body_impact.take().unwrap();
        let start = now_ms();
        if !staged && awake > self.limits.active_limit && replaced_awake == 1 && allowed > 0 {
            report.reused_awake_parent_slots += 1;
        }
        let motion = ImpactMotion {
            pose: *rigid.position(),
            origin: body.origin,
            center: rigid.center_of_mass(),
            linear: rigid.linvel(),
            angular: rigid.angvel(),
        };
        let body = self.bodies.swap_remove(body_index);
        self.remove_fragment(&body);
        self.impacts.remove(index);
        self.fragment_cells_total += body.members.len();
        if staged {
            let part_count = prepared.parts.len();
            self.body_impact_transfer = Some(ImpactTransfer {
                prepared,
                motion,
                stock: body.stock,
                queued_step: impact.queued_step,
                bodies_remaining: allowed,
                count_child_fragments: allowed > 1,
                admission_limit: awake.max(self.limits.active_limit),
                ordered_by_size: allowed < child_count,
                part_count,
                next_part: 0,
                active_part: None,
                active_part_overloaded: false,
                no_slot_since: None,
                next_particle: 0,
            });
            self.advance_body_impact_transfer(work, report);
            report.impact_body_transfer_ms += now_ms() - start;
            return;
        }
        if allowed > 1 {
            report.impact_body_fragments += allowed;
        }
        let BodySplit { chip, mut fragments, .. } = prepared.split;
        if let Some(chip) = chip {
            self.publish_impact_chip(chip, &motion, report);
        }
        let mut parts = prepared.parts;
        let mut priorities = prepared.priorities.into_iter();
        let mut admitted = 0;
        for index in 0..fragments.len() {
            let index = if allowed < child_count { priorities.next().unwrap().1 } else { index };
            let members = std::mem::take(&mut fragments[index]);
            let part = &mut parts[index];
            if admitted < allowed && let Some(child) = part.body.take() {
                admitted += 1;
                self.insert_impact_child(child, members, &motion, report);
            } else {
                report.overload_particle_fragments += usize::from(part.body.is_some());
                if part.body.is_some() {
                    report.overload_particle_cells += members.len();
                }
                self.fragment_particle_cells_total += members.len();
                for particle in &part.particles {
                    self.publish_impact_particle(particle, &motion, part.body.is_some(), report);
                }
            }
        }
        report.completed_plan_age_steps = report.completed_plan_age_steps.max(self.step - impact.queued_step);
        report.impact_body_transfer_ms += now_ms() - start;
    }

    fn advance_deadline_impact(&mut self, work: &mut WorkBudget, report: &mut StepReport) {
        let mut transfer = self.deadline_impact.take().unwrap();
        while transfer.next_cell < transfer.members.len() {
            let chunk = work.limit().saturating_sub(1).saturating_mul(4).clamp(1, LARGE_FALLBACK_CELLS);
            let end = (transfer.next_cell + chunk).min(transfer.members.len());
            let packet = &transfer.members[transfer.next_cell..end];
            if !work.try_charge(1 + packet.len().div_ceil(4)) {
                self.deadline_impact = Some(transfer);
                return;
            }
            self.publish_overload_packets(packet, transfer.motion.origin, transfer.motion.pose, report);
            self.fragment_particle_cells_total += packet.len();
            report.overload_particle_cells += packet.len();
            transfer.stock.subtract(Stock::from_voxels(packet));
            transfer.next_cell = end;
        }
        assert_eq!(transfer.stock.cells, 0);
        report.completed_plan_age_steps = report.completed_plan_age_steps.max(self.step - transfer.queued_step);
    }

    fn advance_body_impact_transfer(&mut self, work: &mut WorkBudget, report: &mut StepReport) {
        let mut transfer = self.body_impact_transfer.take().unwrap();
        if let Some(chip) = transfer.prepared.split.chip {
            if !work.try_charge(1) {
                self.body_impact_transfer = Some(transfer);
                return;
            }
            transfer.prepared.split.chip = None;
            transfer.stock.subtract(Stock::from_voxels(&[chip]));
            self.publish_impact_chip(chip, &transfer.motion, report);
        }
        let members_by_part = &mut transfer.prepared.split.fragments;
        let mut awake = if transfer.bodies_remaining > 0 { self.awake_bodies() } else { 0 };
        while transfer.next_part < transfer.part_count {
            let index = if let Some(index) = transfer.active_part {
                index
            } else {
                if !work.try_charge(1) {
                    break;
                }
                let index = if transfer.ordered_by_size {
                    transfer.prepared.priorities.pop_first().unwrap().1
                } else {
                    let index = transfer.next_part;
                    transfer.prepared.priorities.remove(&(Reverse(members_by_part[index].len()), index));
                    index
                };
                transfer.active_part = Some(index);
                index
            };
            let part = &mut transfer.prepared.parts[index];
            let members = &mut members_by_part[index];
            if awake < transfer.admission_limit {
                transfer.no_slot_since = None;
            }
            if transfer.bodies_remaining > 0 && part.body.is_some() && !transfer.active_part_overloaded
                && awake >= transfer.admission_limit
            {
                // A wake wave can take a reserved slot. Give the body its normal
                // wait before sending its prepared material packets through.
                let since = *transfer.no_slot_since.get_or_insert(self.step);
                if (self.step - since < LARGE_FALLBACK_WAIT_STEPS &&
                    self.step - transfer.queued_step < DEADLINE_FALLBACK_AGE) || !work.try_charge(1) {
                    break;
                }
                transfer.active_part_overloaded = true;
                transfer.bodies_remaining -= 1;
            }
            if transfer.bodies_remaining > 0 && part.body.is_some() && !transfer.active_part_overloaded {
                if !work.try_charge(4) {
                    break;
                }
                let child = part.body.take().unwrap();
                transfer.stock.subtract(child.0.stock);
                self.insert_impact_child(child, std::mem::take(members), &transfer.motion, report);
                report.impact_body_fragments += usize::from(transfer.count_child_fragments);
                report.reused_awake_parent_slots += usize::from(awake >= self.limits.active_limit);
                awake += 1;
                transfer.bodies_remaining -= 1;
            } else {
                while let Some(particle) = part.particles.get(transfer.next_particle) {
                    if !work.try_charge(1) {
                        self.body_impact_transfer = Some(transfer);
                        return;
                    }
                    let cells = particle.cell_count as usize;
                    if part.body.is_some() {
                        report.overload_particle_fragments += usize::from(transfer.next_particle == 0);
                        report.overload_particle_cells += cells;
                    }
                    transfer.stock.subtract(Stock::from_material(particle.material_id, cells));
                    self.fragment_particle_cells_total += cells;
                    self.publish_impact_particle(particle, &transfer.motion, part.body.is_some(), report);
                    transfer.next_particle += 1;
                }
                *members = Vec::new();
            }
            part.body = None;
            part.particles = Vec::new();
            transfer.next_part += 1;
            if transfer.next_part == transfer.part_count {
                report.completed_plan_age_steps = report.completed_plan_age_steps.max(self.step - transfer.queued_step);
            }
            transfer.active_part = None;
            transfer.active_part_overloaded = false;
            transfer.next_particle = 0;
        }
        if transfer.next_part == transfer.part_count {
            assert_eq!(transfer.stock.cells, 0, "body impact transfer retained cells");
            debug_assert!(transfer.stock.mass_kg.abs() <= 1e-8);
            while !members_by_part.is_empty() && work.try_charge(1) {
                let keep = members_by_part.len().saturating_sub(16);
                members_by_part.truncate(keep);
                transfer.prepared.parts.truncate(keep);
            }
        }
        if !members_by_part.is_empty() {
            self.body_impact_transfer = Some(transfer);
        }
    }

    fn insert_impact_child(
        &mut self,
        child: (PreparedFragment, Vec<[i32; 3]>, Vec<u8>),
        members: Vec<Voxel>,
        motion: &ImpactMotion,
        report: &mut StepReport,
    ) {
        let (fragment, positions, materials) = child;
        let offset = local_meters(fragment.origin, motion.origin);
        let local_center = Vector::from_array(fragment.mass.center.map(|value| value as f32));
        let center = motion.pose * (offset + local_center);
        let child_pose = Pose::from_parts(motion.pose * offset, motion.pose.rotation);
        let handle = self.insert_prepared_fragment(fragment, members, positions, materials, child_pose, motion.velocity_at(center));
        self.physics.bodies[handle].set_angvel(motion.angular, true);
        report.new_bodies += 1;
        report.released_bodies += 1;
    }

    fn publish_impact_chip(&mut self, chip: Voxel, motion: &ImpactMotion, report: &mut StepReport) {
        report.impact_body_cells += 1;
        self.fragment_particle_cells_total += 1;
        self.publish_particle(&[chip], motion.origin, motion.pose, |point| motion.velocity_at(point), report);
    }

    fn publish_impact_particle(&mut self, particle: &PreparedParticle, motion: &ImpactMotion, overload: bool, report: &mut StepReport) {
        let position = motion.pose * Vector::from_array(particle.local_position);
        let velocity = if overload { Vector::ZERO } else { motion.velocity_at(position) };
        self.record_particle(particle.material_id, particle.cell_count, position, velocity, report);
    }

    fn impact_commit_units(&self) -> usize {
        let Some(prepared) = &self.prepared_body_impact else {
            return 0;
        };
        if prepared.parts.len() != prepared.split.fragments.len() {
            return 0;
        }
        let Some(parent) = self.bodies.iter().find(|body| body.id == prepared.split.body_id) else {
            return 0;
        };
        let awake = self.awake_bodies();
        let free = self.limits.active_limit.saturating_sub(awake);
        let replaced_awake = usize::from(!self.physics.bodies[parent.handle].is_sleeping());
        prepared.commit_units(prepared.body_count.min(free + replaced_awake))
    }

    fn remove_fragment(&mut self, body: &FragmentBody) {
        self.remove_fragment_physics(body.id, body.handle, body.stock);
        self.new_bodies.retain(|entry| entry.id != body.id);
    }

    fn remove_fragment_physics(&mut self, body_id: u32, handle: RigidBodyHandle, stock: Stock) {
        if let Some(size) = self.bodies.iter().find(|body| body.id == body_id).map(|body| body.size) {
            let pose = *self.physics.bodies[handle].position();
            self.record_retirement_body_change(body_id, pose, pose, size);
        }
        self.body_stock.subtract(stock);
        self.body_revision += 1;
        self.loose_collision.body_changed(handle);
        if self.escaped_loss.as_ref().is_some_and(|job| job.body_id == body_id) {
            self.escaped_loss = None;
        }
        if self
            .body_fracture
            .as_ref()
            .is_some_and(|fracture| fracture.body_id == body_id)
        {
            self.body_fracture = None;
        }
        if self
            .prepared_body_impact
            .as_ref()
            .is_some_and(|impact| impact.split.body_id == body_id)
        {
            self.prepared_body_impact = None;
        }
        self.physics.remove_body(handle);
        self.removed_ids.push(body_id);
    }

    fn spawn_haufen_body(&mut self, report: &mut StepReport) {
        if self.awake_bodies() >= self.limits.active_limit {
            return;
        }
        let haufen = self.haufen.as_mut().unwrap();
        let Some(cells) = haufen.stock.front() else {
            return;
        };
        let start = now_ms();
        let bounds = bounds(cells);
        let size = local_meters(bounds.max, bounds.min);
        let pose = haufen.spawn_pose(size, self.step, |min, max| {
            self.bodies
                .iter()
                .filter(|body| !body.escaped)
                .filter_map(|body| {
                    let (body_min, body_max) =
                        box_envelope(*self.physics.bodies[body.handle].position(), body.size);
                    (body_min.x < max.x
                        && body_max.x > min.x
                        && body_min.z < max.z
                        && body_max.z > min.z)
                        .then_some(body_max.y)
                })
                .fold(haufen::FLOOR_TOP, f32::max)
        });
        let Some(pose) = pose else { return };
        let cells = haufen.stock.pop_front().unwrap();
        let prepared = PreparedFragment::new(&cells);
        self.unspawned_stock.subtract(prepared.stock);
        haufen.spawned += 1;
        self.insert_fragment(prepared, cells, pose, Vector::ZERO);
        report.new_bodies += 1;
        report.released_bodies += 1;
        report.release_ms += now_ms() - start;
    }

    fn observe_haufen_exits(&mut self, report: &mut StepReport) {
        let Some(haufen) = &mut self.haufen else {
            return;
        };
        for body in &mut self.bodies {
            if body.escaped {
                continue;
            }
            let current = *self.physics.bodies[body.handle].position();
            let (min, max) = box_envelope(current, body.size);
            if haufen.basin.outside_aabb(min, max) {
                let mut exit = None;
                for voxel in &body.members {
                    let local = local_meters(voxel.cell, body.origin);
                    match haufen.basin.cell_exit(local, body.previous_pose, current) {
                        Some(Exit::ThroughWall) => {
                            exit = Some(Exit::ThroughWall);
                            break;
                        }
                        Some(kind) => exit = Some(kind),
                        None => {}
                    }
                }
                body.escaped = exit.is_some();
                match exit {
                    Some(Exit::OverWall) => haufen.over_wall += 1,
                    Some(Exit::ThroughWall) => haufen.through_wall += 1,
                    Some(Exit::ThroughFloor) => haufen.through_floor += 1,
                    None => {}
                }
            }
            body.previous_pose = current;
            if !body.escaped {
                report.haufen_height_m = report.haufen_height_m.max(max.y - haufen::FLOOR_TOP);
            }
        }
        report.spawned_haufen_bodies = haufen.spawned;
        report.escaped_over_wall = haufen.over_wall;
        report.escaped_through_wall = haufen.through_wall;
        report.escaped_through_floor = haufen.through_floor;
    }

    fn return_debris(&mut self, work: &mut WorkBudget, ceiling: usize, report: &mut StepReport) {
        let start = now_ms();
        self.advance_retirement(work, ceiling, report);
        report.return_ms += now_ms() - start;
    }

    fn retirement_next_work(&self, ceiling: usize) -> usize {
        let Some(batch) = self.retirement_batch.as_ref().filter(|batch| batch.wakes.is_some()) else {
            return 0;
        };
        let commit = batch.commit_units(self.bodies.len(), self.new_bodies.len());
        if commit > ceiling {
            return 0;
        }
        if batch.changed_blocks.is_empty() && batch.pending_seams.is_empty() {
            commit
        } else if batch.changed_blocks.is_empty()
            && batch.pending_seams.first().is_some_and(|key| batch.unjoined_shapes[key].is_none())
        {
            collider_work::COLLIDER_EMPTY_SEAM_UNITS
        } else if ceiling >= RETURN_COLLIDER_FULL_PATH_CEILING
            && batch.shape_work.is_none() && batch.seam_work.is_none()
        {
            RETURN_COLLIDER_BLOCK_UNITS
        } else {
            0
        }
    }

    fn advance_retirement(&mut self, work: &mut WorkBudget, ceiling: usize, report: &mut StepReport) {
        let before = work.used();
        let mut discarded_current_units = 0;
        let mut committed_units = 0;
        self.advance_retirement_inner(
            work,
            ceiling,
            report,
            true,
            &mut discarded_current_units,
            &mut committed_units,
        );
        self.rubble.ground.track_landing_changes = self.retirement_batch.is_some();
        if self.retirement_batch.is_none() {
            self.rubble.ground.clear_landing_revision_changes();
        }
        if let Some(batch) = &mut self.retirement_batch {
            batch.refresh_rubble_reservations();
            batch.work_units += (work.used() - before)
                .saturating_sub(discarded_current_units)
                .saturating_sub(committed_units);
            report.retirement_batch_age_steps = report.retirement_batch_age_steps
                .max(self.step.saturating_sub(batch.started_step));
        }
    }

    fn apply_retirement_discard_backoff(
        &mut self,
        members: &[SleepingMember],
        reason: RetirementDiscardReason,
    ) {
        if !matches!(
            reason,
            RetirementDiscardReason::NeighborMovedOrWoken
                | RetirementDiscardReason::LandingSurface
                | RetirementDiscardReason::Rubble
        ) {
            return;
        }
        for member in members {
            if let Some(body) = self.bodies.iter_mut().find(|body| body.handle == member.handle) {
                body.retirement_discard_streak = body.retirement_discard_streak.saturating_add(1).min(3);
                let cooldown = RETIREMENT_DISCARD_BACKOFF_STEPS
                    * (1u64 << (body.retirement_discard_streak - 1).min(1));
                body.retirement_retry_after = body.retirement_retry_after.max(self.step + cooldown);
            }
        }
    }

    fn advance_retirement_inner(
        &mut self,
        work: &mut WorkBudget,
        ceiling: usize,
        report: &mut StepReport,
        allow_commit: bool,
        discarded_current_units: &mut usize,
        committed_units: &mut usize,
    ) {
        let advance_start = work.used();
        // A stale batch's validation has already been booked as discarded work.
        // If a replacement begins in this call, its later discard must count
        // only work spent after that replacement started.
        let mut batch_start = advance_start;
        let mut batch = self.retirement_batch.take();
        if let Some(mut existing) = batch.take() {
            let validation_start = now_ms();
            while self.rubble.ground.has_pending_landing_revision_changes() {
                if !work.try_charge(1) {
                    report.retirement_validation_ms += now_ms() - validation_start;
                    self.retirement_batch = Some(existing);
                    return;
                }
                let (block, min_cell, max_cell, revision) = self.rubble.ground.pop_landing_revision_change_cells()
                    .expect("pending landing revision change exists");
                existing.record_landing_cells(block, min_cell, max_cell, revision);
            }
            let dependencies = self.retirement_dependencies_valid_slice(&mut existing, work);
            let validity = match dependencies {
                retirement::DependencyValidation::Pending => RetirementValidation::Pending,
                retirement::DependencyValidation::Stale(kind) => {
                    RetirementValidation::Stale(kind.into())
                }
                retirement::DependencyValidation::Valid if self.retirement_waits_for_pending_work(&existing) => {
                    if self.has_grounded_retirement_candidate(ceiling, &existing.member_handles) {
                        let reason = if !self.away_from_queued_terrain(existing.bounds.mins, existing.bounds.maxs) {
                            RetirementDiscardReason::Terrain
                        } else {
                            RetirementDiscardReason::NeighborMovedOrWoken
                        };
                        RetirementValidation::Stale(reason)
                    } else {
                        RetirementValidation::Pending
                    }
                }
                retirement::DependencyValidation::Valid => match self.retirement_batch_environment_valid(&mut existing) {
                    Ok(()) => RetirementValidation::Valid,
                    Err(reason) => RetirementValidation::Stale(reason),
                },
            };
            report.retirement_validation_ms += now_ms() - validation_start;
            match validity {
                RetirementValidation::Pending => {
                    self.retirement_batch = Some(existing);
                    return;
                }
                RetirementValidation::Stale(reason) => {
                    let validation_units = work.used() - advance_start;
                    record_retirement_discard(
                        report,
                        &existing,
                        existing.work_units + validation_units,
                        self.step,
                        reason,
                    );
                    self.apply_retirement_discard_backoff(&existing.members, reason);
                    *discarded_current_units += validation_units;
                    batch_start = work.used();
                }
                RetirementValidation::Valid => batch = Some(existing),
            }
        }
        if batch.is_none() {
            batch = self.begin_retirement(ceiling);
            report.retirement_preparations_started += usize::from(batch.is_some());
        }
        let Some(mut batch) = batch else {
            return;
        };
        report.retirement_batch_age_steps = report.retirement_batch_age_steps
            .max(self.step.saturating_sub(batch.started_step));
        // Sleeping islands leave the contact solver idle. Raster projection can
        // use that headroom while collider construction keeps its own rate.
        let quiet = self.awake_bodies() == 0;
        let raster_rate = if quiet { 3 } else { 1 };
        // Keep the previous free-projection and page visit envelopes even
        // when their lower prices leave more budget available for other work.
        let mut free_raster_visits = work.remaining().saturating_mul(2);
        let mut page_visits = work.remaining();
        let mut remainder_visits = if quiet { usize::MAX } else { work.remaining().saturating_mul(2) };
        while let Some(member) = batch.members.get(batch.current).copied() {
            if batch.staging.is_none() {
                if !work.try_charge(1) {
                    self.retirement_batch = Some(batch);
                    return;
                }
                let index = self
                    .bodies
                    .iter()
                    .position(|body| body.handle == member.handle)
                    .unwrap();
                let staged = |handle| batch.staged_handles.contains_key(&handle);
                if self.rests_on_body_without(index, staged)
                    && !self.settled_internal_support_only(index, &batch.member_handles)
                {
                    batch.current += 1;
                    continue;
                }
                batch.raster.set_body_read_context(member.handle.into_raw_parts(), batch.current);
                let body = &self.bodies[index];
                let blockers = self.retirement_blockers(index, staged);
                let free = blockers.is_empty();
                let (price, visit_limit) = match (free, quiet) {
                    (true, false) => (AWAKE_RETIREMENT_RASTER_PRICE, free_raster_visits),
                    (true, true) => (RETIREMENT_RASTER_PRICE, free_raster_visits),
                    (false, _) => (RETIREMENT_BLOCKED_RASTER_PRICE, usize::MAX),
                };
                let terrain_revision = |key| self.terrain_block_revision(key);
                let rubble_revision = |key| self.rubble_block_revision(key);
                let floor_columns = &self.floor_columns;
                let revisions = retirement::DependencyRevisionSources {
                    terrain: &terrain_revision,
                    rubble: &rubble_revision,
                    body_global: self.body_revision,
                };
                let (placement, visits) = work.with_price_limit(price, visit_limit, |work| {
                    work.advance_at_rate(raster_rate, |slice| {
                        batch.raster.advance_with_rubble_revisions_and_floor(
                            &body.members,
                            &body.released_faces,
                            body.origin,
                            member.pose,
                            &self.terrain,
                            &batch.staged_cells,
                            &self.rubble.ground,
                            &blockers,
                            revisions,
                            |cell| floor_columns.contains(cell),
                            slice,
                        )
                    })
                });
                if free {
                    free_raster_visits -= visits;
                }
                batch.refresh_rubble_reservations();
                let Some(placement) = placement else {
                    self.retirement_batch = Some(batch);
                    return;
                };
                batch.raster_dependencies.push(batch.raster.take_dependencies());
                batch.raster = retirement::Rasterization::default();
                batch.refresh_rubble_reservations();
                if !placement.particles.is_empty() {
                    // A non-finite world pose cannot supply an authoritative packet origin.
                    batch.rejected.push(member);
                    batch.current += 1;
                    continue;
                }
                batch.staging = Some(PreparingReturn::new(placement));
            }
            let staging = batch.staging.as_mut().unwrap();
            let page_price = if quiet { RETIREMENT_PAGE_PRICE } else { AWAKE_RETIREMENT_PAGE_PRICE };
            let (pages_ready, visits) = work.with_price_limit(page_price, page_visits, |work| {
                while let Some(&voxel) = staging.placement.terrain.get(staging.next_cell) {
                    if !work.try_charge(1) {
                        return false;
                    }
                    staging.next_cell += 1;
                    let cell = voxel.cell;
                    batch.pages.stage_voxel(&self.terrain, voxel);
                    batch.dependencies.write(cell);
                    staging.terrain_stock.record(voxel);
                    batch.staged_cells.insert(cell);
                    batch.changed_blocks.entry(cell.block()).or_default().push(cell);
                    for (axis, coordinate) in cell.local().0.into_iter().enumerate() {
                        let direction = match coordinate {
                            0 => -1,
                            v if v == WIDTH - 1 => 1,
                            _ => continue,
                        };
                        if self.terrain.contains(cell.offset(axis, direction)) {
                            batch.changed_blocks.entry(cell.block().offset(axis, direction)).or_default();
                        }
                    }
                }
                true
            });
            page_visits -= visits;
            if !pages_ready {
                self.retirement_batch = Some(batch);
                return;
            }
            let remainder_price = if quiet { RETIREMENT_STAGE_PRICE } else { AWAKE_RETIREMENT_REMAINDER_PRICE };
            let visit_limit = remainder_visits.min(work.remaining().saturating_mul(2));
            let (prepared, visits) = work.with_price_limit(remainder_price, visit_limit, |work| {
                staging.advance_remainder(
                    member, &mut batch.pages.terrain, &self.terrain, &mut batch.dependencies, work,
                )
            });
            remainder_visits -= visits;
            let Some(prepared) = prepared else {
                self.retirement_batch = Some(batch);
                return;
            };
            batch.placements.push(prepared);
            batch.staging = None;
            batch.staged_handles.insert(member.handle, batch.current);
            batch.current += 1;
        }
        if batch.wakes.is_none() {
            let mut contacts = std::mem::take(&mut batch.contact_scan);
            if !self.advance_retirement_contacts(&batch, &mut contacts, ceiling, work) {
                batch.contact_scan = contacts;
                self.retirement_batch = Some(batch);
                return;
            }
            if !contacts.supports_to_keep.is_empty() {
                // Keep the old load path when the raster cannot carry an
                // unconverted sleeper at its current pose. Replan the rest
                // against those unchanged colliders before publishing.
                batch.retained_supports.extend(
                    batch
                        .members
                        .iter()
                        .copied()
                        .filter(|member| contacts.supports_to_keep.contains(&member.handle)),
                );
                batch
                    .members
                    .retain(|member| !contacts.supports_to_keep.contains(&member.handle));
                let discarded = batch.work_units + work.used() - batch_start;
                record_retirement_discard(report, &batch, discarded, self.step, RetirementDiscardReason::NeighborMovedOrWoken);
                *discarded_current_units += work.used() - batch_start;
                batch.work_units = 0;
                batch.started_step = self.step;
                report.retirement_preparations_started += 1;
                batch.restart();
                self.retirement_batch = Some(batch);
                return;
            }
            batch.wakes = Some(contacts.wakes);
        }
        if !self.advance_return_deposits(&mut batch, work) {
            self.retirement_batch = Some(batch);
            return;
        }
        let commit_units = batch.commit_units(self.bodies.len(), self.new_bodies.len());
        report.return_commit_demand_units = commit_units;
        if commit_units > ceiling || (batch.prefixes.is_some() && batch.placements.is_empty()) {
            // A prefix keeps the original neighborhood so sleepers left outside
            // it still get the same support-patch check before it can commit.
            if batch.next_prefix() {
                let discarded = batch.work_units + work.used() - batch_start;
                record_retirement_discard(report, &batch, discarded, self.step, RetirementDiscardReason::Other);
                *discarded_current_units += work.used() - batch_start;
                batch.work_units = 0;
                batch.started_step = self.step;
                report.retirement_preparations_started += 1;
                report.return_commit_splits += 1;
                self.retirement_batch = Some(batch);
            } else if let Some(body) = self.bodies.iter_mut().find(|body| body.handle == batch.seed.handle) {
                let discarded = batch.work_units + work.used() - batch_start;
                record_retirement_discard(report, &batch, discarded, self.step, RetirementDiscardReason::Other);
                body.return_budget_blocked_at = Some((self.terrain_revision, ceiling));
            } else {
                let discarded = batch.work_units + work.used() - batch_start;
                record_retirement_discard(report, &batch, discarded, self.step, RetirementDiscardReason::Other);
            }
            return;
        }
        let collider_start = now_ms();
        let collider_before = work.used();
        while let Some((&key, additions)) = batch.changed_blocks.first_key_value() {
            batch.collider_sources.entry(key).or_insert_with(|| self.terrain_block_revision(key));
            let before = work.used();
            let full = ceiling >= RETURN_COLLIDER_FULL_PATH_CEILING && batch.shape_work.is_none();
            let shape = if full {
                work.try_charge(RETURN_COLLIDER_BLOCK_UNITS).then(|| {
                    terrain_shape_from_cells(key, self.terrain.block_cells(key).chain(additions.iter().copied()))
                })
            } else if batch.shape_work.is_some() || work.remaining() >= collider_work::COLLIDER_CHUNK_UNITS {
                batch.shape_work.get_or_insert_with(Default::default).advance(
                    key,
                    |range| self.terrain.block_cells_in(key, range).collect(),
                    additions,
                    work,
                )
            } else {
                None
            };
            report.return_collider_work_units += work.used() - before;
            let Some(shape) = shape else {
                self.retirement_batch = Some(batch);
                let elapsed = now_ms() - collider_start;
                report.work_by_kind.collider_build.record(work.used() - collider_before, elapsed);
                report.return_collider_ms += elapsed;
                return;
            };
            report.return_collider_operations += 1;
            report.return_collider_full_operations += usize::from(full);
            batch.shape_work = None;
            batch.changed_blocks.pop_first();
            batch.unjoined_shapes.insert(key, shape);
            batch.pending_seams.insert(key);
        }
        while let Some(&key) = batch.pending_seams.first() {
            if batch.seam_work.is_none() {
                for (neighbor, _) in neighbors(key) {
                    if !batch.unjoined_shapes.contains_key(&neighbor) {
                        batch.collider_sources.entry(neighbor)
                            .or_insert_with(|| self.terrain_block_revision(neighbor));
                    }
                }
            }
            let before = work.used();
            let empty = batch.unjoined_shapes[&key].is_none();
            let full = !empty && ceiling >= RETURN_COLLIDER_FULL_PATH_CEILING && batch.seam_work.is_none();
            let shape = if empty {
                work.try_charge(collider_work::COLLIDER_EMPTY_SEAM_UNITS).then_some(None)
            } else if full {
                work.try_charge(RETURN_COLLIDER_BLOCK_UNITS).then(|| {
                    self.prepare_terrain_seams(key, &batch.unjoined_shapes)
                })
            } else if batch.seam_work.is_some() || work.remaining() >= collider_work::COLLIDER_CHUNK_UNITS {
                batch.seam_work.get_or_insert_with(Default::default)
                    .advance(self, key, &batch.unjoined_shapes, work)
            } else {
                None
            };
            report.return_collider_work_units += work.used() - before;
            let Some(shape) = shape else {
                self.retirement_batch = Some(batch);
                let elapsed = now_ms() - collider_start;
                report.work_by_kind.collider_build.record(work.used() - collider_before, elapsed);
                report.return_collider_ms += elapsed;
                return;
            };
            report.return_collider_operations += 1;
            report.return_collider_full_operations += usize::from(full);
            batch.seam_work = None;
            batch.pending_seams.pop_first();
            batch.prepared_shapes.push((key, shape));
        }
        let elapsed = now_ms() - collider_start;
        report.work_by_kind.collider_build.record(work.used() - collider_before, elapsed);
        report.return_collider_ms += elapsed;
        if !allow_commit || work.remaining() < commit_units {
            self.retirement_batch = Some(batch);
            return;
        }
        if !batch.pages.terrain.is_current(&self.terrain) {
            let discarded = batch.work_units + work.used() - batch_start;
            record_retirement_discard(report, &batch, discarded, self.step, RetirementDiscardReason::Terrain);
            return;
        }
        let incoming = self.rubble.flight_footprint();
        let flight_check_units = incoming.block_count().min(batch.pages.dirty.len());
        // The atomic commit already reserves four visits per changed block.
        // Spend a visit on the packet mask even if publication has to wait.
        work.charge(flight_check_units);
        if incoming.intersects(&batch.pages.returned) {
            self.retirement_batch = Some(batch);
            return;
        }
        work.charge(commit_units - flight_check_units);
        let probe = self.loose_collision.body_probe(&self.physics);
        let reservation_conflict = batch.deposit_plan.reserved.iter().find_map(|&cell| {
            if self.rubble.ground.material(cell).is_some() {
                Some(RetirementDiscardReason::Rubble)
            } else if probe.occupied_excluding(cell, |handle| batch.staged_handles.contains_key(&handle)) {
                Some(RetirementDiscardReason::NeighborMovedOrWoken)
            } else {
                None
            }
        });
        if let Some(reason) = reservation_conflict {
            let discarded = batch.work_units + work.used() - batch_start;
            record_retirement_discard(report, &batch, discarded, self.step, reason);
            self.apply_retirement_discard_backoff(&batch.members, reason);
            return;
        }
        if self.damage.search.as_ref().is_some_and(|search| search.touches_blocks(&batch.pages.connectivity))
            || self.damage.stability.as_ref().is_some_and(|search| {
                search.touches_return(&batch.pages.returned, &batch.pages.adjacent)
            })
        {
            self.damage.restart_search();
        }
        batch.pages.terrain.commit(&mut self.terrain, &batch.pages.dirty);
        if batch.pages.returned.block_count() > 0 {
            self.rubble.ground.queue_fixed_added(std::mem::take(&mut batch.pages.returned));
        }
        self.dirty_blocks.extend(batch.pages.dirty);
        let body_indices: HashMap<_, _> = self
            .bodies
            .iter()
            .enumerate()
            .map(|(index, body)| (body.handle, index))
            .collect();
        let retiring_ids: HashSet<_> = batch.placements.iter().map(|plan| plan.member.id).collect();
        self.new_bodies.retain(|entry| !retiring_ids.contains(&entry.id));
        for placement in &batch.placements {
            let collider = self.physics.bodies[placement.member.handle].colliders()[0];
            self.physics
                .narrow_phase
                .delegate_collider_change_wake(collider);
        }
        let batch_returned = !batch.placements.is_empty();
        for placement in batch.placements {
            let index = body_indices[&placement.member.handle];
            self.bodies[index].return_attempts += 1;
            self.return_body(index, placement, report);
        }
        if batch_returned {
            let start = now_ms();
            self.terrain_revision += u64::from(!batch.prepared_shapes.is_empty());
            if let Some(plan) = &mut self.large_release {
                plan.invalidate_shapes(&batch.prepared_shapes.iter().map(|(key, _)| *key).collect());
            }
            for (key, shape) in batch.prepared_shapes {
                self.set_terrain_collider(key, shape);
                if let Some(&handle) = self.terrain_colliders.get(&key) {
                    self.physics
                        .narrow_phase
                        .delegate_collider_change_wake(handle);
                }
            }
            for handle in batch.wakes.unwrap_or_default() {
                self.physics.wake_up(handle, true);
            }
            for body in &mut self.bodies {
                body.raster_rejected_at = None;
            }
            report.return_collider_ms += now_ms() - start;
        }
        for member in batch.rejected.into_iter().chain(batch.retained_supports) {
            if let Some(&index) = body_indices.get(&member.handle) {
                let body = &mut self.bodies[index];
                body.return_attempts += 1;
                body.raster_rejected_at = Some(self.terrain_revision);
            }
        }
        if batch_returned {
            self.bodies
                .retain(|body| self.physics.bodies.contains(body.handle));
        }
        *committed_units += work.used() - batch_start;
        if batch_returned && allow_commit && work.remaining() > 0 {
            self.advance_retirement_inner(
                work,
                ceiling,
                report,
                false,
                discarded_current_units,
                committed_units,
            );
        }
    }

    fn advance_return_deposits(&self, batch: &mut RetirementBatch, work: &mut WorkBudget) -> bool {
        use crate::rubble::ground::{DepositResult, DepositSearch};
        use retirement::RubbleReturn;

        let ReturnDepositPlan { body, search, reserved } = &mut batch.deposit_plan;
        let dependencies = std::cell::RefCell::new(&mut batch.dependencies);
        let staged_cells = &batch.staged_cells;
        let staged_handles = &batch.staged_handles;
        let probe = self.loose_collision.body_probe(&self.physics);
        while let Some(placement) = batch.placements.get_mut(*body) {
            let Some(&deposit) = placement.deposits.front() else {
                *body += 1;
                continue;
            };
            let origin = deposit.cell;
            let staged = |cell| staged_cells.contains(&cell);
            let self_conflict = staged(origin) || neighbors(origin).any(|(cell, _)| staged(cell));
            let target = if self_conflict || reserved.contains(&origin) {
                let offered = work.remaining() / 2;
                if offered == 0 {
                    return false;
                }
                let search = search.get_or_insert_with(|| DepositSearch::preview(origin, 0));
                let mut left = offered;
                let result = search.find(
                    0,
                    |cell| {
                        let occupied = self.terrain.contains(cell);
                        dependencies.borrow_mut().read_terrain_cell_at(
                            cell,
                            occupied,
                            self.terrain_block_revision(cell),
                        );
                        occupied
                    },
                    |cell| {
                        let staged = staged(cell) || reserved.contains(&cell);
                        let material = self.rubble.ground.material(cell);
                        dependencies.borrow_mut().read_rubble_cell_at(
                            cell,
                            material,
                            self.rubble_block_revision(cell),
                        );
                        let body = probe.occupied_excluding(cell, |handle| staged_handles.contains_key(&handle));
                        dependencies.borrow_mut().read_body_cell_at(cell, body, self.body_revision);
                        staged || material.is_some() || body
                    },
                    &mut left,
                );
                work.charge(2 * (offered - left).max(1));
                match result {
                    DepositResult::Pending => return false,
                    DepositResult::Enclosed => origin,
                    DepositResult::Found(cell) => {
                        assert!(reserved.insert(cell));
                        let occupied = self.terrain.contains(cell);
                        dependencies.borrow_mut().read_terrain_cell_at(
                            cell,
                            occupied,
                            self.terrain_block_revision(cell),
                        );
                        let material = self.rubble.ground.material(cell);
                        dependencies.borrow_mut().read_rubble_cell_at(
                            cell,
                            material,
                            self.rubble_block_revision(cell),
                        );
                        let body = probe.occupied_excluding(cell, |handle| staged_handles.contains_key(&handle));
                        dependencies.borrow_mut().read_body_cell_at(cell, body, self.body_revision);
                        dependencies.borrow_mut().write(cell);
                        cell
                    }
                }
            } else {
                if !work.try_charge(1) {
                    return false;
                }
                let occupied = self.terrain.contains(origin);
                dependencies.borrow_mut().read_terrain_cell_at(
                    origin,
                    occupied,
                    self.terrain_block_revision(origin),
                );
                let material = self.rubble.ground.material(origin);
                dependencies.borrow_mut().read_rubble_cell_at(
                    origin,
                    material,
                    self.rubble_block_revision(origin),
                );
                let body = probe.occupied_excluding(origin, |handle| staged_handles.contains_key(&handle));
                dependencies.borrow_mut().read_body_cell_at(origin, body, self.body_revision);
                dependencies.borrow_mut().write(origin);
                origin
            };
            *search = None;
            placement.deposits.pop_front();
            placement.rubble.push(RubbleReturn::Deposit(Voxel { cell: target, ..deposit }));
        }
        true
    }

    fn advance_retirement_contacts(
        &self,
        batch: &RetirementBatch,
        scan: &mut RetirementContacts,
        ceiling: usize,
        work: &mut WorkBudget,
    ) -> bool {
        let retiring = |collider: ColliderHandle| {
            self.physics.colliders.get(collider).and_then(|collider| collider.parent())
                .is_some_and(|handle| batch.staged_handles.contains_key(&handle))
        };
        let tolerance = self.physics.integration_parameters.allowed_linear_error();
        while let Some(member) = batch.nearby.get(scan.next_nearby) {
                if !work.try_charge(1) {
                    return false;
                }
                scan.next_nearby += 1;
                let rigid = &self.physics.bodies[member.handle];
                let collider_handle = rigid.colliders()[0];
                if !rigid.is_sleeping() || retiring(collider_handle) {
                    continue;
                }
                let collider = &self.physics.colliders[collider_handle];
                let pose = *collider.position();
                let (min, max) = box_envelope(pose, member.size);
                let hull = retirement::Blocker {
                    world_bounds: Aabb::new(min, max),
                    world_to_local: pose.inverse(),
                    voxels: collider.shape().as_voxels().unwrap(),
                    tolerance,
                };
                let min_block = grid_cell_at(min).block().0;
                let max_block = grid_cell_at(max).block().0;
                let overlaps_new_cell = batch.changed_blocks
                    .range(Cell([min_block[0], i32::MIN, i32::MIN])..=Cell([max_block[0], i32::MAX, i32::MAX]))
                    .any(|(key, additions)| {
                        (1..3).all(|axis| (min_block[axis]..=max_block[axis]).contains(&key.0[axis]))
                            && additions.iter().any(|&cell| hull.overlaps(cell))
                    });
                let member_blocks_wake = self
                    .bodies
                    .iter()
                    .find(|body| body.handle == member.handle)
                    .is_some_and(|body| {
                        body.return_budget_blocks(self.terrain_revision, ceiling)
                            || body.raster_rejected_at == Some(self.terrain_revision)
                    });
                let mut wake_member = overlaps_new_cell;
                for pair in self.physics.contact_pairs_with(collider_handle) {
                    if !pair.has_any_active_contact() {
                        continue;
                    }
                    let first = pair.collider1 == collider_handle;
                    let (other, sign) = if first {
                        (pair.collider2, -1.0)
                    } else {
                        (pair.collider1, 1.0)
                    };
                    if !retiring(other) {
                        continue;
                    }
                    for manifold in pair.solver_manifolds().iter().filter(|manifold| {
                        sign * manifold.data.normal.y > 0.25
                            && !manifold.data.solver_contacts.is_empty()
                    }) {
                        let upward = manifold.data.normal * sign;
                        let replaced = upward.y >= 0.999
                            && manifold.data.solver_contacts.iter().all(|contact| {
                                let (a, b) = manifold
                                    .data
                                    .solver_contact_world_points(contact, &self.physics.bodies);
                                let witness = if first { b } else { a };
                                let cell = grid_cell_at(witness - Vector::Y * tolerance.max(0.002));
                                let top = (cell.0[1] + 1) as f32 * CELL_SIZE;
                                let occupied = |cell| {
                                    batch.staged_cells.contains(&cell)
                                        || self.terrain.contains(cell)
                                };
                                (top - witness.y).abs() <= tolerance
                                    && occupied(cell)
                                    && !occupied(cell.offset(1, 1))
                            });
                        if !replaced {
                            if member_blocks_wake {
                                scan.support_chain.push(other);
                            } else {
                                wake_member = true;
                            }
                            break;
                        }
                    }
                }
                if wake_member {
                    scan.wakes.push(member.handle);
                }
        }
        while let Some(&collider) = scan.support_chain.last() {
            if !work.try_charge(1) {
                return false;
            }
            scan.support_chain.pop();
            let Some(handle) = self.physics.colliders.get(collider).and_then(|collider| collider.parent()) else {
                continue;
            };
            if scan.supports_to_keep.insert(handle) {
                scan.support_chain.extend(
                    support_contacts(&self.physics, collider)
                        .filter(|&other| retiring(other)),
                );
            }
        }
        true
    }

    fn begin_retirement(&self, ceiling: usize) -> Option<RetirementBatch> {
        const PACK_RADIUS: f32 = crate::structure::WIDTH as f32 * CELL_SIZE;
        #[derive(Clone, Copy)]
        struct Candidate {
            member: SleepingMember,
            bounds: Aabb,
            cells: usize,
            grounded: bool,
            standalone: bool,
            ready_since: u64,
            local_rubble: bool,
            urgent: bool,
        }
        #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
        enum SeedOrder {
            Urgent { ready_since: u64, idx: usize },
            Normal { local_rubble: bool, awake: bool, idx: usize },
        }
        let impacted = self.impacted_body_ids();
        let rubble_margin = Vector::splat(retirement::PLACEMENT_MARGIN + CELL_SIZE);
        let mut candidates: Vec<Candidate> = self
            .bodies
            .iter()
            .enumerate()
            .filter_map(|(index, body)| {
                if !self.body_eligible_for_retirement(body, ceiling, &impacted) {
                    return None;
                }
                let rigid = &self.physics.bodies[body.handle];
                let sleeping = rigid.is_sleeping();
                let pose = *rigid.position();
                let (min, max) = box_envelope(pose, body.size);
                let grounded = !self.rests_on_body(index);
                let anchor_drift = body
                    .quiet_rest_anchor
                    .map_or(0.0, |anchor| pose_delta_mm_per_second(anchor, pose, body.size));
                let standalone = !sleeping
                    && grounded
                    && (body.quiet_rest_step_delta > QUIET_RETIRE_STANDALONE_DELTA_MM_PER_SEC
                        || anchor_drift > QUIET_RETIRE_STANDALONE_DELTA_MM_PER_SEC);
                let ready_since = self.body_ready_since(body);
                let local_rubble = self.rubble.has_local_activity(
                    grid_cell_at(min - rubble_margin),
                    grid_cell_at(max + rubble_margin),
                );
                let urgent = self.step.saturating_sub(ready_since) >= RETIREMENT_URGENT_AGE_STEPS;
                Some(Candidate {
                    member: SleepingMember {
                        id: body.id,
                        handle: body.handle,
                        pose,
                        size: body.size,
                        sleeping,
                    },
                    bounds: Aabb::new(min, max),
                    cells: body.members.len(),
                    grounded,
                    standalone,
                    ready_since,
                    local_rubble,
                    urgent,
                })
            })
            .collect();
        if candidates.is_empty() {
            return None;
        }
        candidates.sort_unstable_by(|a, b| {
            a.bounds
                .mins
                .y
                .total_cmp(&b.bounds.mins.y)
                .then_with(|| a.member.id.cmp(&b.member.id))
        });
        let n = candidates.len();
        let candidate_index: HashMap<RigidBodyHandle, usize> = candidates
            .iter()
            .enumerate()
            .map(|(idx, candidate)| (candidate.member.handle, idx))
            .collect();
        let mut supports = vec![Vec::new(); n];
        let mut supported_by = vec![Vec::new(); n];
        let mut external_body_support = vec![false; n];
        for (idx, candidate) in candidates.iter().enumerate() {
            let collider = self.physics.bodies[candidate.member.handle].colliders()[0];
            for other in support_contacts(&self.physics, collider) {
                let Some(other) = self.physics.colliders.get(other) else {
                    continue;
                };
                let Some(parent) = other.parent() else {
                    continue;
                };
                if let Some(&sup_idx) = candidate_index.get(&parent) {
                    if sup_idx != idx {
                        supports[idx].push(sup_idx);
                        supported_by[sup_idx].push(idx);
                    }
                } else {
                    external_body_support[idx] = true;
                }
            }
        }
        for idx in 0..n {
            supports[idx].sort_unstable();
            supports[idx].dedup();
            supported_by[idx].sort_unstable();
            supported_by[idx].dedup();
        }
        let downward_closure = |root: usize, already_selected: &[bool]| -> Option<Vec<usize>> {
            let mut closure = Vec::new();
            let mut in_closure = vec![false; n];
            let mut stack = VecDeque::new();
            if !already_selected[root] {
                in_closure[root] = true;
                stack.push_back(root);
            }
            while let Some(u) = stack.pop_front() {
                closure.push(u);
                if candidates[u].grounded {
                    continue;
                }
                if external_body_support[u] {
                    return None;
                }
                for &v in &supports[u] {
                    if !already_selected[v] && !in_closure[v] {
                        in_closure[v] = true;
                        stack.push_back(v);
                    }
                }
            }
            Some(closure)
        };
        let seed_key = |idx: usize| {
            let candidate = candidates[idx];
            let order = if candidate.urgent {
                SeedOrder::Urgent {
                    ready_since: candidate.ready_since,
                    idx,
                }
            } else {
                SeedOrder::Normal {
                    local_rubble: candidate.local_rubble,
                    awake: !candidate.member.sleeping,
                    idx,
                }
            };
            (!candidate.urgent, order)
        };
        let initial_nodes = (0..n)
            .filter(|&idx| candidates[idx].grounded)
            .min_by_key(|&idx| seed_key(idx))
            .map(|idx| vec![idx])
            .or_else(|| {
                let empty = vec![false; n];
                let mut ungrounded: Vec<usize> = (0..n).collect();
                ungrounded.sort_by_key(|&idx| seed_key(idx));
                ungrounded.into_iter().find_map(|idx| {
                    let closure = downward_closure(idx, &empty)?;
                    let mut b = candidates[closure[0]].bounds;
                    for &c in &closure[1..] {
                        b.mins = b.mins.min(candidates[c].bounds.mins);
                        b.maxs = b.maxs.max(candidates[c].bounds.maxs);
                    }
                    self.away_from_queued_terrain(b.mins, b.maxs)
                        .then_some(closure)
                })
            })?;
        let seed_sleeping = initial_nodes.iter().all(|&idx| candidates[idx].member.sleeping);
        let skip_neighbors =
            !seed_sleeping || (initial_nodes.len() == 1 && candidates[initial_nodes[0]].standalone);
        let mut bounds = candidates[initial_nodes[0]].bounds;
        for &idx in &initial_nodes[1..] {
            bounds.mins = bounds.mins.min(candidates[idx].bounds.mins);
            bounds.maxs = bounds.maxs.max(candidates[idx].bounds.maxs);
        }
        let mut selected = vec![false; n];
        let mut selected_list = Vec::new();
        let mut selected_cells = 0usize;
        let mut frontier = VecDeque::new();
        for idx in initial_nodes {
            selected[idx] = true;
            selected_list.push(idx);
            selected_cells += candidates[idx].cells;
            frontier.push_back(idx);
        }
        if !skip_neighbors {
            while let Some(u) = frontier.pop_front() {
                for &up in &supported_by[u] {
                    if selected[up] || !candidates[up].member.sleeping || candidates[up].standalone {
                        continue;
                    }
                    let Some(closure) = downward_closure(up, &selected) else {
                        continue;
                    };
                    if closure
                        .iter()
                        .any(|&idx| !candidates[idx].member.sleeping || candidates[idx].standalone)
                    {
                        continue;
                    }
                    let added_cells: usize = closure.iter().map(|&idx| candidates[idx].cells).sum();
                    if selected_list.len() + closure.len() > RETIREMENT_BATCH_MAX_BODIES
                        || selected_cells + added_cells > RETIREMENT_BATCH_MAX_CELLS
                    {
                        continue;
                    }
                    let mut next_mins = bounds.mins;
                    let mut next_maxs = bounds.maxs;
                    for &idx in &closure {
                        next_mins = next_mins.min(candidates[idx].bounds.mins);
                        next_maxs = next_maxs.max(candidates[idx].bounds.maxs);
                    }
                    if !self.away_from_queued_terrain(next_mins, next_maxs) {
                        continue;
                    }
                    bounds.mins = next_mins;
                    bounds.maxs = next_maxs;
                    for idx in closure {
                        selected[idx] = true;
                        selected_list.push(idx);
                        selected_cells += candidates[idx].cells;
                        frontier.push_back(idx);
                    }
                }
            }
        }
        let pack_anchor = bounds;
        if !skip_neighbors
            && selected_list.len() < RETIREMENT_PACK_MAX_BODIES
            && selected_cells < RETIREMENT_PACK_MAX_CELLS
        {
            for idx in 0..n {
                if selected[idx]
                    || !candidates[idx].grounded
                    || !candidates[idx].member.sleeping
                    || candidates[idx].standalone
                {
                    continue;
                }
                if selected_list.len() + 1 > RETIREMENT_PACK_MAX_BODIES
                    || selected_cells + candidates[idx].cells > RETIREMENT_PACK_MAX_CELLS
                {
                    continue;
                }
                let envelope = candidates[idx].bounds;
                let gap = (envelope.mins - pack_anchor.maxs)
                    .max(pack_anchor.mins - envelope.maxs)
                    .max(Vector::ZERO);
                if gap.length() <= PACK_RADIUS {
                    let next_mins = bounds.mins.min(envelope.mins);
                    let next_maxs = bounds.maxs.max(envelope.maxs);
                    if !self.away_from_queued_terrain(next_mins, next_maxs) {
                        continue;
                    }
                    selected[idx] = true;
                    selected_list.push(idx);
                    selected_cells += candidates[idx].cells;
                    bounds.mins = next_mins;
                    bounds.maxs = next_maxs;
                }
            }
        }
        let mut in_degree = vec![0usize; n];
        let mut dependents = vec![Vec::new(); n];
        for &u in &selected_list {
            for &sup in &supports[u] {
                if selected[sup] && sup != u {
                    in_degree[u] += 1;
                    dependents[sup].push(u);
                }
            }
        }
        let mut ready = std::collections::BinaryHeap::new();
        for &u in &selected_list {
            if in_degree[u] == 0 {
                ready.push(std::cmp::Reverse(u));
            }
        }
        let mut ordered = Vec::with_capacity(selected_list.len());
        let mut emitted = vec![false; n];
        while let Some(std::cmp::Reverse(u)) = ready.pop() {
            if emitted[u] {
                continue;
            }
            emitted[u] = true;
            ordered.push(u);
            for &dep in &dependents[u] {
                in_degree[dep] -= 1;
                if in_degree[dep] == 0 {
                    ready.push(std::cmp::Reverse(dep));
                }
            }
        }
        if ordered.len() < selected_list.len() {
            selected_list.sort_unstable();
            for u in selected_list {
                if !emitted[u] {
                    ordered.push(u);
                }
            }
        }
        let connected: HashSet<_> = ordered
            .iter()
            .map(|&idx| candidates[idx].member.handle)
            .collect();
        let members: Vec<_> = ordered
            .iter()
            .map(|&idx| candidates[idx].member)
            .collect();
        let first = members[0];
        let nearby = self.retirement_nearby(bounds);
        Some(RetirementBatch {
            seed: first,
            members,
            member_handles: connected,
            prefixes: None,
            nearby,
            bounds,
            started_step: self.step,
            work_units: 0,
            dependencies: retirement::CellDependencies::default(),
            raster_dependencies: Vec::new(),
            revision_changes: retirement::RevisionChangeJournal::default(),
            revision_cursor: retirement::RevisionChangeCursor::default(),
            rubble_reservations: Arc::new(BlockCellSet::default()),
            current: 0,
            raster: retirement::Rasterization::default(),
            staging: None,
            staged_cells: HashSet::new(),
            staged_handles: HashMap::new(),
            placements: Vec::new(),
            deposit_plan: ReturnDepositPlan::default(),
            rejected: Vec::new(),
            changed_blocks: BTreeMap::new(),
            unjoined_shapes: BTreeMap::new(),
            pending_seams: BTreeSet::new(),
            prepared_shapes: Vec::new(),
            shape_work: None,
            seam_work: None,
            collider_sources: BTreeMap::new(),
            wakes: None,
            contact_scan: RetirementContacts::default(),
            retained_supports: Vec::new(),
            pages: ReturnPages::default(),
        })
    }

    #[cfg(test)]
    fn retirement_batch_valid(&self, batch: &RetirementBatch) -> bool {
        let body_probe = self.loose_collision.body_probe(&self.physics);
        if !batch.dependencies.matches(&self.terrain, &self.rubble.ground, |cell| {
                body_probe.occupied_excluding(cell, |handle| {
                    staged_body_excluded(handle, batch.dependencies.body_read_context(), &batch.staged_handles)
                })
            })
            || !batch.raster_dependencies.iter().all(|dependencies| {
                let context = dependencies.body_read_context();
                dependencies.matches(&self.terrain, &self.rubble.ground, |cell| {
                    body_probe.occupied_excluding(cell, |handle| {
                        staged_body_excluded(handle, context, &batch.staged_handles)
                    })
                })
            })
            || {
                let dependencies = batch.raster.dependencies();
                let context = dependencies.body_read_context();
                !dependencies.matches(&self.terrain, &self.rubble.ground, |cell| {
                    body_probe.occupied_excluding(cell, |handle| {
                        staged_body_excluded(handle, context, &batch.staged_handles)
                    })
                })
            }
        {
            return false;
        }
        !self.retirement_waits_for_pending_work(batch) && self.retirement_batch_static_valid(batch).is_ok()
    }

    fn body_ready_since(&self, body: &FragmentBody) -> u64 {
        if self.physics.bodies[body.handle].is_sleeping() {
            body.sleeping_since.unwrap_or(self.step)
        } else {
            body.quiet_rest_since.unwrap_or(self.step)
        }
    }

    fn impacted_body_ids(&self) -> HashSet<u32> {
        self.impacts
            .iter()
            .filter_map(|impact| match impact.target {
                Target::Body { id, .. } => Some(id),
                Target::Terrain { .. } => None,
            })
            .collect()
    }

    fn body_eligible_for_retirement(
        &self,
        body: &FragmentBody,
        ceiling: usize,
        impacted: &HashSet<u32>,
    ) -> bool {
        let rigid = &self.physics.bodies[body.handle];
        let sleeping = rigid.is_sleeping();
        if !(sleeping || body.quiet_rest_ready(self.step))
            || self.step < body.retirement_retry_after
            || body.return_budget_blocks(self.terrain_revision, ceiling)
            || body.raster_rejected_at == Some(self.terrain_revision)
            || impacted.contains(&body.id)
            || !body.ready_for_return(&self.physics, self.step)
        {
            return false;
        }
        let (min, max) = box_envelope(*rigid.position(), body.size);
        self.away_from_queued_terrain(min, max)
    }

    fn has_grounded_retirement_candidate(
        &self,
        ceiling: usize,
        exclude: &HashSet<RigidBodyHandle>,
    ) -> bool {
        let impacted = self.impacted_body_ids();
        self.bodies.iter().enumerate().any(|(index, body)| {
            !exclude.contains(&body.handle)
                && self.body_eligible_for_retirement(body, ceiling, &impacted)
                && !self.rests_on_body(index)
        })
    }

    fn retirement_batch_ready_to_commit(&self) -> bool {
        self.retirement_batch.as_ref().is_some_and(|batch| {
            batch.wakes.is_some()
                && batch.changed_blocks.is_empty()
                && batch.pending_seams.is_empty()
        })
    }

    fn retirement_waits_for_pending_work(&self, batch: &RetirementBatch) -> bool {
        !self.away_from_queued_terrain(batch.bounds.mins, batch.bounds.maxs)
            || self.impacts.iter().any(|impact| {
                matches!(impact.target, Target::Body { id, .. } if batch.members.iter().any(|member| member.id == id))
            })
    }

    fn retirement_batch_static_valid(
        &self,
        batch: &RetirementBatch,
    ) -> Result<(), RetirementDiscardReason> {
        if !batch.pages.terrain.is_current(&self.terrain)
            || batch.collider_sources.iter().any(|(&key, &revision)| {
                self.terrain_block_revision(key) != revision
            })
        {
            return Err(RetirementDiscardReason::Terrain);
        }
        if !batch.members.iter().all(|member| {
            let Some(rigid) = self.physics.bodies.get(member.handle) else {
                return false;
            };
            if member.sleeping {
                rigid.is_sleeping() && *rigid.position() == member.pose
            } else {
                let quiet_ok = rigid.is_sleeping()
                    || self
                        .bodies
                        .iter()
                        .find(|body| body.handle == member.handle)
                        .is_some_and(|body| body.quiet_rest_ready(self.step));
                quiet_ok
                    && pose_delta_mm_per_second(member.pose, *rigid.position(), member.size)
                        <= QUIET_RETIRE_ANCHOR_DRIFT_MM_PER_SEC
            }
        }) {
            return Err(RetirementDiscardReason::NeighborMovedOrWoken);
        }
        Ok(())
    }

    fn retirement_batch_environment_valid(
        &mut self,
        batch: &mut RetirementBatch,
    ) -> Result<(), RetirementDiscardReason> {
        self.retirement_batch_static_valid(batch)?;
        let nearby = self.retirement_nearby(batch.bounds);
        let retained_support_changed = batch.retained_supports.iter().any(|member| {
            let current = nearby.iter().find(|current| current.handle == member.handle);
            current.is_none_or(|current| {
                current.id != member.id || current.pose != member.pose || current.sleeping != member.sleeping
            })
        });
        if retained_support_changed {
            return Err(RetirementDiscardReason::NeighborMovedOrWoken);
        }
        let nearby_changed = nearby.len() != batch.nearby.len()
            || nearby.iter().zip(&batch.nearby).any(|(a, b)| {
                a.id != b.id
                    || a.sleeping != b.sleeping
                    || (a.pose != b.pose && (a.sleeping || !batch.member_handles.contains(&a.handle)))
            });
        if nearby_changed {
            batch.nearby = nearby;
            batch.contact_scan = RetirementContacts::default();
            batch.wakes = None;
        }
        Ok(())
    }

    fn retirement_dependencies_valid_slice(
        &self,
        batch: &mut RetirementBatch,
        work: &mut WorkBudget,
    ) -> retirement::DependencyValidation {
        let body_probe = self.loose_collision.body_probe(&self.physics);
        let terrain_revision = |cell| self.terrain_block_revision(cell);
        let rubble_revision = |cell| self.rubble_block_revision(cell);
        let revisions = retirement::DependencyRevisionSources {
            terrain: &terrain_revision,
            rubble: &rubble_revision,
            body_global: self.body_revision,
        };
        let staged_handles = &batch.staged_handles;
        loop {
            let main_dependencies = &batch.dependencies;
            let raster_dependencies = &batch.raster_dependencies;
            let current_raster_dependencies = batch.raster.dependencies();
            let (revision_cursor, revision_changes) = (&mut batch.revision_cursor, &mut batch.revision_changes);
            let (change, block) = match revision_cursor.next(revision_changes, work, |change, after| {
                std::iter::once(main_dependencies)
                    .chain(raster_dependencies.iter())
                    .chain(std::iter::once(current_raster_dependencies))
                    .filter_map(|dependencies| {
                        dependencies.next_body_read_block(change.min_block, change.max_block, after)
                    })
                    .min()
            }) {
                Ok(Some(change)) => change,
                Ok(None) => break,
                Err(()) => return retirement::DependencyValidation::Pending,
            };
            let current_revision = match change.kind {
                retirement::ReadKind::Terrain => terrain_revision(block),
                retirement::ReadKind::Rubble => rubble_revision(block),
                retirement::ReadKind::Landing | retirement::ReadKind::Passage => {
                    self.rubble.ground.landing_block_revision(block)
                }
                retirement::ReadKind::Body => self.body_revision,
            };
            for dependencies in batch
                .raster_dependencies
                .iter_mut()
                .chain(std::iter::once(&mut batch.dependencies))
                .chain(std::iter::once(batch.raster.dependencies_mut()))
            {
                dependencies.mark_changed_block_cells(
                    change.kind,
                    block,
                    change.revision,
                    current_revision,
                    change.cell_range,
                );
            }
        }
        for dependencies in batch
            .raster_dependencies
            .iter_mut()
            .chain(std::iter::once(&mut batch.dependencies))
            .chain(std::iter::once(batch.raster.dependencies_mut()))
        {
            let context = dependencies.body_read_context();
            match dependencies.validate_slice(
                &self.terrain,
                &self.rubble.ground,
                |cell| body_probe.occupied_excluding(cell, |handle| {
                    staged_body_excluded(handle, context, staged_handles)
                }),
                revisions,
                work,
            ) {
                retirement::DependencyValidation::Valid => {}
                result => return result,
            }
        }
        retirement::DependencyValidation::Valid
    }

    fn retirement_nearby(&self, bounds: Aabb) -> Vec<SleepingMember> {
        let margin = Vector::splat(retirement::PLACEMENT_MARGIN + CELL_SIZE);
        let mut nearby: Vec<_> = self
            .bodies
            .iter()
            .filter_map(|body| {
                let rigid = self.physics.bodies.get(body.handle)?;
                let pose = *rigid.position();
                let (min, max) = box_envelope(pose, body.size);
                (0..3)
                    .all(|axis| {
                        bounds.mins[axis] - margin[axis] <= max[axis]
                            && min[axis] <= bounds.maxs[axis] + margin[axis]
                    })
                    .then_some(SleepingMember {
                        id: body.id,
                        handle: body.handle,
                        pose,
                        size: body.size,
                        sleeping: rigid.is_sleeping(),
                    })
            })
            .collect();
        nearby.sort_unstable_by_key(|member| member.id);
        nearby
    }

    fn away_from_queued_terrain(&self, min: Vector, max: Vector) -> bool {
        let cell_margin = Vector::splat(CELL_SIZE);
        let min_cell = grid_cell_at(min - cell_margin);
        let max_cell = grid_cell_at(max + cell_margin);
        let min_block = min_cell.block();
        let max_block = max_cell.block();
        let block_overlaps = |block: &Cell| {
            (0..3).all(|axis| (min_block.0[axis]..=max_block.0[axis]).contains(&block.0[axis]))
        };
        let queued_blocked = if self.queued_detached_members.block_count() == 0
            && self.release_queue.is_empty()
            && !self.queued_blocks.is_empty()
        {
            // Synthetic unit tests write directly to queued_blocks without queued_detached_members.
            let margin = Vector::splat(retirement::PLACEMENT_MARGIN + CELL_SIZE);
            let smin = grid_cell_at(min - margin).block();
            let smax = grid_cell_at(max + margin).block();
            self.queued_blocks.iter().any(|block| {
                (0..3).all(|axis| (smin.0[axis]..=smax.0[axis]).contains(&block.0[axis]))
            })
        } else {
            self.queued_detached_members.intersects_box(min_cell, max_cell)
        };
        !queued_blocked
            && !self.damage.has_detached_near(min_cell, max_cell, &block_overlaps)
            && !self.next_damage.has_detached_near(min_cell, max_cell, &block_overlaps)
    }

    fn return_body(&mut self, index: usize, placement: PreparedReturn, report: &mut StepReport) {
        let body = &self.bodies[index];
        if let Some(since) = body.sleeping_since {
            report.max_sleeping_body_age_steps = report.max_sleeping_body_age_steps
                .max(self.step.saturating_sub(since));
        }
        let before = body.stock;
        let body_id = body.id;
        let rubble_stock = placement.rubble.stock();
        debug_assert_eq!(before.cells, placement.terrain_stock.cells + rubble_stock.cells);
        self.remove_fragment_physics(body_id, body.handle, before);
        self.rubble.accept_return_batch(placement.rubble, self.step);
        let transfer = self.return_stats.record(
            body_id,
            before,
            placement.terrain_stock,
            rubble_stock,
            Stock::default(),
        );
        report.return_transfer = Some(transfer);
        report.return_transfers.push(transfer);
        report.returned_bodies += 1;
        report.return_rubble_cells += rubble_stock.cells;
        report.return_rubble_bodies += usize::from(rubble_stock.cells > 0);
    }

    fn rests_on_body(&self, index: usize) -> bool {
        self.rests_on_body_without(index, |_| false)
    }

    fn rests_on_body_without(
        &self,
        index: usize,
        staged: impl Fn(RigidBodyHandle) -> bool,
    ) -> bool {
        let rigid = &self.physics.bodies[self.bodies[index].handle];
        let collider = rigid.colliders()[0];
        let mut body_support = false;
        for other in support_contacts(&self.physics, collider) {
            let Some(other) = self.physics.colliders.get(other) else {
                continue;
            };
            if other.parent().is_none_or(&staged) {
                return false;
            }
            body_support = true;
        }
        body_support
    }

    fn settled_internal_support_only(
        &self,
        index: usize,
        members: &HashSet<RigidBodyHandle>,
    ) -> bool {
        let body = &self.bodies[index];
        let rigid = &self.physics.bodies[body.handle];
        let (min, max) = box_envelope(*rigid.position(), body.size);
        let margin = Vector::splat(retirement::PLACEMENT_MARGIN + CELL_SIZE);
        if self
            .rubble
            .has_local_activity(grid_cell_at(min - margin), grid_cell_at(max + margin))
        {
            return false;
        }
        let collider = rigid.colliders()[0];
        let mut body_support = false;
        for other in support_contacts(&self.physics, collider) {
            let Some(handle) = self.physics.colliders.get(other).and_then(|collider| collider.parent()) else {
                return false;
            };
            if !members.contains(&handle) {
                return false;
            }
            let support_ready = self.physics.bodies[handle].is_sleeping()
                || self
                    .bodies
                    .iter()
                    .find(|body| body.handle == handle)
                    .is_some_and(|body| body.quiet_rest_ready(self.step));
            if !support_ready {
                return false;
            }
            body_support = true;
        }
        body_support
    }

    fn plan_retirement(&self, index: usize) -> Placement {
        let body = &self.bodies[index];
        let pose = *self.physics.bodies[body.handle].position();
        let blockers = self.retirement_blockers(index, |_| false);
        let floor_columns = &self.floor_columns;
        retirement::Rasterization::default().advance_with_rubble_and_floor(
            &body.members,
            &body.released_faces,
            body.origin,
            pose,
            &self.terrain,
            &HashSet::new(),
            &self.rubble.ground,
            &blockers,
            |cell| floor_columns.contains(cell),
            &mut WorkBudget::new(usize::MAX),
        ).unwrap()
    }

    fn retirement_blockers(
        &self,
        index: usize,
        staged: impl Fn(RigidBodyHandle) -> bool,
    ) -> Vec<retirement::Blocker<'_>> {
        let body = &self.bodies[index];
        let pose = *self.physics.bodies[body.handle].position();
        let (min, max) = box_envelope(pose, body.size);
        let margin = Vector::splat(retirement::PLACEMENT_MARGIN);
        self.bodies
            .iter()
            .enumerate()
            .filter(|(other_index, other)| *other_index != index && !staged(other.handle))
            .filter_map(|(_, other)| {
                let rigid = self.physics.bodies.get(other.handle)?;
                let collider = &self.physics.colliders[rigid.colliders()[0]];
                let pose = *collider.position();
                let (other_min, other_max) = box_envelope(pose, other.size);
                (0..3)
                    .all(|axis| {
                        min[axis] - margin[axis] < other_max[axis]
                            && other_min[axis] < max[axis] + margin[axis]
                    })
                    .then(|| retirement::Blocker {
                        world_bounds: Aabb::new(other_min, other_max),
                        world_to_local: pose.inverse(),
                        voxels: collider
                            .shape()
                            .as_voxels()
                            .expect("fragment voxel collider"),
                        tolerance: self.physics.integration_parameters.allowed_linear_error(),
                    })
            })
            .collect()
    }

    pub fn retirement_diagnostics(&self) -> Vec<BodyRetirementStatus> {
        let mut diagnostics: Vec<_> = self
            .bodies
            .iter()
            .enumerate()
            .map(|(index, body)| {
                let rigid = &self.physics.bodies[body.handle];
                let sleeping = rigid.is_sleeping();
                let sleeping_steps = body.sleeping_since.map_or(0, |start| self.step - start);
                let center_meters = rigid.center_of_mass().to_array();
                let outside_terrain = center_meters
                    .iter()
                    .zip(sprengplatz::SIZE_CELLS)
                    .any(|(&value, size)| !(0.0..size as f32 * CELL_SIZE).contains(&value));
                let placement = (body.members.len() <= MAX_RETURN_DIAGNOSTIC_CELLS)
                    .then(|| self.plan_retirement(index));
                let supporting_body = self.rests_on_body(index);
                let status = if !sleeping {
                    "awake"
                } else if sleeping_steps < RETURN_AFTER_STEPS {
                    "sleepTime"
                } else if body.return_budget_blocked_at.is_some_and(|(revision, _)| revision == self.terrain_revision) {
                    "retainedByCommitBudget"
                } else if body.raster_rejected_at == Some(self.terrain_revision) {
                    "retainedRasterGeometry"
                } else if supporting_body {
                    "waitingForSupportingBody"
                } else {
                    "waitingForBudget"
                };
                BodyRetirementStatus {
                    body_id: body.id,
                    cells: body.members.len(),
                    center_meters,
                    outside_terrain,
                    sleeping,
                    sleeping_steps,
                    eligible_seconds: rigid.activation().time_since_can_sleep,
                    speed_mps: rigid.linvel().length(),
                    rotation_speed_radps: rigid.angvel().length(),
                    return_attempts: body.return_attempts,
                    supporting_body,
                    status,
                    placement_terrain_cells: placement.as_ref().map_or(0, |p| p.terrain.len()),
                    placement_no_room_cells: placement.as_ref().map_or(0, |p| p.no_room_cells),
                    placement_unsupported_cells: placement
                        .as_ref()
                        .map_or(0, |p| (p.rubble.len() + p.particles.len()).saturating_sub(p.no_room_cells)),
                }
            })
            .collect();
        diagnostics.sort_unstable_by_key(|body| body.body_id);
        diagnostics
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
        self.take_projection_changes(true)
    }

    pub(crate) fn take_projection_changes(&mut self, include_material_blocks: bool) -> WorldChanges {
        self.dirty_blocks.extend(self.terrain.take_material_change_keys());
        let mut material_blocks = crate::structure::MaterialBlocks::default();
        if include_material_blocks {
            material_blocks.offsets.push(0);
        }
        let blocks = std::mem::take(&mut self.dirty_blocks)
            .into_iter()
            .filter_map(|key| {
                let bits = rubble_display::block_bits(&self.terrain, &self.rubble.ground, key);
                if bits == [0; 512] && !self.published_block_bits.contains_key(&key) {
                    return None;
                }
                let digest = rubble_display::material_digest(&self.terrain, &self.rubble.ground, key);
                if self.published_block_bits.get(&key) == Some(&bits)
                    && self.published_block_materials.get(&key) == Some(&digest)
                {
                    return None;
                }
                if bits == [0; 512] {
                    self.published_block_bits.remove(&key);
                    self.published_block_materials.remove(&key);
                } else {
                    self.published_block_bits.insert(key, bits);
                    self.published_block_materials.insert(key, digest);
                }
                if include_material_blocks {
                    let materials = rubble_display::block_materials(&self.terrain, &self.rubble.ground, key);
                    material_blocks.push_block(key, &materials);
                }
                Some(BlockChange { key: key.0, bits })
            })
            .collect();
        WorldChanges {
            blocks,
            material_blocks,
            body_materials: if self.new_body_materials.len() == 1 {
                self.new_body_materials.pop().unwrap()
            } else {
                std::mem::take(&mut self.new_body_materials).into_iter().flatten().collect()
            },
            new_bodies: std::mem::take(&mut self.new_bodies),
            removed_ids: std::mem::take(&mut self.removed_ids),
            particles: std::mem::take(&mut self.particles),
        }
    }

    #[cfg(any(test, target_arch = "wasm32"))]
    fn refresh_terrain_colliders(&mut self, changed: impl Iterator<Item = Cell>) {
        let mut rebuild = BTreeSet::new();
        for cell in changed {
            self.dirty_blocks.insert(cell.block());
            self.collect_collider_blocks(cell, &mut rebuild);
        }
        self.rebuild_terrain_colliders(rebuild);
    }

    fn collect_collider_blocks(&self, cell: Cell, rebuild: &mut BTreeSet<Cell>) {
        rebuild.insert(cell.block());
        rebuild.extend(
            collider_seam_neighbors(cell)
                .filter(|&neighbor| self.terrain.contains(neighbor))
                .map(Cell::block),
        );
    }

    #[cfg(any(test, target_arch = "wasm32"))]
    fn rebuild_terrain_colliders(&mut self, rebuild: BTreeSet<Cell>) {
        // In the pinned Parry build, deleting the last voxel in an internal
        // chunk can panic during BVH removal. Rebuild from final occupancy.
        let shapes = rebuild
            .into_iter()
            .map(|key| (key, terrain_shape(&self.terrain, key)))
            .collect();
        self.install_terrain_colliders(shapes);
    }

    fn install_terrain_colliders(&mut self, shapes: Vec<(Cell, Option<SharedShape>)>) {
        self.terrain_revision += u64::from(!shapes.is_empty());
        let rebuild: BTreeSet<_> = shapes.iter().map(|(key, _)| *key).collect();
        if let Some(plan) = &mut self.large_release {
            plan.invalidate_shapes(&rebuild);
        }
        for (key, shape) in shapes {
            self.set_terrain_collider(key, shape);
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
                    if rebuild.contains(&neighbor) {
                        join_terrain_colliders(
                            &mut self.physics,
                            &self.terrain_colliders,
                            key,
                            neighbor,
                        );
                    } else {
                        self.join_rebuilt_to_unchanged(key, neighbor);
                    }
                }
            }
        }
    }

    fn prepare_terrain_seams(
        &self,
        key: Cell,
        shapes: &BTreeMap<Cell, Option<SharedShape>>,
    ) -> Option<SharedShape> {
        let mut shape = shapes[&key].clone()?;
        let voxels = shape.make_mut().as_voxels_mut().unwrap();
        for (neighbor, _) in neighbors(key) {
            if let Some(mut neighbor_shape) = collider_work::collider_shape(self, shapes, neighbor) {
                let neighbor_voxels = neighbor_shape.make_mut().as_voxels_mut().unwrap();
                join_voxel_faces(voxels, neighbor_voxels, grid_offset(neighbor.origin(), key.origin()));
            }
        }
        Some(shape)
    }

    fn set_terrain_collider(&mut self, key: Cell, shape: Option<SharedShape>) {
        self.terrain_block_revisions.insert(key, self.terrain_revision);
        self.record_retirement_revision_change(retirement::ReadKind::Terrain, key, self.terrain_revision);
        match (self.terrain_colliders.get(&key).copied(), shape) {
            (Some(handle), Some(shape)) => self.physics.colliders[handle].set_shape(shape),
            (None, Some(shape)) => {
                let collider = ColliderBuilder::new(shape)
                    .translation(local_meters(key.origin(), WORLD_ORIGIN))
                    .friction(0.8);
                self.terrain_colliders.insert(key, self.physics.colliders.insert(collider));
            }
            (Some(handle), None) => {
                self.physics.remove_collider(handle);
                self.terrain_colliders.remove(&key);
            }
            (None, None) => {}
        }
    }

    fn join_rebuilt_to_unchanged(&mut self, key: Cell, neighbor: Cell) {
        let (Some(&first), Some(&second)) = (
            self.terrain_colliders.get(&key),
            self.terrain_colliders.get(&neighbor),
        ) else {
            return;
        };
        // Parry's seam operation mutates both shapes. The unchanged side
        // already has correct face flags and may support sleeping bodies.
        let mut unchanged = self.physics.colliders[second].shared_shape().clone();
        let first = self.physics.colliders[first]
            .shape_mut()
            .as_voxels_mut()
            .unwrap();
        let unchanged = unchanged.make_mut().as_voxels_mut().unwrap();
        join_voxel_faces(
            first,
            unchanged,
            grid_offset(neighbor.origin(), key.origin()),
        );
    }

    fn insert_fragment(
        &mut self,
        fragment: PreparedFragment,
        mut cells: Vec<Voxel>,
        pose: Pose,
        velocity: Vector,
    ) -> RigidBodyHandle {
        cells.sort_unstable_by_key(|voxel| voxel.cell.order_zyx());
        let body_cells = cells.iter()
            .map(|voxel| grid_offset(voxel.cell, fragment.origin).to_array())
            .collect();
        let materials = if self.terrain.tracks_material_changes() {
            cells.iter().map(|voxel| voxel.material_id).collect()
        } else {
            Vec::new()
        };
        self.insert_prepared_fragment(fragment, cells, body_cells, materials, pose, velocity)
    }

    fn insert_prepared_fragment(
        &mut self,
        fragment: PreparedFragment,
        cells: Vec<Voxel>,
        body_cells: Vec<[i32; 3]>,
        materials: Vec<u8>,
        pose: Pose,
        velocity: Vector,
    ) -> RigidBodyHandle {
        self.loose_collision.body_bounds_changed(&self.rubble.ground, pose, fragment.size);
        let mass = precise_inertia(fragment.mass);
        let mut body = RigidBodyBuilder::dynamic()
            .pose(pose)
            .linvel(velocity)
            .ccd_enabled(self.haufen.is_some())
            .gyroscopic_forces_enabled(false)
            .additional_mass_properties(mass);
        if self.haufen.is_none() {
            // Damp residual rolling in loaded voxel contacts so the whole
            // pile can reach Rapier's normal sleep state.
            body = body
                .linear_damping(0.35)
                .angular_damping(debris_angular_damping(cells.len()));
        }
        let (handle, _) = self.physics.insert(body, fragment.collider);
        if self.haufen.is_none() {
            // Voxel contact corrections can keep an otherwise still island
            // awake. Use one cell per second as Rapier's linear sleep scale.
            self.physics.bodies[handle]
                .activation_mut()
                .normalized_linear_threshold = CELL_SIZE;
        }
        let id = self.next_body_id;
        self.next_body_id = id.checked_add(1).expect("fragment ID range");
        if !materials.is_empty() {
            self.new_body_materials.push(materials);
        }
        self.new_bodies.push(NewBody {
            id,
            origin: fragment.origin.0,
            cells: body_cells,
        });
        self.body_stock.add(fragment.stock);
        self.record_retirement_body_change(id, pose, pose, fragment.size);
        self.body_revision += 1;
        self.bodies.push(FragmentBody {
            id,
            handle,
            origin: fragment.origin,
            members: cells,
            released_faces: fragment.released_faces,
            stock: fragment.stock,
            sleeping_since: None,
            quiet_rest_since: None,
            quiet_rest_anchor: None,
            quiet_rest_step_delta: 0.0,
            retirement_retry_after: 0,
            retirement_discard_streak: 0,
            return_attempts: 0,
            raster_rejected_at: None,
            return_budget_blocked_at: None,
            size: fragment.size,
            previous_pose: pose,
            previous_center: self.physics.bodies[handle].center_of_mass(),
            center_drift_per_step: Vector::ZERO,
            quiet_contact_steps: 0,
            last_active_contact: None,
            contact_drift_mm_per_second: 0.0,
            escaped: false,
        });
        handle
    }
}

fn debris_angular_damping(cells: usize) -> f32 {
    let volume_m3 = cells as f32 * CELL_SIZE.powi(3);
    4.0 / volume_m3.cbrt().max(1.0)
}

fn support_contacts(
    physics: &PhysicsWorld,
    collider: ColliderHandle,
) -> impl Iterator<Item = ColliderHandle> + '_ {
    physics
        .contact_pairs_with(collider)
        .filter_map(move |pair| {
            let (other, sign) = if pair.collider1 == collider {
                (pair.collider2, -1.0)
            } else {
                (pair.collider1, 1.0)
            };
            (pair.has_any_active_contact()
                && pair
                    .solver_manifolds()
                    .iter()
                    .any(|manifold| sign * manifold.data.normal.y > 0.25))
            .then_some(other)
        })
}

fn pose_delta_mm_per_second(before: Pose, after: Pose, size: Vector) -> f32 {
    let translation = (after.translation - before.translation).length();
    let a = before.rotation.to_array();
    let b = after.rotation.to_array();
    let sign = if (0..4).map(|axis| a[axis] * b[axis]).sum::<f32>() < 0.0 {
        -1.0
    } else {
        1.0
    };
    let quaternion_delta = (0..4)
        .map(|axis| (a[axis] - sign * b[axis]).powi(2))
        .sum::<f32>()
        .sqrt();
    (translation + 2.0 * quaternion_delta * size.length()) * 60_000.0
}

fn grid_cell_at(position: Vector) -> Cell {
    Cell((position / CELL_SIZE).floor().to_array().map(|v| v as i32))
}

fn surface_voxel(position: Vector, material_at: impl Fn(Cell) -> Option<u8>) -> Option<(Cell, u8)> {
    let cell = grid_cell_at(position);
    if let Some(material) = material_at(cell) {
        return Some((cell, material));
    }
    crate::structure::cells(Cell(cell.0.map(|v| v - 1)), Cell([3; 3]))
        .filter_map(|candidate| material_at(candidate).map(|material| (candidate, material)))
        .min_by(|(a, _), (b, _)| {
            let distance = |cell| {
                let center = local_meters(cell, WORLD_ORIGIN) + Vector::splat(CELL_SIZE * 0.5);
                (center - position).length_squared()
            };
            distance(*a).total_cmp(&distance(*b))
        })
}

fn floor_penetration(
    terrain: &Terrain,
    voxels: &Voxels,
    pose: Pose,
    size: Vector,
    mut depth: f32,
) -> f32 {
    const FLOOR_TOP: f32 = 2.0 * CELL_SIZE;
    let (min, max) = box_envelope(pose, size);
    let query_top = FLOOR_TOP - depth.max(0.002);
    if min.y >= query_top {
        return depth;
    }
    let local_query = Aabb::new(min, Vector::new(max.x, max.y.min(query_top), max.z))
        .transform_by(&pose.inverse());
    let corner_offsets: [Vector; 8] = std::array::from_fn(|corner| {
        pose.rotation
            * Vector::from_array(std::array::from_fn(|axis| {
                if corner & (1 << axis) == 0 {
                    -CELL_SIZE * 0.5
                } else {
                    CELL_SIZE * 0.5
                }
            }))
    });
    for voxel in voxels.voxels_intersecting_local_aabb(&local_query) {
        let center = pose * voxel.center;
        for offset in corner_offsets {
            let point = center + offset;
            if point.y >= FLOOR_TOP - depth {
                continue;
            }
            let column = Cell([
                (point.x / CELL_SIZE).floor() as i32,
                1,
                (point.z / CELL_SIZE).floor() as i32,
            ]);
            if terrain.contains(column) {
                depth = depth.max(FLOOR_TOP - point.y);
            } else if terrain.contains(column.offset(1, -1)) {
                depth = depth.max(CELL_SIZE - point.y);
            }
        }
    }
    depth
}

fn box_envelope(pose: Pose, size: Vector) -> (Vector, Vector) {
    let half = size * 0.5;
    let center = pose * half;
    let r = pose.rotation;
    let radius = (r * Vector::X).abs() * half.x
        + (r * Vector::Y).abs() * half.y
        + (r * Vector::Z).abs() * half.z;
    (center - radius, center + radius)
}

fn body_change_cells(before: Pose, after: Pose, size: Vector) -> (Cell, Cell) {
    let (before_min, before_max) = box_envelope(before, size);
    let (after_min, after_max) = box_envelope(after, size);
    let minimum = Vector::new(
        before_min.x.min(after_min.x),
        before_min.y.min(after_min.y),
        before_min.z.min(after_min.z),
    ) - Vector::splat(CELL_SIZE);
    let maximum = Vector::new(
        before_max.x.max(after_max.x),
        before_max.y.max(after_max.y),
        before_max.z.max(after_max.z),
    ) + Vector::splat(CELL_SIZE);
    let cell = |point: Vector| {
        Cell((point / CELL_SIZE).floor().to_array().map(|coordinate| coordinate as i32))
    };
    (cell(minimum), cell(maximum))
}

#[cfg(test)]
fn body_change_blocks(before: Pose, after: Pose, size: Vector) -> (Cell, Cell) {
    let (min_cell, max_cell) = body_change_cells(before, after, size);
    (min_cell.block(), max_cell.block())
}

fn topology_allowance(report: &StepReport) -> usize {
    EDIT_AND_TOPOLOGY_STEP_UNITS.saturating_sub(report.edit_work_units)
        .min(TOPOLOGY_STEP_UNITS)
        .saturating_sub(report.connectivity_work_units)
}

fn untrack_release_age(ages: &mut BTreeMap<u64, usize>, since: u64) {
    let mut entry = match ages.entry(since) {
        std::collections::btree_map::Entry::Occupied(entry) => entry,
        std::collections::btree_map::Entry::Vacant(_) => unreachable!("queued fragment age was not recorded"),
    };
    if *entry.get() == 1 {
        entry.remove();
    } else {
        *entry.get_mut() -= 1;
    }
}

fn cell_distance_squared(cell: Cell, center: Cell) -> i32 {
    (0..3).map(|axis| (cell.0[axis] - center.0[axis]).pow(2)).sum()
}

#[cfg(test)]
fn fragment_distance(fragment: &[Voxel], centers: &[Cell]) -> i32 {
    fragment
        .iter()
        .flat_map(|voxel| {
            centers.iter().map(move |&center| cell_distance_squared(voxel.cell, center))
        })
        .min()
        .unwrap_or(0)
}

fn fragment_center(cells: &[Voxel]) -> Vector {
    let origin = bounds(cells).min;
    let mass = mass_from_cells(cells, origin);
    local_meters(origin, WORLD_ORIGIN) + Vector::from_array(mass.center.map(|m| m as f32))
}

fn material_centers(
    members: &[Voxel],
    origin: Cell,
    pose: Pose,
) -> impl Iterator<Item = (u8, u32, Vector)> {
    let mut centers = MaterialCenters::default();
    centers.add(members, origin);
    centers.into_world(pose)
}

fn local_particle_groups(
    members: &[Voxel],
    origin: Cell,
    pose: Pose,
) -> impl Iterator<Item = (u8, u32, Vector)> {
    assert!(members.len() <= LARGE_FALLBACK_CELLS);
    let mut groups = BTreeMap::new();
    for voxel in members {
        let tile = Cell(voxel.cell.0.map(|axis| axis.div_euclid(4)));
        let (_, count) = groups.entry((tile, voxel.material_id)).or_insert((voxel.cell, 0));
        *count += 1;
    }
    groups.into_iter().map(move |((_, material_id), (cell, count))| {
        let position = pose * (local_meters(cell, origin) + Vector::splat(0.5 * CELL_SIZE));
        (material_id, count, position)
    })
}

#[derive(Default)]
struct MaterialCenters([(u32, Vector); crate::material::COUNT]);

impl MaterialCenters {
    fn add(&mut self, members: &[Voxel], origin: Cell) {
        for voxel in members {
            self.add_voxel(voxel, origin);
        }
    }

    fn add_voxel(&mut self, voxel: &Voxel, origin: Cell) {
        let (cells, sum) = &mut self.0[usize::from(voxel.material_id)];
        *cells += 1;
        *sum += local_meters(voxel.cell, origin);
    }

    fn into_world(self, pose: Pose) -> impl Iterator<Item = (u8, u32, Vector)> {
        self.0
            .into_iter()
            .enumerate()
            .filter(|(_, (cells, _))| *cells > 0)
            .map(move |(id, (cells, sum))| {
                let center = sum / cells as f32 + Vector::splat(0.5 * CELL_SIZE);
                (id as u8, cells, pose * center)
            })
    }
}

impl World {
    pub(super) fn implicit_loss_reason(&self, position: Vector) -> ImplicitLossReason {
        if self.floor_columns.contains_position(position) {
            ImplicitLossReason::BelowFloor
        } else {
            ImplicitLossReason::OutsideWorldSide
        }
    }
}

fn fragment_velocity(cells: &[Voxel], impulses: &[SphereImpulse]) -> Vector {
    if impulses.is_empty() {
        return Vector::ZERO;
    }
    velocity_at_center(fragment_center(cells), impulses)
}

fn velocity_at_center(center: Vector, impulses: &[SphereImpulse]) -> Vector {
    let mut velocity = Vector::ZERO;
    for impulse in impulses {
        let delta = center - impulse.center;
        let attenuation = (1.0 - delta.length() / impulse.reach).max(0.0);
        velocity += delta.normalize_or_zero() * (attenuation * impulse.speed);
    }
    velocity
}

fn terrain_shape(terrain: &Terrain, key: Cell) -> Option<SharedShape> {
    terrain_shape_from_cells(key, terrain.block_cells(key))
}

fn collider_seam_neighbors(cell: Cell) -> impl Iterator<Item = Cell> {
    cell.local().0.into_iter().enumerate().filter_map(move |(axis, value)| {
        match value {
            0 => Some(cell.offset(axis, -1)),
            value if value == WIDTH - 1 => Some(cell.offset(axis, 1)),
            _ => None,
        }
    })
}

fn release_planning_units(makes_body: bool, cells: usize) -> usize {
    let price = if makes_body { RELEASE_BODY_FORECAST_PRICE } else { RELEASE_PARTICLE_PLAN_PRICE };
    price.units(cells.div_ceil(4))
}

fn release_work_charge(makes_body: bool, cells: usize, blocks: usize) -> usize {
    let fragment_cost = if makes_body {
        16 + cells.div_ceil(16) + SMALL_BODY_FORMATION_PRICE.units(cells)
    } else {
        4 + cells.div_ceil(16)
    };
    cells + fragment_cost + blocks * COLLIDER_BLOCK_UNITS
}

fn release_load_allowance(awake: usize, cells: usize, blocks: usize) -> usize {
    // Physics admission still measures its own predicted load, not paid work.
    220 + 5 * awake + cells + 200 * blocks
}

fn release_contact_faces(terrain: &Terrain, members: &[Voxel]) -> usize {
    members
        .iter()
        .map(|voxel| {
            neighbors(voxel.cell)
                .filter(|(cell, _)| {
                    terrain.contains(*cell)
                        && members
                            .binary_search_by_key(&cell.order_zyx(), |voxel| voxel.cell.order_zyx())
                            .is_err()
                })
                .count()
        })
        .sum()
}

fn cells_by_block(cells: impl Iterator<Item = Cell>) -> BTreeMap<Cell, Vec<Cell>> {
    let mut blocks = BTreeMap::<Cell, Vec<Cell>>::new();
    for cell in cells {
        blocks.entry(cell.block()).or_default().push(cell);
    }
    blocks
}

fn terrain_shape_from_cells(key: Cell, cells: impl Iterator<Item = Cell>) -> Option<SharedShape> {
    let origin = key.origin();
    let grid: Vec<_> = cells.map(|cell| grid_offset(cell, origin)).collect();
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
    let first = first.unwrap().shape_mut().as_voxels_mut().unwrap();
    let second = second.unwrap().shape_mut().as_voxels_mut().unwrap();
    join_voxel_faces(first, second, grid_offset(neighbor.origin(), key.origin()));
}

fn join_voxel_faces(first: &mut Voxels, second: &mut Voxels, shift: IVector) {
    collider_work::join_voxel_face_range(first, second, shift, 0..(WIDTH * WIDTH) as usize);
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

pub(crate) fn local_meters(cell: Cell, origin: Cell) -> Vector {
    Vector::from_array(
        grid_offset(cell, origin)
            .to_array()
            .map(|v| v as f32 * CELL_SIZE),
    )
}

#[cfg(test)]
mod ownership_tests;

#[cfg(any(test, target_arch = "wasm32"))]
mod rubble_return_tests;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retirement_raster_tracks_empty_blocker_reads_and_excludes_only_its_owner() {
        fn run_case(neighbor_destination: Cell) -> (retirement::DependencyValidation, World, RigidBodyHandle) {
            let first = Cell([8, 10, 8]);
            let members: Vec<_> = (0..8)
                .map(|offset| Voxel { cell: first.offset(1, offset), material_id: crate::material::STONE })
                .collect();
            let mut world = World::from_terrain(
                WorldConfig {
                    terrain: TerrainKind::Sprengplatz,
                    seed: sprengplatz::DEFAULT_SEED,
                    haufen_count: 0,
                },
                Terrain::default(),
                None,
            ).unwrap();
            let owner = world.insert_fragment(
                PreparedFragment::new(&members),
                members.clone(),
                Pose::from_translation(local_meters(first, WORLD_ORIGIN)),
                Vector::ZERO,
            );
            let neighbor_cell = Cell([100, 10, 100]);
            let neighbor = world.insert_fragment(
                PreparedFragment::new(&[Voxel { cell: neighbor_cell, material_id: crate::material::STONE }]),
                vec![Voxel { cell: neighbor_cell, material_id: crate::material::STONE }],
                Pose::from_translation(local_meters(neighbor_cell, WORLD_ORIGIN)),
                Vector::ZERO,
            );
            world.physics.step();
            for handle in [owner, neighbor] {
                world.physics.bodies[handle].sleep();
                let body = world.bodies.iter_mut().find(|body| body.handle == handle).unwrap();
                body.sleeping_since = Some(0);
            }
            world.step = RETURN_AFTER_STEPS;

            let mut first_report = StepReport::default();
            world.advance_retirement(&mut WorkBudget::new(4), 6_000, &mut first_report);
            assert_eq!(first_report.retirement_preparations_started, 1);
            let batch = world.retirement_batch.as_ref().expect("budget leaves raster in its active batch");
            let saved_read = batch.raster.dependencies().body_read(first)
                .or_else(|| batch.raster_dependencies.iter().find_map(|dependencies| dependencies.body_read(first)));
            assert_eq!(saved_read, Some(false), "the actual raster offered this cell with no blockers");
            assert_eq!(batch.current, 0, "the source remains the active batch member");
            let owner_pose = *world.physics.bodies[owner].position();

            let neighbor_before = *world.physics.bodies[neighbor].position();
            let neighbor_pose = Pose::from_translation(local_meters(neighbor_destination, WORLD_ORIGIN));
            world.physics.bodies[neighbor].set_position(neighbor_pose, false);
            world.physics.detect_collisions(&(), &());
            world.physics.bodies[neighbor].wake_up(true);
            assert_eq!(*world.physics.bodies[owner].position(), owner_pose, "foreign motion leaves the current body unchanged");
            assert!(!world.physics.bodies[neighbor].is_sleeping());

            let neighbor_body = world.bodies.iter().find(|body| body.handle == neighbor).unwrap();
            let (min_block, max_block) = body_change_blocks(neighbor_before, neighbor_pose, neighbor_body.size);
            let neighbor_id = neighbor_body.id;
            world.body_revision += 1;
            world.retirement_batch.as_mut().unwrap().record_body_change(
                neighbor_id,
                min_block,
                max_block,
                world.body_revision,
            );
            let mut batch = world.retirement_batch.take().unwrap();
            let mut validation_work = WorkBudget::new(128);
            let validation = world.retirement_dependencies_valid_slice(&mut batch, &mut validation_work);
            world.retirement_batch = Some(batch);
            (validation, world, owner)
        }

        let target = Cell([8, 10, 8]);
        let (aside, _, _) = run_case(target.offset(0, 1));
        assert_eq!(aside, retirement::DependencyValidation::Valid,
            "an adjacent cell is outside the unchanged exact SAT/tolerance test; the owner's own overlap is excluded");

        let (overlap, mut world, _) = run_case(target);
        assert_eq!(overlap, retirement::DependencyValidation::Stale(retirement::ReadKind::Body),
            "a live neighbor entering the offered cell invalidates the body's saved false read");
        let mut report = StepReport::default();
        world.advance_retirement(&mut WorkBudget::new(128), 6_000, &mut report);
        assert_eq!(report.retirement_preparations_discarded, 1,
            "the exact body-read conflict discards the whole preparation batch");
    }

    #[test]
    fn lagoon_returns_an_error_for_an_isolated_floating_rock() {
        let [width, _, depth] = sprengplatz::SIZE_CELLS;
        let mut data = vec![0; (width * depth) as usize];
        data.extend_from_slice(b"LGN\x01");
        data.extend_from_slice(&0_u32.to_le_bytes());
        data.extend_from_slice(&[1, 2]);
        assert_eq!(
            World::lagoon(0, &data).err(),
            Some("lagoon terrain has unstable initial geometry")
        );
    }

    #[test]
    fn distance_pricing_holds_raw_cap_and_preserves_a_late_nearest_center() {
        let voxel = Voxel { cell: Cell([21, 17, -16]), material_id: 1 };
        let mut centers = vec![voxel.cell.offset(0, 100); 257];
        centers[240] = voxel.cell;
        let mut queue = EnqueueFragments::new(
            Connectivity {
                status: Status::Ready,
                fragments: vec![vec![voxel]],
                detached_cells: 1,
                detached_blocks: BTreeSet::from([voxel.cell.block()]),
                detached_cell_set: {
                    let mut set = BlockCellSet::default();
                    set.insert(voxel.cell);
                    set
                },
                proof_steps: VecDeque::from([Some(8)]),
            },
            40,
            centers.len(),
            true,
        );
        let waiting = HashMap::new();
        let blocks = HashSet::new();
        let mut distances = 0;
        let complete = (0..5).find(|_| {
            let mut work = WorkBudget::new(4);
            let mut visits = EnqueueVisits::default();
            let done = queue.advance(&waiting, &centers, &blocks, &mut work, &mut visits);
            assert!(visits.raw <= 64);
            if distances == 0 {
                assert_eq!((visits.distance, visits.members, work.used()), (64, 1, 1));
            } else {
                assert_eq!(visits.members, 0, "resumption must not record a member twice");
            }
            distances += visits.distance;
            done
        });
        assert_eq!(complete, Some(4));
        assert_eq!(distances, centers.len());
        let fragment = queue.ready.pop_front().unwrap();
        assert_eq!((fragment.distance_squared, fragment.detached_step), (0, 8));
        assert_eq!(fragment.members, [voxel]);
    }

    #[test]
    fn expired_queue_limits_real_geometry_and_resumes_with_exact_membership() {
        let members: Vec<_> = crate::structure::cells(Cell([0, 17, -16]), Cell([100, 8, 24]))
            .map(|cell| Voxel { cell, material_id: if cell.0[0] < 50 { 1 } else { 5 } })
            .collect();
        let expected_mass = mass_from_cells(&members, members[0].cell);
        let center = [Cell([0, 17, -16])];
        for centers in [&[][..], &center[..]] {
            let mut queue = EnqueueFragments::new(
                Connectivity {
                    status: Status::Ready,
                    detached_cells: members.len(),
                    detached_blocks: members.iter().map(|voxel| voxel.cell.block()).collect(),
                    detached_cell_set: BlockCellSet::default(),
                    fragments: vec![members.clone()],
                    proof_steps: VecDeque::from([Some(8)]),
                },
                40,
                centers.len(),
                true,
            );
            let waiting = HashMap::new();
            let blocks = HashSet::new();
            let mut visits = EnqueueVisits::default();
            let finished = queue.advance(&waiting, centers, &blocks, &mut WorkBudget::new(3_200), &mut visits);
            assert_eq!(finished, !centers.is_empty());
            if centers.is_empty() {
                assert_eq!(visits.geometry, ENQUEUE_GEOMETRY_WITHOUT_DISTANCE);
                assert!(queue.cells.contains(members[visits.geometry - 1].cell));
                assert!(!queue.cells.contains(members[visits.geometry].cell));
                assert!(queue.advance(
                    &waiting, centers, &blocks, &mut WorkBudget::new(3_200), &mut EnqueueVisits::default(),
                ));
            }
            let fragment = queue.ready.pop_front().unwrap();
            assert_eq!(fragment.detached_step, 8);
            assert_eq!(fragment.members, members);
            let actual = fragment.geometry.unwrap().mass;
            assert_eq!(actual.total_mass_kg, expected_mass.total_mass_kg);
            assert_eq!(actual.center, expected_mass.center);
            for (a, b) in actual.inertia.into_iter().zip(expected_mass.inertia) {
                assert!((a - b).abs() < 1e-6, "inertia {a} differs from {b}");
            }
        }
    }

    #[test]
    fn disconnected_queue_keeps_age_distance_and_position_order_across_slices() {
        let voxel = |x| Voxel { cell: Cell([x, 17, 0]), material_id: 1 };
        let centers = [Cell([0, 17, 0]); 8];
        let waiting = HashMap::from([(voxel(33).cell, 4)]);
        for limit in [1, 120] {
            let mut queue = EnqueueFragments::new(
                Connectivity {
                    status: Status::Ready,
                    fragments: vec![vec![voxel(4)], vec![voxel(2)], vec![voxel(32), voxel(33)], vec![voxel(-2)]],
                    detached_cells: 5,
                    detached_blocks: BTreeSet::from([Cell([-1, 1, 0]), Cell([0, 1, 0]), Cell([2, 1, 0])]),
                    detached_cell_set: BlockCellSet::default(),
                    proof_steps: VecDeque::new(),
                },
                40,
                centers.len(),
                true,
            );
            let completed = (0..100).find(|_| {
                let mut work = WorkBudget::new(limit);
                let ready = queue.advance(
                    &waiting, &centers, &HashSet::new(), &mut work, &mut EnqueueVisits::default(),
                );
                assert!(work.used() <= limit);
                ready
            }).unwrap();
            if limit == 1 {
                assert!(completed > 0);
            }
            assert_eq!(
                queue.ready.iter().map(|f| (f.members[0].cell, f.detached_step, f.distance_squared))
                    .collect::<Vec<_>>(),
                [(voxel(32).cell, 4, 1024), (voxel(-2).cell, 40, 4), (voxel(2).cell, 40, 4), (voxel(4).cell, 40, 16)]
            );
            assert_eq!(queue.blocks, BTreeSet::from([Cell([-1, 1, 0]), Cell([0, 1, 0]), Cell([2, 1, 0])]));
        }
    }

    #[test]
    fn overlapping_edit_preserves_detachment_age_before_release_handoff() {
        let mut world = World::from_terrain(
            WorldConfig { terrain: TerrainKind::Sprengplatz, seed: 1, haufen_count: 0 },
            Terrain::default(),
            None,
        ).unwrap();
        let cell = |x| Cell([x, 18, 0]);
        for x in [1, 2, 3, 4, 20, 34] {
            world.terrain.insert(Voxel { cell: cell(x), material_id: 1 });
        }
        let anchored = Cell([48, 0, 0]);
        world.terrain.insert(Voxel { cell: anchored, material_id: 1 });
        world.damage.seeds = vec![cell(1), cell(20), anchored];
        world.damage.waiting_since.insert(cell(2), 4);
        world.step = 40;
        let mut report = StepReport::default();
        let disconnected = world.advance_connectivity(&mut WorkBudget::new(usize::MAX), 1, &mut report).unwrap();
        assert_eq!(disconnected.fragments.len(), 2);
        world.edit_centers = vec![Cell([0; 3]); 16];
        world.queue_disconnected(disconnected, world.step, true);
        assert!(!world.advance_enqueue(&mut WorkBudget::new(1), &mut report));
        assert!(world.release_queue.is_empty());
        assert!(!world.damage.enqueue.as_ref().unwrap().cells.contains(cell(20)));
        let unseen = local_meters(cell(20), WORLD_ORIGIN);
        assert!(!world.away_from_queued_terrain(unseen, unseen));
        let far = local_meters(Cell([500, 18, 500]), WORLD_ORIGIN);
        assert!(world.away_from_queued_terrain(far, far));

        let anchored_block = anchored.block();
        assert!(world.damage.search.as_ref().unwrap().touches_block(anchored_block));
        assert!(world.terrain.remove(anchored));
        assert!(!world.damage.invalidate(world.step, &[anchored], &HashSet::from([anchored_block])));
        assert!(world.terrain.remove(cell(2)));
        assert!(world.damage.invalidate(world.step, &[cell(2)], &HashSet::from([cell(2).block()])));
        world.damage.applied.removed.push(cell(2));
        world.damage.seeds.push(cell(34));
        world.step = 70;
        for _ in 0..1000 {
            let mut work = WorkBudget::new(8);
            world.advance_damage(&mut work, &mut report);
            assert!(work.used() <= 8);
            if !world.release_queue.is_empty() {
                break;
            }
        }
        assert_eq!(
            world.release_queue.iter().map(|fragment| (fragment.members[0].cell, fragment.detached_step))
                .collect::<Vec<_>>(),
            [(cell(1), 4), (cell(3), 4), (cell(20), 40), (cell(34), 70)],
        );
    }

    #[test]
    fn active_connectivity_protects_completed_detached_parts_and_carries_original_age() {
        let mut world = World::landscape_loader(1, Terrain::default(), false, now_ms()).complete().unwrap();
        let first = Cell([1, 18, 0]);
        let survivor = Cell([2, 18, 0]);
        let later = Cell([36, 18, 0]);
        for cell in [first, survivor, later] {
            world.terrain.insert(Voxel { cell, material_id: 7 });
        }
        let mut search = ConnectivitySearch::new(&AppliedChanges::default(), vec![first, later]);
        for _ in 0..5_000 {
            let mut work = WorkBudget::new(1);
            let mut slices = ConnectivitySlices {
                labels: WorkBudget::new(usize::MAX),
                members: WorkBudget::new(usize::MAX),
                seams: WorkBudget::new(usize::MAX),
            };
            assert!(search.advance_at(&mut world.terrain, &mut work, Some(12), &mut slices).is_none());
            assert!(work.used() <= 1);
            if search.detached_inventory().1 == 1 {
                break;
            }
        }
        assert_eq!(search.detached_inventory(), (2, 1, Some(12)));
        world.damage.search = Some(search);
        assert_eq!(world.damage.detached_waiting(), (2, Some(12)));
        assert_eq!(world.damage.proven_waiting_parts(), 1);
        let near = local_meters(first, WORLD_ORIGIN);
        let outside = local_meters(later, WORLD_ORIGIN);
        assert!(!world.away_from_queued_terrain(near, near));
        assert!(world.away_from_queued_terrain(outside, outside));
        assert!(!world.damage.invalidate(25, &[later], &HashSet::from([later.block()])));
        assert!(world.terrain.remove(first));
        assert!(world.damage.invalidate(25, &[first], &HashSet::from([first.block()])));
        assert!(!world.damage.detached_counts_exact());
        let mut carry = world.damage.enqueue_age.take().unwrap();
        assert!(carry.advance(&world.terrain, &mut world.damage, &mut WorkBudget::new(20)));
        assert_eq!(world.damage.detached_waiting(), (1, Some(12)));
        assert!(!world.away_from_queued_terrain(near, near));
    }

    #[test]
    fn proved_walk_keeps_its_age_through_materialization_and_overlapping_edit() {
        let mut world = World::landscape_loader(1, Terrain::default(), false, now_ms()).complete().unwrap();
        let cut = Cell([2, 18, 0]);
        let survivor = Cell([1, 18, 0]);
        for cell in [cut, survivor] {
            world.terrain.insert(Voxel { cell, material_id: 7 });
        }
        let mut search = ConnectivitySearch::new(&AppliedChanges::default(), vec![cut]);
        let mut slices = ConnectivitySlices {
            labels: WorkBudget::new(usize::MAX),
            members: WorkBudget::new(0),
            seams: WorkBudget::new(usize::MAX),
        };
        assert!(search.advance_at(&mut world.terrain, &mut WorkBudget::new(usize::MAX), Some(12), &mut slices).is_none());
        assert!(search.materializing_detached_walk());
        assert_eq!(search.detached_inventory(), (0, 0, Some(12)));
        world.damage.search = Some(search);
        world.step = 25;
        world.submit(Edit::Cut { cell: cut.0 });
        let mut report = StepReport::default();
        assert!(!world.apply_direct_edits(&mut WorkBudget::new(6_000), &mut report));
        assert!(world.terrain.contains(cut));
        assert_eq!(world.oldest_detached_step(), Some(12));

        world.step = 38;
        slices.members = WorkBudget::new(usize::MAX);
        let result = world.damage.search.as_mut().unwrap()
            .advance_at(&mut world.terrain, &mut WorkBudget::new(usize::MAX), Some(38), &mut slices)
            .unwrap();
        assert_eq!(result.proof_steps.front(), Some(&Some(12)));
        world.queue_disconnected(result, 38, true);
        assert!(world.apply_direct_edits(&mut WorkBudget::new(6_000), &mut report));
        assert!(!world.terrain.contains(cut));
        assert!(world.terrain.contains(survivor));
        let mut carry = world.damage.enqueue_age.take().unwrap();
        assert!(carry.advance(&world.terrain, &mut world.damage, &mut WorkBudget::new(20)));
        assert_eq!(world.damage.detached_waiting(), (1, Some(12)));
    }

    #[test]
    fn disconnected_material_parcels_report_a_part_upper_bound_until_release() {
        let mut world = World::landscape_loader(1, Terrain::default(), false, now_ms()).complete().unwrap();
        for cell in crate::structure::cells(Cell([64, 32, 64]), Cell([16; 3]))
            .filter(|cell| cell.0.iter().all(|coordinate| coordinate % 2 == 0))
            .take(201)
        {
            world.terrain.insert(Voxel { cell, material_id: 7 });
            world.damage.remember_waiting(cell, 1);
        }
        world.initial_stock = world.terrain.stock();
        world.step = DEADLINE_SERVICE_AGE + 1;
        world.limits.work_budget_ms = 0.25;
        assert!(world.queue_deadline_survivors(&mut WorkBudget::new(201), &mut StepReport::default()));
        assert_eq!(world.release_queue.len(), 4);
        let report = world.step();
        assert_eq!(report.detached_waiting_cells, 201);
        assert_eq!(report.detached_waiting_parts, 201);
        assert!(!report.detached_waiting_counts_exact);
        assert!(report.work_units <= report.work_available_units);
    }

    #[test]
    fn audit_beam_rechecks_the_seventeen_cell_remainder_under_budget() {
        let mut world = World::new(WorldConfig {
            terrain: TerrainKind::Bauwerk(crate::BuildingScene::Hall),
            seed: 17_845_293,
            haufen_count: 200,
        });
        // A separate island reproduces the audit coordinates exactly.
        let mut fixture_cells = Vec::new();
        for (x, y, width, material_id) in [
            (13, 0, 19, 1),
            (22, 1, 1, 4),
            (22, 2, 1, 4),
            (13, 3, 19, 4),
            (22, 4, 1, 4),
        ] {
            for cell in crate::structure::cells(Cell([x, y, 0]), Cell([width, 1, 1])) {
                world.terrain.insert(Voxel { cell, material_id });
                fixture_cells.push(cell);
            }
        }
        world.initial_stock = world.terrain.stock();
        let trigger = Cell([22, 4, 0]);
        world.direct_removed.record(Voxel {
            cell: trigger,
            material_id: 4,
        });
        world.damage.applied = world.terrain.apply(&Changes {
            removed: vec![trigger],
            released_faces: vec![],
        });
        world.refresh_terrain_colliders(fixture_cells.into_iter());
        world.take_changes();
        let mut releases = Vec::new();
        let mut particles = Vec::new();
        let mut bodies = Vec::new();
        let mut finished = false;
        for _ in 0..100 {
            // Keep the 16-unit audit slice. Only an already queued physics handoff
            // gets the normal 6 ms transfer budget.
            let limit = if world.release_queue.is_empty() {
                16
            } else {
                6_000
            };
            world.limits.work_budget_ms = limit as f64 / 1_000.0;
            let report = world.step();
            assert!(report.work_units <= limit);
            assert_eq!(
                report.initial_cells,
                report.terrain_cells + report.loose_cells + report.body_cells + report.particle_cells + 1
            );
            assert!(
                (report.initial_mass_kg
                    - report.terrain_mass_kg
                    - report.loose_mass_kg
                    - report.body_mass_kg
                    - report.particle_mass_kg
                    - report.direct_removed_mass_kg)
                    .abs()
                    < 1e-8
            );
            if report.stability_released_cells > 0 {
                releases.push(report.stability_released_cells);
            }
            let changes = world.take_changes();
            particles.extend(changes.particles.iter().map(|piece| piece.cell_count));
            bodies.extend(changes.new_bodies.iter().map(|piece| piece.cells.len()));
            if report.connectivity_pending == 0 && report.release_queue_length == 0 {
                assert_eq!(report.fragment_cells_total, 21);
                finished = true;
                break;
            }
        }
        assert!(
            finished,
            "the connected remainder must reach a fixed point and transfer"
        );
        assert_eq!(releases, [4, 17]);
        particles.sort_unstable();
        bodies.sort_unstable();
        assert_eq!(particles, [1, 3]);
        assert_eq!(bodies, [8, 9]);
    }

    #[test]
    fn a_local_hall_roof_hole_does_not_release_distant_roof_cells() {
        let mut world = World::new(WorldConfig {
            terrain: TerrainKind::Halle,
            seed: sprengplatz::DEFAULT_SEED,
            haufen_count: 200,
        });
        world.submit(Edit::Cut { cell: [80, 38, 64] });
        let mut finished = false;
        for _ in 0..350 {
            let report = world.step();
            assert_eq!(report.stability_released_cells, 0);
            for piece in world
                .release_queue
                .iter()
                .map(|piece| &piece.members)
                .chain(world.bodies.iter().map(|piece| &piece.members))
            {
                assert!(piece.iter().all(|voxel| {
                    let [x, y, z] = voxel.cell.0;
                    (79..85).contains(&x) && (37..43).contains(&y) && (63..69).contains(&z)
                }));
            }
            if report.connectivity_pending == 0 && report.release_queue_length == 0 {
                assert_eq!(report.direct_removed_cells_total, 64);
                finished = true;
                break;
            }
        }
        assert!(finished);
        for x in [24, 135] {
            for z in [8, 119] {
                assert!(world.terrain.contains(Cell([x, 38, z])));
            }
        }
    }

    #[test]
    fn oversized_impact_drains_bodies_and_particles_within_the_250_unit_policy() {
        for (pieces, cells_per_piece, wake_blocks_slots) in [(56, 8, false), (512, 1, false), (56, 8, true)] {
            let mut world = World::landscape_loader(1, Terrain::default(), false, now_ms()).complete().unwrap();
            assert!(world.configure_work(WorkLimits {
                work_budget_ms: 0.25,
                particle_threshold: DEFAULT_PARTICLE_THRESHOLD,
                active_limit: if wake_blocks_slots { 56 } else { 240 },
            }));
            let fragments: Vec<Vec<_>> = (0..pieces)
                .map(|index| {
                    crate::structure::cells(
                        Cell([(index % 16) * 4, 0, (index / 16) * 4]),
                        if cells_per_piece == 8 { Cell([2, 2, 2]) } else { Cell([1, 1, 1]) },
                    )
                    .map(|cell| Voxel {
                        cell,
                        material_id: if index % 2 == 0 { crate::material::STONE } else { crate::material::SAND },
                    })
                    .collect()
                })
                .collect();
            let members: Vec<_> = fragments.iter().flatten().copied().collect();
            let source_stock = Stock::from_voxels(&members);
            world.initial_stock.add(source_stock);
            world.insert_fragment(
                PreparedFragment::new(&members), members,
                Pose::from_translation(Vector::Y * 200.0), Vector::ZERO,
            );
            world.take_changes();
            let body = &world.bodies[0];
            world.impacts.push_back(PendingImpact {
                queued_step: 0,
                target: Target::Body { id: body.id, cell: body.members[0].cell },
                force_n: 1.0e6,
                energy_j_kg: 50.0,
            });
            let mut prepared = PreparedImpact::new(BodySplit { body_id: body.id, chip: None, fragments });
            assert!(prepared.advance(body, DEFAULT_PARTICLE_THRESHOLD, false, &mut WorkBudget::new(usize::MAX), &mut WorkMeasure::default(), false));
            assert!(prepared.commit_units(prepared.body_count) > 250);
            world.prepared_body_impact = Some(prepared);

            let mut bodies = 0;
            let mut reported_fragments = 0;
            let mut first_body_batch = 0;
            let mut particle_cells = [0; 2];
            let mut outputs = BTreeSet::new();
            let mut despawns = Vec::new();
            let mut pending_seen = false;
            let mut complete = false;
            let mut total_stock = source_stock;
            let steps = if wake_blocks_slots { 192 } else { 16 };
            for step in 1..=steps {
                let report = world.step();
                material_balance::assert_conserved(&report);
                reported_fragments += report.impact_body_fragments;
                assert!(report.work_units <= report.work_available_units);
                assert_eq!(report.body_cells + report.particle_cells, total_stock.cells);
                assert_eq!(report.body_mass_kg + report.particle_mass_kg, total_stock.mass_kg);
                let changes = world.take_changes();
                pending_seen |= report.pending_impact_cells > 0;
                despawns.extend(changes.removed_ids);
                bodies += changes.new_bodies.len();
                if !changes.new_bodies.is_empty() || !changes.particles.is_empty() {
                    outputs.insert(step);
                }
                for particle in changes.particles {
                    if wake_blocks_slots {
                        assert!(step >= LARGE_FALLBACK_WAIT_STEPS + 2);
                    }
                    let index = match particle.material_id {
                        crate::material::STONE => 0,
                        crate::material::SAND => 1,
                        id => panic!("unexpected material {id}"),
                    };
                    particle_cells[index] += particle.cell_count as usize;
                }
                if step == 1 && wake_blocks_slots {
                    first_body_batch = bodies;
                    assert!((1..56).contains(&first_body_batch));
                    let mut sleepers = Vec::new();
                    for column in 0..56 {
                        let members = vec![Voxel { cell: Cell([0; 3]), material_id: crate::material::STONE }];
                        let stock = Stock::from_voxels(&members);
                        world.initial_stock.add(stock);
                        total_stock.add(stock);
                        let handle = world.insert_fragment(
                            PreparedFragment::new(&members), members,
                            Pose::from_translation(Vector::new(100.0 + 2.0 * column as f32, 200.0, 0.0)),
                            Vector::ZERO,
                        );
                        world.physics.bodies[handle].sleep();
                        sleepers.push(handle);
                    }
                    for handle in sleepers {
                        world.physics.wake_up(handle, true);
                    }
                    world.take_changes();
                }
                if report.impact_pending == 0 {
                    assert_eq!(report.pending_impact_cells, 0);
                    complete = true;
                    break;
                }
            }
            assert!(complete && pending_seen && outputs.len() > 1, "transfer must finish across steps");
            assert_eq!(despawns, [1]);
            assert_eq!(reported_fragments, bodies);
            if wake_blocks_slots {
                assert_eq!(bodies, first_body_batch);
                assert_eq!(particle_cells.into_iter().sum::<usize>(), (56 - bodies) * 8);
            } else if cells_per_piece == 1 {
                assert_eq!(bodies, 0);
                assert_eq!(particle_cells, [256, 256]);
            } else {
                assert_eq!(bodies, 56);
                assert_eq!(particle_cells, [0, 0]);
                let mut body_cells = [0; 2];
                for voxel in world.bodies.iter().flat_map(|body| &body.members) {
                    let index = match voxel.material_id {
                        crate::material::STONE => 0,
                        crate::material::SAND => 1,
                        id => panic!("unexpected material {id}"),
                    };
                    body_cells[index] += 1;
                }
                assert_eq!(body_cells, [224, 224]);
            }
        }
    }

    #[test]
    fn waking_a_neighbor_preserves_the_awake_parents_slot_for_its_largest_child() {
        let mut world = World::new(WorldConfig {
            terrain: TerrainKind::Halle,
            seed: sprengplatz::DEFAULT_SEED,
            haufen_count: 200,
        });
        world.limits.active_limit = 1;
        let parent: Vec<_> = crate::structure::cells(Cell([0; 3]), Cell([16, 2, 16]))
            .map(|cell| Voxel {
                cell,
                material_id: einsturz::MASONRY,
            })
            .collect();
        world.initial_stock.add(Stock::from_voxels(&parent));
        world.insert_fragment(
            PreparedFragment::new(&parent),
            parent,
            Pose::from_translation(Vector::Y * 20.0),
            Vector::ZERO,
        );
        let neighbor = vec![Voxel {
            cell: Cell([0; 3]),
            material_id: einsturz::MASONRY,
        }];
        world.initial_stock.add(Stock::from_voxels(&neighbor));
        let handle = world.insert_fragment(
            PreparedFragment::new(&neighbor),
            neighbor,
            Pose::from_translation(Vector::new(10.0, 20.0, 0.0)),
            Vector::ZERO,
        );
        world.physics.bodies[handle].sleep();
        assert_eq!(world.awake_bodies(), 1);
        world.physics.wake_up(handle, true);
        assert_eq!(world.awake_bodies(), 2);
        world.take_changes();
        world.impacts.push_back(PendingImpact {
            queued_step: world.step,
            target: Target::Body {
                id: 1,
                cell: Cell([4, 0, 4]),
            },
            force_n: 1.0e6,
            energy_j_kg: 50.0,
        });
        world.step();
        let fragments = &world.prepared_body_impact.as_ref().unwrap().split.fragments;
        let expected = fragments.iter().map(Vec::len).max().unwrap();
        assert!(fragments.iter().filter(|cells| cells.len() >= 8).count() > 1);
        let mut completed = None;
        let mut staged_steps = 0;
        for _ in 0..200 {
            let allowance = 31.max(world.impact_commit_units());
            let mut work = WorkBudget::new(allowance);
            let mut report = StepReport::default();
            world.apply_body_impact(&mut work, usize::MAX, &mut report);
            let changes = world.take_changes();
            if !changes.removed_ids.is_empty() {
                completed = Some((report, changes));
                break;
            }
            staged_steps += 1;
            assert!(changes.new_bodies.is_empty() && changes.particles.is_empty());
            assert_eq!(world.bodies.iter().find(|body| body.id == 1).unwrap().members.len(), 512);
            assert_eq!(world.particle_stock.cells, 0);
        }
        assert!(staged_steps > 1, "the preparation should span work slices");
        let (report, changes) = completed.expect("the atomic transfer eventually commits");
        assert_eq!(report.reused_awake_parent_slots, 1);
        assert_eq!(changes.removed_ids, [1]);
        assert_eq!(changes.new_bodies.len(), 1);
        assert_eq!(changes.new_bodies[0].cells.len(), expected);
        assert_eq!(
            changes
                .particles
                .iter()
                .map(|p| p.cell_count as usize)
                .sum::<usize>()
                + expected,
            512
        );
    }

    #[test]
    #[should_panic(expected = "key not present")]
    fn pinned_parry_panics_when_two_internal_chunks_are_emptied() {
        // Each cell belongs to a different 8³ internal Parry chunk.
        // Deleting both exposes the BVH leaf-index bug with no Hestia state.
        let cells = [IVector::ZERO, IVector::new(8, 0, 0)];
        let mut shape = SharedShape::voxels(Vector::splat(CELL_SIZE), &cells);
        let voxels = shape.make_mut().as_voxels_mut().unwrap();
        for cell in cells {
            voxels.set_voxel(cell, false);
        }
    }

    #[test]
    fn cut_preserves_ownership_and_mass_through_release_and_return() {
        {
            let mut world = World::new(WorldConfig {
                terrain: TerrainKind::Sprengplatz,
                seed: sprengplatz::DEFAULT_SEED,
                haufen_count: 200,
            });
            world.take_changes();
            let initial_cells = world.terrain.occupied();
            world.submit(Edit::Cut {
                cell: sprengplatz::CUT_CELL,
            });
            assert!(world.take_changes().blocks.is_empty());
            assert!(world.bodies().is_empty());
            let report = world.step();
            assert_eq!((report.removed_cells, report.new_bodies), (64, 0));
            assert_eq!(world.terrain.occupied(), initial_cells - 64);
            let mut released = false;
            for _ in 0..60 {
                if world.step().new_bodies == 1 {
                    released = true;
                    break;
                }
                assert_eq!(world.terrain.occupied(), initial_cells - 64);
            }
            assert!(released);
            let changes = world.take_changes();
            let fragment = &changes.new_bodies[0];
            let id = fragment.id;
            assert_eq!(world.terrain.occupied(), initial_cells - 64 - 384);
            assert_eq!(fragment.cells.len(), 384);
            assert_eq!(fragment.origin, [34, 36, 34]);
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
            assert!(world.bodies()[0].position[1] < 4.25);
            for _ in 15..90 {
                if world.bodies()[0].sleeping {
                    break;
                }
                world.step();
            }
            let settled = &world.bodies()[0];
            assert!(settled.sleeping);
            assert!((3.97..=4.03).contains(&settled.position[1]));
            let returned = (0..190).any(|_| world.step().returned_bodies == 1);
            assert!(returned, "the sleeping overhang must return to terrain");
            assert!(world.bodies().is_empty());
            assert_eq!(world.terrain.occupied(), initial_cells - 64);
            let returned = world.take_changes();
            assert_eq!(returned.removed_ids, [id]);
            assert!(!returned.blocks.is_empty());

            // Remove one corner. The opposite corner still touches the floor,
            // but the returned stone has no tensile bonds to that floor.
            let far_corner = Cell([41, 32, 41]);
            assert!(world.terrain.contains(far_corner));
            world.submit(Edit::Cut { cell: [34, 32, 34] });
            for _ in 0..60 {
                world.step();
                if world
                    .bodies
                    .iter()
                    .any(|body| contains_member(&body.members, far_corner))
                {
                    assert!(!world.terrain.contains(far_corner));
                    eprintln!("return and cut: {id} returned, opposite corner {far_corner:?} detached on step {}", world.step);
                    return;
                }
            }
            panic!("the far corner stayed welded to the ground after the follow-up cut");
        }
    }

    #[test]
    fn building_stays_whole_until_contact_then_fractures_with_exact_balance() {
        for (terrain, removed, original) in [
            (
                TerrainKind::Halle,
                einsturz::HALL_SUPPORT_CELLS,
                einsturz::HALL_ROOF_CELLS,
            ),
            (
                TerrainKind::Turm,
                einsturz::TOWER_CUT_CELLS,
                einsturz::TOWER_CELLS - einsturz::TOWER_CUT_CELLS,
            ),
        ] {
            let mut world = World::new(WorldConfig {
                terrain,
                seed: sprengplatz::DEFAULT_SEED,
                haufen_count: 200,
            });
            world.take_changes();
            world.submit(Edit::StructureBlast);
            let mut first_height = None;
            let mut first_body_contact = None;
            let mut body_damage = 0;
            let mut body_fragments = 0;
            let mut floor_damage = 0;
            for _ in 0..280 {
                let report = world.step();
                assert!(
                    report.work_units <= report.work_available_units,
                    "{terrain:?} step {} exceeded its allowance: {} > {}",
                    report.step,
                    report.work_units,
                    report.work_available_units
                );
                assert!(
                    report.max_terrain_penetration_m <= 2.0 * CELL_SIZE,
                    "{terrain:?} penetrated terrain by {:.3} m in step {}",
                    report.max_terrain_penetration_m,
                    report.step
                );
                assert!(report.direct_removed_cells_total <= removed);
                if report.edits_in_progress == 0 && report.edits_waiting == 0 {
                    assert_eq!(report.direct_removed_cells_total, removed);
                }
                assert_eq!(
                    report.initial_cells,
                    report.terrain_cells
                        + report.loose_cells
                        + report.body_cells
                        + report.particle_cells
                        + report.direct_removed_cells_total
                        + report.implicit_lost_cells_total
                );
                assert_eq!(
                    report.initial_mass_kg,
                    report.terrain_mass_kg
                        + report.loose_mass_kg
                        + report.body_mass_kg
                        + report.particle_mass_kg
                        + report.direct_removed_mass_kg
                        + report.implicit_lost_mass_kg
                );
                if report.body_cells == original
                    && body_damage == 0
                    && report.impact_body_cells == 0
                {
                    assert_eq!(report.body_count, 1, "{terrain:?} must fall as one body");
                    let body = &world.bodies[0];
                    let pose = *world.physics.bodies[body.handle].position();
                    let start = *first_height.get_or_insert(pose.translation.y);
                    if first_body_contact.is_none()
                        && let Some((cell, force_n)) =
                            world.impacts.iter().find_map(|impact| match impact.target {
                                Target::Body { id, cell } if id == body.id => {
                                    Some((cell, impact.force_n))
                                }
                                _ => None,
                            })
                    {
                        first_body_contact = Some(report.step);
                        if matches!(terrain, TerrainKind::Halle) {
                            let fall = start - pose.translation.y;
                            assert!(
                                fall > 3.9,
                                "roof fell {fall:.3} m at the first damaging contact"
                            );
                            println!(
                                "Halle: first damaging roof contact step {}, fall {fall:.3} m, cell {:?}, force {force_n:.0} N",
                                report.step, cell.0
                            );
                        } else {
                            let tilt = (pose.rotation * Vector::Y)
                                .y
                                .clamp(-1.0, 1.0)
                                .acos()
                                .to_degrees();
                            let tip_corner = [0.0, body.size.x]
                                .into_iter()
                                .flat_map(|x| {
                                    [0.0, body.size.z]
                                        .map(|z| (pose * Vector::new(x, body.size.y, z)).y)
                                })
                                .fold(f32::INFINITY, f32::min);
                            let contact_height = (cell.0[1] - body.origin.0[1]) as f32 * CELL_SIZE;
                            assert!(
                                tilt > 80.0
                                    && tip_corner < 0.40
                                    && contact_height > 2.0 * CELL_SIZE,
                                "premature tower fracture in step {}: {tilt:.1}°, tip corner {tip_corner:.3} m, contact {contact_height:.3} m above cut",
                                report.step
                            );
                            println!(
                                "Turm: first damaging shaft contact step {}, {tilt:.1}°, tip corner {tip_corner:.3} m, contact {contact_height:.3} m above cut, force {force_n:.0} N",
                                report.step
                            );
                        }
                    }
                }
                body_damage += report.impact_body_cells;
                if body_fragments == 0 && report.impact_body_fragments > 1 {
                    let largest = world
                        .bodies
                        .iter()
                        .map(|body| body.members.len())
                        .max()
                        .unwrap();
                    assert!(
                        largest < original / 3,
                        "{terrain:?}: the first break left a core of {largest} of {original} cells"
                    );
                }
                body_fragments += report.impact_body_fragments;
                floor_damage += report.impact_terrain_cells;
                world.take_changes();
                if body_fragments > 1 && floor_damage > 0 {
                    println!(
                        "{terrain:?}: split by step {}, fragments {body_fragments}, body chips {body_damage}, floor chips {floor_damage}",
                        report.step
                    );
                    break;
                }
            }
            assert!(
                first_height.is_some(),
                "{terrain:?} never released as one body"
            );
            assert!(
                first_body_contact.is_some(),
                "{terrain:?} never had a damaging contact"
            );
            assert!(
                body_fragments > 1 && floor_damage > 0,
                "{terrain:?}: body damage {body_damage}, fragments {body_fragments}, floor damage {floor_damage}"
            );
        }
    }

    #[test]
    fn structural_impact_order_ignores_timing_telemetry() {
        for terrain in [TerrainKind::Halle, TerrainKind::Turm] {
            let impact_events = |pressured| {
                let mut world = World::new(WorldConfig {
                    terrain,
                    seed: sprengplatz::DEFAULT_SEED,
                    haufen_count: 200,
                });
                world.take_changes();
                world.submit(Edit::StructureBlast);
                let mut events = Vec::new();
                for step in 1..=320 {
                    if pressured {
                        world.physics_reserve_ms = 16.0;
                    }
                    let report = world.step();
                    if report.impact_body_cells > 0 || report.impact_terrain_cells > 0 {
                        events.push([
                            step,
                            report.impact_terrain_cells,
                            report.impact_body_cells,
                            report.impact_body_fragments,
                            report.body_count,
                            report.body_cells,
                        ]);
                    }
                    world.take_changes();
                }
                events
            };
            let reference = impact_events(false);
            let pressured = impact_events(true);
            assert!(
                reference.iter().any(|event| event[3] > 1),
                "{terrain:?} never split"
            );
            assert_eq!(
                reference, pressured,
                "{terrain:?} impact order depends on timing telemetry"
            );
            println!(
                "{terrain:?}: {} impact events and {} new bodies from splits in 320 steps",
                reference.len(),
                reference.iter().map(|event| event[3]).sum::<usize>()
            );
        }
    }

    #[test]
    fn repeat_sphere_replay_is_independent_of_measured_physics_time() {
        let scenario = crate::replay::Case::RepeatSphere;
        let reference = scenario.run(|_| {}).unwrap();
        let other = scenario
            .run(|world| world.physics_reserve_ms = 16.0)
            .unwrap();
        assert_eq!(
            reference, other,
            "profiling measurements changed the simulation"
        );
        assert_eq!(
            (reference.pending_fragments, reference.pending_changes),
            (0, 0)
        );
        assert!(reference.fragment_cells > 0);
        assert!(
            reference.final_second_pose_delta_mm_per_second <= 1.0,
            "{reference:?}"
        );
        assert!(
            reference.last_pose_change_step + 600 <= reference.steps,
            "{reference:?}"
        );
        assert_eq!(reference.final_second_block_changes, 0);
        assert!(
            reference.fragment_particle_cells * 10 <= reference.fragment_cells,
            "too many fragment cells became particles: {reference:?}",
        );
    }

    #[test]
    fn only_the_house_side_loss_brings_down_the_house() {
        for edit in [None, Some(Edit::HouseWallHole), Some(Edit::HouseSideBlast)] {
            let mut world = World::new(WorldConfig {
                terrain: TerrainKind::Haus,
                seed: sprengplatz::DEFAULT_SEED,
                haufen_count: 200,
            });
            let terrain_hash = |world: &World| {
                let mut hash = crate::checksum::Checksum::default();
                world.terrain.hash_into(|bytes| hash.bytes(bytes));
                hash.finish()
            };
            let initial_hash = terrain_hash(&world);
            if let Some(edit) = edit {
                world.submit(edit);
            }
            let mut detached = 0;
            let mut bodies_created = 0;
            let mut initial_height = HashMap::new();
            let mut fall = 0.0_f32;
            let mut angle = 0.0_f32;
            let mut final_second_pose_delta = 0.0_f32;
            let mut last_new_body_step = 0;
            let mut last_block_change_step = 0;
            let mut last_pose_change_step = 0;
            let mut n7_tile_changes = 0;
            let mut n7_sleeping_wakes = 0;
            let mut n7_awake_timer_resets = 0;
            let mut n7_half_budget_steps = 0;
            let mut n7_window_tile_changes = 0;
            let mut n7_window_sleeping_wakes = 0;
            let mut n7_window_awake_timer_resets = 0;
            let mut n7_samples = Vec::new();
            let mut last_n7_step_state = None;
            let side_blast = matches!(edit, Some(Edit::HouseSideBlast));
            let steps = 3600;
            for index in 0..steps {
                let report = world.step();
                last_n7_step_state = Some((
                    report.step,
                    report.active_bodies,
                    report.moving_bodies,
                    report.stability_released_cells,
                    report.new_bodies,
                    report.flight_packets,
                    report.loose_active_cells,
                    report.loose_collider_tile_changes,
                    report.loose_sleeping_bodies_woken,
                    report.loose_awake_sleep_timers_reset,
                ));
                n7_tile_changes += report.loose_collider_tile_changes;
                n7_sleeping_wakes += report.loose_sleeping_bodies_woken;
                n7_awake_timer_resets += report.loose_awake_sleep_timers_reset;
                n7_half_budget_steps += usize::from(report.work_available_units < report.work_budget_units);
                if side_blast && (470..=730).contains(&report.step) {
                    n7_window_tile_changes += report.loose_collider_tile_changes;
                    n7_window_sleeping_wakes += report.loose_sleeping_bodies_woken;
                    n7_window_awake_timer_resets += report.loose_awake_sleep_timers_reset;
                    if matches!(report.step, 473 | 502 | 600 | 726) {
                        n7_samples.push(format!(
                            "{}:tiles={} sleepers={} awakeTimerResets={} active={} quiet={} moving={} work={}/{}",
                            report.step,
                            report.loose_collider_tile_changes,
                            report.loose_sleeping_bodies_woken,
                            report.loose_awake_sleep_timers_reset,
                            report.active_bodies,
                            report.quiet_awake_bodies,
                            report.moving_bodies,
                            report.work_units,
                            report.work_available_units,
                        ));
                    }
                }
                assert!(
                    report.max_terrain_penetration_m <= 2.0 * CELL_SIZE,
                    "Haus {edit:?} penetrated terrain by {:.3} m in step {}",
                    report.max_terrain_penetration_m,
                    report.step
                );
                detached += report.stability_released_cells;
                bodies_created += report.new_bodies;
                if report.new_bodies > 0 {
                    last_new_body_step = report.step;
                }
                if report.changed_terrain_blocks > 0 {
                    last_block_change_step = report.step;
                }
                if report.max_pose_delta_mm_per_second > 1.0 {
                    last_pose_change_step = report.step;
                }
                for body in world.bodies.iter().filter(|body| body.members.len() >= 100) {
                    let rigid = &world.physics.bodies[body.handle];
                    let y = rigid.center_of_mass().y;
                    fall = fall.max(*initial_height.entry(body.id).or_insert(y) - y);
                    angle = angle.max(
                        (rigid.rotation() * Vector::Y)
                            .y
                            .clamp(-1.0, 1.0)
                            .acos()
                            .to_degrees(),
                    );
                }
                if index + 60 >= steps {
                    final_second_pose_delta =
                        final_second_pose_delta.max(report.max_pose_delta_mm_per_second);
                }
                assert_eq!(
                    report.initial_cells,
                    report.terrain_cells
                        + report.loose_cells
                        + report.body_cells
                        + report.particle_cells
                        + report.direct_removed_cells_total
                        + report.implicit_lost_cells_total
                );
                assert_eq!(
                    report.initial_mass_kg,
                    report.terrain_mass_kg
                        + report.loose_mass_kg
                        + report.body_mass_kg
                        + report.particle_mass_kg
                        + report.direct_removed_mass_kg
                        + report.implicit_lost_mass_kg
                );
                world.take_changes();
            }
            match edit {
                None => {
                    assert_eq!(terrain_hash(&world), initial_hash);
                    assert_eq!(bodies_created, 0);
                }
                Some(Edit::HouseWallHole) => {
                    assert_eq!(world.direct_removed.cells, 72);
                    assert_eq!((detached, bodies_created), (0, 0));
                }
                Some(Edit::HouseSideBlast) => {
                    assert!(
                        detached > 15_000 && bodies_created > 1 && fall > 0.75 && angle > 15.0,
                        "house stayed up: {detached} detached cells, {bodies_created} bodies, fall {fall:.3} m, angle {angle:.1}°",
                    );
                    if world.rest.quiet_window_end.is_none() {
                        let (
                            step,
                            active,
                            moving,
                            released,
                            created,
                            packets,
                            loose_active,
                            tile_changes,
                            sleeping_wakes,
                            awake_timer_resets,
                        ) = last_n7_step_state.expect("the house simulation ran at least one step");
                        println!(
                            "N7 Haus without first quiet window at step {step}: bodies={} active={active} moving={moving} released_total={detached} released_last={released} bodies_created_total={bodies_created} bodies_created_last={created} release_queue={} packets={packets} loose_active={loose_active} last_tiles={tile_changes} last_sleepers_woken={sleeping_wakes} last_awake_timer_resets={awake_timer_resets} total_tiles={n7_tile_changes} total_sleepers_woken={n7_sleeping_wakes} total_awake_timer_resets={n7_awake_timer_resets} half_budget_steps={n7_half_budget_steps}/{steps}",
                            world.bodies.len(),
                            world.release_queue_count(),
                        );
                    }
                    assert!(world.release_queue.is_empty());
                    let quiet = world
                        .rest
                        .quiet_window_end
                        .expect("30 quiet steps after the house fall");
                    let settled = world
                        .rest
                        .settled_step
                        .expect("house debris eventually settles");
                    println!(
                        "Haus rest quiet={quiet} settled={settled} stable={} end={} packets={} loose_active={} stateHash={}",
                        world.rest.stable_steps, world.step, world.rubble.packet_count(),
                        world.rubble.ground.active_len(), world.state_hash(),
                    );
                    assert!(
                        settled - quiet <= 120 && world.rest.stable_steps >= 600,
                        "house debris: quiet in step {quiet}, settled in {settled}, stable for {} steps",
                        world.rest.stable_steps
                    );
                    println!(
                        "Haus: {} directly removed cells, {detached} stability cells released, {bodies_created} bodies created by step {last_new_body_step}, last block change {last_block_change_step}, last pose change {last_pose_change_step}, fall {fall:.3} m, angle {angle:.1}°, rest pose rate {final_second_pose_delta:.3} mm/s",
                        world.direct_removed.cells
                    );
                    println!(
                        "N7 Haus: tile_changes={n7_tile_changes}, direct_sleepers_woken={n7_sleeping_wakes}, awake_timer_resets={n7_awake_timer_resets}, half_budget_steps={n7_half_budget_steps}/{steps}, steps470_730=tiles:{n7_window_tile_changes},sleepers:{n7_window_sleeping_wakes},timer_resets:{n7_window_awake_timer_resets}, samples={n7_samples:?}",
                    );
                }
                _ => unreachable!(),
            }
            assert!(
                final_second_pose_delta <= 1.0,
                "house pose drift: {final_second_pose_delta} mm/s"
            );
            assert!(
                last_pose_change_step + 600 <= steps as u64,
                "house moving at step {last_pose_change_step}"
            );
        }
    }

    #[test]
    fn collider_only_rebuild_does_not_republish_the_terrain_block() {
        let mut world = World::new(WorldConfig {
            terrain: TerrainKind::Haus,
            seed: sprengplatz::DEFAULT_SEED,
            haufen_count: 200,
        });
        assert!(!world.take_changes().blocks.is_empty());
        world.refresh_terrain_colliders(std::iter::once(Cell([16, 1, 16])));
        let report = world.step();
        assert_eq!(report.unchanged_dirty_blocks_suppressed, 1);
        assert!(world.take_changes().blocks.is_empty());
    }

    #[test]
    fn a_large_unanchored_body_returns_within_budget_without_losing_cells() {
        let mut world = World::from_terrain(WorldConfig {
            terrain: TerrainKind::Sprengplatz,
            seed: sprengplatz::DEFAULT_SEED,
            haufen_count: 200,
        }, Terrain::default(), None).unwrap();
        let members: Vec<_> = crate::structure::cells(Cell([4, 4, 4]), Cell([72, 4, 72]))
            .map(|cell| Voxel {
                cell,
                material_id: einsturz::MASONRY,
            })
            .collect();
        let prepared = PreparedFragment::new(&members);
        world.initial_stock.add(prepared.stock);
        let pose = Pose::from_translation(Vector::new(0.5, 0.25, 0.5));
        let handle = world.insert_fragment(prepared, members, pose, Vector::ZERO);
        world.physics.bodies[handle].sleep();
        world.step = RETURN_AFTER_STEPS + 1;
        world.bodies[0].sleeping_since = Some(0);
        let count = 72 * 4 * 72;
        let mut peak_work = 0;
        for slice in 1..=120 {
            let mut work = WorkBudget::new(6_000);
            let mut report = StepReport::default();
            world.return_debris(&mut work, 6_000, &mut report);
            peak_work = peak_work.max(work.used());
            assert!(work.used() <= 6_000);
            if let Some(transfer) = report.return_transfer {
                assert!(slice > 1, "transfer must be prepared over multiple slices");
                assert_eq!(transfer.terrain_cells, 0);
                assert_eq!(transfer.particle_cells, count);
                assert_eq!(transfer.removed_cells, 0);
                assert_eq!(world.rubble.particle_cells(), count);
                assert_eq!(world.rubble.packet_count(), count);
                assert!(world.bodies.is_empty());
                println!("large return cells={count} slices={slice} peak_work={peak_work}");
                return;
            }
            assert_eq!(world.bodies[0].stock.cells, count);
            assert_eq!(world.rubble.particle_cells(), 0);
        }
        panic!("no budgeted return for {count} unanchored cells");
    }

    #[test]
    fn angular_sweep_bounds_occupied_voxels_about_the_rotated_bodys_mass_center() {
        let mut world = World::new(WorldConfig {
            terrain: TerrainKind::Halle,
            seed: sprengplatz::DEFAULT_SEED,
            haufen_count: 200,
        });
        let cells: Vec<_> = crate::structure::cells(WORLD_ORIGIN, Cell([4, 2, 2]))
            .filter(|cell| cell.0[0] == 0 || (cell.0[1] == 0 && cell.0[2] == 0))
            .map(|cell| Voxel {
                cell,
                material_id: einsturz::MASONRY,
            })
            .collect();
        let pose = Pose::from_parts(
            Vector::new(1.0, 0.25, 1.0),
            Rotation::from_scaled_axis(Vector::Y * 0.67),
        );
        let fragment = PreparedFragment::new(&cells);
        let size = fragment.size;
        let handle = world.insert_fragment(fragment, cells.clone(), pose, Vector::ZERO);
        world.physics.bodies[handle]
            .recompute_mass_properties_from_colliders(&world.physics.colliders);
        let rigid = &world.physics.bodies[handle];
        let center = rigid.center_of_mass();
        let chunk_radius = rigid.mass_properties().max_extent();
        let corners: Vec<_> = crate::structure::cells(WORLD_ORIGIN, Cell([2; 3]))
            .map(|corner| Vector::from_array(corner.0.map(|axis| axis as f32)))
            .collect();
        let occupied = cells
            .iter()
            .flat_map(|voxel| {
                let min = local_meters(voxel.cell, WORLD_ORIGIN);
                corners
                    .iter()
                    .map(move |corner| (pose * (min + *corner * CELL_SIZE) - center).length())
            })
            .fold(0.0, f32::max);
        let outer = corners
            .iter()
            .map(|corner| (pose * (*corner * size) - center).length())
            .fold(0.0, f32::max);
        let centered = size.length() * 0.5;
        assert!(
            occupied > centered && chunk_radius > outer * 2.0,
            "chunk {chunk_radius}, occupied {occupied}, occupied bound {outer}, centered {centered}"
        );
        let dt = world.physics.integration_parameters.dt;
        let half_cell = CELL_SIZE * 0.5;
        let safe = 0.9 * half_cell / (outer * dt);
        world.physics.bodies[handle].set_angvel(Vector::Y * safe, true);
        assert_eq!(world.physics_substeps(true, dt), 1);
        let fast = half_cell / ((centered + occupied) * 0.5 * dt);
        world.physics.bodies[handle].set_angvel(Vector::Y * fast, true);
        assert!(world.physics_substeps(true, dt) > 1);
        println!(
            "angular sweep: chunk radius {chunk_radius:.4} m, occupied {occupied:.4} m, outer {outer:.4} m, centered {centered:.4} m"
        );
    }

    #[test]
    fn a_fast_body_substeps_only_if_its_sweep_can_touch_terrain_or_a_body() {
        let mut world = World::new(WorldConfig {
            terrain: TerrainKind::Halle,
            seed: sprengplatz::DEFAULT_SEED,
            haufen_count: 200,
        });
        let make_cells = || {
            crate::structure::cells(Cell([0, 0, 0]), Cell([2, 2, 2]))
                .map(|cell| Voxel {
                    cell,
                    material_id: 1,
                })
                .collect::<Vec<_>>()
        };
        let cells = make_cells();
        let fast = world.insert_fragment(
            PreparedFragment::new(&cells),
            cells,
            Pose::from_translation(Vector::new(0.5, 4.0, 0.5)),
            -Vector::Y * 12.0,
        );
        let dt = world.physics.integration_parameters.dt;
        assert_eq!(world.physics_substeps(true, dt), 1, "free flight");
        let cells = make_cells();
        world.insert_fragment(
            PreparedFragment::new(&cells),
            cells,
            Pose::from_translation(Vector::new(0.5, 3.6, 0.5)),
            Vector::ZERO,
        );
        assert!(
            world.physics_substeps(true, dt) > 1,
            "intersecting body sweep"
        );
        world.physics.bodies[fast].set_translation(Vector::new(0.5, 0.25, 0.5), true);
        let before_contact = world.physics_substeps(true, dt);
        assert!(before_contact > 1, "sweep to the foundation");
        let mut report = StepReport::default();
        world.step_physics(true, &mut report);
        assert!(
            report.physics_substeps < before_contact,
            "a stopped body no longer needs the remaining substeps"
        );
        assert!(report.max_terrain_penetration_m <= 0.25);
    }

    #[test]
    fn actual_drop_breaks_only_with_enough_energy_and_contact_force() {
        for (side, height, must_break) in [(8, 0.5, false), (2, 4.0, false), (8, 4.0, true)] {
            let mut world = World::new(WorldConfig {
                terrain: TerrainKind::Halle,
                seed: sprengplatz::DEFAULT_SEED,
                haufen_count: 200,
            });
            let block: Vec<_> = crate::structure::cells(Cell([0, 1, 0]), Cell([side; 3]))
                .map(|cell| Voxel {
                    cell,
                    material_id: einsturz::MASONRY,
                })
                .collect();
            world.initial_stock.add(Stock::from_voxels(&block));
            let prepared = PreparedFragment::new(&block);
            let pose = Pose::from_translation(Vector::new(0.5, 0.25 + height, 0.5));
            world.insert_fragment(prepared, block, pose, Vector::ZERO);
            let mut terrain_damage = 0;
            let mut body_damage = 0;
            for _ in 0..150 {
                let report = world.step();
                terrain_damage += report.impact_terrain_cells;
                body_damage += report.impact_body_cells;
            }
            assert_eq!(
                terrain_damage > 0,
                must_break,
                "terrain, test block side {side}, drop {height} m"
            );
            assert_eq!(
                body_damage > 0,
                must_break,
                "body, test block side {side}, drop {height} m"
            );
        }
    }

    #[test]
    fn large_plate_keeps_terrain_ownership_while_its_collider_is_prepared() {
        let mut world = World::new(WorldConfig {
            terrain: TerrainKind::Platte,
            seed: sprengplatz::DEFAULT_SEED,
            haufen_count: 200,
        });
        world.take_changes();
        world.submit(Edit::StructureBlast);
        let mut waiting = 0;
        for _ in 0..240 {
            let report = world.step();
            assert!(
                report.work_units <= report.work_available_units,
                "plate exceeded its step work allowance in step {}: {} > {}",
                report.step,
                report.work_units,
                report.work_available_units,
            );
            assert_eq!(
                report.terrain_cells + report.body_cells + report.direct_removed_cells_total,
                report.initial_cells
            );
            assert_eq!(
                report.terrain_mass_kg + report.body_mass_kg + report.direct_removed_mass_kg,
                report.initial_mass_kg
            );
            world.take_changes();
            if report.released_bodies == 1 {
                assert!(
                    waiting > 1,
                    "large collider preparation finished in one step"
                );
                assert_eq!(report.body_cells, 100_352);
                return;
            }
            assert_eq!(report.body_cells, 0);
            waiting += usize::from(report.release_queue_length > 0);
        }
        panic!("the plate did not become a single rigid body");
    }

    fn grenade_release_distances(work_budget_ms: f64, deadline: usize) -> (Vec<i32>, usize, bool) {
        let mut world = World::new(WorldConfig {
            terrain: TerrainKind::Sprengplatz,
            seed: sprengplatz::DEFAULT_SEED,
            haufen_count: 200,
        });
        assert!(world.configure_work(WorkLimits {
            work_budget_ms,
            ..WorkLimits::for_terrain(TerrainKind::Sprengplatz)
        }));
        world.take_changes();
        world.submit(Edit::Grenade {
            cell: sprengplatz::GRENADE_CELL,
        });
        let mut distances = Vec::new();
        let mut progress = Vec::new();
        let mut release_complete = false;
        let mut multiple_proof_steps = false;
        // Include the standing search and the separately scheduled activation in the deadline.
        for _ in 0..deadline {
            let report = world.step();
            assert!(
                report.work_units <= report.work_available_units,
                "step {}",
                report.step
            );
            if world.release_invalidation.is_none() {
                assert_eq!(
                    world.oldest_release_step(),
                    world.release_queue.iter().map(|fragment| fragment.detached_step).min(),
                );
            }
            multiple_proof_steps |= world.queued_detached_ages.len() > 1;
            progress.push((
                report.generation_pending,
                report.connectivity_pending,
                report.release_queue_length,
                report.released_bodies,
                report.work_units,
                world.release_queue.front().map(|fragment| fragment.members.len()),
            ));
            for body in world.take_changes().new_bodies {
                let nearest = body
                    .cells
                    .iter()
                    .map(|local| {
                        local
                            .iter()
                            .enumerate()
                            .map(|(axis, offset)| {
                                (body.origin[axis] + offset - sprengplatz::GRENADE_CELL[axis])
                                    .pow(2)
                            })
                            .sum::<i32>()
                    })
                    .min()
                    .unwrap();
                distances.push(nearest);
            }
            if report.generation_pending == 0
                && report.connectivity_pending == 0
                && report.release_queue_length == 0
            {
                release_complete = true;
                break;
            }
        }
        assert!(
            release_complete,
            "M with {work_budget_ms} ms must finish by step {deadline} (generation, connectivity, release queue, new bodies, work, next cells): {progress:?}"
        );
        assert!((40..=65).contains(&distances.len()), "{distances:?}");
        assert!(distances.first() < distances.last());
        assert!(
            distances.windows(2).all(|pair| pair[0] <= pair[1]),
            "{distances:?}"
        );
        let first = progress.iter().position(|row| row.3 > 0).unwrap() + 1;
        println!("M budget={work_budget_ms:.2} first={first} drained={} bodies={}", progress.len(), distances.len());
        (distances, first, multiple_proof_steps)
    }

    #[test]
    fn grenade_releases_nearest_fragments_before_farther_ones() {
        let (standard, standard_first, standard_multiple_proofs) = grenade_release_distances(6.0, 48);
        let (smaller, smaller_first, smaller_multiple_proofs) = grenade_release_distances(4.0, 96);
        assert_eq!(standard, smaller);
        assert_ne!(standard_first, smaller_first);
        assert!(standard_multiple_proofs || smaller_multiple_proofs);
    }

    #[test]
    fn repeated_spheres_empty_the_release_queue_and_retire_sleepers() {
        let mut world = World::new(WorldConfig {
            terrain: TerrainKind::Sprengplatz,
            seed: sprengplatz::DEFAULT_SEED,
            haufen_count: 200,
        });
        assert!(world.configure_work(WorkLimits {
            active_limit: 4,
            ..WorkLimits::for_terrain(TerrainKind::Sprengplatz)
        }));
        world.take_changes();
        let hits = [sprengplatz::SPHERE_CENTER, [232, 31, 200], [350, 31, 224]];
        let mut peak_bodies = 0;
        let mut admitted_with_sleepers = false;
        let mut overload_particles = 0;
        let mut placed_rotated_cells = false;
        let mut last_report = StepReport::default();
        for index in 0..1200 {
            let hit = index / 120;
            if index % 120 == 0 && hit < hits.len() {
                world.submit(Edit::Sphere {
                    center: hits[hit],
                    radius: 14,
                    impulse: 2.0,
                });
            }
            let rotated_sleepers: Vec<_> = world
                .bodies
                .iter()
                .filter(|body| body.sleeping_since.is_some())
                .filter_map(|body| {
                    let rotation = world.physics.bodies[body.handle].position().rotation;
                    ((rotation * Vector::X).abs().max_element() < 0.999
                        || (rotation * Vector::Y).abs().max_element() < 0.999)
                        .then_some(body.id)
                })
                .collect();
            last_report = world.step();
            peak_bodies = peak_bodies.max(last_report.body_count);
            admitted_with_sleepers |= last_report.released_bodies > 0 && last_report.body_count > 4;
            for transfer in &last_report.return_transfers {
                assert_eq!(
                    transfer.before_cells,
                    transfer.terrain_cells + transfer.particle_cells + transfer.removed_cells
                );
                assert_eq!(
                    transfer.before_mass_kg,
                    transfer.terrain_mass_kg + transfer.particle_mass_kg + transfer.removed_mass_kg
                );
                placed_rotated_cells |=
                    transfer.terrain_cells > 0 && rotated_sleepers.contains(&transfer.body_id);
            }
            overload_particles += last_report.overload_particle_fragments;
            assert_eq!(
                last_report.initial_cells,
                last_report.terrain_cells
                    + last_report.loose_cells
                    + last_report.body_cells
                    + last_report.particle_cells
                    + last_report.direct_removed_cells_total
                    + last_report.implicit_lost_cells_total,
                "cell balance in step {}",
                last_report.step
            );
            assert_eq!(
                last_report.initial_mass_kg,
                last_report.terrain_mass_kg
                    + last_report.loose_mass_kg
                    + last_report.body_mass_kg
                    + last_report.particle_mass_kg
                    + last_report.direct_removed_mass_kg
                    + last_report.implicit_lost_mass_kg,
                "mass balance in step {}",
                last_report.step
            );
            world.take_changes();
        }
        assert!(last_report.direct_removed_cells_total > 12_000);
        assert_eq!(last_report.connectivity_pending, 0);
        assert_eq!(
            last_report.release_queue_length, 0,
            "detached fragments remain in terrain"
        );
        assert!(
            world.bodies.len() < peak_bodies,
            "the body count must drop after rest"
        );
        assert!(
            admitted_with_sleepers,
            "sleeping bodies must leave room for new fragments"
        );
        assert!(
            overload_particles > 0,
            "persistent overload must free waiting fragments as particles"
        );
        assert!(last_report.release_wait_max_steps >= MAX_ATTACHED_WAIT_STEPS);
        assert!(placed_rotated_cells, "rotated sleepers must rejoin terrain");
    }

    #[test]
    fn release_charges_the_preview_install_only_if_its_block_is_unchanged() {
        let separate_hole = Cell([207, 30, 300]);
        let block = separate_hole.block();
        for stale in [false, true] {
            let mut world = World::new(WorldConfig {
                terrain: TerrainKind::Sprengplatz,
                seed: sprengplatz::DEFAULT_SEED,
                haufen_count: 200,
            });
            let mut rebuild = BTreeSet::new();
            let members: Vec<_> = crate::structure::cells(Cell([200, 30, 300]), Cell([2, 2, 2]))
                .map(|cell| {
                    world.collect_collider_blocks(cell, &mut rebuild);
                    Voxel { cell, material_id: world.terrain.material_at(cell).unwrap() }
                })
                .collect();
            world.queue_fixture(QueuedFragment {
                members,
                detached_step: 0,
                distance_squared: 0,
                overload_started: false,
                geometry: None,
            });
            world.prepare_queued_release_colliders(
                &mut WorkBudget::new(6000),
                &mut StepReport::default(),
            );
            assert_eq!(world.release_collider_previews.len(), rebuild.len());
            assert!(world.release_collider_previews.contains_key(&block));
            if stale {
                assert!(world.terrain.remove(separate_hole));
                world.rebuild_terrain_colliders(BTreeSet::from([block]));
            }
            let mut work = WorkBudget::new(6000);
            let mut report = StepReport::default();
            world.release_fragments(&mut work, &mut report);
            assert_eq!(report.released_bodies, 1);
            assert_eq!(report.release_prepared_blocks, rebuild.len() - usize::from(stale));
            assert_eq!(
                report.work_by_kind.collider_build.units,
                report.release_prepared_blocks * PREVIEW_COLLIDER_INSTALL_UNITS
                    + usize::from(stale) * COLLIDER_BLOCK_UNITS,
            );
            assert_eq!(report.work_by_kind.total().units, work.used());
            let shape = world.physics.colliders[world.terrain_colliders[&block]]
                .shape()
                .as_voxels()
                .unwrap();
            assert_eq!(
                shape.voxel_state(grid_offset(separate_hole, block.origin()))
                    .is_none_or(|state| state.is_empty()),
                stale,
            );
        }
    }

    #[test]
    fn retiring_a_fragment_leaves_unaffected_sleeper_on_same_block_asleep() {
        let mut world = World::new(WorldConfig {
            terrain: TerrainKind::Sprengplatz,
            seed: sprengplatz::DEFAULT_SEED,
            haufen_count: 200,
        });
        let mut handles = Vec::new();
        for x in [200, 205] {
            let origin = Cell([x, 32, 300]);
            let members: Vec<_> = crate::structure::cells(origin, Cell([2, 2, 2]))
                .map(|cell| Voxel {
                    cell,
                    material_id: 1,
                })
                .collect();
            world.initial_stock.add(Stock::from_voxels(&members));
            handles.push(world.insert_fragment(
                PreparedFragment::new(&members),
                members,
                Pose::from_translation(local_meters(origin, WORLD_ORIGIN)),
                Vector::ZERO,
            ));
        }
        let affected = handles[0];
        let sleeper = handles[1];
        for _ in 0..120 {
            let report = world.step();
            if report.returned_bodies == 0 {
                continue;
            }
            assert_eq!(report.returned_bodies, 1);
            assert!(!world.physics.bodies.contains(affected));
            assert!(
                world.physics.bodies[sleeper].is_sleeping(),
                "return changed a seam of the sleeper's floor block, far from its support"
            );

            // A later cut into the actual support must still wake the body.
            let mut rebuild = BTreeSet::new();
            for cell in crate::structure::cells(Cell([205, 30, 300]), Cell([2, 2, 2])) {
                assert!(world.terrain.remove(cell));
                world.collect_collider_blocks(cell, &mut rebuild);
            }
            world.rebuild_terrain_colliders(rebuild);
            world.physics.step();
            assert!(
                !world.physics.bodies[sleeper].is_sleeping(),
                "the actual support is gone"
            );
            return;
        }
        panic!("no retirement in the fixture");
    }

    #[test]
    fn retirement_ignores_removed_collider_edges_before_the_next_physics_step() {
        let mut world = World::new(WorldConfig {
            terrain: TerrainKind::Sprengplatz,
            seed: sprengplatz::DEFAULT_SEED,
            haufen_count: 200,
        });
        let [bottom, middle, top, floor_supported] = [
            Cell([200, 32, 300]),
            Cell([200, 34, 300]),
            Cell([200, 36, 300]),
            Cell([205, 32, 300]),
        ].map(|origin| {
            let members: Vec<_> = crate::structure::cells(origin, Cell([3, 2, 3]))
                .map(|cell| Voxel { cell, material_id: crate::material::STONE })
                .collect();
            world.insert_fragment(
                PreparedFragment::new(&members),
                members,
                Pose::from_translation(local_meters(origin, WORLD_ORIGIN)),
                Vector::ZERO,
            )
        });
        let [bottom_collider, middle_collider, top_collider, floor_body_collider] =
            [bottom, middle, top, floor_supported].map(|handle| world.physics.bodies[handle].colliders()[0]);
        for _ in 0..12 {
            world.physics.step();
        }
        assert!(support_contacts(&world.physics, middle_collider).any(|other| other == bottom_collider));
        assert!(support_contacts(&world.physics, top_collider).any(|other| other == middle_collider));
        assert!(support_contacts(&world.physics, floor_body_collider)
            .any(|other| world.physics.colliders[other].parent().is_none()));

        let removed = world.bodies.swap_remove(0);
        assert_eq!(removed.handle, bottom);
        world.remove_fragment(&removed);
        assert!(world.physics.colliders.get(bottom_collider).is_none());
        assert!(support_contacts(&world.physics, middle_collider).any(|other| other == bottom_collider),
            "Rapier still exposes the deleted support edge before the next pipeline step");
        world.step = RETURN_AFTER_STEPS;
        for body in &mut world.bodies {
            world.physics.bodies[body.handle].sleep();
            if body.handle != floor_supported {
                body.sleeping_since = Some(0);
            }
        }

        let mut batch = world.begin_retirement(usize::MAX).expect("live stack can still return");
        assert_eq!(batch.members.iter().map(|member| member.handle).collect::<Vec<_>>(), [middle, top]);
        let index = |handle| world.bodies.iter().position(|body| body.handle == handle).unwrap();
        assert!(!world.rests_on_body_without(index(middle), |_| false));
        assert!(world.rests_on_body_without(index(top), |_| false));
        assert!(!world.rests_on_body_without(index(floor_supported), |_| false));
        assert!(world.settled_internal_support_only(index(top), &batch.member_handles));
        assert!(
            !world.settled_internal_support_only(index(floor_supported), &batch.member_handles),
            "a static terrain support must not qualify as an internal body support");
        world.physics.bodies[middle].wake_up(true);
        assert!(
            !world.settled_internal_support_only(index(top), &batch.member_handles),
            "an active internal support must block the fallback");
        world.physics.bodies[middle].sleep();
        world.physics.bodies[top].sleep();
        let mut contacts = RetirementContacts {
            next_nearby: batch.nearby.len(),
            support_chain: vec![middle_collider, bottom_collider],
            ..RetirementContacts::default()
        };
        assert!(world.advance_retirement_contacts(&batch, &mut contacts, usize::MAX, &mut WorkBudget::new(8)));
        assert_eq!(contacts.supports_to_keep, HashSet::from([middle]));
        batch.members.retain(|member| !contacts.supports_to_keep.contains(&member.handle));
        batch.restart();
        assert!(!world.settled_internal_support_only(index(top), &batch.member_handles),
            "the retained support is external to the restarted batch");
    }

    #[test]
    fn retirement_collider_build_and_seams_keep_their_full_price_in_small_slices() {
        let origin = Cell([14, 1, 4]);
        let cells = |origin| crate::structure::cells(origin, Cell([4, 1, 2]));
        let voxel = |cell| Voxel { cell, material_id: crate::material::STONE };
        let mut reference = None;
        // 500 is the normal one-sixth share of a dense RX step (3000).
        for ceiling in [3_000, 500, RETURN_COLLIDER_FULL_PATH_CEILING - 1] {
            let mut terrain = Terrain::default();
            for cell in cells(origin.offset(1, -1)) {
                terrain.insert(voxel(cell));
            }
            let mut world = World::from_terrain(
                WorldConfig {
                    terrain: TerrainKind::Sprengplatz,
                    seed: sprengplatz::DEFAULT_SEED,
                    haufen_count: 0,
                },
                terrain,
                None,
            ).unwrap();
            let members: Vec<_> = cells(origin).map(voxel).collect();
            world.initial_stock.add(Stock::from_voxels(&members));
            let handle = world.insert_fragment(
                PreparedFragment::new(&members), members,
                Pose::from_translation(local_meters(origin, WORLD_ORIGIN)), Vector::ZERO,
            );
            world.physics.step();
            world.physics.bodies[handle].sleep();
            world.bodies[0].sleeping_since = Some(0);
            world.step = RETURN_AFTER_STEPS;
            let mut too_small = WorkBudget::new(RETURN_COLLIDER_BLOCK_UNITS - 1);
            world.advance_retirement(&mut too_small, 3_000, &mut StepReport::default());
            let pending = world.retirement_batch.as_ref().unwrap();
            assert_eq!(pending.changed_blocks.len(), 2);
            assert!(pending.unjoined_shapes.is_empty());
            assert_eq!(world.retirement_next_work(3_000), RETURN_COLLIDER_BLOCK_UNITS);
            assert!(!world.terrain.contains(origin));

            let mut spent = 0;
            let mut completed = 0;
            if ceiling == 3_000 {
                world.rest.previous_awake = 80;
                world.limits.work_budget_ms = 1.5;
                world.submit(Edit::Sphere { center: [200, 32, 200], radius: 24, impulse: 0.0 });
                let report = world.step();
                assert_eq!(report.work_available_units, 750);
                assert!(report.edit_work_units > 0);
                assert!(report.return_work_units <= report.work_available_units);
                assert!(report.return_collider_work_units >= report.return_collider_full_operations * RETURN_COLLIDER_BLOCK_UNITS);
                spent += report.return_collider_work_units;
                completed += report.return_collider_operations;
            }
            for _ in 0..32 {
                if !world.physics.bodies.contains(handle) {
                    break;
                }
                let mut slice = WorkBudget::new(ceiling);
                let mut report = StepReport::default();
                world.advance_retirement(&mut slice, ceiling, &mut report);
                spent += report.return_collider_work_units;
                completed += report.return_collider_operations;
                assert!(report.return_collider_work_units >= report.return_collider_full_operations * RETURN_COLLIDER_BLOCK_UNITS);
                if !world.physics.bodies.contains(handle) {
                    break;
                }
                assert!(slice.used() > 0);
                assert!(!world.terrain.contains(origin));
            }
            assert!(!world.physics.bodies.contains(handle));
            assert!(spent >= 4 * RETURN_COLLIDER_BLOCK_UNITS);
            assert_eq!(completed, 4, "two collider blocks and their seams");
            assert_eq!(world.terrain.stock().cells, world.initial_stock.cells);
            let seam_states: Vec<_> = cells(origin)
                .chain(cells(origin.offset(1, -1)))
                .map(|cell| {
                    let block = cell.block();
                    let collider = world.terrain_colliders[&block];
                    world.physics.colliders[collider].shape().as_voxels().unwrap()
                        .voxel_state(grid_offset(cell, block.origin()))
                        .unwrap()
                })
                .collect();
            if let Some(reference) = &reference {
                assert_eq!(&seam_states, reference);
            } else {
                reference = Some(seam_states);
            }
        }
    }

    #[test]
    fn retirement_rubble_reservation_is_cell_precise_and_expires_after_120_steps() {
        let members = vec![Voxel { cell: Cell([8, 1, 8]), material_id: crate::material::STONE }];
        let mut world = World::from_terrain(
            WorldConfig {
                terrain: TerrainKind::Sprengplatz,
                seed: sprengplatz::DEFAULT_SEED,
                haufen_count: 0,
            },
            Terrain::default(),
            None,
        ).unwrap();
        let handle = world.insert_fragment(
            PreparedFragment::new(&members),
            members,
            Pose::from_translation(local_meters(Cell([8, 1, 8]), WORLD_ORIGIN)),
            Vector::ZERO,
        );
        world.physics.step();
        world.physics.bodies[handle].sleep();
        world.bodies[0].sleeping_since = Some(0);
        world.step = RETURN_AFTER_STEPS;

        let mut batch = world.begin_retirement(6_000).expect("eligible sleeping body");
        let reserved = Cell([8, 1, 8]);
        batch.dependencies.write(reserved);
        batch.refresh_rubble_reservations();
        let reservations = retirement_rubble_reservations(Some(&batch), batch.started_step).unwrap();
        assert!(reservations.contains(reserved));
        assert!(!reservations.contains(Cell([80, 80, 80])));
        assert!(retirement_rubble_reservations(Some(&batch), batch.started_step + 119).is_some());
        assert!(retirement_rubble_reservations(Some(&batch), batch.started_step + 120).is_none());
    }

    #[test]
    fn retirement_report_counts_a_stale_preparation_and_its_age_and_work() {
        let members = vec![Voxel { cell: Cell([8, 1, 8]), material_id: crate::material::STONE }];
        let mut world = World::from_terrain(
            WorldConfig {
                terrain: TerrainKind::Sprengplatz,
                seed: sprengplatz::DEFAULT_SEED,
                haufen_count: 0,
            },
            Terrain::default(),
            None,
        ).unwrap();
        let handle = world.insert_fragment(
            PreparedFragment::new(&members),
            members,
            Pose::from_translation(local_meters(Cell([8, 1, 8]), WORLD_ORIGIN)),
            Vector::ZERO,
        );
        world.physics.step();
        world.physics.bodies[handle].sleep();
        world.bodies[0].sleeping_since = Some(0);
        world.step = RETURN_AFTER_STEPS;

        let changed = Cell([80, 80, 80]);
        let mut batch = world.begin_retirement(6_000).expect("eligible sleeping body");
        batch.started_step = world.step - 10;
        batch.work_units = 73;
        batch.dependencies.read_terrain_cell(changed, false);
        world.retirement_batch = Some(batch);
        world.terrain.insert(Voxel { cell: changed, material_id: 1 });
        world.terrain_revision += 1;
        world.terrain_block_revisions.insert(changed.block(), world.terrain_revision);
        world.retirement_batch.as_mut().unwrap().record_revision_change(
            retirement::ReadKind::Terrain,
            changed.block(),
            world.terrain_revision,
        );

        let mut work = WorkBudget::new(2);
        let mut report = StepReport::default();
        world.advance_retirement(&mut work, 6_000, &mut report);
        assert_eq!(report.retirement_preparations_started, 1);
        assert_eq!(report.retirement_preparations_discarded, 1);
        assert_eq!(report.retirement_discards_by_reason.terrain, 1);
        assert_eq!(report.retirement_discards_by_reason.other, 0);
        assert_eq!(report.retirement_discarded_work_units, 75);
        assert_eq!(report.retirement_batch_age_steps, 10);
        assert!(world.retirement_batch.is_some());
    }

    #[test]
    fn stale_batch_validation_is_not_counted_again_when_replacement_is_discarded() {
        let members = vec![Voxel { cell: Cell([8, 1, 8]), material_id: crate::material::STONE }];
        let mut world = World::from_terrain(
            WorldConfig {
                terrain: TerrainKind::Sprengplatz,
                seed: sprengplatz::DEFAULT_SEED,
                haufen_count: 0,
            },
            Terrain::default(),
            None,
        ).unwrap();
        let handle = world.insert_fragment(
            PreparedFragment::new(&members),
            members,
            Pose::from_translation(local_meters(Cell([8, 1, 8]), WORLD_ORIGIN)),
            Vector::ZERO,
        );
        world.physics.step();
        world.physics.bodies[handle].sleep();
        world.bodies[0].sleeping_since = Some(0);
        world.step = RETURN_AFTER_STEPS;

        let changed = Cell([80, 80, 80]);
        let mut stale = world.begin_retirement(6_000).expect("eligible sleeping body");
        stale.work_units = 73;
        stale.dependencies.read_terrain_cell(changed, false);
        world.retirement_batch = Some(stale);
        world.terrain.insert(Voxel { cell: changed, material_id: 1 });
        world.terrain_revision += 1;
        world.terrain_block_revisions.insert(changed.block(), world.terrain_revision);
        world.retirement_batch.as_mut().unwrap().record_revision_change(
            retirement::ReadKind::Terrain,
            changed.block(),
            world.terrain_revision,
        );

        let mut work = WorkBudget::new(20_000);
        let mut report = StepReport::default();
        world.advance_retirement(&mut work, 1, &mut report);

        assert_eq!(report.retirement_preparations_started, 1);
        assert_eq!(report.retirement_preparations_discarded, 2);
        assert_eq!(report.retirement_discards_by_reason.terrain, 1);
        assert_eq!(report.retirement_discards_by_reason.other, 1);
        assert_eq!(report.retirement_discarded_work_units, 73 + work.used());
    }

    #[test]
    fn nearby_wake_replans_contacts_without_discarding_raster_placements() {
        let mut world = World::from_terrain(
            WorldConfig {
                terrain: TerrainKind::Sprengplatz,
                seed: sprengplatz::DEFAULT_SEED,
                haufen_count: 0,
            },
            Terrain::default(),
            None,
        ).unwrap();
        let handles = [Cell([100, 10, 100]), Cell([103, 10, 100])].map(|origin| {
            let members = vec![Voxel { cell: origin, material_id: crate::material::STONE }];
            world.insert_fragment(
                PreparedFragment::new(&members),
                members,
                Pose::from_translation(local_meters(origin, WORLD_ORIGIN)),
                Vector::ZERO,
            )
        });
        world.physics.step();
        world.step = RETURN_AFTER_STEPS;
        for handle in handles {
            world.physics.bodies[handle].sleep();
        }
        world.bodies[0].sleeping_since = Some(0);
        world.bodies[1].sleeping_since = Some(world.step);

        let mut batch = world.begin_retirement(6_000).expect("first sleeper is eligible");
        assert_eq!(batch.members.iter().map(|member| member.handle).collect::<Vec<_>>(), [handles[0]]);
        assert_eq!(batch.nearby.len(), 2, "second body is a nearby nonmember");
        batch.dependencies.read_body_cell_at(Cell([103, 10, 100]), true, world.body_revision);
        batch.staged_handles.insert(handles[0], 0);
        batch.staged_cells.insert(Cell([100, 10, 100]));
        batch.placements.push(PreparedReturn {
            member: batch.members[0],
            terrain_stock: Stock::default(),
            rubble: crate::rubble::ReturnBatch::default(),
            deposits: VecDeque::new(),
        });
        batch.wakes = Some(Vec::new());
        batch.contact_scan.next_nearby = batch.nearby.len();
        let original_cells = batch.staged_cells.clone();
        let original_placement_id = batch.placements[0].member.id;

        world.physics.bodies[handles[1]].wake_up(true);
        let mut validation_work = WorkBudget::new(8);
        assert_eq!(
            world.retirement_dependencies_valid_slice(&mut batch, &mut validation_work),
            retirement::DependencyValidation::Valid,
            "the exact body-cell read remains valid when only sleep state changes",
        );
        assert!(world.retirement_batch_environment_valid(&mut batch).is_ok());

        assert_eq!(batch.nearby.len(), 2);
        assert!(!batch.nearby.iter().find(|member| member.handle == handles[1]).unwrap().sleeping);
        assert_eq!(batch.placements.len(), 1);
        assert_eq!(batch.placements[0].member.id, original_placement_id);
        assert_eq!(batch.staged_cells, original_cells);
        assert!(batch.wakes.is_none(), "old wake results cannot be reused");
        assert_eq!(batch.contact_scan.next_nearby, 0, "contact scan restarts from current neighbors");
        assert_eq!(batch.retained_supports.len(), 0);
    }

    #[test]
    fn world_step_reports_budgeted_retirement_validation_subtime() {
        let members = vec![Voxel { cell: Cell([8, 1, 8]), material_id: crate::material::STONE }];
        let mut world = World::from_terrain(
            WorldConfig {
                terrain: TerrainKind::Sprengplatz,
                seed: sprengplatz::DEFAULT_SEED,
                haufen_count: 0,
            },
            Terrain::default(),
            None,
        ).unwrap();
        let handle = world.insert_fragment(
            PreparedFragment::new(&members),
            members,
            Pose::from_translation(local_meters(Cell([8, 1, 8]), WORLD_ORIGIN)),
            Vector::ZERO,
        );
        world.physics.step();
        world.physics.bodies[handle].sleep();
        world.bodies[0].sleeping_since = Some(0);
        world.step = RETURN_AFTER_STEPS;

        let mut batch = world.begin_retirement(6_000).expect("eligible sleeping body");
        for block_x in 0..64 {
            for x in 0..8 {
                for y in 0..8 {
                    for z in 0..8 {
                        let cell = Cell([block_x * WIDTH + x, y, z]);
                        batch.dependencies.read_terrain_cell_at(
                            cell,
                            world.terrain.contains(cell),
                            world.terrain_block_revision(cell),
                        );
                    }
                }
            }
        }
        world.retirement_batch = Some(batch);

        let report = world.step();

        assert!(report.retirement_validation_ms.is_finite());
        assert!(report.retirement_validation_ms > 0.0);
        assert!(report.retirement_validation_ms <= report.phases_ms.retirement);
        eprintln!(
            "World::step retirementValidationMs={:.4}, retirementPhaseMs={:.4}, dependencyReads=32768, observedBlocks=64",
            report.retirement_validation_ms,
            report.phases_ms.retirement,
        );
    }

    #[test]
    fn sleeping_body_age_report_uses_sleeping_since_at_exactly_300_steps() {
        let members = vec![Voxel { cell: Cell([8, 1, 8]), material_id: crate::material::STONE }];
        let mut world = World::from_terrain(
            WorldConfig {
                terrain: TerrainKind::Sprengplatz,
                seed: sprengplatz::DEFAULT_SEED,
                haufen_count: 0,
            },
            Terrain::default(),
            None,
        ).unwrap();
        let handle = world.insert_fragment(
            PreparedFragment::new(&members),
            members,
            Pose::from_translation(local_meters(Cell([8, 1, 8]), WORLD_ORIGIN)),
            Vector::ZERO,
        );
        world.physics.step();
        world.physics.bodies[handle].sleep();
        world.bodies[0].sleeping_since = Some(0);
        world.bodies[0].return_budget_blocked_at = Some((world.terrain_revision, usize::MAX));
        world.step = 299;

        let report = world.step();

        assert_eq!(report.max_sleeping_body_age_steps, 300);
        assert_eq!(report.returned_bodies, 0);
        assert_eq!(world.bodies.len(), 1);
    }

    #[test]
    #[ignore = "native hall retirement timing and balance comparison"]
    fn hall_retirement_comparison() {
        for cuts in [false, true] {
            let mut world = World::new(WorldConfig {
                terrain: TerrainKind::Halle,
                seed: sprengplatz::DEFAULT_SEED,
                haufen_count: 200,
            });
            world.take_changes();
            let mut first_return = None;
            let mut last_return = None;
            let mut last_move = 0;
            let mut peak_penetration = 0.0_f32;
            let mut tail_motion = 0.0_f32;
            let mut return_units = 0;
            let mut return_steps = 0;
            let mut first_146_returns = None;
            let end_step = if cuts { 1_200 } else { 720 };
            for step in 1..=end_step {
                if cuts && step <= 600 {
                    let index = step as i32 - 1;
                    world.submit(Edit::Cut {
                        cell: [24 + 4 * (index % 28), 34 + 4 * ((index / 28) % 2), 8 + 8 * (index / 56)],
                    });
                } else if !cuts && step == 1 {
                    world.submit(Edit::StructureBlast);
                }
                let report = world.step();
                world.take_changes();
                assert!(report.work_units <= report.work_available_units);
                assert_eq!(report.initial_cells, report.terrain_cells + report.loose_cells + report.body_cells
                    + report.particle_cells + report.direct_removed_cells_total + report.implicit_lost_cells_total);
                assert_eq!(report.initial_mass_kg, report.terrain_mass_kg + report.loose_mass_kg + report.body_mass_kg
                    + report.particle_mass_kg + report.direct_removed_mass_kg + report.implicit_lost_mass_kg);
                peak_penetration = peak_penetration.max(report.max_terrain_penetration_m);
                return_units += report.return_work_units;
                return_steps += usize::from(report.return_work_units != 0);
                if report.max_pose_delta_mm_per_second > 1.0 {
                    last_move = step;
                }
                if step + 60 > end_step {
                    tail_motion = tail_motion.max(report.max_pose_delta_mm_per_second);
                }
                if report.returned_bodies > 0 {
                    first_return.get_or_insert(step);
                    last_return = Some(step);
                }
                if cuts && report.return_stats.bodies >= 146 {
                    first_146_returns.get_or_insert(step);
                }
                if step == end_step {
                    eprintln!(
                        "hall cuts={cuts} end={step} firstReturn={first_return:?} lastReturn={last_return:?} first146Returns={first_146_returns:?} lastMove={last_move} peakPenetration={peak_penetration} tailMotion={tail_motion} returnSteps={return_steps} returnUnits={return_units} returned={} terrainReturned={} lost={} lostKg={} bodies={} awake={} pending={}/{}/{} hash={}",
                        report.return_stats.bodies, report.return_stats.terrain_cells,
                        report.implicit_lost_cells_total, report.implicit_lost_mass_kg,
                        report.body_count, report.active_bodies,
                        report.release_queue_length, report.connectivity_pending, report.edits_in_progress + report.edits_waiting,
                        world.state_hash(),
                    );
                }
            }
        }
    }

    #[test]
    fn sleeping_stack_returns_its_support_before_the_top() {
        let mut world = World::new(WorldConfig {
            terrain: TerrainKind::Sprengplatz,
            seed: sprengplatz::DEFAULT_SEED,
            haufen_count: 200,
        });
        for (min, size) in [
            ([200, 36, 300], [3, 2, 3]),
            ([200, 32, 300], [3, 4, 3]),
            ([400, 400, 400], [3, 2, 3]),
        ] {
            let min = Cell(min);
            let members: Vec<_> = crate::structure::cells(min, Cell(size))
                .map(|cell| Voxel {
                    cell,
                    material_id: 1,
                })
                .collect();
            world.initial_stock.add(Stock::from_voxels(&members));
            world.insert_fragment(
                PreparedFragment::new(&members),
                members,
                Pose::from_translation(local_meters(min, WORLD_ORIGIN)),
                Vector::ZERO,
            );
        }
        let mut transfers = Vec::new();
        for _ in 0..360 {
            let report = world.step();
            if report.returned_bodies != 0 {
                assert_eq!(
                    report.returned_bodies, 2,
                    "the connected stack must be published in one step, before the unrelated fall settles"
                );
            }
            transfers.extend(report.return_transfers);
            if transfers.len() >= 2 {
                break;
            }
        }
        let ids: Vec<_> = transfers.iter().map(|transfer| transfer.body_id).collect();
        assert_eq!(
            ids,
            [2, 1],
            "bottom must return before the top, with the falling body still active"
        );
        assert!(
            transfers
                .iter()
                .all(|transfer| transfer.terrain_cells == transfer.before_cells),
            "{transfers:?}"
        );
        assert!(world.terrain.contains(Cell([201, 37, 301])));
        assert_eq!(world.bodies.len(), 1);
        assert!(!world.physics.bodies[world.bodies[0].handle].is_sleeping());
    }

    #[test]
    fn particles_preserve_material_centers_and_cap_each_emission() {
        let mut world = World::landscape_loader(1, Terrain::default(), false, now_ms()).complete().unwrap();
        let origin = Cell([100, 0, 0]);
        let mut members: Vec<_> = (0..66)
            .map(|column| Voxel {
                cell: origin.offset(0, column),
                material_id: crate::material::STONE,
            })
            .collect();
        members.push(Voxel {
            cell: origin.offset(1, 2),
            material_id: crate::material::SAND,
        });
        let pose = Pose::from_translation(Vector::new(1.0, 2.0, 3.0));
        let mut report = StepReport::default();
        world.publish_particle(
            &members,
            origin,
            pose,
            |point| point - pose.translation,
            &mut report,
        );
        let particles = world.take_changes().particles;
        assert_eq!(
            particles.iter().map(|p| (p.material_id, p.cell_count)).collect::<Vec<_>>(),
            [
                (crate::material::STONE, 64),
                (crate::material::STONE, 2),
                (crate::material::SAND, 1),
            ],
        );
        assert_eq!(report.particles, 3);
        assert_eq!(particles[0].position, [5.0, 2.0625, 3.0625]);
        assert_eq!(particles[2].position, [1.0625, 2.3125, 3.0625]);
        assert_eq!(particles[2].velocity, [0.0625, 0.3125, 0.0625]);
        assert_eq!(world.particle_stock.cells, members.len());
        assert_eq!(world.particle_stock.mass_kg, Stock::from_voxels(&members).mass_kg);
    }

    #[test]
    fn return_remnants_preserve_each_cell_and_material_at_the_body_pose() {
        let mut world = World::landscape_loader(1, Terrain::default(), false, now_ms()).complete().unwrap();
        let origin = Cell([100, 8, 24]);
        let members: Vec<_> = (0..32)
            .map(|column| Voxel {
                cell: origin.offset(0, column).offset(1, if column < 24 { 0 } else { 4 }),
                material_id: if column < 28 {
                    crate::material::STONE
                } else {
                    crate::material::SAND
                },
            })
            .collect();
        world.initial_stock.add(Stock::from_voxels(&members));
        let pose = Pose::from_translation(Vector::new(1.0, 0.0, 3.0));
        let placement = retirement::Rasterization::default().advance_with_rubble(
            &members,
            &BTreeSet::new(),
            origin,
            pose,
            &world.terrain,
            &HashSet::new(),
            &world.rubble.ground,
            &[],
            &mut WorkBudget::new(usize::MAX),
        ).unwrap();
        assert_eq!(placement.terrain.len(), 24);
        assert_eq!(placement.no_room_cells, 0);
        world.insert_fragment(PreparedFragment::new(&members), members, pose, Vector::ZERO);
        let mut report = StepReport::default();
        let body = &world.bodies[0];
        let member = SleepingMember { id: body.id, handle: body.handle, pose, size: body.size, sleeping: true };
        let mut preparation = PreparingReturn::new(placement);
        let mut pages = ReturnPages::default();
        for &voxel in &preparation.placement.terrain {
            pages.stage_voxel(&world.terrain, voxel);
            preparation.terrain_stock.record(voxel);
        }
        let prepared = preparation.advance_remainder(
            member, &mut pages.terrain, &world.terrain,
            &mut retirement::CellDependencies::default(), &mut WorkBudget::new(100),
        ).unwrap();
        pages.terrain.commit(&mut world.terrain, &pages.dirty);
        world.return_body(0, prepared, &mut report);
        assert_eq!(report.return_transfer.unwrap().removed_cells, 0);
        assert_eq!(world.implicit_lost.cells, 0);
        assert_eq!(world.direct_removed.cells, 0);
        assert!(report.implicit_losses.is_empty());
        assert_eq!(world.rubble.particle_cells(), 8);
        for (index, packet) in world.rubble.packets(1.0 / 60.0).enumerate() {
            let material = if index < 4 { crate::material::STONE } else { crate::material::SAND };
            assert_eq!(packet.material_id, material);
            assert_eq!(packet.cell_count, 1);
            assert_eq!(packet.position_m, [4.0625 + 0.125 * index as f32, 0.5625, 3.0625]);
            assert!(packet.waiting);
        }
    }

    #[test]
    fn debris_below_the_playable_floor_frees_capacity_without_losing_mass() {
        let mut world = World::new(WorldConfig {
            terrain: TerrainKind::Sprengplatz,
            seed: sprengplatz::DEFAULT_SEED,
            haufen_count: 200,
        });
        for height in [-2.0, 4.0] {
            let members: Vec<_> = crate::structure::cells(Cell([200, 16, 300]), Cell([2, 2, 2]))
                .map(|cell| Voxel {
                    cell,
                    material_id: if cell.0[0] == 200 {
                        crate::material::STONE
                    } else {
                        crate::material::SAND
                    },
                })
                .collect();
            world.initial_stock.add(Stock::from_voxels(&members));
            world.insert_fragment(
                PreparedFragment::new(&members),
                members,
                Pose::from_translation(Vector::new(25.0, height, 37.5)),
                Vector::NEG_Y,
            );
        }
        assert_eq!(world.awake_bodies(), 2);
        world.take_changes();
        let mut work = WorkBudget::new(2);
        let mut staged = StepReport::default();
        world.retire_escaped_debris(&mut work, &mut staged);
        assert!(staged.implicit_losses.is_empty());
        assert_eq!(world.bodies.len(), 2);
        assert_eq!(world.escaped_loss.as_ref().unwrap().next_cell, 8);
        let report = world.step();
        let changes = world.take_changes();
        assert_eq!(
            report.active_bodies, 1,
            "a body below the world must free its place"
        );
        assert_eq!(report.escaped_debris_bodies, 1);
        assert_eq!(report.escaped_debris_cells, 8);
        assert_eq!(changes.removed_ids, vec![1]);
        assert!(changes.particles.is_empty());
        assert_eq!(report.direct_removed_cells_total, 0);
        assert_eq!(report.direct_removed_mass_kg, 0.0);
        assert_eq!(report.implicit_lost_cells_total, 8);
        assert_eq!(report.implicit_losses.len(), 2);
        for (index, event) in report.implicit_losses.iter().enumerate() {
            let material = [crate::material::STONE, crate::material::SAND][index];
            assert_eq!(event.reason, ImplicitLossReason::BelowFloor);
            assert_eq!(event.body_id, 1);
            assert_eq!(event.material_id, material);
            assert_eq!(event.cell_count, 4);
            assert_eq!(event.mass_kg, 4.0 * crate::material::cell_mass(material));
            assert!(event.position_m[1] < -1.0);
            assert!((event.position_m[0] - (25.0625 + index as f32 * CELL_SIZE)).abs() < 1e-4);
        }
        material_balance::assert_conserved(&report);
        let next = world.step();
        assert!(next.implicit_losses.is_empty());
        assert_eq!(next.implicit_lost_cells_total, 8);
    }

    #[test]
    fn editing_a_block_seam_keeps_unaffected_collider_shapes() {
        use rapier3d::parry::shape::AxisMask;

        let mut world = World::new(WorldConfig {
            terrain: TerrainKind::Sprengplatz,
            seed: sprengplatz::DEFAULT_SEED,
            haufen_count: 200,
        });
        let affected = world.terrain_colliders[&Cell([1, 1, 0])];
        let unaffected = world.terrain_colliders[&Cell([0, 1, 1])];
        let unchanged_shape = world.physics.colliders[unaffected].shared_shape().clone();
        let seam_open = |world: &World| {
            world.physics.colliders[affected]
                .shape()
                .as_voxels()
                .unwrap()
                .voxel_state(IVector::new(0, 15, 8))
                .unwrap()
                .free_faces()
                .contains(AxisMask::X_NEG)
        };
        assert!(!seam_open(&world));
        let removed = Cell([15, 31, 8]);
        assert!(world.terrain.remove(removed));
        world.refresh_terrain_colliders(std::iter::once(removed));
        assert!(
            seam_open(&world),
            "the neighboring voxel must expose its newly free face"
        );
        assert!(
            std::sync::Arc::ptr_eq(
                &unchanged_shape.0,
                &world.physics.colliders[unaffected].shared_shape().0
            ),
            "unchanged neighbor shape must retain its cached contacts"
        );
    }

    #[test]
    fn waiting_fragments_still_become_bodies_below_the_limit() {
        let mut world = World::new(WorldConfig {
            terrain: TerrainKind::Sprengplatz,
            seed: sprengplatz::DEFAULT_SEED,
            haufen_count: 200,
        });
        let mut report = StepReport::default();
        world.step = 60;
        for (x, count, detached_step) in [(200, 12, 0), (232, 8, 1)] {
            let members = crate::structure::cells(Cell([x, 31, 300]), Cell([1, 1, count]))
                .map(|cell| Voxel {
                    cell,
                    material_id: 1,
                })
                .collect();
            world.queue_fixture(QueuedFragment {
                distance_squared: 0,
                detached_step,
                members,
                overload_started: false,
                geometry: None,
            });
        }

        world.release_fragments(&mut WorkBudget::new(0), &mut report);
        assert_eq!(
            world.release_queue.len(),
            2,
            "below the body limit, release must respect the budget"
        );

        world.release_fragments(&mut WorkBudget::new(usize::MAX), &mut report);
        let particles = world.take_changes().particles;
        assert_eq!(
            report.overload_particle_fragments, 0,
            "age alone must not send a fragment to particles"
        );
        assert!(particles.is_empty());
        assert_eq!(report.released_bodies, 2, "both fragments should be bodies");
        assert!(world.release_queue.is_empty());
    }

    #[test]
    fn proven_survivors_keep_age_and_exclude_raster_welds_until_particle_release() {
        let mut world = World::landscape_loader(1, Terrain::default(), false, now_ms()).complete().unwrap();
        let first = Cell([64, 18, 64]);
        let cells: Vec<_> = crate::structure::cells(first, Cell([8, 2, 8])).collect();
        for &cell in &cells {
            world.terrain.insert(Voxel { cell, material_id: 7 });
            world.next_damage.remember_waiting(cell, 5);
        }
        let removed = cells[0];
        assert!(world.terrain.remove(removed));
        world.next_damage.mark_waiting_removed(removed);
        assert_eq!(world.next_damage.detached_waiting(), (127, Some(5)));
        let near = local_meters(first, WORLD_ORIGIN);
        assert!(!world.away_from_queued_terrain(near, near));
        let far = local_meters(Cell([500, 18, 500]), WORLD_ORIGIN);
        assert!(world.away_from_queued_terrain(far, far));
        let carry = std::mem::take(&mut world.next_damage);
        world.damage.preliminary = Some(Connectivity {
            status: Status::Ready,
            fragments: vec![cells[1..].iter().map(|&cell| Voxel { cell, material_id: 7 }).collect()],
            detached_cells: 127,
            detached_blocks: BTreeSet::from([first.block()]),
            detached_cell_set: {
                let mut set = BlockCellSet::default();
                set.extend(cells[1..].iter().copied());
                set
            },
            proof_steps: VecDeque::new(),
        });
        assert!(!world.away_from_queued_terrain(near, near));
        assert!(world.away_from_queued_terrain(far, far));
        world.damage.preliminary = None;
        world.next_damage = carry;
        world.step = DEADLINE_SERVICE_AGE + 5;
        let mut work = WorkBudget::new(1_000);
        let mut report = StepReport { step: world.step, ..StepReport::default() };
        assert!(world.queue_deadline_survivors(&mut work, &mut report));
        assert_eq!(world.queued_detached_cells, 127);
        assert_eq!(world.next_damage.detached_waiting(), (0, None));
        assert_eq!(world.oldest_detached_step(), Some(5));
        assert!(!world.away_from_queued_terrain(near, near));
        world.release_fragments(&mut work, &mut report);
        assert_eq!(world.queued_detached_cells, 0);
        assert_eq!(world.oldest_detached_step(), None);
        assert_eq!(world.release_wait.max_steps, DEADLINE_SERVICE_AGE);
        assert!(world.away_from_queued_terrain(near, near));
        let particles = world.take_changes().particles;
        assert!(particles.iter().all(|p| p.cell_count <= 64 && p.material_id == 7));
        assert_eq!(particles.iter().map(|p| p.cell_count).sum::<u32>(), 127);
    }

    #[test]
    fn deadline_impact_uses_original_age_and_emits_all_material_through_slices() {
        let mut world = World::landscape_loader(1, Terrain::default(), false, now_ms()).complete().unwrap();
        let members: Vec<_> = crate::structure::cells(Cell([0, 3, 0]), Cell([16, 2, 4]))
            .map(|cell| Voxel { cell, material_id: if cell.0[0] % 2 == 0 { 1 } else { 7 } })
            .collect();
        let stock = Stock::from_voxels(&members);
        let origin = bounds(&members).min;
        let pose = Pose::from_translation(Vector::new(1.0, 2.0, 3.0));
        let velocity = Vector::new(4.0, 5.0, 6.0);
        world.insert_fragment(PreparedFragment::new(&members), members.clone(), pose, velocity);
        let parent = &world.bodies[0];
        world.impacts.push_back(PendingImpact {
            queued_step: 2,
            target: Target::Body { id: parent.id, cell: parent.members[0].cell },
            force_n: 1.0,
            energy_j_kg: 1.0,
        });
        world.step = DEADLINE_FALLBACK_AGE + 2;
        let mut counts = BTreeMap::<u8, usize>::new();
        for _ in 0..4 {
            let mut work = WorkBudget::new(20);
            let mut report = StepReport { step: world.step, ..StepReport::default() };
            world.apply_body_impact(&mut work, 20, &mut report);
            assert!(work.used() <= 20);
            world.report_balance(&mut report);
            assert_eq!(report.body_cells + report.particle_cells, stock.cells);
            assert_eq!(report.body_mass_kg + report.particle_mass_kg, stock.mass_kg);
            for particle in world.take_changes().particles {
                assert!(particle.cell_count <= 64);
                assert_eq!(particle.velocity, [0.0; 3]);
                assert!(members.iter().any(|voxel| {
                    voxel.material_id == particle.material_id
                        && particle.position == (pose * (local_meters(voxel.cell, origin)
                            + Vector::splat(0.5 * CELL_SIZE))).to_array()
                }));
                *counts.entry(particle.material_id).or_default() += particle.cell_count as usize;
            }
            if world.deadline_impact.is_none() {
                assert_eq!(report.completed_plan_age_steps, world.step - 2);
                break;
            }
            assert_eq!(world.oldest_body_impact_step(), Some(2));
            world.step += 1;
        }
        assert!(world.impacts.is_empty() && world.deadline_impact.is_none());
        assert_eq!(counts, BTreeMap::from([(1, 64), (7, 64)]));
    }

    #[test]
    fn large_release_moments_match_the_standalone_mass_in_offset_terrain() {
        let mut members: Vec<_> = crate::structure::cells(Cell([351, 78, 171]), Cell([5, 6, 9]))
            .map(|cell| Voxel {
                cell,
                material_id: if cell.0[1] % 2 == 0 { 1 } else { 7 },
            }).collect();
        members.reverse();
        let mut geometry = ReleaseGeometry::new(members[0].cell);
        for voxel in &members {
            geometry.record(voxel);
        }
        let geometry = geometry.finish();
        let expected = mass_from_cells(&members, geometry.bounds.min);
        assert_eq!(geometry.bounds, bounds(&members));
        assert_eq!(geometry.mass.total_mass_kg, expected.total_mass_kg);
        for (actual, expected) in geometry.mass.center.into_iter().chain(geometry.mass.inertia)
            .zip(expected.center.into_iter().chain(expected.inertia))
        {
            assert!((actual - expected).abs() < 1e-8, "{actual} != {expected}");
        }
    }

    #[test]
    fn persistent_overload_drains_a_large_release_in_bounded_particles() {
        let mut world = World::new(WorldConfig {
            terrain: TerrainKind::Halle,
            seed: sprengplatz::DEFAULT_SEED,
            haufen_count: 200,
        });
        world.limits.active_limit = 1;
        let occupied = Voxel {
            cell: Cell([4, 4, 4]),
            material_id: 5,
        };
        world.insert_fragment(
            PreparedFragment::new(&[occupied]),
            vec![occupied],
            Pose::IDENTITY,
            Vector::ZERO,
        );
        let members: Vec<_> = crate::structure::cells(Cell([64, 70, 64]), Cell([20, 1, 15]))
            .map(|cell| Voxel { cell, material_id: 7 })
            .collect();
        for &voxel in &members {
            world.terrain.insert(voxel);
        }
        let total = world.terrain.stock();
        world.queue_fixture(QueuedFragment {
            members,
            detached_step: 0,
            distance_squared: 0,
            overload_started: false,
            geometry: None,
        });
        world.step = LARGE_FALLBACK_WAIT_STEPS - 1;
        world.release_fragments(&mut WorkBudget::new(300), &mut StepReport::default());
        assert_eq!(world.terrain.stock().cells, total.cells);
        assert!(world.take_changes().particles.is_empty());
        world.step += 1;
        let mut steps = 0;
        let mut released = 0;
        while !world.release_queue.is_empty() && steps < 100 {
            let mut work = WorkBudget::new(300);
            world.release_fragments(&mut work, &mut StepReport::default());
            assert!(work.used() <= 300);
            assert_eq!(world.oldest_release_step(), (!world.release_queue.is_empty()).then_some(0));
            for particle in world.take_changes().particles {
                assert!((1..=64).contains(&particle.cell_count));
                released += particle.cell_count;
            }
            assert_eq!(total.cells, world.terrain.stock().cells + world.particle_stock.cells);
            assert_eq!(total.mass_kg, world.terrain.stock().mass_kg + world.particle_stock.mass_kg);
            steps += 1;
        }
        assert!(world.release_queue.is_empty());
        assert_eq!(released, 300);
        assert!(steps > 1);
    }

    #[test]
    fn overloaded_release_drains_fragments_in_queue_order() {
        let mut world = World::new(WorldConfig {
            terrain: TerrainKind::Halle,
            seed: sprengplatz::DEFAULT_SEED,
            haufen_count: 200,
        });
        world.limits.active_limit = 1;
        let cell = Voxel {
            cell: Cell([4, 4, 4]),
            material_id: 5,
        };
        world.insert_fragment(
            PreparedFragment::new(&[cell]),
            vec![cell],
            Pose::from_translation(Vector::new(0.5, 0.5, 0.5)),
            Vector::ZERO,
        );
        let center = Cell([32, 1, 20]);
        for (x, count) in [(36, 8), (48, 8), (60, 12)] {
            let members: Vec<_> = crate::structure::cells(Cell([x, 1, 20]), Cell([1, 1, count]))
                .map(|cell| Voxel {
                    cell,
                    material_id: 7,
                })
                .collect();
            world.queue_fixture(QueuedFragment {
                distance_squared: fragment_distance(&members, &[center]),
                detached_step: 0,
                members,
                overload_started: false,
                geometry: None,
            });
        }
        world.step = 60;
        let mut report = StepReport::default();
        world.release_fragments(&mut WorkBudget::new(usize::MAX), &mut report);
        let particles = world.take_changes().particles;
        assert_eq!(
            particles
                .iter()
                .map(|group| group.cell_count)
                .collect::<Vec<_>>(),
            [8, 8, 12]
        );
        assert!(particles[0].position[0] < particles[1].position[0]);
        assert_eq!(report.overload_particle_fragments, 3);
        assert_eq!(world.release_wait.max_steps, 60);
        assert!(world.release_queue.is_empty());
    }

    #[test]
    fn large_overload_drops_locally_and_wakes_loose_cells_on_released_support() {
        let support = Cell([40, 5, 40]);
        let loose = support.offset(1, 1);
        for budget in [250, 3_000] {
            let members: Vec<_> = crate::structure::cells(Cell([36, 5, 36]), Cell([9, 1, 9]))
                .map(|cell| Voxel { cell, material_id: if cell.0[0] % 2 == 0 { 1 } else { 7 } })
                .collect();
            let mut terrain = Terrain::default();
            for &voxel in &members {
                terrain.insert(voxel);
            }
            let mut world = World::landscape_loader(1, terrain, true, now_ms()).complete().unwrap();
            world.rubble.ground.insert(loose, 7);
            world.advance_rubble(&mut WorkBudget::new(3_000), &mut StepReport::default());
            assert_eq!(world.rubble.ground.active_len(), 0);
            assert_eq!(world.rubble.ground.material(loose), Some(7));
            world.impulses.push(SphereImpulse {
                center: Vector::ZERO,
                reach: 30.0,
                speed: 10.0,
            });
            world.queue_fixture(QueuedFragment {
                members: members.clone(),
                detached_step: 0,
                distance_squared: 0,
                overload_started: true,
                geometry: None,
            });
            let mut report = StepReport::default();
            for _ in 0..40 {
                let mut work = WorkBudget::new(budget);
                world.release_fragments(&mut work, &mut report);
                assert!(work.used() <= budget);
                if world.release_queue.is_empty() {
                    break;
                }
            }
            assert!(world.release_queue.is_empty());
            assert!(!world.terrain.contains(support));
            assert_eq!(report.overload_particle_cells, members.len());
            let mut counts = [0; crate::material::COUNT];
            for particle in &world.particles {
                assert_eq!(particle.velocity, [0.0; 3]);
                assert!(particle.cell_count <= 64);
                assert!(members.iter().any(|voxel| {
                    voxel.material_id == particle.material_id
                        && particle.position == (local_meters(voxel.cell, WORLD_ORIGIN)
                            + Vector::splat(0.5 * CELL_SIZE)).to_array()
                }));
                counts[usize::from(particle.material_id)] += particle.cell_count;
            }
            assert_eq!((counts[1], counts[7]), (45, 36));
            world.advance_rubble(&mut WorkBudget::new(3_000), &mut StepReport::default());
            assert_eq!(world.rubble.ground.material(loose), None);
        }
    }

    #[test]
    fn staged_release_refreshes_changed_occupancy_and_new_seam_neighbors() {
        use rapier3d::parry::shape::AxisMask;

        let mut world = World::landscape_loader(1, Terrain::default(), false, now_ms()).complete().unwrap();
        let members: Vec<_> = crate::structure::cells(Cell([64, 70, 64]), Cell([32, 1, 4]))
            .map(|cell| Voxel { cell, material_id: 7 })
            .collect();
        let removed = Cell([64, 70, 69]);
        let survivor = Cell([64, 70, 70]);
        for voxel in members.iter().copied().chain(
            [removed, survivor].map(|cell| Voxel { cell, material_id: 7 }),
        ) {
            world.terrain.insert(voxel);
        }
        world.queue_fixture(QueuedFragment {
            members,
            detached_step: 0,
            distance_squared: 0,
            overload_started: false,
            geometry: None,
        });
        let key = removed.block();
        let mut charged = 0;
        for _ in 0..10 {
            let mut work = WorkBudget::new(250);
            world.release_fragments(&mut work, &mut StepReport::default());
            assert!(work.used() <= 250);
            charged += work.used();
            if world.large_release.as_ref().unwrap().terrain_shapes.contains_key(&key) {
                break;
            }
        }
        assert!(world.large_release.as_ref().unwrap().terrain_shapes.contains_key(&key));
        assert!(world.terrain.remove(removed));
        world.refresh_terrain_colliders(std::iter::once(removed));
        let seam_neighbor = Cell([96, 70, 64]);
        let seam_key = seam_neighbor.block();
        let seam_is_open = |world: &World| {
            world.physics.colliders[world.terrain_colliders[&seam_key]]
                .shape()
                .as_voxels()
                .unwrap()
                .voxel_state(grid_offset(seam_neighbor, seam_key.origin()))
                .unwrap()
                .free_faces()
                .contains(AxisMask::X_NEG)
        };
        assert!(!world.large_release.as_ref().unwrap().blocks.contains(&seam_key));
        world.terrain.insert(Voxel { cell: seam_neighbor, material_id: 7 });
        world.refresh_terrain_colliders(std::iter::once(seam_neighbor));
        assert!(!seam_is_open(&world));
        for _ in 0..40 {
            let mut work = WorkBudget::new(250);
            world.release_fragments(&mut work, &mut StepReport::default());
            assert!(work.used() <= 250);
            charged += work.used();
            if world.release_queue.is_empty() {
                break;
            }
        }
        assert!(world.release_queue.is_empty());
        assert!(charged >= 4 * STAGED_COLLIDER_BLOCK_UNITS, "used {charged} units");
        let body = &world.new_bodies[0];
        let expected: Vec<_> = crate::structure::cells(Cell([0; 3]), Cell([32, 1, 4]))
            .map(|cell| cell.0).collect();
        assert_eq!(body.cells, expected);
        assert!(!world.terrain.contains(removed));
        assert!(world.terrain.contains(survivor));
        let shape = world.physics.colliders[world.terrain_colliders[&key]]
            .shape()
            .as_voxels()
            .unwrap();
        assert!(shape.voxel_state(grid_offset(removed, key.origin())).is_none_or(|state| state.is_empty()));
        assert!(shape.voxel_state(grid_offset(survivor, key.origin())).is_some_and(|state| !state.is_empty()));
        assert!(seam_is_open(&world), "the new neighbor must expose its face after release");
    }

    #[test]
    fn sparse_release_larger_than_a_full_budget_falls_back_without_cell_loss() {
        let mut world = World::new(WorldConfig {
            terrain: TerrainKind::Halle,
            seed: sprengplatz::DEFAULT_SEED,
            haufen_count: 200,
        });
        world.limits.work_budget_ms = 0.25;
        let members: Vec<_> = crate::structure::cells(Cell([64, 70, 64]), Cell([1_536, 1, 1]))
            .map(|cell| Voxel { cell, material_id: 7 })
            .collect();
        for &voxel in &members {
            world.terrain.insert(voxel);
        }
        let total = world.terrain.stock();
        world.queue_fixture(QueuedFragment {
            members,
            detached_step: 0,
            distance_squared: 0,
            overload_started: false,
            geometry: None,
        });
        let mut released = 0;
        for step in 1..1_000 {
            world.step = step;
            let mut work = WorkBudget::new(250);
            world.release_fragments(&mut work, &mut StepReport::default());
            assert!(work.used() <= 250);
            let changes = world.take_changes();
            assert!(changes.new_bodies.is_empty());
            for particle in changes.particles {
                assert!(step >= LARGE_FALLBACK_WAIT_STEPS);
                assert!((1..=64).contains(&particle.cell_count));
                released += particle.cell_count;
            }
            if world.release_queue.is_empty() {
                break;
            }
        }
        assert!(world.release_queue.is_empty());
        assert_eq!(released, 1_536);
        assert_eq!(total.cells, world.terrain.stock().cells + world.particle_stock.cells);
        assert_eq!(total.mass_kg, world.terrain.stock().mass_kg + world.particle_stock.mass_kg);
    }

    // P0 #1: only a static collider that really is the terrain-block collider
    // of the struck cell may produce Target::Terrain. Loose rubble tiles and
    // the immutable floor rectangles are static too, but they are not terrain.
    fn p0_1_world() -> World {
        World::landscape_loader(1, Terrain::default(), false, now_ms()).complete().unwrap()
    }

    fn p0_1_add_terrain(world: &mut World, cell: Cell, material_id: u8) {
        world.initial_stock.record(Voxel { cell, material_id });
        world.terrain.insert(Voxel { cell, material_id });
        world.refresh_terrain_colliders(std::iter::once(cell));
    }

    fn p0_1_falling_slab(world: &mut World, bottom: Vector, material_id: u8, size: [i32; 3]) -> u32 {
        // Slab of `size` cells. hallMasonry (id 5, weak) breaks its struck
        // cell on a real hit; a big steel (id 10) slab is for terrain tests.
        let members: Vec<_> = crate::structure::cells(Cell([0, 0, 0]), Cell(size))
            .map(|cell| Voxel { cell, material_id })
            .collect();
        world.initial_stock.add(Stock::from_voxels(&members));
        let handle = world.insert_fragment(
            PreparedFragment::new(&members),
            members,
            Pose::from_translation(bottom),
            Vector::ZERO,
        );
        world.bodies.iter().find(|body| body.handle == handle).unwrap().id
    }

    fn p0_1_observe_fall(world: &mut World) -> Vec<Target> {
        // Production path: a gravity fall in full steps. Impacts sit in
        // world.impacts and later steps consume them, so snapshot each step.
        let mut targets = Vec::new();
        for _ in 0..300 {
            world.step();
            world.take_changes();
            for impact in world.impacts.iter() {
                if !targets.contains(&impact.target) {
                    targets.push(impact.target);
                }
            }
            if world.bodies.is_empty() {
                break;
            }
        }
        targets
    }

    fn p0_1_loose_tile_world() -> (World, Cell) {
        // Loose sand cell on a stone support; the stone neighbor sits one
        // cell below the loose top beside the support, inside the 3x3x3
        // surface search but never touched by the falling slab.
        let stone = Cell([9, 4, 8]);
        let loose = Cell([8, 5, 8]);
        let mut world = p0_1_world();
        p0_1_add_terrain(&mut world, stone, crate::material::STONE);
        p0_1_add_terrain(&mut world, Cell([8, 4, 8]), crate::material::STONE);
        world.initial_stock.record(Voxel { cell: loose, material_id: crate::material::SAND });
        world.rubble.ground.insert(loose, crate::material::SAND);
        world.loose_collision.begin_step();
        world.loose_collision.project(
            &mut world.physics,
            &world.rubble.ground,
            [loose],
            &mut WorkBudget::new(100),
        );
        p0_1_falling_slab(&mut world, Vector::new(6.0 * CELL_SIZE, 6.0, 6.0 * CELL_SIZE), 5, [4, 6, 4]);
        (world, stone)
    }

    #[test]
    fn p0_1_terrain_collider_only_loose_tile_next_to_stone_no_terrain_hit() {
        let (mut world, stone) = p0_1_loose_tile_world();
        let targets = p0_1_observe_fall(&mut world);
        assert!(
            targets.iter().any(|target| matches!(target, Target::Body { .. })),
            "fixture must really hit the loose tile, got {targets:?}"
        );
        assert!(
            !targets.iter().any(|target| matches!(target, Target::Terrain { .. })),
            "loose tile must not become a terrain hit beside stone, got {targets:?}"
        );
        assert!(world.terrain.contains(stone), "the stone neighbor must stay intact");
    }

    #[test]
    fn p0_1_terrain_collider_only_floor_rectangle_next_to_stone_no_terrain_hit() {
        // Stone directly below the floor top (y=0), inside the 3x3x3 surface
        // search around the floor contact but never touched by the slab.
        let stone = Cell([9, -1, 8]);
        let mut world = p0_1_world();
        p0_1_add_terrain(&mut world, stone, crate::material::STONE);
        FloorRectangle { min_x: 6, max_x: 10, min_z: 6, max_z: 10 }.install(&mut world.physics);
        p0_1_falling_slab(&mut world, Vector::new(6.0 * CELL_SIZE, 3.0, 6.0 * CELL_SIZE), 5, [4, 6, 4]);
        let targets = p0_1_observe_fall(&mut world);
        assert!(
            targets.iter().any(|target| matches!(target, Target::Body { .. })),
            "fixture must really hit the floor rectangle, got {targets:?}"
        );
        assert!(
            !targets.iter().any(|target| matches!(target, Target::Terrain { .. })),
            "floor rectangle must not become a terrain hit beside stone, got {targets:?}"
        );
        assert!(world.terrain.contains(stone), "the stone neighbor must stay intact");
    }

    #[test]
    fn p0_1_terrain_collider_only_real_terrain_collider_still_hits() {
        let cell = Cell([8, 5, 8]);
        let mut world = p0_1_world();
        p0_1_add_terrain(&mut world, cell, crate::material::STONE);
        p0_1_falling_slab(&mut world, Vector::new(6.0 * CELL_SIZE, 6.0, 6.0 * CELL_SIZE), 10, [8, 6, 8]);
        let targets = p0_1_observe_fall(&mut world);
        assert!(
            targets.contains(&Target::Terrain { cell, material: crate::material::STONE }),
            "a real terrain collider hit must stay a terrain hit, got {targets:?}"
        );
    }

    #[test]
    fn p0_1_terrain_collider_only_loose_tile_body_self_break_still_possible() {
        let (mut world, _) = p0_1_loose_tile_world();
        let body_id = world.bodies[0].id;
        let targets = p0_1_observe_fall(&mut world);
        assert!(
            targets.iter().any(|target| matches!(target, Target::Body { id, .. } if *id == body_id)),
            "the falling body itself must still break on the loose tile, got {targets:?}"
        );
    }

    #[test]
    fn p0_1_terrain_collider_only_block_seam_hit_uses_hit_block_material() {
        // Block x=0 (cell x=15, denseStone id 2) meets block x=16 (STONE id 1)
        // at the seam x=15/16. A hit must report the hit block's material.
        for (min_x, cell, material) in
            [(8_i32, Cell([15, 5, 8]), 2_u8), (16, Cell([16, 5, 8]), crate::material::STONE)]
        {
            let mut world = p0_1_world();
            p0_1_add_terrain(&mut world, Cell([15, 5, 8]), 2);
            p0_1_add_terrain(&mut world, Cell([16, 5, 8]), crate::material::STONE);
            world.rebuild_terrain_colliders(
                BTreeSet::from([Cell([15, 5, 8]).block(), Cell([16, 5, 8]).block()]),
            );
            p0_1_falling_slab(&mut world, Vector::new(min_x as f32 * CELL_SIZE, 6.0, 6.0 * CELL_SIZE), 10, [8, 6, 8]);
            let targets = p0_1_observe_fall(&mut world);
            assert!(
                targets.contains(&Target::Terrain { cell, material }),
                "seam hit at x={} must use material {material} of its own block, got {targets:?}",
                cell.0[0]
            );
        }
    }
}
