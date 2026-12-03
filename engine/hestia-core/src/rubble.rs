use std::collections::{BTreeMap, VecDeque};

use crate::checksum::Checksum;
use crate::material::COUNT;
use crate::structure::{BlockCellSet, Cell};

mod flight;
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

#[cfg(target_arch = "wasm32")]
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
    BelowFloor { material_id: u8, cell_count: u32, position_m: [f32; 3] },
}

pub(crate) fn fixed_acceleration(gravity_mps2: [f32; 3], dt: f32) -> [i64; 3] {
    fixed_units(gravity_mps2, f64::from(dt).powi(2))
}

type Stock = [usize; COUNT];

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
    searches: BTreeMap<Cell, SearchSlot>,
    search_digest: u64,
    stock: Stock,
    particle_cells: usize,
    deposited_cells_total: usize,
    #[cfg(target_arch = "wasm32")]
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
        *self.wait_counts.entry(step).or_default() += 1;
        let search = self.searches.entry(origin).or_insert_with(|| {
            let search = SearchSlot::new(origin);
            self.search_digest ^= search.digest;
            self.ground.reserve_landing_column(origin);
            search
        });
        search.users += 1;
        self.waiting.push(Waiting { cargo, origin, landed: step });
    }

    fn land_or_place(
        &mut self,
        mut cargo: Cargo,
        origin: Cell,
        landed: u64,
        floor_y: i32,
        solid: &impl Fn(Cell) -> bool,
        body_occupied: &impl Fn(Cell) -> bool,
        left: &mut usize,
        emit: &mut impl FnMut(RubbleChange),
    ) {
        let material_id = cargo.material_id;
        if self.ground.try_place_supported(origin, material_id, floor_y, solid, body_occupied, left) {
            cargo.cells -= 1;
            self.remove_stock(material_id, 1);
            self.deposited_cells_total += 1;
            emit(RubbleChange::Deposited { cell: origin, material_id });
        }
        if cargo.cells != 0 {
            self.land(cargo, origin, landed);
        }
    }

    pub(crate) fn particle_cells(&self) -> usize {
        self.particle_cells
    }

    pub(crate) fn packet_count(&self) -> usize {
        self.flying.items.len() + self.sweeps.items.len() + self.waiting.items.len() + self.returning_cells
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
            self.search_digest,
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
        mut emit: impl FnMut(RubbleChange),
    ) -> usize {
        let mut left = budget;
        if self.ground.has_pending_removals() && left > 0 {
            let offered = (left / 4).max(1);
            let mut share = offered;
            self.ground.advance_terrain_removals(&mut share);
            left -= offered - share;
        }
        if self.returning_cells > 0 && left > 0 {
            let offered = (left / 3).max(1);
            let mut share = offered;
            self.advance_returns(step, floor_y, &solid, &body_occupied, &mut share, &mut emit);
            left -= offered - share;
        }
        let has_packets = self.packet_count() != 0;
        let mut ground_share = if has_packets { left / 3 } else { left };
        let offered = ground_share;
        self.advance_ground(step, floor_y, &solid, &body_occupied, &slope_squared_ppm, &mut ground_share, &mut emit);
        left -= offered - ground_share;

        let mut flight_share = if self.waiting.items.is_empty() { left } else { left.div_ceil(2) };
        let offered = flight_share;
        self.advance_flight(step, floor_y, acceleration, &solid, &body_occupied, &mut flight_share, &mut emit);
        left -= offered - flight_share;

        self.advance_deposits(floor_y, &solid, &body_occupied, &mut left, &mut emit);
        self.advance_flight(step, floor_y, acceleration, &solid, &body_occupied, &mut left, &mut emit);
        self.advance_ground(step, floor_y, &solid, &body_occupied, &slope_squared_ppm, &mut left, &mut emit);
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
            GroundChange::Falling { cell, material_id } => {
                stock[material_id as usize] += 1;
                *particle_cells += 1;
                flight_cells.insert(cell);
                flying.push(InFlight {
                    cargo: Cargo::new(material_id, 1),
                    motion: Motion::new(center(cell), [0; 3]),
                    next_step: step + 1,
                });
                emit(RubbleChange::Falling { cell, material_id });
            }
        });
    }

    fn advance_flight(
        &mut self,
        step: u64,
        floor_y: i32,
        acceleration: [i64; 3],
        solid: &impl Fn(Cell) -> bool,
        body_occupied: &impl Fn(Cell) -> bool,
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
            let result = packet.motion.advance(floor_y, acceleration, |cell| {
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
                    #[cfg(target_arch = "wasm32")]
                    if let Some(landings) = &mut self.flight_landings {
                        landings.latest = step;
                        if packet.cargo.cells > 1 {
                            landings.latest_multi_cell = step;
                            landings.multi_cell_count += 1;
                        }
                    }
                    self.land_or_place(packet.cargo, origin, step, floor_y, solid, body_occupied, left, emit);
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
        floor_y: i32,
        solid: &impl Fn(Cell) -> bool,
        body_occupied: &impl Fn(Cell) -> bool,
        left: &mut usize,
        emit: &mut impl FnMut(RubbleChange),
    ) {
        let waiting = self.waiting.items.len();
        for slots in (1..=waiting).rev() {
            if *left == 0 {
                break;
            }
            let mut packet = self.waiting.pop().unwrap();
            let mut share = (*left).min((*left / slots).max(MAX_PACKET_CELLS as usize));
            let offered = share;
            let origin = packet.origin;
            let material_id = packet.cargo.material_id;
            let slot = self.searches.get_mut(&origin).unwrap();
            self.search_digest ^= slot.digest;
            while packet.cargo.cells != 0 && share != 0 {
                let before = share;
                let result = self.ground.deposit(&mut slot.walk, material_id, floor_y, solid, body_occupied, &mut share);
                if share == before {
                    share -= 1;
                }
                let Some(cell) = result else { break };
                packet.cargo.cells -= 1;
                self.stock[material_id as usize] -= 1;
                self.particle_cells -= 1;
                self.deposited_cells_total += 1;
                emit(RubbleChange::Deposited { cell, material_id });
            }
            *left -= offered - share;
            if packet.cargo.cells != 0 {
                self.waiting.push(packet);
            } else {
                slot.users -= 1;
                let count = self.wait_counts.get_mut(&packet.landed).unwrap();
                *count -= 1;
                if *count == 0 {
                    self.wait_counts.remove(&packet.landed);
                }
            }
            if slot.users == 0 {
                self.searches.remove(&origin);
                self.ground.release_landing_column(origin);
            } else {
                slot.digest = search_digest(&slot.walk);
                self.search_digest ^= slot.digest;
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
}

struct SearchSlot {
    walk: DepositSearch,
    users: usize,
    digest: u64,
}

impl SearchSlot {
    fn new(origin: Cell) -> Self {
        let walk = DepositSearch::new(origin);
        Self { digest: search_digest(&walk), walk, users: 0 }
    }
}

fn search_digest(search: &DepositSearch) -> u64 {
    let mut hash = Checksum::default();
    search.hash_into(&mut hash);
    hash.raw()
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
