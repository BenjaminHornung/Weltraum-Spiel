use serde_json::json;
use wasm_bindgen::prelude::*;

use crate::checksum::Checksum;
use crate::rubble::ground::tests::flank_fixture;
use crate::rubble::scene_tests::mixed_packet_scenes;
use crate::rubble::point_source::PointSource;
use crate::wasm::now_ms;
use crate::World;

#[wasm_bindgen]
pub fn rubble_cases(scenario: &str) -> Result<String, JsError> {
    let row = match scenario {
        "B" => {
            let (hash, slowest, steps, work) = mixed_packet_scenes();
            json!({
                "stateHash": hash, "pass": true, "sceneCount": 2000,
                "maxSteps": steps, "slowestScenario": slowest, "workByScenario": work,
            })
        }
        "E" => {
            let materials: Vec<_> = (1..crate::material::COUNT as u8).map(flank_fixture).collect();
            let mut hash = Checksum::default();
            for material in &materials {
                hash.value(&material.state_hash);
            }
            json!({
                "stateHash": hash.finish(),
                "pass": materials.iter().all(|material| material.pass),
                "materials": materials,
            })
        }
        _ => return Err(JsError::new("expected a Schutt kernel fixture B or E")),
    };
    Ok(row.to_string())
}

#[wasm_bindgen]
pub struct RubbleProbe {
    source: PointSource,
}

#[derive(Clone, Copy)]
enum WorldCase {
    Overload,
    Undercut,
    Contact { landing: bool },
    Return,
}

#[wasm_bindgen]
pub struct RubbleWorldProbe {
    scenario: WorldCase,
    world: World,
    step: u64,
    contact_start: Option<(f32, f32, bool)>,
}

#[wasm_bindgen]
impl RubbleWorldProbe {
    #[wasm_bindgen(constructor)]
    pub fn new(scenario: &str) -> Result<RubbleWorldProbe, JsError> {
        let scenario = match scenario {
            "F" => WorldCase::Overload,
            "G" => WorldCase::Undercut,
            "H1" => WorldCase::Contact { landing: true },
            "H2" => WorldCase::Contact { landing: false },
            "I" => WorldCase::Return,
            _ => return Err(JsError::new("expected a Schutt world fixture F, G, H1, H2 or I")),
        };
        let world = match scenario {
            WorldCase::Overload => World::rubble_overload_fixture(),
            WorldCase::Undercut => World::rubble_undercut_fixture(),
            WorldCase::Contact { landing } => World::new_rubble_contact_probe(landing),
            WorldCase::Return => World::rubble_return_fixture(),
        };
        let contact_start = match scenario {
            WorldCase::Contact { .. } => world.rubble_contact_probe_body(),
            _ => None,
        };
        Ok(Self { scenario, world, step: 0, contact_start })
    }

    pub fn step(&mut self) -> String {
        self.step += 1;
        if matches!(self.scenario, WorldCase::Undercut) && self.step == 2 {
            self.world.submit_rubble_undercut_fixture_cut();
        }
        let (report, body) = match self.scenario {
            WorldCase::Contact { landing } => {
                let report = self.world.step_rubble_contact_probe(landing);
                (report, self.world.rubble_contact_probe_body())
            }
            _ => (self.world.step(), None),
        };
        let changes = self.world.take_changes();
        let body_ids: Vec<_> = changes.new_bodies.iter().map(|body| body.id).collect();
        let mut row = serde_json::to_value(report).expect("serialize world fixture report");
        row["stateHash"] = json!(self.world.state_hash());
        row["newBodyIds"] = json!(body_ids);
        if matches!(self.scenario, WorldCase::Undercut) {
            row["undercutSourceCleared"] = json!(self.world.undercut_source_cleared());
        }
        row["bodyY"] = json!(body.map(|(y, _, _)| y));
        row["bodySpeed"] = json!(body.map(|(_, speed, _)| speed));
        row["bodySleeping"] = json!(body.map(|(_, _, sleeping)| sleeping));
        row["initialBodyY"] = json!(self.contact_start.map(|(y, _, _)| y));
        row["initialBodySleeping"] = json!(self.contact_start.map(|(_, _, sleeping)| sleeping));
        row.to_string()
    }
}

#[wasm_bindgen]
impl RubbleProbe {
    #[wasm_bindgen(constructor)]
    pub fn new(cells: u32) -> Result<RubbleProbe, JsError> {
        if !matches!(cells, 10_000 | 80_000) {
            return Err(JsError::new("point-source probe requires 10000 or 80000 cells"));
        }
        Ok(Self { source: PointSource::new(cells) })
    }

    pub fn step(&mut self) -> String {
        let start = now_ms();
        let units = self.source.advance();
        let loose_ms = now_ms() - start;
        self.source.audit(units);
        let rubble = &self.source.rubble;
        let loose = rubble.ground.len();
        let packet_cells = rubble.particle_cells();
        let landings = rubble.flight_landings.as_ref().unwrap();
        let mut hash = Checksum::default();
        rubble.hash_into(&mut hash);
        json!({
            "step": self.source.step,
            "sourceFlying": self.source.launched_packets > landings.multi_cell_count,
            "packetCells": packet_cells,
            "flightPackets": rubble.packet_count(),
            "looseCells": loose,
            "looseActiveCells": rubble.ground.active_len(),
            "historyPending": rubble.has_pending_history(),
            "packetAgeSteps": rubble.oldest_packet_wait_steps(self.source.step)
                .max(rubble.search_work.completed_packet_age_max),
            "workUnits": units,
            "searchesStartedTotal": rubble.search_work.started,
            "searchesDiscardedTotal": rubble.search_work.discarded,
            "discardedSearchUnitsTotal": rubble.search_work.discarded_units,
            "deposits": rubble.deposited_cells_total(),
            "moves": self.source.moves,
            "hops": rubble.deposit_hops_total,
            "reflights": self.source.reflights,
            "emergencyDeposits": self.source.emergency_deposits,
            "looseMs": loose_ms,
            "stateHash": hash.finish(),
            "lastSourceLandingStep": landings.latest_multi_cell,
            "lastLandingStep": landings.latest,
        })
        .to_string()
    }
}
