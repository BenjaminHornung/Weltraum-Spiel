use crate::retirement::RubbleReturn;
use crate::structure::{Cell, Voxel};

use super::{Cargo, Checksum, Motion, PacketHash, PacketQueue, Rubble, RubbleChange, Stock, center, fixed_position, metres};

#[derive(Default)]
pub(crate) struct ReturnBatch {
    entries: PacketQueue<ReturnPacket>,
    stock: Stock,
}

impl ReturnBatch {
    pub(crate) fn push(&mut self, remnant: RubbleReturn) {
        let packet = match remnant {
            RubbleReturn::Fall { material_id, position_m } => ReturnPacket::Fall {
                material_id, position: fixed_position(position_m),
            },
            RubbleReturn::Deposit(voxel) => ReturnPacket::Deposit(voxel),
        };
        self.stock[packet.material_id() as usize] += 1;
        self.entries.push(packet);
    }

    pub(crate) fn len(&self) -> usize {
        self.entries.items.len()
    }

    pub(crate) fn stock(&self) -> crate::material::Stock {
        crate::material::Stock::from_counts(self.stock)
    }

    pub(crate) fn hash_into(&self, hash: &mut Checksum) {
        hash.value(&(self.len(), self.entries.digest, self.stock));
    }
}

#[derive(Clone, Copy, serde::Serialize)]
enum ReturnPacket {
    Fall { material_id: u8, position: [i64; 3] },
    Deposit(Voxel),
}

impl ReturnPacket {
    fn material_id(self) -> u8 {
        match self {
            Self::Fall { material_id, .. } => material_id,
            Self::Deposit(voxel) => voxel.material_id,
        }
    }
}

impl PacketHash for ReturnPacket {
    fn digest(&self) -> u64 {
        let mut hash = Checksum::default();
        hash.value(self);
        hash.raw()
    }
}

pub(super) struct Returning {
    entries: PacketQueue<ReturnPacket>,
    step: u64,
}

impl Returning {
    pub(super) fn intersects_box(&self, min: Cell, max: Cell) -> bool {
        self.entries.items.iter().any(|&(remnant, _)| {
            let cell = match remnant {
                ReturnPacket::Fall { position, .. } => Motion::new(position, [0; 3]).current_cell(),
                ReturnPacket::Deposit(voxel) => voxel.cell,
            };
            (0..3).all(|axis| (min.0[axis]..=max.0[axis]).contains(&cell.0[axis]))
        })
    }

    pub(super) fn views(&self) -> impl Iterator<Item = super::FlightView> + '_ {
        self.entries.items.iter().map(|&(remnant, _)| super::FlightView {
            position_m: match remnant {
                ReturnPacket::Fall { position, .. } => metres(position),
                ReturnPacket::Deposit(voxel) => metres(center(voxel.cell)),
            },
            velocity_mps: [0.; 3],
            material_id: remnant.material_id(),
            cell_count: 1,
            waiting: true,
            from_return: true,
        })
    }
}

impl PacketHash for Returning {
    fn digest(&self) -> u64 {
        let mut hash = Checksum::default();
        hash.value(&(self.step, self.entries.items.len(), self.entries.digest));
        hash.raw()
    }
}

impl Rubble {
    pub(crate) fn accept_return_batch(&mut self, batch: ReturnBatch, step: u64) {
        let count = batch.len();
        if count == 0 {
            return;
        }
        for (total, added) in self.stock.iter_mut().zip(batch.stock) {
            *total += added;
        }
        self.particle_cells += count;
        self.returning_cells += count;
        *self.wait_counts.entry(step).or_default() += count;
        self.returning.push(Returning { entries: batch.entries, step });
    }

    pub(super) fn advance_returns(
        &mut self,
        step: u64,
        floor_y: i32,
        solid: &impl Fn(Cell) -> bool,
        body_occupied: &impl Fn(Cell) -> bool,
        slope: &impl Fn(u8) -> u32,
        budget: &mut usize,
        emit: &mut impl FnMut(RubbleChange),
    ) {
        while *budget > 0 {
            let Some(mut pending) = self.returning.pop() else { break };
            *budget -= 1;
            let remnant = pending.entries.pop().unwrap();
            let cargo = Cargo { from_return: true, ..Cargo::new(remnant.material_id(), 1) };
            self.returning_cells -= 1;
            let waiting = self.wait_counts.get_mut(&pending.step).unwrap();
            *waiting -= 1;
            if *waiting == 0 {
                self.wait_counts.remove(&pending.step);
            }
            match remnant {
                ReturnPacket::Fall { position, .. } => {
                    self.push_flight(cargo, Motion::new(position, [0; 3]), step);
                }
                ReturnPacket::Deposit(voxel) => {
                    self.land_or_place(cargo, voxel.cell, pending.step, floor_y, solid, body_occupied, slope, budget, emit);
                }
            }
            if !pending.entries.items.is_empty() {
                self.returning.push(pending);
            }
        }
    }
}
