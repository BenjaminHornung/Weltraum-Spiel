use std::collections::{BTreeMap, VecDeque};

use crate::checksum::Checksum;
use crate::material::COUNT;
use crate::structure::{BlockCellSet, Cell};

mod flight;
#[cfg(any(test, target_arch = "wasm32"))]
pub(crate) mod point_source;
pub(crate) mod ground;
mod return_queue;
pub(crate) use return_queue::ReturnBatch;

#[cfg(test)]
mod body_tests;
#[cfg(test)]
mod flight_tests;
#[cfg(test)]
mod overload_tests;
#[cfg(any(test, target_arch = "wasm32"))]
pub(crate) mod scene_tests;

use flight::{Advance, Motion, center, fixed_position, fixed_units, metres};
use ground::{DepositSearch, Ground, GroundChange};

pub(crate) const MAX_PACKET_CELLS: u32 = 64;
pub(crate) const COLLIDER_TILE_SIZE: i32 = 4;
pub(crate) const COLLIDER_TILES_PER_GROUND_UNIT: usize = 2;

#[cfg(any(test, target_arch = "wasm32"))]
#[derive(Default)]
pub(crate) struct FlightLandings {
    pub(crate) latest: u64,
    pub(crate) latest_multi_cell: u64,
    pub(crate) multi_cell_count: usize,
}

pub(crate) struct FlightView {
    pub(crate) position_m: [f32; 3],
    pub(crate) velocity_mps: [f32; 3],
    pub(crate) material_id: u8,
    pub(crate) cell_count: u32,
    pub(crate) waiting: bool,
    pub(crate) from_return: bool,
}

pub(crate) enum RubbleChange {
    Deposited { cell: Cell, material_id: u8 },
    Moved { from: Cell, to: Cell, material_id: u8 },
    Falling { cell: Cell, material_id: u8 },
    EmergencyDeposit { cell: Cell, material_id: u8 },
    BelowFloor { material_id: u8, cell_count: u32, position_m: [f32; 3] },
}

pub(crate) fn fixed_acceleration(gravity_mps2: [f32; 3], dt: f32) -> [i64; 3] {
    fixed_units(gravity_mps2, f64::from(dt).powi(2))
}

type Stock = [usize; COUNT];

// A waiting packet keeps its revision until its next slice. Tracking counts
// lets the ground retire edit history without walking the whole packet queue.
#[derive(Default)]
struct WaitingRevisions(BTreeMap<u64, usize>);

impl WaitingRevisions {
    fn update(&mut self, before: Option<u64>, after: Option<u64>) {
        if before == after {
            return;
        }
        if let Some(revision) = before {
            let count = self.0.get_mut(&revision).expect("queued search owns its revision");
            *count -= 1;
            if *count == 0 {
                self.0.remove(&revision);
            }
        }
        if let Some(revision) = after {
            *self.0.entry(revision).or_default() += 1;
        }
    }

    fn oldest_or(&self, current: u64) -> u64 {
        self.0.first_key_value().map_or(current, |(&revision, _)| revision)
    }
}

#[derive(Default)]
pub(crate) struct SearchWork {
    pub(crate) started: usize,
    pub(crate) discarded: usize,
    pub(crate) discarded_units: usize,
    pub(crate) completed_packet_age_max: u64,
}

impl SearchWork {
    fn collect(&mut self, search: &mut DepositSearch) {
        let (started, discarded, units) = search.take_search_work();
        self.started += started as usize;
        self.discarded += discarded as usize;
        self.discarded_units += units as usize;
    }
}

#[derive(Default)]
pub(crate) struct Rubble {
    pub(crate) ground: Ground,
    flying: PacketQueue<InFlight>,
    sweeps: PacketQueue<InFlight>,
    flight_cells: FlightCells,
    prefer_sweep: bool,
    waiting: PacketQueue<Waiting>,
    returning: PacketQueue<return_queue::Returning>,
    returning_cells: usize,
    wait_counts: BTreeMap<u64, usize>,
    waiting_fixed_revisions: WaitingRevisions,
    waiting_search_revisions: WaitingRevisions,
    landing_counts: BTreeMap<Cell, usize>,
    stock: Stock,
    particle_cells: usize,
    deposited_cells_total: usize,
    pub(crate) deposit_hops_total: usize,
    pub(crate) search_work: SearchWork,
    #[cfg(any(test, target_arch = "wasm32"))]
    pub(crate) flight_landings: Option<FlightLandings>,
}

