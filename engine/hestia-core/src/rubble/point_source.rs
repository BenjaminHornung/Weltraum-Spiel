use super::{FlightLandings, MAX_PACKET_CELLS, Rubble, RubbleChange, fixed_acceleration};
use crate::material::{STONE, material};

const INPUT_STEPS: u64 = 60;
const DT: f32 = 1. / 60.;
const BUDGET: usize = 6_000;

pub(crate) struct PointSource {
    pub(crate) rubble: Rubble,
    count: u64,
    pub(crate) step: u64,
    pub(crate) launched_packets: usize,
    pub(crate) moves: usize,
    pub(crate) reflights: usize,
    pub(crate) emergency_deposits: usize,
}

impl PointSource {
    pub(crate) fn new(count: u32) -> Self {
        assert!(matches!(count, 10_000 | 80_000));
        let rubble = Rubble { flight_landings: Some(FlightLandings::default()), ..Rubble::default() };
        Self { rubble, count: count.into(), step: 0, launched_packets: 0, moves: 0, reflights: 0, emergency_deposits: 0 }
    }

    pub(crate) fn advance(&mut self) -> usize {
        self.step += 1;
        if self.step <= INPUT_STEPS {
            let mut cells = (self.count * self.step / INPUT_STEPS
                - self.count * (self.step - 1) / INPUT_STEPS) as u32;
            while cells > 0 {
                let packet = cells.min(MAX_PACKET_CELLS);
                assert!(packet > 1, "source landing indicator uses multi-cell packets");
                self.rubble.launch(STONE, packet, [0.0625, 5., 0.0625], [0.; 3], DT, self.step);
                self.launched_packets += 1;
                cells -= packet;
            }
        }
        self.rubble.advance(self.step, 0, fixed_acceleration([0., -9.81, 0.], DT), |_| false,
            |id| material(id).repose_slope_squared_ppm().unwrap(), BUDGET, |event| match event {
                RubbleChange::Moved { .. } => self.moves += 1,
                RubbleChange::Falling { .. } => self.reflights += 1,
                RubbleChange::EmergencyDeposit { .. } => self.emergency_deposits += 1,
                _ => {}
            })
    }

    pub(crate) fn audit(&self, units: usize) {
        let packets = self.rubble.particle_cells();
        let injected = self.count * self.step.min(INPUT_STEPS) / INPUT_STEPS;
        assert_eq!(self.rubble.ground.len() + packets, injected as usize);
        assert_eq!(self.rubble.flight_stock()[STONE as usize], packets);
        assert_eq!(self.rubble.ground.material_counts()[STONE as usize], self.rubble.ground.len());
        assert!(units <= BUDGET);
    }
}

#[test]
#[ignore = "native point-source acceptance measurement"]
fn measure_both_point_sources() {
    let mut passed = true;
    for (count, limit, ms_limit) in [(10_000, 300, 200.), (80_000, 1200, 1600.)] {
        let mut source = PointSource::new(count);
        let mut time = std::time::Duration::ZERO;
        let mut work = 0;
        let mut max_wait = 0;
        for _ in 0..4000 {
            let start = std::time::Instant::now();
            let units = source.advance();
            time += start.elapsed();
            source.audit(units);
            work += units;
            max_wait = max_wait.max(source.rubble.oldest_packet_wait_steps(source.step))
                .max(source.rubble.search_work.completed_packet_age_max);
            if source.step >= INPUT_STEPS && source.rubble.packet_count() == 0
                && source.rubble.ground.active_len() == 0 && !source.rubble.has_pending_history() { break; }
        }
        let rubble = &source.rubble;
        let last = rubble.flight_landings.as_ref().unwrap().latest_multi_cell;
        let elapsed_ms = time.as_secs_f64() * 1000.;
        let quiet = rubble.ground.len() == count as usize && rubble.packet_count() == 0
            && rubble.ground.active_len() == 0 && !rubble.has_pending_history();
        let pass = quiet && source.step - last <= limit && elapsed_ms <= ms_limit &&
            rubble.deposited_cells_total() == count as usize && source.reflights == 0;
        println!("D {}", serde_json::json!({
            "cells":count, "step":source.step, "lastSourceLanding":last, "quiet":quiet, "looseMs":elapsed_ms,
            "workUnits":work,"moves":source.moves,"hops":rubble.deposit_hops_total,"reflights":source.reflights,"deposits":rubble.deposited_cells_total(),
            "waitingCells":rubble.particle_cells(),"active":rubble.ground.active_len(),"maxWait":max_wait,"pass":pass,
            "emergencyDeposits":source.emergency_deposits, "discardedSearchUnits":rubble.search_work.discarded_units,
        }));
        passed &= pass;
    }
    assert!(passed, "native point-source limits");
}
