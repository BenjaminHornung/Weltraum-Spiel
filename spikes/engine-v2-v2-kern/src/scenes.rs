use std::collections::{BTreeMap, HashMap, HashSet};

use rapier3d::math::Rotation;
use serde::{Deserialize, Serialize};

use crate::structure::{Cell, Changes, Face, Terrain, Voxel, WIDTH, cells};

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub enum Scene {
    S,
    M,
    Pile,
}

impl Scene {
    pub fn from_id(id: u32) -> Self {
        match id {
            0 => Self::S,
            1 => Self::M,
            2 => Self::Pile,
            _ => panic!("unknown scene: {id}"),
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ClassS {
    cell_meters: f64,
    static_blocks: i32,
    floor_layers: i32,
    support_per_body: Support,
    removed_cells: usize,
    fragments: FragmentS,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Support {
    min_offset: Cell,
    size: Cell,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FragmentS {
    first_origin: Cell,
    size: Cell,
    count: usize,
    cells_per_fragment: usize,
}

#[derive(Deserialize)]
struct Config {
    m: ClassM,
    pile: Pile,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ClassM {
    world_blocks: Cell,
    solid_min: Cell,
    solid_size: Cell,
    #[serde(flatten)]
    edit: Excavation,
}

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Excavation {
    seed: u32,
    cut_min: Cell,
    cut_size: Cell,
    damage_min: Cell,
    damage_size: Cell,
    seed_grid: Cell,
    small_seeds: usize,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Pile {
    seed: u32,
    width: i32,
    fragments: usize,
    per_step: usize,
    floor_layers: i32,
    wall_top: i32,
    spawn_half_width_meters: f32,
    solid_size: Cell,
    seed_grid: Cell,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub enum PileCase {
    Rubble,
    Legacy,
    LegacyCcd,
}

impl PileCase {
    pub fn from_id(id: u32) -> Self {
        match id {
            0 => Self::Rubble,
            1 => Self::Legacy,
            2 => Self::LegacyCcd,
            _ => panic!("unknown pile case: {id}"),
        }
    }
}

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum EditDescription {
    Box { min: Cell, size: Cell },
    Excavation(Excavation),
}

impl EditDescription {
    pub fn generate(self, terrain: &Terrain) -> Changes {
        match self {
            Self::Box { min, size } => Changes {
                removed: cells(min, size).collect(),
                ..Changes::default()
            },
            Self::Excavation(description) => excavation(terrain, description),
        }
    }
}

pub struct Falling {
    pub members: Vec<Voxel>,
    pub step: usize,
    pub xz_meters: [f32; 2],
    pub rotation: Rotation,
    pub euler_radians: [f32; 3],
}

#[derive(Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PileSource {
    pub batches: Vec<SourceBatch>,
    pub accepted: usize,
    pub out_of_range: usize,
    pub cuboids: usize,
    pub surplus: usize,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceBatch {
    seed: u32,
    removed: usize,
    released_faces: usize,
    fragments: usize,
}

pub struct Fixture {
    pub terrain: Terrain,
    pub falling: Vec<Falling>,
    pub starting_fragments: Vec<Vec<Voxel>>,
    pub basin_width: Option<i32>,
    pub floor_top: i32,
    pub wall_top: i32,
    pub seed: Option<u32>,
    pub pile_source: Option<PileSource>,
}

fn material(cell: Cell) -> Voxel {
    Voxel {
        cell,
        material_id: 1,
    }
}

fn fill(terrain: &mut Terrain, min: Cell, size: Cell) {
    for cell in cells(min, size) {
        terrain.insert(material(cell));
    }
}

fn config() -> Config {
    serde_json::from_str(include_str!("../scenes.json")).expect("spike scene definitions")
}

fn class_s_definition() -> ClassS {
    serde_json::from_str(include_str!(
        "../../../docs/hestia/engine-v2/lastklassen/S.json"
    ))
    .expect("class S")
}

pub fn edit_description(scene: Scene) -> Option<EditDescription> {
    match scene {
        Scene::S => {
            let support = class_s_definition().support_per_body;
            Some(EditDescription::Box {
                min: support.min_offset,
                size: support.size,
            })
        }
        Scene::M => Some(EditDescription::Excavation(config().m.edit)),
        Scene::Pile => None,
    }
}

pub fn fixture(scene: Scene, pile_case: PileCase) -> Fixture {
    let config = config();
    match scene {
        Scene::S => class_s(),
        Scene::M => class_m(config.m),
        Scene::Pile if pile_case == PileCase::Rubble => pile(config.pile),
        Scene::Pile => legacy_pile(config.pile.seed),
    }
}

fn class_s() -> Fixture {
    let class = class_s_definition();
    let mut terrain = Terrain::default();
    assert_eq!(class.cell_meters, crate::structure::CELL_METERS);
    assert_eq!(class.fragments.count, 1);
    fill(
        &mut terrain,
        Cell([0; 3]),
        Cell([class.static_blocks * WIDTH, class.floor_layers, WIDTH]),
    );
    fill(
        &mut terrain,
        class.support_per_body.min_offset,
        class.support_per_body.size,
    );
    fill(
        &mut terrain,
        class.fragments.first_origin,
        class.fragments.size,
    );
    let removed = cells(
        class.support_per_body.min_offset,
        class.support_per_body.size,
    )
    .count();
    assert_eq!(removed, class.removed_cells);
    assert_eq!(
        cells(class.fragments.first_origin, class.fragments.size).count(),
        class.fragments.cells_per_fragment
    );
    Fixture {
        terrain,
        falling: Vec::new(),
        starting_fragments: Vec::new(),
        basin_width: None,
        floor_top: class.floor_layers,
        wall_top: 0,
        seed: None,
        pile_source: None,
    }
}

struct Random(u32);

impl Random {
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0
    }

    fn below(&mut self, upper: i32) -> i32 {
        (self.next() % upper as u32) as i32
    }

    fn symmetric(&mut self, half_width: f32) -> f32 {
        (self.next() as f32 / u32::MAX as f32 * 2.0 - 1.0) * half_width
    }
}

fn class_m(config: ClassM) -> Fixture {
    let mut terrain = Terrain::default();
    let [nx, _, nz] = config.world_blocks.0;
    fill(
        &mut terrain,
        Cell([0; 3]),
        Cell([nx * WIDTH, 1, nz * WIDTH]),
    );
    fill(&mut terrain, config.solid_min, config.solid_size);
    Fixture {
        terrain,
        falling: Vec::new(),
        starting_fragments: Vec::new(),
        basin_width: None,
        floor_top: 1,
        wall_top: 0,
        seed: Some(config.edit.seed),
        pile_source: None,
    }
}

fn excavation(terrain: &Terrain, config: Excavation) -> Changes {
    let mut rng = Random(config.seed);
    let removed: Vec<_> = cells(config.cut_min, config.cut_size).collect();
    let cavity: HashSet<_> = removed.iter().copied().collect();
    let mut seeds = Vec::new();
    for point in cells(Cell([0; 3]), config.seed_grid) {
        let mut seed = config.damage_min;
        for axis in 0..3 {
            let scale = config.damage_size.0[axis];
            let steps = config.seed_grid.0[axis];
            let start = point.0[axis] * scale / steps;
            let end = (point.0[axis] + 1) * scale / steps;
            seed.0[axis] += start + rng.below(end - start);
        }
        if !cavity.contains(&seed) {
            seeds.push(seed);
        }
    }

    let zone: Vec<_> = cells(config.damage_min, config.damage_size)
        .filter(|cell| !cavity.contains(cell))
        .collect();
    let mut region: HashMap<_, _> = zone
        .iter()
        .map(|&cell| {
            let (region, _) = seeds
                .iter()
                .enumerate()
                .min_by_key(|(_, seed)| (0..3).map(|i| (cell.0[i] - seed.0[i]).pow(2)).sum::<i32>())
                .expect("Voronoi seeds");
            (cell, region)
        })
        .collect();

    // Each small seed gets its own one-cell region near the cut. The region
    // controls which faces the edit releases. The initial terrain stays solid.
    let rim: Vec<_> = zone
        .iter()
        .copied()
        .filter(|cell| {
            (0..3).any(|axis| {
                [-1, 1]
                    .into_iter()
                    .any(|delta| cavity.contains(&cell.offset(axis, delta)))
            })
        })
        .collect();
    let mut small = HashSet::new();
    while small.len() < config.small_seeds {
        let cell = rim[rng.below(rim.len() as i32) as usize];
        if small.insert(cell) {
            region.insert(cell, seeds.len() + small.len());
        }
    }

    let mut released = Vec::new();
    for &cell in &zone {
        for axis in 0..3 {
            let next = cell.offset(axis, 1);
            let previous = cell.offset(axis, -1);
            if !cavity.contains(&next)
                && terrain.contains(next)
                && region.get(&next) != region.get(&cell)
            {
                released.push(Face { lower: cell, axis });
            }
            if !region.contains_key(&previous)
                && !cavity.contains(&previous)
                && terrain.contains(previous)
            {
                released.push(Face {
                    lower: previous,
                    axis,
                });
            }
        }
    }
    released.sort_unstable();
    released.dedup();
    Changes {
        removed,
        released_faces: released,
    }
}

fn basin(width: i32, floor_layers: i32, wall_top: i32) -> Terrain {
    let mut terrain = Terrain::default();
    fill(
        &mut terrain,
        Cell([0; 3]),
        Cell([width, floor_layers, width]),
    );
    for y in floor_layers..wall_top {
        // Thicker at the bottom, with a continuous two-cell outer rim.
        let thickness = (6 - y / 3).max(2);
        for cell in cells(Cell([0, y, 0]), Cell([width, 1, width])) {
            let [x, _, z] = cell.0;
            if x.min(z).min(width - 1 - x).min(width - 1 - z) < thickness {
                terrain.insert(material(cell));
            }
        }
    }
    terrain
}

fn legacy_pile(seed: u32) -> Fixture {
    let mut rng = Random(seed);
    let width = 74;
    let terrain = basin(width, 1, 13);
    let mut starting_fragments = Vec::new();
    // Exact input of the second Phase A pilot, which crossed the floor.
    for index in 0..200 {
        let column = index % 7;
        let row = (index / 7) % 7;
        let layer = index / 49;
        let origin = Cell([
            6 + column * 9 + rng.below(2),
            3 + layer * 8 + rng.below(2),
            6 + row * 9 + rng.below(2),
        ]);
        let [sx, sy, sz] = [6 + rng.below(3), 4 + rng.below(4), 5 + rng.below(4)];
        let mut members = Vec::new();
        for cell in cells(origin, Cell([sx, 1, sz])) {
            let [x, _, z] = cell.0;
            let dx = x - origin.0[0];
            let dz = z - origin.0[2];
            let rim = dx == 0 || dx == sx - 1 || dz == 0 || dz == sz - 1;
            let height = if dx == 0 && dz == 0 {
                1
            } else if rim {
                sy - rng.below(3)
            } else {
                sy
            };
            members.extend((0..height).map(|dy| material(cell.offset(1, dy))));
        }
        assert!((50..=500).contains(&members.len()));
        starting_fragments.push(members);
    }
    Fixture {
        terrain,
        falling: Vec::new(),
        starting_fragments,
        basin_width: Some(width),
        floor_top: 1,
        wall_top: 13,
        seed: Some(seed),
        pile_source: None,
    }
}

fn pile(config: Pile) -> Fixture {
    let mut rng = Random(config.seed);
    let mut source = PileSource::default();
    let mut stock = Vec::new();
    while stock.len() < config.fragments {
        let seed = rng.next();
        let damage_min = Cell([1, 1, 1]);
        let mut solid = Terrain::default();
        let [width, _, depth] = config.solid_size.0;
        fill(&mut solid, Cell([1, 0, 1]), Cell([width, 1, depth]));
        fill(&mut solid, damage_min, config.solid_size);
        let changes = excavation(
            &solid,
            Excavation {
                seed,
                cut_min: Cell([16, 1, 16]),
                cut_size: Cell([4, 4, 4]),
                damage_min,
                damage_size: config.solid_size,
                seed_grid: config.seed_grid,
                small_seeds: 0,
            },
        );
        let applied = solid.apply(&changes);
        let result = solid.connected_fragments(&applied);
        assert!(matches!(result.status, crate::structure::Status::Ready));
        assert!(!result.fragments.is_empty());
        source.batches.push(SourceBatch {
            seed,
            removed: applied.removed.len(),
            released_faces: applied.released_faces.len(),
            fragments: result.fragments.len(),
        });
        for fragment in result.fragments {
            if !(50..=500).contains(&fragment.len()) {
                source.out_of_range += 1;
                continue;
            }
            let bounds = crate::fragment::bounds(&fragment);
            let volume = crate::fragment::extent(bounds.min, bounds.max)
                .0
                .into_iter()
                .product::<i32>();
            if fragment.len() == volume as usize {
                source.cuboids += 1;
                continue;
            }
            stock.push(fragment);
        }
    }
    for index in (1..stock.len()).rev() {
        stock.swap(index, rng.below(index as i32 + 1) as usize);
    }
    source.surplus = stock.len() - config.fragments;
    source.accepted = config.fragments;
    let center = config.width as f32 * crate::structure::CELL_METERS as f32 / 2.0;
    let falling = stock
        .into_iter()
        .take(config.fragments)
        .enumerate()
        .map(|(index, members)| {
            let [rx, ry, rz] = std::array::from_fn(|_| rng.symmetric(std::f32::consts::PI));
            Falling {
                members,
                step: index / config.per_step,
                xz_meters: std::array::from_fn(|_| {
                    center + rng.symmetric(config.spawn_half_width_meters)
                }),
                rotation: Rotation::from_rotation_z(rz)
                    * Rotation::from_rotation_y(ry)
                    * Rotation::from_rotation_x(rx),
                euler_radians: [rx, ry, rz],
            }
        })
        .collect();
    Fixture {
        terrain: basin(config.width, config.floor_layers, config.wall_top),
        falling,
        starting_fragments: Vec::new(),
        basin_width: Some(config.width),
        floor_top: config.floor_layers,
        wall_top: config.wall_top,
        seed: Some(config.seed),
        pile_source: Some(source),
    }
}

#[derive(Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FragmentEvidence {
    pub sizes: Vec<usize>,
    pub size_histogram: BTreeMap<usize, usize>,
    pub non_cuboids: usize,
    pub fragment_to_fragment_faces: usize,
    pub fragment_to_fragment_pairs: usize,
    pub fragment_to_terrain_faces: usize,
    pub fragments_touching_fragments: usize,
    pub fragments_touching_terrain: usize,
}

impl FragmentEvidence {
    pub fn from_birth(fragments: &[Vec<Voxel>], released: &[Face], terrain: &Terrain) -> Self {
        let mut evidence = Self::default();
        let mut owner = HashMap::new();
        for (id, fragment) in fragments.iter().enumerate() {
            let size = fragment.len();
            let bounds = crate::fragment::bounds(fragment);
            let volume: i32 = crate::fragment::extent(bounds.min, bounds.max)
                .0
                .into_iter()
                .product();
            evidence.sizes.push(size);
            *evidence.size_histogram.entry(size).or_default() += 1;
            evidence.non_cuboids += usize::from(size != volume as usize);
            owner.extend(fragment.iter().map(|voxel| (voxel.cell, id)));
        }
        let mut touched = HashSet::new();
        let mut paired = HashSet::new();
        let mut on_terrain = HashSet::new();
        for &face in released {
            let lower = owner.get(&face.lower);
            let upper = owner.get(&face.upper());
            match (lower, upper) {
                (Some(&a), Some(&b)) if a != b => {
                    evidence.fragment_to_fragment_faces += 1;
                    touched.extend([a, b]);
                    paired.insert((a.min(b), a.max(b)));
                }
                (Some(&a), None) if terrain.contains(face.upper()) => {
                    evidence.fragment_to_terrain_faces += 1;
                    on_terrain.insert(a);
                }
                (None, Some(&b)) if terrain.contains(face.lower) => {
                    evidence.fragment_to_terrain_faces += 1;
                    on_terrain.insert(b);
                }
                _ => {}
            }
        }
        evidence.sizes.sort_unstable();
        evidence.fragment_to_fragment_pairs = paired.len();
        evidence.fragments_touching_fragments = touched.len();
        evidence.fragments_touching_terrain = on_terrain.len();
        evidence
    }
}