impl Rubble {
    pub(crate) fn launch(
        &mut self,
        material_id: u8,
        cells: u32,
        position_m: [f32; 3],
        velocity_mps: [f32; 3],
        dt: f32,
        step: u64,
    ) {
        self.add_flight(
            Cargo::new(material_id, cells),
            Motion::new(fixed_position(position_m), fixed_units(velocity_mps, f64::from(dt))),
            step,
        );
    }

    fn add_flight(&mut self, cargo: Cargo, motion: Motion, step: u64) {
        self.add_stock(cargo);
        self.push_flight(cargo, motion, step);
    }

    fn push_flight(&mut self, cargo: Cargo, motion: Motion, step: u64) {
        self.flight_cells.insert(motion.current_cell());
        self.flying.push(InFlight { cargo, motion, next_step: step + 1 });
    }

    pub(crate) fn flight_footprint(&self) -> &BlockCellSet {
        &self.flight_cells.footprint
    }

    pub(crate) fn queue_deposit(&mut self, material_id: u8, cells: u32, origin: Cell, step: u64) {
        let cargo = Cargo::new(material_id, cells);
        self.add_stock(cargo);
        self.land(cargo, origin, step);
    }

    fn add_stock(&mut self, cargo: Cargo) {
        self.stock[cargo.material_id as usize] += cargo.cells as usize;
        self.particle_cells += cargo.cells as usize;
    }

    fn remove_stock(&mut self, material_id: u8, cells: u32) {
        self.stock[material_id as usize] -= cells as usize;
        self.particle_cells -= cells as usize;
    }

    fn land(&mut self, cargo: Cargo, origin: Cell, step: u64) {
        self.wait_at(cargo, origin, step, DepositSearch::new(origin));
    }

    fn wait_at(&mut self, cargo: Cargo, origin: Cell, step: u64, search: DepositSearch) {
        *self.wait_counts.entry(step).or_default() += 1;
        let count = self.landing_counts.entry(origin).or_default();
        if *count == 0 {
            self.ground.reserve_landing_column(origin);
        }
        *count += 1;
        self.waiting_fixed_revisions.update(None, self.ground.fixed_search_revision(&search));
        self.waiting_search_revisions.update(None, search.observed_changes_revision());
        self.waiting.push(Waiting { cargo, origin, landed: step, last_placement: step, search });
    }

    fn land_or_place(
        &mut self,
        mut cargo: Cargo,
        origin: Cell,
        landed: u64,
        floor_y: i32,
        solid: &impl Fn(Cell) -> bool,
        body_occupied: &impl Fn(Cell) -> bool,
        _slope: &impl Fn(u8) -> u32,
        left: &mut usize,
        emit: &mut impl FnMut(RubbleChange),
    ) {
        let material_id = cargo.material_id;
        // On the world floor no downhill step exists. Pay for the occupancy
        // check and publish immediately when the landing cell is free.
        let floor_supported = !self.ground.finite_floor_support
            || floor_y.checked_sub(1).is_some_and(|support_y| {
                let support = Cell([origin.0[0], support_y, origin.0[2]]);
                solid(support) || body_occupied(support)
            });
        if origin.0[1] == floor_y && floor_supported && *left > 0 {
            *left -= 1;
            if self.ground.material(origin).is_none() && !solid(origin) && !body_occupied(origin)
                && !self.ground.write_reserved(origin)
            {
                self.ground.insert_settled(origin, material_id);
                self.remove_stock(material_id, 1);
                self.deposited_cells_total += 1;
                emit(RubbleChange::Deposited { cell: origin, material_id });
                cargo.cells -= 1;
            }
            if cargo.cells != 0 {
                self.land(cargo, origin, landed);
            }
            return;
        }
        self.land(cargo, origin, landed);
    }

