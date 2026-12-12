use super::{Key, water::Water};
pub const SIDE: usize = 512;
pub const SEA: u16 = 24;
const AREA: usize = SIDE * SIDE;

pub struct Hydro {
    pub water: Water,
    // Derived from the authoritative core blocks. No second copy in a snapshot.
    pub solid: Vec<u128>,
    changed: Vec<usize>,
    pub active_since: Option<u32>,
}

impl Hydro {
    pub fn new(sea: u16) -> Self {
        Self {
            water: Water::new(SIDE as u16, sea),
            solid: vec![0; AREA],
            changed: vec![],
            active_since: None,
        }
    }

    pub fn change(&mut self, [bx, by, bz]: Key, old: &[u8], new: &[u8], init: bool) {
        if !(0..32).contains(&bx) || !(0..32).contains(&bz) || !(0..8).contains(&by) {
            return;
        }
        let base = (bx as usize + bz as usize * SIDE) * 16;
        for (i, pair) in new.chunks_exact(2).enumerate() {
            let prev = if old.is_empty() {
                0
            } else {
                u16::from_le_bytes([old[2 * i], old[2 * i + 1]])
            };
            let mut delta = u16::from_le_bytes([pair[0], pair[1]]) ^ prev;
            if delta == 0 {
                continue;
            }
            let layer = 1u128 << (by as usize * 16 + i % 16);
            while delta != 0 {
                let col = base + (i / 16) * SIDE + delta.trailing_zeros() as usize;
                self.solid[col] ^= layer;
                if !init {
                    self.changed.push(col);
                }
                delta &= delta - 1;
            }
        }
    }

    pub fn advance(&mut self, tick: u32, budget: u32) -> Result<u32, String> {
        let volume = self.water.volume() as i128;
        let boundary = self.water.boundary() as i128;
        let mut gaps = Vec::new();
        if tick == 0 {
            self.changed.extend(0..AREA);
        } else {
            self.changed.sort_unstable();
            self.changed.dedup();
        }
        for col in self.changed.drain(..) {
            gaps.clear();
            let mut open = !self.solid[col];
            while open != 0 {
                let bottom = open.trailing_zeros();
                let top = bottom + (open >> bottom).trailing_ones();
                gaps.push((bottom as u16, top as u16));
                if top == 128 {
                    break;
                }
                open &= u128::MAX << top;
            }
            self.water
                .set_column((col % SIDE) as u16, (col / SIDE) as u16, &gaps);
        }
        if tick == 0 {
            self.water.fill_sea();
            return Ok(0);
        }
        let work = self.water.advance(budget);
        if work > budget
            || self.water.volume() as i128 - volume != self.water.boundary() as i128 - boundary
        {
            return Err("water balance or budget violated".into());
        }
        if self.water.pending() == 0 {
            self.active_since = None;
        } else {
            self.active_since.get_or_insert(tick);
        }
        Ok(work)
    }

    pub fn surfaces(&mut self, full: bool) -> Vec<u32> {
        let mut indices = self.water.drain_dirty();
        if full {
            indices.clear();
            indices.extend(0..AREA as u32);
        }
        let mut words = Vec::with_capacity(indices.len() * 5);
        for index in indices {
            let x = (index % SIDE as u32) as u16;
            let z = (index / SIDE as u32) as u16;
            let mask = self.water.wet_mask(x, z);
            words.extend([
                index,
                mask as u32,
                (mask >> 32) as u32,
                (mask >> 64) as u32,
                (mask >> 96) as u32,
            ]);
        }
        words
    }
}
