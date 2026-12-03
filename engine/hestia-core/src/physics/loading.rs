use super::*;
use crate::stability::Separation;
use crate::structure::{BLOCK_CELLS, SearchSeeds};
use crate::voxel_scene::CityTerrainLoad;

#[derive(Clone, Debug)]
pub(crate) enum LoadFailure {
    Input(String),
    Unstable(TerrainKind, usize, usize),
}

impl LoadFailure {
    pub(crate) fn describe(self, source: &str) -> String {
        match self {
            Self::Input(error) => error,
            Self::Unstable(_scene, faces, unsupported) => format!(
                "{source} has unstable initial geometry: {faces} released faces, {unsupported} unsupported cells"
            ),
        }
    }
}

#[derive(Clone, Copy)]
enum LoadPhase {
    FloorColumns,
    FloorRectangles,
    FloorColliders,
    Seeds,
    Standing,
    SettlementSeeds,
    SettlementFaces,
    Colliders,
    Seams,
    Physics,
    #[cfg(target_arch = "wasm32")]
    PhysicsWarmup,
    #[cfg(target_arch = "wasm32")]
    RetirementWarmup,
    Ready,
}

pub(crate) struct WorldLoader {
    pub(super) config: WorldConfig,
    pub(super) terrain: Terrain,
    pub(super) floor_columns: super::FloorColumns,
    floor_key_cursor: usize,
    floor_row_cursor: Option<i32>,
    floor_active_rectangles: BTreeMap<(i32, i32), i32>,
    floor_rectangles: Vec<super::FloorRectangle>,
    floor_rectangle_cursor: usize,
    pub(super) haufen: Option<Haufen>,
    pub(super) structure_regions: Option<StructureRegions>,
    pub(super) physics: PhysicsWorld,
    pub(super) terrain_colliders: HashMap<Cell, ColliderHandle>,
    pub(super) damage: DamageWork,
    pub(super) dirty_blocks: BTreeSet<Cell>,
    pub(super) timings: ConstructionTimings,
    pub(super) unspawned_stock: Stock,
    city_input: Option<CityTerrainLoad<Vec<u8>>>,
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
        let floor_columns = super::FloorColumns::new();
        let mut unspawned_stock = Stock::default();
        if let Some(haufen) = &haufen {
            for cells in &haufen.stock {
                unspawned_stock.add(Stock::from_voxels(cells));
            }
        }
        let preparation_ms = now_ms() - started;
        let timings = ConstructionTimings {
            input_preparation_ms: preparation_ms,
            input_preparation_peak_slice_ms: preparation_ms,
            ..ConstructionTimings::default()
        };
        Self {
            config,
            terrain,
            floor_columns,
            floor_key_cursor: 0,
            floor_row_cursor: None,
            floor_active_rectangles: BTreeMap::new(),
            floor_rectangles: Vec::new(),
            floor_rectangle_cursor: 0,
            haufen,
            structure_regions,
            physics,
            terrain_colliders: HashMap::new(),
            damage: DamageWork::default(),
            dirty_blocks: BTreeSet::new(),
            timings,
            unspawned_stock,
            city_input: None,
            keys,
            validation,
            settle,
            separation: Separation::default(),
            settlement_seeds: SearchSeeds::default(),
            phase: LoadPhase::FloorColumns,
            cursor: 0,
            credit: 0,
            rejected: None,
        }
    }

    pub(super) fn city(config: WorldConfig, bytes: Vec<u8>) -> Result<Self, String> {
        let started = now_ms();
        let city_input = CityTerrainLoad::new(bytes)?;
        let mut loader = Self::new(config, Terrain::default(), None, false, started);
        loader.city_input = Some(city_input);
        Ok(loader)
    }

    pub(crate) fn advance(&mut self, units: usize) -> Result<bool, LoadFailure> {
        if let Some(rejected) = &self.rejected {
            return Err(rejected.clone());
        }
        let started = now_ms();
        let mut work = WorkBudget::new(units);
        let input_slice = self.city_input.is_some();
        let result = if input_slice {
            self.advance_city_input(&mut work)
        } else {
            self.advance_phases(&mut work)
        };
        let elapsed_ms = now_ms() - started;
        if input_slice {
            self.timings.input_preparation_ms += elapsed_ms;
            self.timings.input_preparation_peak_slice_ms =
                self.timings.input_preparation_peak_slice_ms.max(elapsed_ms);
            self.timings.input_preparation_slice_count += 1;
        }
        self.timings.slice_count += 1;
        self.timings.peak_slice_work_units = self.timings.peak_slice_work_units.max(work.used());
        self.timings.peak_slice_ms = self.timings.peak_slice_ms.max(elapsed_ms);
        if let Err(failure) = &result {
            self.rejected = Some(failure.clone());
        }
        result
    }

    fn advance_city_input(&mut self, work: &mut WorkBudget) -> Result<bool, LoadFailure> {
        let input = self.city_input.as_mut().unwrap();
        if input.advance(work).map_err(LoadFailure::Input)? {
            (self.terrain, self.keys) = self.city_input.take().unwrap().finish();
        }
        // Keep the entire call attributable to input, including its final handoff.
        Ok(false)
    }

    fn advance_phases(&mut self, work: &mut WorkBudget) -> Result<bool, LoadFailure> {
        loop {
            let started = now_ms();
            match self.phase {
                LoadPhase::FloorColumns => {
                    if !self.capture_floor_columns(work) {
                        return Ok(false);
                    }
                    self.transition(LoadPhase::FloorRectangles);
                }
                LoadPhase::FloorRectangles => {
                    if !self.mesh_floor_rectangles(work) {
                        return Ok(false);
                    }
                    self.transition(LoadPhase::FloorColliders);
                }
                LoadPhase::FloorColliders => {
                    if !self.install_floor_colliders(work) {
                        return Ok(false);
                    }
                    self.transition(LoadPhase::Seeds);
                }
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
                        return Err(LoadFailure::Unstable(
                            self.config.terrain, separation.faces.len(), separation.unsupported_cells,
                        ));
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
                    #[cfg(target_arch = "wasm32")]
                    {
                        self.transition(LoadPhase::PhysicsWarmup);
                        return Ok(false);
                    }
                    #[cfg(not(target_arch = "wasm32"))]
                    self.transition(LoadPhase::Ready);
                }
                #[cfg(target_arch = "wasm32")]
                LoadPhase::PhysicsWarmup => {
                    if !work.try_charge(1) {
                        return Ok(false);
                    }
                    // This probe warms the module's code and Rayon entry points.
                    // Its bodies, colliders and solver state never enter the loaded world.
                    static WARMED: std::sync::OnceLock<()> = std::sync::OnceLock::new();
                    WARMED.get_or_init(|| {
                        let probe = warm_rapier();
                        self.timings.physics_warmup_ms = now_ms() - started;
                        self.timings.physics_warmup_free_flight_ms = probe.free_flight_ms;
                        self.timings.physics_warmup_contacts_ms = probe.contacts_ms;
                        self.timings.physics_warmup_contact_points = probe.contact_points;
                        self.timings.physics_warmup_body_contact_points = probe.body_contact_points;
                    });
                    self.transition(LoadPhase::RetirementWarmup);
                    return Ok(false);
                }
                #[cfg(target_arch = "wasm32")]
                LoadPhase::RetirementWarmup => {
                    if !work.try_charge(1) {
                        return Ok(false);
                    }
                    // Compile the actual raster and atomic return path with a
                    // small disposable world. No scene body or clock is touched.
                    static WARMED: std::sync::OnceLock<()> = std::sync::OnceLock::new();
                    WARMED.get_or_init(|| {
                        let probe = warm_retirement();
                        self.timings.retirement_warmup_ms = now_ms() - started;
                        self.timings.retirement_warmup_contact_points = probe.contact_points;
                        self.timings.retirement_warmup_blocked_cells = probe.blocked_cells;
                        self.timings.retirement_warmup_terrain_cells = probe.terrain_cells;
                        self.timings.retirement_warmup_balanced = probe.balanced;
                    });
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

    fn capture_floor_columns(&mut self, work: &mut WorkBudget) -> bool {
        const BLOCK_SCAN_UNITS: usize = (WIDTH * WIDTH) as usize / 32;
        while let Some(&key) = self.keys.get(self.floor_key_cursor) {
            self.floor_key_cursor += 1;
            if key.0[1] != 0 {
                if !self.pay(1, work) {
                    self.floor_key_cursor -= 1;
                    return false;
                }
                continue;
            }
            if !self.pay(BLOCK_SCAN_UNITS, work) {
                self.floor_key_cursor -= 1;
                return false;
            }
            for local_z in 0..WIDTH as usize {
                let start = local_z * (WIDTH * WIDTH) as usize;
                for cell in self.terrain.block_cells_in(key, start..start + WIDTH as usize) {
                    self.floor_columns.insert(cell.0[0], cell.0[2]);
                }
            }
        }
        true
    }

    fn mesh_floor_rectangles(&mut self, work: &mut WorkBudget) -> bool {
        if self.floor_row_cursor.is_none() {
            let Some([min_x, min_z, max_x, max_z]) = self.floor_columns.bounds else {
                self.floor_row_cursor = Some(0);
                return true;
            };
            if self.floor_columns.is_full_rectangle() {
                if !work.try_charge(1) {
                    return false;
                }
                self.floor_rectangles.push(super::FloorRectangle { min_x, max_x, min_z, max_z });
                self.floor_row_cursor = Some(max_z + 1);
                return true;
            }
            self.floor_row_cursor = Some(min_z);
        }
        let Some([min_x, _min_z, max_x, max_z]) = self.floor_columns.bounds else { return true };
        let mut z = self.floor_row_cursor.unwrap();
        while z < max_z {
            let row_units = ((max_x - min_x) as usize).div_ceil(32).max(1);
            if !self.pay(row_units, work) {
                return false;
            }
            let runs = self.floor_columns.row_runs(z, min_x, max_x);
            let mut next = BTreeMap::new();
            for run in runs {
                next.insert(run, self.floor_active_rectangles.remove(&run).unwrap_or(z));
            }
            for ((run_start, run_end), first_z) in std::mem::take(&mut self.floor_active_rectangles) {
                self.floor_rectangles.push(super::FloorRectangle {
                    min_x: run_start, max_x: run_end, min_z: first_z, max_z: z,
                });
            }
            self.floor_active_rectangles = next;
            z += 1;
            self.floor_row_cursor = Some(z);
        }
        for ((run_start, run_end), first_z) in std::mem::take(&mut self.floor_active_rectangles) {
            self.floor_rectangles.push(super::FloorRectangle {
                min_x: run_start, max_x: run_end, min_z: first_z, max_z,
            });
        }
        self.floor_row_cursor = Some(max_z + 1);
        true
    }

    fn install_floor_colliders(&mut self, work: &mut WorkBudget) -> bool {
        while let Some(&rectangle) = self.floor_rectangles.get(self.floor_rectangle_cursor) {
            if !work.try_charge(1) {
                return false;
            }
            rectangle.install(&mut self.physics);
            self.floor_rectangle_cursor += 1;
        }
        true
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

    #[test]
    fn retirement_warmup_reaches_blocked_voxel_raster_and_balanced_terrain_commit() {
        let warmup = warm_retirement();
        assert!(warmup.contact_points > 0);
        assert!(warmup.blocked_cells > 0);
        assert_eq!(warmup.terrain_cells, 4);
        assert!(warmup.balanced);
    }

    #[test]
    fn warmup_reaches_active_voxel_contacts_without_changing_the_loaded_world() {
        let mut terrain = Terrain::default();
        terrain.insert_ground(Voxel { cell: WORLD_ORIGIN, material_id: 1 });
        let world = WorldLoader::new(config(), terrain, None, false, now_ms()).complete().unwrap();
        let before = world.state_hash();
        let warmup = warm_rapier();
        assert!(warmup.body_contact_points > 0);
        assert!(warmup.contact_points > warmup.body_contact_points);
        assert!(warmup.free_flight_ms.is_finite() && warmup.contacts_ms.is_finite());
        assert_eq!(world.state_hash(), before);
    }

    fn fixture() -> Terrain {
        let mut terrain = Terrain::default();
        for x in 14..19 {
            terrain.insert_ground(Voxel { cell: Cell([x, 0, 0]), material_id: 1 });
        }
        terrain.insert(Voxel { cell: Cell([16, 8, 0]), material_id: 1 });
        terrain
    }

    #[test]
    fn perforated_floor_capture_mesh_and_install_progress_with_one_unit_slices() {
        let mut terrain = Terrain::default();
        for x in 4..8 {
            for z in 4..8 {
                if (x, z) != (6, 6) {
                    terrain.insert_ground(Voxel { cell: Cell([x, 0, z]), material_id: 1 });
                }
            }
        }
        terrain.insert(Voxel { cell: Cell([4, 16, 4]), material_id: 1 });
        let mut loader = WorldLoader::new(config(), terrain, None, false, now_ms());

        let mut capture_slices = 0;
        loop {
            let mut work = WorkBudget::new(1);
            let complete = loader.capture_floor_columns(&mut work);
            assert!(work.used() <= 1);
            capture_slices += 1;
            if complete {
                break;
            }
            assert_eq!(work.used(), 1, "floor capture must spend each one-unit slice");
            assert!(capture_slices < 16, "floor capture must resume its partial block scan");
        }
        assert_eq!(capture_slices, 9, "one floor block scan plus one skipped upper block");
        assert!(loader.floor_columns.contains(Cell([4, 0, 4])));
        assert!(!loader.floor_columns.contains(Cell([6, 0, 6])));
        assert!(!loader.floor_columns.contains(Cell([8, 0, 4])));

        let mut mesh_slices = 0;
        loop {
            let mut work = WorkBudget::new(1);
            if loader.mesh_floor_rectangles(&mut work) {
                mesh_slices += 1;
                break;
            }
            assert_eq!(work.used(), 1, "row meshing must retain partial work credit");
            mesh_slices += 1;
            assert!(mesh_slices < 8, "perforated floor row cursor must resume");
        }
        assert_eq!(mesh_slices, 4);
        assert_eq!(loader.floor_rectangles.len(), 4, "the central opening stays open");

        let mut install_slices = 0;
        loop {
            let mut work = WorkBudget::new(1);
            if loader.install_floor_colliders(&mut work) {
                install_slices += 1;
                break;
            }
            assert_eq!(work.used(), 1);
            install_slices += 1;
            assert!(install_slices < 8);
        }
        assert_eq!(install_slices, 4);
        assert_eq!(loader.physics.colliders.len(), 4);
    }

    #[test]
    fn floor_capture_and_cuboids_preserve_negative_columns_and_open_neighbors() {
        let mut terrain = Terrain::default();
        for cell in [Cell([-20, 0, -20]), Cell([-19, 0, -20]), Cell([20, 0, 20])] {
            terrain.insert_ground(Voxel { cell, material_id: 1 });
        }
        let mut loader = WorldLoader::new(config(), terrain, None, false, now_ms());
        assert!(loader.capture_floor_columns(&mut WorkBudget::new(100)));

        assert!(loader.floor_columns.contains(Cell([-20, 0, -20])));
        assert!(loader.floor_columns.contains(Cell([-19, 0, -20])));
        assert!(loader.floor_columns.contains(Cell([20, 0, 20])));
        assert!(!loader.floor_columns.contains(Cell([-21, 0, -20])));
        assert!(!loader.floor_columns.contains(Cell([-20, 0, -19])));
        assert_eq!(loader.floor_columns.bounds, Some([-20, -20, 21, 21]));
        assert_eq!(loader.floor_columns.row_runs(-20, -21, -18), [(-20, -18)]);

        assert!(loader.mesh_floor_rectangles(&mut WorkBudget::new(1_000)));
        assert_eq!(loader.floor_rectangles.len(), 2);
        assert!(loader.install_floor_colliders(&mut WorkBudget::new(10)));
        assert_eq!(loader.physics.colliders.len(), 2);
    }

    fn config() -> WorldConfig {
        WorldConfig { terrain: TerrainKind::Sprengplatz, seed: 1, haufen_count: 0 }
    }

    #[test]
    fn city_input_is_bounded_and_bad_bytes_never_reach_a_world() {
        let bytes = include_bytes!("../../../../apps/weltraum-browser/src/engine-v2/city/city-block.bin");
        let mut loader = World::city_loader(crate::DEFAULT_SEED, bytes.to_vec()).unwrap();
        let mut slices = 0;
        while loader.city_input.is_some() {
            assert!(!loader.advance(768).unwrap());
            slices += 1;
        }
        assert!(slices * 768 * 16 >= 2_946_022);
        assert_eq!(loader.timings.input_preparation_slice_count, slices);
        assert_eq!(loader.timings.peak_slice_work_units, 768);
        assert!(loader.timings.input_preparation_peak_slice_ms <= loader.timings.input_preparation_ms);
        let stock = loader.terrain.stock();
        assert_eq!((stock.cells, stock.mass_kg), (2_946_022, 14_988_678.320_312_5));
        assert_eq!(loader.keys.len(), 1_534);
        assert_eq!(loader.keys, loader.terrain.block_keys());
        assert!(loader.finish().is_none());

        let mut bad = bytes.to_vec();
        *bad.last_mut().unwrap() ^= 1;
        let mut rejected = World::city_loader(crate::DEFAULT_SEED, bad).unwrap();
        assert!(!rejected.advance(768).unwrap());
        for _ in 0..2 {
            let error = rejected.advance(768).unwrap_err();
            assert_eq!(error.describe("city"), "unrecognized S01 geometry for the city material catalog");
        }
        assert_eq!(rejected.terrain.stock().cells, 0);
        assert!(rejected.finish().is_none());
    }

    #[test]
    fn loading_rejects_strict_imports_before_handoff() {
        let create = || WorldLoader::new(config(), fixture(), None, false, now_ms());
        assert!(create().finish().is_none());
        assert!(matches!(World::from_terrain(config(), fixture(), None), Err(LoadFailure::Unstable(_, 0, 1))));
        let mut loader = create();
        let verdict = (0..1000).find_map(|_| match loader.advance(17) {
            Ok(false) => None,
            result => Some(result),
        });
        assert!(matches!(verdict, Some(Err(LoadFailure::Unstable(_, 0, 1)))));
        assert!(matches!(loader.advance(17), Err(LoadFailure::Unstable(_, 0, 1))));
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