    pub(crate) fn particle_cells(&self) -> usize {
        self.particle_cells
    }

    pub(crate) fn packet_count(&self) -> usize {
        self.flying.items.len() + self.sweeps.items.len() + self.waiting.items.len() + self.returning_cells
    }

    pub(crate) fn has_local_activity(&self, min: Cell, max: Cell) -> bool {
        if self.ground.has_active_in_box(min, max) {
            return true;
        }
        let min_block = min.block().0;
        let max_block = max.block().0;
        if self.flight_cells.occupied_cells_by_block
            .range(
                Cell([min_block[0], i32::MIN, i32::MIN])
                    ..=Cell([max_block[0], i32::MAX, i32::MAX]),
            )
            .any(|(&block, &count)| {
                count > 0
                    && (1..3).all(|axis| (min_block[axis]..=max_block[axis]).contains(&block.0[axis]))
            })
        {
            return true;
        }
        if self.landing_counts
            .range(
                Cell([min.0[0], i32::MIN, i32::MIN])
                    ..=Cell([max.0[0], i32::MAX, i32::MAX]),
            )
            .any(|(&cell, &count)| {
                count > 0 && (1..3).all(|axis| (min.0[axis]..=max.0[axis]).contains(&cell.0[axis]))
            })
        {
            return true;
        }
        self.returning_cells > 0
            && self.returning.items.iter().any(|(batch, _)| batch.intersects_box(min, max))
    }

    pub(crate) fn oldest_packet_wait_steps(&self, step: u64) -> u64 {
        self.wait_counts.first_key_value().map_or(0, |(&landed, _)| step.saturating_sub(landed))
    }

    pub(crate) fn flight_stock(&self) -> &Stock {
        &self.stock
    }

    pub(crate) fn deposited_cells_total(&self) -> usize {
        self.deposited_cells_total
    }

    pub(crate) fn has_pending_history(&self) -> bool {
        let oldest = self.waiting_search_revisions.oldest_or(self.ground.current_search_revision());
        self.ground.has_prunable_search_changes(oldest) || self.ground.has_pending_fixed_changes()
    }

