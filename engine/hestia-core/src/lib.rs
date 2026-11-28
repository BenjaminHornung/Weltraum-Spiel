mod fragment;
mod physics;
mod sprengplatz;
mod structure;

#[cfg(target_arch = "wasm32")]
mod wasm;

#[cfg(test)]
mod reference;

pub use physics::{
    BlockChange, BodyState, BodyStates, Edit, FragmentShape, NewBody, StepReport, TerrainKind,
    World, WorldChanges, WorldConfig,
};
pub use sprengplatz::{CUT_CELL, DEFAULT_SEED, FLOOR_GRENADE_CELL, GRENADE_CELL, SIZE_CELLS};
pub use structure::CELL_METERS;
