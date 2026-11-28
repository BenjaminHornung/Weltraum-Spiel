mod fragment;
mod haufen;
mod physics;
mod sprengplatz;
mod structure;

#[cfg(target_arch = "wasm32")]
mod wasm;

#[cfg(test)]
mod reference;

pub use physics::{
    BlockChange, BodyState, BodyStates, Edit, FragmentShape, NewBody, Particle, StepReport,
    TerrainKind, WorkLimits, World, WorldChanges, WorldConfig,
};
pub use sprengplatz::{
    CUT_CELL, DEFAULT_SEED, FLOOR_GRENADE_CELL, GRENADE_CELL, SIZE_CELLS, SPHERE_CENTER,
    SPHERE_IMPULSE, SPHERE_RADIUS,
};
pub use structure::CELL_METERS;
