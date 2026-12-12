use crate::{Key, Reader, air::Air, data, put};
pub struct Atmos {
    pub gas: crate::gas::Gas,
    pub map: Air,
    pub since: Option<u32>,
    pub publish: bool,
    pub work: u32,
}

impl Atmos {
    pub fn new() -> Self {
        Self {
            map: Air::new(128, 32, 128),
            gas: crate::gas::Gas::new(),
            since: None,
            publish: false,
            work: 0,
        }
    }
    pub fn change(&mut self, [bx, by, bz]: Key, bytes: &[u8]) {
        if !(0..32).contains(&bx) || !(0..8).contains(&by) || !(0..32).contains(&bz) {
            return;
        }
        for z in 0..4usize {
            for y in 0..4usize {
                let mut cells = [0u64; 4];
                for dz in 0..4 {
                    for dy in 0..4 {
                        let b = 2 * ((4 * z + dz) * 16 + 4 * y + dy);
                        let row = u16::from_le_bytes([bytes[b], bytes[b + 1]]);
                        for (dx, cell) in cells.iter_mut().enumerate() {
                            *cell |= u64::from((row >> (4 * dx)) & 15) << (4 * dy + 16 * dz);
                        }
                    }
                }
                for (x, cell) in cells.into_iter().enumerate() {
                    let removed = self.map.set_solid(
                        bx as u16 * 4 + x as u16,
                        by as u16 * 4 + y as u16,
                        bz as u16 * 4 + z as u16,
                        cell,
                    );
                    if removed > 0 {
                        let index = (4 * bx as u32 + x as u32)
                            + 128 * (4 * by as u32 + y as u32)
                            + 4096 * (4 * bz as u32 + z as u32);
                        self.gas.source(index, 0, removed);
                    }
                }
            }
        }
    }
    pub fn advance(&mut self, tick: u32, w: [i32; 8]) -> u32 {
        if tick == 0 {
            self.map.set_wind(w[4], w[5]);
            self.map.advance(u32::MAX);
            for _ in 0..60 {
                self.map.advance(0);
            }
            self.publish = true;
            return 0;
        }
        // Keep the forcing constant within each solved map. When several
        // changes arrive, the next map starts with the latest completed tick.
        if self.map.pending() == 0 && tick % 60 == 0 {
            self.map.set_wind(w[4], w[5]);
        }
        self.work = self.map.advance(16384);
        self.work += self.gas.advance(&self.map, tick, 8192);
        self.publish = self.map.map_ready();
        if self.map.pending() == 0 {
            self.since = None;
        } else {
            self.since.get_or_insert(tick);
        }
        self.work
    }
    pub fn save(&self, out: &mut Vec<u8>) {
        put(out, self.since.unwrap_or(0));
        data(out, &self.map.save());
        self.gas.save(out);
    }
    pub fn load(&mut self, r: &mut Reader<'_>, tick: u32) -> Result<(), String> {
        let since = r.number()?;
        if since > tick {
            return Err("invalid air age".into());
        }
        self.since = (since != 0).then_some(since);
        let len = r.number()? as usize;
        let bytes = r.0.split_off(..len).ok_or("truncated air")?;
        if bytes.get(4..10) != Some(&[128, 0, 32, 0, 128, 0]) {
            return Err("wrong air extent".into());
        }
        self.map = Air::load(bytes)?;
        self.gas.load(r, tick)?;
        self.publish = true;
        Ok(())
    }
}