    pub(crate) fn packets(&self, dt: f32) -> impl Iterator<Item = FlightView> + '_ {
        self.flying.items.iter().chain(&self.sweeps.items).map(move |(packet, _)| FlightView {
            position_m: metres(packet.motion.visible_position()),
            velocity_mps: metres(packet.motion.velocity).map(|axis| axis / dt),
            material_id: packet.cargo.material_id,
            cell_count: packet.cargo.cells,
            waiting: false,
            from_return: packet.cargo.from_return,
        }).chain(self.waiting.items.iter().map(|(packet, _)| FlightView {
            position_m: metres(center(packet.origin)),
            velocity_mps: [0.; 3],
            material_id: packet.cargo.material_id,
            cell_count: packet.cargo.cells,
            waiting: true,
            from_return: packet.cargo.from_return,
        })).chain(self.returning.items.iter().flat_map(|(batch, _)| batch.views()))
    }

    pub(crate) fn hash_into(&self, hash: &mut Checksum) {
        hash.bytes(b"rubble/1\n");
        self.ground.hash_into(hash);
        hash.value(&(
            self.flying.items.len(),
            self.flying.digest,
            self.sweeps.items.len(),
            self.sweeps.digest,
            self.prefer_sweep,
            self.waiting.items.len(),
            self.waiting.digest,
            self.returning_cells,
            self.returning.digest,
            self.stock,
            self.deposited_cells_total,
        ));
    }

    pub(crate) fn advance(
        &mut self,
        step: u64,
        floor_y: i32,
        acceleration: [i64; 3],
        solid: impl Fn(Cell) -> bool,
        slope_squared_ppm: impl Fn(u8) -> u32,
        budget: usize,
        emit: impl FnMut(RubbleChange),
    ) -> usize {
        self.advance_with_body_occupancy(step, floor_y, acceleration, solid, |_| false, slope_squared_ppm, budget, emit)
    }

    pub(crate) fn advance_with_body_occupancy(
        &mut self,
        step: u64,
        floor_y: i32,
        acceleration: [i64; 3],
        solid: impl Fn(Cell) -> bool,
        body_occupied: impl Fn(Cell) -> bool,
        slope_squared_ppm: impl Fn(u8) -> u32,
        budget: usize,
        emit: impl FnMut(RubbleChange),
    ) -> usize {
        self.advance_inner(
            step, floor_y, acceleration, solid, body_occupied, None, slope_squared_ppm, budget, emit,
        )
    }

    pub(crate) fn advance_with_floor_columns(
        &mut self,
        step: u64,
        floor_y: i32,
        acceleration: [i64; 3],
        solid: impl Fn(Cell) -> bool,
        body_occupied: impl Fn(Cell) -> bool,
        floor_column: impl Fn(Cell) -> bool,
        slope_squared_ppm: impl Fn(u8) -> u32,
        budget: usize,
        emit: impl FnMut(RubbleChange),
    ) -> usize {
        self.advance_inner(
            step, floor_y, acceleration, solid, body_occupied, Some(&floor_column), slope_squared_ppm, budget, emit,
        )
    }

    fn advance_inner(
        &mut self,
        step: u64,
        floor_y: i32,
        acceleration: [i64; 3],
        solid: impl Fn(Cell) -> bool,
        body_occupied: impl Fn(Cell) -> bool,
        floor_column: Option<&dyn Fn(Cell) -> bool>,
        slope_squared_ppm: impl Fn(u8) -> u32,
        budget: usize,
        mut emit: impl FnMut(RubbleChange),
    ) -> usize {
        self.ground.finite_floor_support = floor_column.is_some();
        let floor_support = |cell: Cell| {
            let Some(floor_column) = floor_column else { return false };
            floor_column(Cell([cell.0[0], 0, cell.0[2]]))
        };
        let ground_solid = |cell: Cell| {
            solid(cell)
                || (floor_y.checked_sub(1) == Some(cell.0[1]) && floor_support(cell))
        };
        let mut left = budget;
        self.ground.begin_runout_cache_slice();
        let oldest = self.waiting_search_revisions.oldest_or(self.ground.current_search_revision());
        if self.ground.has_prunable_search_changes(oldest) && left > 0 {
            let offered = left / 16;
            let mut share = offered;
            self.ground.prune_search_changes_before(oldest, &mut share);
            left -= offered - share;
        }
        if self.ground.has_pending_removals() && left > 0 {
            let offered = (left / 4).max(1);
            let mut share = offered;
            self.ground.advance_terrain_removals(&mut share);
            left -= offered - share;
        }
        let mut deposited_first = false;
        if !self.waiting.items.is_empty() && left > 0 {
            let wait_age = self.oldest_packet_wait_steps(step);
            let offered = if wait_age >= 60 { (left * 2) / 3 } else { left / 3 };
            if offered > 0 {
                let mut share = offered;
                self.advance_deposits(step, floor_y, &ground_solid, &body_occupied, &slope_squared_ppm, &mut share, &mut emit);
                left -= offered - share;
                deposited_first = true;
            }
        }
        if self.returning_cells > 0 && left > 0 {
            let offered = if deposited_first { left / 2 } else { left / 3 }.max(1);
            let mut share = offered;
            self.advance_returns(step, floor_y, &ground_solid, &body_occupied, &slope_squared_ppm, &mut share, &mut emit);
            left -= offered - share;
        }
        let has_packets = self.packet_count() != 0;
        let mut ground_share = if has_packets { left / 3 } else { left };
        let offered = ground_share;
        self.advance_ground(step, floor_y, &ground_solid, &body_occupied, &slope_squared_ppm, &mut ground_share, &mut emit);
        left -= offered - ground_share;

        let mut flight_share = if deposited_first || self.waiting.items.is_empty() { left } else { left.div_ceil(2) };
        let offered = flight_share;
        self.advance_flight(step, floor_y, acceleration, &solid, &ground_solid, &body_occupied, floor_column, &slope_squared_ppm, &mut flight_share, &mut emit);
        left -= offered - flight_share;

        self.advance_deposits(step, floor_y, &ground_solid, &body_occupied, &slope_squared_ppm, &mut left, &mut emit);
        self.advance_flight(step, floor_y, acceleration, &solid, &ground_solid, &body_occupied, floor_column, &slope_squared_ppm, &mut left, &mut emit);
        self.advance_ground(step, floor_y, &ground_solid, &body_occupied, &slope_squared_ppm, &mut left, &mut emit);
        if self.returning_cells > 0 && left > 0 {
            self.advance_returns(step, floor_y, &ground_solid, &body_occupied, &slope_squared_ppm, &mut left, &mut emit);
        }
        let oldest = self.waiting_search_revisions.oldest_or(self.ground.current_search_revision());
        self.ground.prune_search_changes_before(oldest, &mut left);
        if self.ground.has_pending_fixed_changes() {
            let oldest = self.waiting_fixed_revisions.oldest_or(self.ground.fixed_added_revision());
            self.ground.prune_fixed_added_before(oldest);
        }
        self.ground.finite_floor_support = false;
        self.ground.end_runout_cache_slice();
        budget - left
    }

    fn advance_ground(
        &mut self,
        step: u64,
        floor_y: i32,
        solid: &impl Fn(Cell) -> bool,
        body_occupied: &impl Fn(Cell) -> bool,
        slope_squared_ppm: &impl Fn(u8) -> u32,
        left: &mut usize,
        emit: &mut impl FnMut(RubbleChange),
    ) {
        let (flying, flight_cells, stock, particle_cells) =
            (&mut self.flying, &mut self.flight_cells, &mut self.stock, &mut self.particle_cells);
        self.ground.advance(floor_y, solid, body_occupied, slope_squared_ppm, left, |change| match change {
            GroundChange::Moved { from, to, material_id } => emit(RubbleChange::Moved { from, to, material_id }),
            GroundChange::Falling { cell, material_id, cell_count } => {
                stock[material_id as usize] += cell_count as usize;
                *particle_cells += cell_count as usize;
                flight_cells.insert(cell);
                flying.push(InFlight {
                    cargo: Cargo::new(material_id, cell_count),
                    motion: Motion::new(center(cell), [0; 3]),
                    next_step: step + 1,
                });
                for dy in 0..cell_count {
                    emit(RubbleChange::Falling { cell: cell.offset(1, dy as i32), material_id });
                }
            }
        });
    }

    fn advance_flight(
        &mut self,
        step: u64,
        floor_y: i32,
        acceleration: [i64; 3],
        solid: &impl Fn(Cell) -> bool,
        deposit_solid: &impl Fn(Cell) -> bool,
        body_occupied: &impl Fn(Cell) -> bool,
        floor_column: Option<&dyn Fn(Cell) -> bool>,
        slope: &impl Fn(u8) -> u32,
        left: &mut usize,
        emit: &mut impl FnMut(RubbleChange),
    ) {
        while *left > 0 {
            let ready = self.flying.items.front().is_some_and(|(packet, _)| packet.next_step <= step);
            // A long sweep gets another slice without blocking packets due for their first slice.
            let resume = !self.sweeps.items.is_empty() && (!ready || self.prefer_sweep);
            let queued = if resume {
                self.sweeps.pop()
            } else if ready {
                self.flying.pop()
            } else {
                None
            };
            let Some(mut packet) = queued else { break };
            *left -= 1;
            self.prefer_sweep = !resume;
            let current = packet.motion.current_cell();
            let result = packet.motion.advance(floor_y, acceleration, floor_column, |cell| {
                solid(cell) || self.ground.material(cell).is_some()
            });
            let still_flying = matches!(result, Advance::Flying | Advance::Pending);
            let next = packet.motion.current_cell();
            if !still_flying || current != next {
                self.flight_cells.remove(current);
                if still_flying {
                    self.flight_cells.insert(next);
                }
            }
            match result {
                Advance::Flying => {
                    packet.next_step = step + 1;
                    self.flying.push(packet);
                }
                Advance::Pending => self.sweeps.push(packet),
                Advance::Hit(origin) => {
                    #[cfg(any(test, target_arch = "wasm32"))]
                    if let Some(landings) = &mut self.flight_landings {
                        landings.latest = step;
                        if packet.cargo.cells > 1 {
                            landings.latest_multi_cell = step;
                            landings.multi_cell_count += 1;
                        }
                    }
                    self.land_or_place(packet.cargo, origin, step, floor_y, deposit_solid, body_occupied, slope, left, emit);
                }
                Advance::BelowFloor => {
                    let Cargo { cells, material_id, .. } = packet.cargo;
                    self.remove_stock(material_id, cells);
                    emit(RubbleChange::BelowFloor {
                        material_id,
                        cell_count: cells,
                        position_m: metres(packet.motion.position),
                    });
                }
            }
        }
    }

    fn advance_deposits(
        &mut self,
        step: u64,
        floor_y: i32,
        solid: &impl Fn(Cell) -> bool,
        body_occupied: &impl Fn(Cell) -> bool,
        slope: &impl Fn(u8) -> u32,
        left: &mut usize,
        emit: &mut impl FnMut(RubbleChange),
    ) {
        let waiting = self.waiting.items.len();
        for _ in 0..waiting {
            if *left == 0 {
                break;
            }
            let mut packet = self.waiting.pop().unwrap();
            let previous_revision = self.ground.fixed_search_revision(&packet.search);
            let previous_search_revision = packet.search.observed_changes_revision();
            let incoming_cells = packet.cargo.cells;
            // Finish cells in arrival order. A stalled search still yields to
            // later packets; a large queue must not subdivide a single path
            // into hundreds of independently invalidated advances.
            let mut share = (*left).min(2_048);
            let offered = share;
            let origin = packet.origin;
            let material_id = packet.cargo.material_id;
            while packet.cargo.cells != 0 && share != 0 {
                let before = share;
                let result = self.ground.deposit(&mut packet.search, material_id, floor_y, solid, body_occupied,
                    step.saturating_sub(packet.last_placement), slope(material_id), &mut share);
                self.search_work.collect(&mut packet.search);
                if share == before {
                    share -= 1;
                }
                let Some(placement) = result else { break };
                let cell = placement.cell;
                packet.last_placement = step;
                self.deposit_hops_total += placement.hops as usize;
                packet.cargo.cells -= 1;
                self.stock[material_id as usize] -= 1;
                self.particle_cells -= 1;
                self.deposited_cells_total += 1;
                emit(RubbleChange::Deposited { cell, material_id });
                if placement.fallback {
                    emit(RubbleChange::EmergencyDeposit { cell, material_id });
                }
            }
            *left -= offered - share;
            let next_revision = if packet.cargo.cells == 0 { None } else {
                self.ground.fixed_search_revision(&packet.search)
            };
            self.waiting_fixed_revisions.update(previous_revision, next_revision);
            self.waiting_search_revisions.update(previous_search_revision,
                if packet.cargo.cells == 0 { None } else { packet.search.observed_changes_revision() });
            if packet.cargo.cells != 0 {
                if share == 0 && packet.cargo.cells < incoming_cells {
                    self.waiting.push_front(packet);
                } else {
                    self.waiting.push(packet);
                }
            } else {
                self.search_work.completed_packet_age_max =
                    self.search_work.completed_packet_age_max.max(step.saturating_sub(packet.landed));
                let users = self.landing_counts.get_mut(&origin).unwrap();
                *users -= 1;
                if *users == 0 {
                    self.landing_counts.remove(&origin);
                    self.ground.release_landing_column(origin);
                }
                let count = self.wait_counts.get_mut(&packet.landed).unwrap();
                *count -= 1;
                if *count == 0 {
                    self.wait_counts.remove(&packet.landed);
                }
            }
        }
    }
}

