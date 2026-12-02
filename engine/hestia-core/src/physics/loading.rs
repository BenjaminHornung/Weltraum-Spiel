use super::*;
use crate::stability::Separation;
use crate::structure::{BLOCK_CELLS, SearchSeeds};

pub(crate) type LoadFailure = (TerrainKind, usize, usize);

#[derive(Clone, Copy)]
enum LoadPhase {
    Seeds,
    Standing,
    SettlementSeeds,
    SettlementFaces,
    Colliders,
    Seams,
    Physics,
    Ready,
}

pub(crate) struct WorldLoader {
    pub(super) config: WorldConfig,
    pub(super) terrain: Terrain,
    pub(super) haufen: Option<Haufen>,
    pub(super) structure_regions: Option<StructureRegions>,
    pub(super) physics: PhysicsWorld,
    pub(super) terrain_colliders: HashMap<Cell, ColliderHandle>,
    pub(super) damage: DamageWork,
    pub(super) dirty_blocks: BTreeSet<Cell>,
    pub(super) timings: ConstructionTimings,
    pub(super) unspawned_stock: Stock,
    keys: Vec<Cell>,
    validation: Option<StabilitySearch>,
    settle: bool,
    separation: Separation,
    settlement_seeds: SearchSeeds,
    phase: LoadPhase,
    cursor: usize,
    credit: usize,
    rejected: Option<LoadFailure>,
}

impl WorldLoader {
    pub(super) fn new(
        config: WorldConfig,
        terrain: Terrain,
        haufen: Option<Haufen>,
        settle: bool,
        started: f64,
    ) -> Self {
        let keys = terrain.block_keys();
        let structure_regions = matches!(config.terrain, TerrainKind::Haus)
            .then(StructureRegions::default);
        let validation = Some(StabilitySearch::pending(config.seed));
        let mut physics = PhysicsWorld::new();
        physics.integration_parameters.dt = 1.0 / 60.0;
        let mut unspawned_stock = Stock::default();
        if let Some(haufen) = &haufen {
            for cells in &haufen.stock {
                unspawned_stock.add(Stock::from_voxels(cells));
            }
        }
        let timings = ConstructionTimings {
            input_preparation_ms: now_ms() - started,
            ..ConstructionTimings::default()
        };
        Self {
            config,
            terrain,
            haufen,
            structure_regions,
            physics,
            terrain_colliders: HashMap::new(),
            damage: DamageWork::default(),
            dirty_blocks: BTreeSet::new(),
            timings,
            unspawned_stock,
            keys,
            validation,
            settle,
            separation: Separation::default(),
            settlement_seeds: SearchSeeds::default(),
            phase: LoadPhase::Seeds,
            cursor: 0,
            credit: 0,
            rejected: None,
        }
    }

    pub(crate) fn advance(&mut self, units: usize) -> Result<bool, LoadFailure> {
        if let Some(rejected) = self.rejected {
            return Err(rejected);
        }
        let started = now_ms();
        let mut work = WorkBudget::new(units);
        let result = self.advance_phases(&mut work);
        self.timings.slice_count += 1;
        self.timings.peak_slice_work_units = self.timings.peak_slice_work_units.max(work.used());
        self.timings.peak_slice_ms = self.timings.peak_slice_ms.max(now_ms() - started);
        if let Err(failure) = result {
            self.rejected = Some(failure);
        }
        result
    }

