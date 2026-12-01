use std::fs;
use std::time::{Duration, Instant};

use hestia_v2_core::physics::{
    MIN_EDIT_STEPS, PRELUDE_STEPS, REST_CONFIRM_STEPS, Simulation, Variant, now_ms,
};
use hestia_v2_core::scenes::{PileCase, Scene, edit_description};

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if let [mode, input] = args.as_slice()
        && mode == "reference"
    {
        let input = fs::read_to_string(input).expect("read the generated TypeScript fixture");
        println!(
            "{}",
            hestia_v2_core::reference::compare_input(&input).expect("run reference")
        );
        return;
    }
    if let [mode, scene, variant, steps, phase, pile_case] = args.as_slice()
        && mode == "simulate"
    {
        run(
            Scene::from_id(scene.parse().unwrap()),
            Variant::from_id(variant.parse().unwrap()),
            steps.parse().unwrap(),
            phase == "A",
            PileCase::from_id(pile_case.parse().unwrap()),
        );
        return;
    }
    panic!(
        "usage: hestia-v2-kern reference <reference-input.json> | simulate <scene> <variant> <steps> <A/B> <pile-case>"
    );
}

fn run(scene: Scene, variant: Variant, steps: usize, pilot: bool, pile_case: PileCase) {
    let mut simulation = Simulation::new(scene, variant, pile_case);
    let edit = edit_description(scene);
    let start = Instant::now();
    let mut measured = Vec::with_capacity(steps);
    let mut stop_reason = "stepLimit";
    for index in 0..steps {
        let due = start + Duration::from_secs_f64(index as f64 / 60.0);
        if let Some(remaining) = due.checked_duration_since(Instant::now()) {
            std::thread::sleep(remaining);
        }
        if pilot && start.elapsed() >= Duration::from_millis(9750) {
            stop_reason = "pilotWallLimit";
            break;
        }
        let entered_at = now_ms();
        let command = if index == PRELUDE_STEPS { edit } else { None };
        measured.push(simulation.step(entered_at, command));
        if !pilot
            && (scene == Scene::Pile || measured.len() >= MIN_EDIT_STEPS)
            && measured.last().unwrap().quiet_steps >= REST_CONFIRM_STEPS
        {
            stop_reason = "restConfirmed";
            break;
        }
    }
    println!(
        "{}",
        serde_json::json!({
            "stepTimes": measured, "requestedSteps": steps, "elapsedMs": start.elapsed().as_secs_f64() * 1000.0,
            "preludeSteps": if edit.is_some() { PRELUDE_STEPS } else { 0 }, "editDescription": edit,
            "stopReason": stop_reason, "simulatedSeconds": measured.len() as f64 / 60.0,
            "outcome": simulation.finish(),
        })
    );
}