// Derived from the positions in the flight and sweep queues.
#[derive(Default)]
struct FlightCells {
    count: BTreeMap<Cell, usize>,
    occupied_cells_by_block: BTreeMap<Cell, usize>,
    footprint: BlockCellSet,
}

impl FlightCells {
    fn insert(&mut self, cell: Cell) {
        let count = self.count.entry(cell).or_default();
        if *count == 0 {
            *self.occupied_cells_by_block.entry(cell.block()).or_default() += 1;
            self.footprint.insert(cell);
        }
        *count += 1;
    }

    fn remove(&mut self, cell: Cell) {
        let count = self.count.get_mut(&cell).unwrap();
        *count -= 1;
        if *count != 0 {
            return;
        }
        self.count.remove(&cell);
        let block = cell.block();
        let cells = self.occupied_cells_by_block.get_mut(&block).unwrap();
        *cells -= 1;
        if *cells == 0 {
            self.occupied_cells_by_block.remove(&block);
            self.footprint.remove_block(block);
        } else {
            self.footprint.remove(&cell);
        }
    }
}

#[derive(Clone, Copy)]
struct Cargo {
    material_id: u8,
    from_return: bool,
    cells: u32,
}

impl Cargo {
    fn new(material_id: u8, cells: u32) -> Self {
        assert!((1..=MAX_PACKET_CELLS).contains(&cells));
        Self { material_id, from_return: false, cells }
    }