    fn advance_phases(&mut self, work: &mut WorkBudget) -> Result<bool, LoadFailure> {
        loop {
            let started = now_ms();
            match self.phase {
                LoadPhase::Seeds => {
                    let complete = self.scan_seeds(work, false);
                    self.timings.structure_preparation_ms += now_ms() - started;
                    if !complete {
                        return Ok(false);
                    }
                    self.transition(LoadPhase::Standing);
                }
                LoadPhase::Standing => {
                    let separation = self.validation.as_mut().unwrap().advance(
                        &self.terrain, work, self.structure_regions.as_ref(),
                    );
                    self.timings.standing_validation_ms += now_ms() - started;
                    let Some(separation) = separation else { return Ok(false); };
                    if !self.settle && (!separation.faces.is_empty() || separation.unsupported_cells != 0) {
                        return Err((self.config.terrain, separation.faces.len(), separation.unsupported_cells));
                    }
                    let next = if separation.unsupported_cells != 0 {
                        LoadPhase::SettlementSeeds
                    } else {
                        self.validation = None;
                        LoadPhase::SettlementFaces
                    };
                    self.separation = separation;
                    self.transition(next);
                }
                LoadPhase::SettlementSeeds => {
                    let complete = self.scan_seeds(work, true) && self.drain_settlement_seeds(work);
                    self.timings.settlement_preparation_ms += now_ms() - started;
                    if !complete {
                        return Ok(false);
                    }
                    self.validation = None;
                    self.transition(LoadPhase::SettlementFaces);
                }
                LoadPhase::SettlementFaces => {
                    let complete = self.apply_settlement_faces(work);
                    self.timings.settlement_preparation_ms += now_ms() - started;
                    if !complete {
                        return Ok(false);
                    }
                    self.transition(LoadPhase::Colliders);
                }
                LoadPhase::Colliders => {
                    let complete = self.build_colliders(work);
                    self.timings.collider_preparation_ms += now_ms() - started;
                    if !complete {
                        return Ok(false);
                    }
                    self.transition(LoadPhase::Seams);
                }
                LoadPhase::Seams => {
                    let complete = self.join_colliders(work);
                    self.timings.collider_preparation_ms += now_ms() - started;
                    if !complete {
                        return Ok(false);
                    }
                    self.transition(LoadPhase::Physics);
                    // Rapier's initial broad-phase setup is a separate, atomic call.
                    return Ok(false);
                }
                LoadPhase::Physics => {
                    if !work.try_charge(1) {
                        return Ok(false);
                    }
                    self.physics.step();
                    self.timings.initial_physics_ms = now_ms() - started;
                    self.transition(LoadPhase::Ready);
                }
                LoadPhase::Ready => return Ok(true),
            }
        }
    }

    fn transition(&mut self, phase: LoadPhase) {
        self.phase = phase;
        self.cursor = 0;
    }

    fn scan_seeds(&mut self, work: &mut WorkBudget, checked: bool) -> bool {
        let total = self.keys.len() * BLOCK_CELLS;
        let visits = if self.structure_regions.is_some() && !checked { 1 } else { 32 };
        while self.cursor < total {
            if !work.try_charge(1) {
                return false;
            }
            let end = (self.cursor + visits).min(total);
            while self.cursor < end {
                let key = self.keys[self.cursor / BLOCK_CELLS];
                let voxel = self.terrain.structure_voxel_at(key, self.cursor % BLOCK_CELLS);
                self.cursor += 1;
                let Some(voxel) = voxel else { continue };
                let validation = self.validation.as_mut().unwrap();
                if checked {
                    if validation.visited(voxel.cell) {
                        self.settlement_seeds.insert(voxel.cell);
                    }
                } else {
                    validation.add_initial_seed(voxel.cell);
                    if let Some(regions) = &mut self.structure_regions {
                        regions.prepare_cell(voxel, self.config.seed);
                    }
                }
            }
        }
        true
    }

    fn drain_settlement_seeds(&mut self, work: &mut WorkBudget) -> bool {
        while let Some(cell) = self.settlement_seeds.first() {
            if !work.try_charge(1) {
                return false;
            }
            self.settlement_seeds.pop_first();
            self.damage.seeds.push(cell);
        }
        true
    }

    fn apply_settlement_faces(&mut self, work: &mut WorkBudget) -> bool {
        while let Some(&face) = self.separation.faces.get(self.cursor) {
            if !work.try_charge(1) {
                return false;
            }
            self.cursor += 1;
            if self.terrain.release_face(face) {
                self.damage.applied.released_faces.push(face);
            }
        }
        if !self.separation.faces.is_empty() || self.separation.unsupported_cells != 0 {
            let remainder = std::mem::take(&mut self.separation.remainder);
            self.damage.stability_complete = remainder.is_empty();
            if !self.damage.stability_complete {
                self.damage.stability = Some(StabilitySearch::from_seeds(remainder, self.config.seed));
            }
        }
        true
    }

