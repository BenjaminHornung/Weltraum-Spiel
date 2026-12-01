use std::cell::RefCell;
use wasm_bindgen::prelude::*;

use crate::physics::{Simulation, Variant};
use crate::scenes::{PileCase, Scene};

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = performance, js_name = now)]
    fn clock_ms() -> f64;
}

pub(crate) fn now_ms() -> f64 {
    // The worker provides the same monotonic clock used at message receipt.
    clock_ms()
}

thread_local! {
    static SIMULATION: RefCell<Option<Simulation>> = const { RefCell::new(None) };
}

#[wasm_bindgen]
pub fn init(scene: u32, variant: u32, pile_case: u32) {
    SIMULATION.replace(Some(Simulation::new(
        Scene::from_id(scene),
        Variant::from_id(variant),
        PileCase::from_id(pile_case),
    )));
}

#[wasm_bindgen]
pub fn step(entered_at_ms: f64, description_json: &str) -> String {
    let description = if description_json.is_empty() {
        None
    } else {
        Some(serde_json::from_str(description_json).expect("edit description"))
    };
    SIMULATION.with_borrow_mut(|simulation| {
        let result = simulation
            .as_mut()
            .unwrap()
            .step(entered_at_ms, description);
        serde_json::to_string(&result).unwrap()
    })
}

#[wasm_bindgen]
pub fn finish() -> String {
    let outcome = SIMULATION.take().unwrap().finish();
    serde_json::to_string(&outcome).unwrap()
}
