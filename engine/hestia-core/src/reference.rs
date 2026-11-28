use serde::Deserialize;

use crate::fragment::{BoxCells, Mass, exact_boxes, mass_from_cells};
use crate::structure::{Cell, Changes, Status, Terrain, Voxel};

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

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ExpectedRow {
    id: String,
    trial: usize,
    state: String,
    status: Status,
    direct_removed: Vec<Cell>,
    fragments: Vec<ExpectedFragment>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ExpectedFragment {
    cell_count: usize,
    members: Vec<Voxel>,
    boxes: Vec<BoxCells>,
    mass: Mass,
}

impl Fixture {
    fn terrain(&self) -> Terrain {
        let mut terrain = Terrain::bounded(self.size);
        for run in &self.runs {
            for dx in 0..run.length {
                terrain.insert(Voxel {
                    cell: run.start.offset(0, dx),
                    material_id: run.material_id,
                });
            }
        }
        terrain
    }

    fn check(&self, terrain: &mut Terrain, expected: &ExpectedRow) {
        let original: Vec<_> = self
            .removed
            .iter()
            .map(|&cell| {
                let [x, y, z] = cell.0;
                let run = self
                    .runs
                    .iter()
                    .find(|run| {
                        let [rx, ry, rz] = run.start.0;
                        y == ry && z == rz && (rx..rx + run.length).contains(&x)
                    })
                    .expect("reference removes an occupied cell");
                Voxel {
                    cell,
                    material_id: run.material_id,
                }
            })
            .collect();
        let applied = terrain.apply(&Changes {
            removed: self.removed.clone(),
            ..Changes::default()
        });
        let result = terrain.connected_fragments(&applied);
        let context = format!("{} / {} / {}", self.id, expected.trial, expected.state);
        assert_eq!(result.status, expected.status, "{context}");
        assert_eq!(applied.removed, expected.direct_removed, "{context}");
        assert_eq!(
            result.fragments.len(),
            expected.fragments.len(),
            "{context}"
        );
        for (members, fragment) in result.fragments.iter().zip(&expected.fragments) {
            assert_eq!(members.len(), fragment.cell_count, "{context}");
            assert_eq!(*members, fragment.members, "{context}");
            assert_eq!(exact_boxes(members), fragment.boxes, "{context}");
            let mass = mass_from_cells(members, Cell([0; 3]));
            for (value, reference) in std::iter::once(mass.total_mass_kg)
                .chain(mass.center)
                .chain(mass.inertia)
                .zip(
                    std::iter::once(fragment.mass.total_mass_kg)
                        .chain(fragment.mass.center)
                        .chain(fragment.mass.inertia),
                )
            {
                let tolerance = (reference.abs() * 1e-10).max(1e-8);
                assert!(
                    (value - reference).abs() <= tolerance,
                    "{context}: mass property {value} differs from {reference}"
                );
            }
        }
        for voxel in original {
            terrain.insert(voxel);
        }
    }
}

#[test]
fn typescript_component_index_reference() {
    let fixtures: Vec<Fixture> =
        serde_json::from_str(include_str!("../fixtures/reference-input.json")).unwrap();
    let expected: Vec<ExpectedRow> = serde_json::from_str(include_str!(
        "../../../spikes/engine-v2-v2-kern/reference-expected.json"
    ))
    .unwrap();
    let mut rows = expected.iter();
    let mut passed = 0;
    for fixture in fixtures {
        for trial in 0..3 {
            let mut cold = fixture.terrain();
            let mut streamed = fixture.terrain();
            streamed.warm();
            for (state, terrain) in [("cold", &mut cold), ("streamed", &mut streamed)] {
                let row = rows.next().unwrap();
                assert_eq!(
                    (&row.id, row.trial, row.state.as_str()),
                    (&fixture.id, trial, state)
                );
                fixture.check(terrain, row);
                passed += 1;
            }
            let row = rows.next().unwrap();
            assert_eq!(
                (&row.id, row.trial, row.state.as_str()),
                (&fixture.id, trial, "repeated")
            );
            fixture.check(&mut streamed, row);
            passed += 1;
        }
    }
    assert!(rows.next().is_none());
    assert_eq!(passed, 72);
    println!("{passed}/72 Referenzfälle stimmen");
}
