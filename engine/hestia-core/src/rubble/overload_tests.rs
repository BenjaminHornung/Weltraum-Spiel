use super::*;
use crate::structure::CELL_METERS;

#[test]
fn overload_keeps_all_100000_cells_while_serving_a_shared_budget() {
    let dt = 1.0 / 60.0;
    let gravity = fixed_acceleration([0.0, -9.81, 0.0], dt);
    let slope = |id| crate::material::material(id).repose_slope_squared_ppm().unwrap();
    let mut rubble = Rubble::default();
    // Two adjacent materials in a falling sheet. Each 4 x 4 x 4 piece
    // contributes at most 64 cells, just as at the particle handoff.
    let mut initial = [0usize; crate::material::COUNT];
    for (i, start) in (0..100_000).step_by(64).enumerate() {
        let n = 64.min(100_000 - start);
        let id = (1 + i % 2) as u8;
        initial[id as usize] += n;
        let cell = [(i % 40) * 4 + 2, 42, (i / 40) * 4 + 2];
        let position = cell.map(|c| (c as f32 + 0.5) * CELL_METERS as f32);
        rubble.launch(id, n as u32, position, [0.0; 3], dt, 0);
    }
    let mut loose = [0usize; crate::material::COUNT];
    let mut peak = 0;
    for step in 1..=12_000 {
        // The combined World test also applies the 20 spherical edits. Here
        // reserve 3,000 of the 6,000 units to exercise backpressure directly.
        let units = rubble.advance(step, 0, gravity, |_| false,
            slope, 3_000, |change| match change {
                RubbleChange::Deposited { material_id, .. } => loose[material_id as usize] += 1,
                RubbleChange::Falling { material_id, .. } => loose[material_id as usize] -= 1,
                RubbleChange::Moved { .. } => {}
                RubbleChange::BelowFloor { .. } => panic!("a packet crossed a flat world floor"),
                RubbleChange::EmergencyDeposit { .. } => {}
            });
        assert!(units <= 3_000);
        peak = peak.max(units);
        for id in 1..=2 {
            assert_eq!(rubble.flight_stock()[id] + loose[id], initial[id], "step {step}");
        }
        assert_eq!(rubble.ground.len(), loose.iter().sum::<usize>());
        if rubble.packet_count() == 0 && rubble.ground.active_len() == 0 && !rubble.has_pending_history() {
            assert_eq!(rubble.ground.len(), 100_000);
            assert_eq!(rubble.advance(step + 1, 0, gravity, |_| false,
                slope, 3_000, |_| unreachable!()), 0);
            println!("100000 overload cells: quiet at {step}, peak {peak}/3000 rubble units");
            return;
        }
    }
    panic!("still pending after 12000 steps: {} packets, {} active cells",
        rubble.packet_count(), rubble.ground.active_len());
}
