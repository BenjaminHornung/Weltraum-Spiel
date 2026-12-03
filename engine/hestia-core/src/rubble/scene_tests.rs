use super::*;
use crate::material::{cell_mass, material};

pub(crate) fn mixed_packet_scenes() -> (String, usize, u64) {
    let dt = 1.0 / 60.0;
    let gravity = fixed_acceleration([0., -9.81, 0.], dt);
    let slope = |id| material(id).repose_slope_squared_ppm().unwrap();
    let mut random = 0x9b17d3a5u32;
    let mut draw = |range| {
        random = random.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (random >> 8) % range
    };
    let mut slowest = (0, 0);
    let mut hash = Checksum::default();
    for seed in 0..2000 {
        let heights: [i32; 121] = std::array::from_fn(|_| draw(4) as i32);
        let solid = |Cell([x, y, z])| {
            if (0..11).contains(&x) && (0..11).contains(&z) {
                let wall = if x == 0 || z == 10 { 5 } else { 0 };
                y <= heights[(x + 11 * z) as usize] + wall
            } else {
                false
            }
        };
        let mut rubble = Rubble::default();
        let (mut arrived, mut loose) = ([0usize; COUNT], [0usize; COUNT]);
        for _ in 0..12 {
            let id = (1 + draw(COUNT as u32 - 1)) as u8;
            let n = 1 + draw(7);
            let position = [(draw(9) as f32 + 1.5) * 0.125, 1.125, (draw(9) as f32 + 1.5) * 0.125];
            rubble.launch(id, n, position, [0.; 3], dt, 0);
            arrived[id as usize] += n as usize;
        }
        for step in 1..=2000 {
            let used = rubble.advance(step, 0, gravity, solid, slope, 128, |change| match change {
                RubbleChange::Deposited { material_id, .. } => loose[material_id as usize] += 1,
                RubbleChange::Falling { material_id, .. } => loose[material_id as usize] -= 1,
                RubbleChange::Moved { .. } => {}
                RubbleChange::BelowFloor { .. } => panic!("belowFloor in scene {seed}"),
                RubbleChange::EmergencyDeposit { .. } => {}
            });
            assert!(used <= 128);
            assert_eq!(rubble.ground.len(), loose.iter().sum::<usize>());
            for id in 1..COUNT {
                let left = loose[id] + rubble.flight_stock()[id];
                assert_eq!(arrived[id], left, "scene {seed}, step {step}, material {id}");
                assert_eq!(arrived[id] as f64 * cell_mass(id as u8), left as f64 * cell_mass(id as u8));
            }
            if rubble.packet_count() == 0 && rubble.ground.active_len() == 0 && !rubble.has_pending_history() {
                if step > slowest.1 { slowest = (seed, step); }
                assert_eq!(rubble.advance(step + 1, 0, gravity, solid, slope, 128, |_| unreachable!()), 0);
                hash.value(&(seed, step));
                rubble.hash_into(&mut hash);
                break;
            }
            assert!(step < 2000, "scene {seed} did not settle");
        }
    }
    (hash.finish(), slowest.0, slowest.1)
}

#[test]
fn mixed_packets_settle_in_2000_uneven_scenes() {
    let (hash, scenario, steps) = mixed_packet_scenes();
    println!("B: scenes=2000, maximum_steps={steps}, scenario_index={scenario}, units_per_step=128, state_hash={hash}");
}
