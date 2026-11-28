use serde::{Deserialize, Serialize};

use crate::fragment::{BoxCells, Mass, exact_boxes, mass_from_cells};
use crate::structure::{Cell, Changes, ConnectivityWork, Status, Terrain, Voxel};

#[derive(Deserialize)]
struct Fixture {
    id: String,
    size: Cell,
    runs: Vec<Run>,
    removed: Vec<Cell>,
}

#[derive(Deserialize)]
struct Run {
    start: Cell,
    length: i32,
    material_id: u8,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Row<'a> {
    id: &'a str,
    trial: usize,
    state: &'a str,
    status: Status,
    direct_removed: Vec<Cell>,
    fragments: Vec<Fragment>,
    work: ConnectivityWork,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Fragment {
    cell_count: usize,
    members: Vec<Voxel>,
    boxes: Vec<BoxCells>,
    mass: Mass,
}

pub fn compare_input(input: &str) -> serde_json::Result<String> {
    let fixtures: Vec<Fixture> = serde_json::from_str(input)?;
    let mut rows = Vec::new();
    for fixture in &fixtures {
        let make_terrain = || {
            let mut terrain = Terrain::bounded(fixture.size);
            for run in &fixture.runs {
                for dx in 0..run.length {
                    terrain.insert(Voxel {
                        cell: run.start.offset(0, dx),
                        material_id: run.material_id,
                    });
                }
            }
            terrain
        };

        for trial in 0..3 {
            let mut cold = make_terrain();
            let mut streamed = make_terrain();
            streamed.warm();
            // Reference prepares twice from the same base. Reuse the unedited
            // labels in the warm index and rebuild the changed blocks each time.
            for (state, terrain) in [("cold", &mut cold), ("streamed", &mut streamed)] {
                rows.push(prepare(fixture, trial, state, terrain));
            }
            rows.push(prepare(fixture, trial, "repeated", &mut streamed));
        }
    }
    serde_json::to_string(&rows)
}

fn prepare<'a>(
    fixture: &'a Fixture,
    trial: usize,
    state: &'a str,
    terrain: &mut Terrain,
) -> Row<'a> {
    let mut originals = Vec::new();
    for run in &fixture.runs {
        for &cell in &fixture.removed {
            let [x, y, z] = cell.0;
            let [rx, ry, rz] = run.start.0;
            if y == ry && z == rz && x >= rx && x < rx + run.length {
                originals.push(Voxel {
                    cell,
                    material_id: run.material_id,
                });
            }
        }
    }
    let applied = terrain.apply(&Changes {
        removed: fixture.removed.clone(),
        ..Changes::default()
    });
    let result = terrain.connected_fragments(&applied);
    for voxel in originals {
        terrain.insert(voxel);
    }
    Row {
        id: &fixture.id,
        trial,
        state,
        status: result.status,
        direct_removed: applied.removed,
        work: result.work,
        fragments: result
            .fragments
            .into_iter()
            .map(|members| Fragment {
                cell_count: members.len(),
                boxes: exact_boxes(&members),
                mass: mass_from_cells(&members, Cell([0; 3])),
                members,
            })
            .collect(),
    }
}