    fn build_colliders(&mut self, work: &mut WorkBudget) -> bool {
        while let Some(&key) = self.keys.get(self.cursor) {
            if !self.pay(128, work) {
                return false;
            }
            let collider = ColliderBuilder::new(terrain_shape(&self.terrain, key).unwrap())
                .translation(local_meters(key.origin(), WORLD_ORIGIN))
                .friction(0.8);
            self.terrain_colliders.insert(key, self.physics.colliders.insert(collider));
            self.dirty_blocks.insert(key);
            self.cursor += 1;
        }
        true
    }

    fn join_colliders(&mut self, work: &mut WorkBudget) -> bool {
        while let Some(&key) = self.keys.get(self.cursor) {
            if !self.pay(16, work) {
                return false;
            }
            for axis in 0..3 {
                join_terrain_colliders(&mut self.physics, &self.terrain_colliders, key, key.offset(axis, 1));
            }
            self.cursor += 1;
        }
        true
    }

    fn pay(&mut self, units: usize, work: &mut WorkBudget) -> bool {
        let charge = (units - self.credit).min(work.remaining());
        work.charge(charge);
        self.credit += charge;
        if self.credit == units {
            self.credit = 0;
            return true;
        }
        false
    }

    pub(crate) fn finish(self) -> Option<World> {
        matches!(self.phase, LoadPhase::Ready).then(|| World::from_loader(self))
    }

    pub(super) fn complete(mut self) -> Result<World, LoadFailure> {
        while !self.advance(usize::MAX)? {}
        Ok(self.finish().unwrap())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> Terrain {
        let mut terrain = Terrain::default();
        for x in 14..19 {
            terrain.insert_ground(Voxel { cell: Cell([x, 0, 0]), material_id: 1 });
        }
        terrain.insert(Voxel { cell: Cell([16, 8, 0]), material_id: 1 });
        terrain
    }

    fn config() -> WorldConfig {
        WorldConfig { terrain: TerrainKind::Sprengplatz, seed: 1, haufen_count: 0 }
    }

    #[test]
    fn loading_rejects_strict_imports_before_handoff() {
        let create = || WorldLoader::new(config(), fixture(), None, false, now_ms());
        assert!(create().finish().is_none());
        assert!(matches!(World::from_terrain(config(), fixture(), None), Err((_, 0, 1))));
        let mut loader = create();
        let verdict = (0..1000).find_map(|_| match loader.advance(17) {
            Ok(false) => None,
            result => Some(result),
        });
        assert!(matches!(verdict, Some(Err((_, 0, 1)))));
        assert!(matches!(loader.advance(17), Err((_, 0, 1))));
        assert!(loader.finish().is_none());
    }

    #[test]
    fn sliced_settlement_matches_synchronous_world_and_pays_each_slice() {
        let create = || WorldLoader::new(config(), fixture(), None, true, now_ms());
        let mut synchronous = create().complete().unwrap();
        let mut loader = create();
        let slices = (1..1000)
            .find(|_| loader.advance(17).unwrap())
            .expect("small fixture finishes with 17 units per slice");
        let mut sliced = loader.finish().unwrap();
        assert_eq!(sliced.construction_timings().slice_count, slices);
        assert!(slices > 1);
        assert_eq!(sliced.construction_timings().peak_slice_work_units, 17);
        assert_eq!(sliced.terrain_material_at(16, 8, 0), 1);
        assert_eq!(sliced.damage.seeds, [Cell([16, 8, 0])]);
        assert_eq!(sliced.state_hash(), synchronous.state_hash());
        assert_eq!(sliced.step().step, 1);
        assert_eq!(synchronous.step().step, 1);
        assert_eq!(sliced.state_hash(), synchronous.state_hash());
    }
}