    fn hash_into(self, hash: &mut Checksum) {
        // Packet provenance affects the particle projection only.
        hash.bytes(&[self.material_id, self.cells as u8]);
    }
}

struct InFlight {
    cargo: Cargo,
    motion: Motion,
    next_step: u64,
}

struct Waiting {
    cargo: Cargo,
    origin: Cell,
    landed: u64,
    last_placement: u64,
    search: DepositSearch,
}

trait PacketHash {
    fn digest(&self) -> u64;
}

impl PacketHash for InFlight {
    fn digest(&self) -> u64 {
        let mut hash = Checksum::default();
        self.cargo.hash_into(&mut hash);
        self.motion.hash_into(&mut hash);
        hash.bytes(&self.next_step.to_le_bytes());
        hash.raw()
    }
}

impl PacketHash for Waiting {
    fn digest(&self) -> u64 {
        let mut hash = Checksum::default();
        self.cargo.hash_into(&mut hash);
        for axis in self.origin.0 {
            hash.bytes(&axis.to_le_bytes());
        }
        hash.bytes(&self.landed.to_le_bytes());
        hash.bytes(&self.last_placement.to_le_bytes());
        self.search.hash_into(&mut hash);
        hash.raw()
    }
}

struct PacketQueue<T> {
    items: VecDeque<(T, u64)>,
    digest: u64,
    power: u64,
}

impl<T> Default for PacketQueue<T> {
    fn default() -> Self {
        Self { items: VecDeque::new(), digest: 0, power: 1 }
    }
}

impl<T: PacketHash> PacketQueue<T> {
    const BASE: u64 = 0x100000001b3;
    const BASE_INVERSE: u64 = 0xce965057aff6957b;

    fn push_front(&mut self, packet: T) {
        let token = packet.digest();
        self.items.push_front((packet, token));
        self.digest = self.digest.wrapping_add(token.wrapping_mul(self.power));
        self.power = self.power.wrapping_mul(Self::BASE);
    }

    fn push(&mut self, packet: T) {
        let token = packet.digest();
        self.items.push_back((packet, token));
        self.digest = self.digest.wrapping_mul(Self::BASE).wrapping_add(token);
        self.power = self.power.wrapping_mul(Self::BASE);
    }

    fn pop(&mut self) -> Option<T> {
        let (packet, token) = self.items.pop_front()?;
        // Remove the contribution of the front packet from the ordered digest.
        self.power = self.power.wrapping_mul(Self::BASE_INVERSE);
        self.digest = self.digest.wrapping_sub(token.wrapping_mul(self.power));
        Some(packet)
    }
}
