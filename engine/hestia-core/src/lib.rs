mod bauwerke;
mod checksum;
mod einsturz;
mod fragment;
mod haufen;
mod impact;
mod material;
mod physics;
#[cfg(not(target_arch = "wasm32"))]
pub mod replay;
mod retirement;
mod rubble;
#[cfg(target_arch = "wasm32")]
mod rubble_probe;
mod sprengplatz;
mod stability;
mod structure;
mod work;

#[cfg(target_arch = "wasm32")]
mod wasm;

#[cfg(test)]
mod reference;

pub use bauwerke::BuildingScene;
pub use material::material_id;
pub use physics::{
    BlockChange, BodyState, BodyStates, ConstructionTimings, Edit, NewBody, Particle, StepReport, TerrainKind,
    MaterialBalanceRow, MaterialQuantity, WorkLimits, World, WorldChanges, WorldConfig,
};
pub use retirement::{BodyRetirementStatus, Stats as ReturnStats, Transfer as ReturnTransfer};
pub use sprengplatz::{
    CUT_CELL, DEFAULT_SEED, FLOOR_GRENADE_CELL, GRENADE_CELL, REPEAT_SPHERE_CENTERS,
    REPEAT_SPHERE_INTERVAL_STEPS, REPEAT_SPHERE_REST_STEPS, SIZE_CELLS, SPHERE_CENTER,
    SPHERE_IMPULSE, SPHERE_RADIUS,
};
pub use structure::CELL_METERS;
pub use structure::voxel_scene;
pub use physics::toy_container::ToyContainer;
