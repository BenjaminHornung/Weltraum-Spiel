//! Local deviations only. A 0.5 m cell holds 64 gas parts of 1/512 m³.
use crate::{Reader, air::Air, put};
use std::collections::{BTreeSet, VecDeque};

const N: usize = 128 * 32 * 128;
const STRIDE: [u32; 3] = [1, 128, 4096];

#[derive(Default, Clone, Copy)]
struct Cell {
    value: [u32; 3],
    remainder: [u8; 3],
    fraction: [u16; 3],
    queued: bool,
    dirty: bool,
    last: u32,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn corner_and_sealed_wall() {
        let mut map = Air::new(128, 32, 128);
        let source = 48 + 128 * 10 + 4096 * 52;
        for z in 48..=54 {
            for y in 6..=14 {
                map.set_solid(49, y, z, u64::MAX);
            }
        }
        let mut gas = Gas::new();
        gas.source(source, 60000, 0);
        let target = source + 2 + 4096 * 2;
        for t in 1..=4 {
            gas.advance(&map, t, 8192);
            assert_eq!(gas.cells[target as usize].value[0], 0);
        }
        for t in 5..=120 {
            gas.advance(&map, t, 8192);
        }
        assert!(gas.cells[target as usize].value[0] > 0);
    }
    #[test]
    fn round_front_returns_and_resume_keeps_balance() {
        let map = Air::new(128, 32, 128);
        let mut gas = Gas::new();
        let i = 41 + 128 * 16 + 4096 * 52;
        gas.source(i, 2000, 53);
        gas.blast(i, 6, 1);
        assert_eq!(gas.advance(&map, 1, 512), 512);
        let mut bytes = Vec::new();
        gas.save(&mut bytes);
        let mut other = Gas::new();
        other.load(&mut Reader(&bytes), 1).unwrap();
        for t in 2..400 {
            for g in [&mut gas, &mut other] {
                assert!(g.advance(&map, t, 8192) <= 8192);
                for k in 0..3 {
                    assert_eq!(
                        g.totals[1][k],
                        g.totals[0][k] + g.totals[2][k] + g.totals[3][k]
                    );
                }
                if t == 2 {
                    assert_eq!(g.cells[i as usize].value[0], 0);
                    assert!(g.cells[(i + 4 + 4 * 4096) as usize].value[2] > 0);
                    assert_eq!(g.cells[(i + 5 + 5 * 4096) as usize].value[2], 0);
                }
            }
        }
        let mut a = vec![];
        let mut b = vec![];
        gas.save(&mut a);
        other.save(&mut b);
        assert_eq!(a, b);
        assert!(gas.cells[i as usize].value[2] < 5);
    }
}

fn coords(i: u32) -> [u16; 3] {
    [(i % 128) as u16, ((i / 128) % 32) as u16, (i / 4096) as u16]
}
fn neighbor(i: u32, d: usize) -> u32 {
    if d % 2 == 0 {
        i - STRIDE[d / 2]
    } else {
        i + STRIDE[d / 2]
    }
}

// One connected wave with a shared reserve for displaced smoke. Only
// locations reached via open faces are eligible to receive that reserve.
#[derive(Default)]
struct Wave {
    origin: u32,
    radius: u32,
    start: u32,
    front: BTreeSet<(u32, u32)>,
    visited: BTreeSet<u32>,
    reserve: u64,
}

pub struct Gas {
    cells: Vec<Cell>,
    active: VecDeque<u32>,
    dirty: Vec<u32>,
    waves: VecDeque<Wave>,
    // Live, source, decay, boundary. Live includes smoke in transit.
    pub totals: [[u64; 3]; 4],
}

impl Gas {
    pub fn new() -> Self {
        Self {
            cells: vec![Cell::default(); N],
            active: VecDeque::new(),
            dirty: Vec::new(),
            waves: VecDeque::new(),
            totals: [[0; 3]; 4],
        }
    }
    fn mark(&mut self, i: u32) {
        let c = &mut self.cells[i as usize];
        if !c.queued {
            self.active.push_back(i);
            c.queued = true;
        }
        if !c.dirty {
            self.dirty.push(i);
            c.dirty = true;
        }
    }
    pub fn source(&mut self, i: u32, smoke: u32, dust: u32) {
        for (k, v) in [smoke, dust].into_iter().enumerate() {
            self.cells[i as usize].value[k] += v;
            self.totals[0][k] += u64::from(v);
            self.totals[1][k] += u64::from(v);
        }
        self.mark(i);
    }
    pub fn blast(&mut self, origin: u32, radius: u32, start: u32) {
        self.waves.push_back(Wave {
            origin,
            radius,
            start,
            front: BTreeSet::from([(0, origin)]),
            visited: BTreeSet::from([origin]),
            reserve: 0,
        });
    }
    fn expand(&mut self, map: &Air) {
        let w = self.waves.front_mut().unwrap();
        let (r2, i) = w.front.pop_first().unwrap();
        let inside = r2 <= w.radius * w.radius;
        let cell = &mut self.cells[i as usize];
        if inside {
            w.reserve += u64::from(cell.value[0]);
            cell.value[0] = 0;
            let fill = 64 - cell.value[2];
            cell.value[2] = 64;
            self.totals[0][2] += u64::from(fill);
            self.totals[1][2] += u64::from(fill);
        } else {
            // Spread smoke across multiple shells at 1/32 of cell volume.
            let take = w.reserve.min(u64::from(2u32.saturating_sub(cell.value[0])));
            w.reserve -= take;
            cell.value[0] += take as u32;
        }
        if inside || w.reserve != 0 {
            let links = map.links(i as usize);
            let origin = coords(w.origin);
            for d in 0..6 {
                if links & (1 << d) == 0 {
                    continue;
                }
                let j = neighbor(i, d);
                if w.visited.insert(j) {
                    let [x, y, z] = coords(j);
                    let sq = |a: u16, b: u16| u32::from(a.abs_diff(b)).pow(2);
                    let distance = sq(x, origin[0]) + sq(y, origin[1]) + sq(z, origin[2]);
                    if distance <= (w.radius + 6).pow(2) {
                        w.front.insert((distance, j));
                    }
                }
            }
        }
        // In a sealed cavity excess smoke cannot leave. Restore it to the
        // origin before the next flow pass, including it in the ledger once.
        let done = w.front.is_empty()
            || (w.reserve == 0 && w.front.first().unwrap().0 > w.radius * w.radius);
        if done {
            let w = self.waves.pop_front().unwrap();
            if w.reserve != 0 {
                self.cells[w.origin as usize].value[0] += u32::try_from(w.reserve).unwrap();
                self.mark(w.origin);
            }
        }
        self.mark(i);
    }
    fn transport(&mut self, map: &Air, tick: u32) {
        let i = self.active.pop_front().unwrap();
        let [x, y, z] = coords(i);
        let [vx, vz] = map.wind(x, y, z);
        let links = map.links(i as usize);
        let old = self.cells[i as usize].value;
        let mut left = old;
        for n in 0..6 {
            let d = (n + tick as usize % 6) % 6;
            let border =
                [x == 0, x == 127, false, y == 31, z == 0, z == 127][d] && map.outdoor(i as usize);
            if !border && links & (1 << d) == 0 {
                continue;
            }
            let j = if border { 0 } else { neighbor(i, d) };
            let other = if border {
                [0; 3]
            } else {
                self.cells[j as usize].value
            };
            let speed = [-vx, vx, 0, 0, -vz, vz][d].max(0) as u64;
            for k in 0..3 {
                let fraction = &mut self.cells[i as usize].fraction[k];
                let flux = u64::from(old[k].saturating_sub(other[k])) * 250
                    + u64::from(old[k]) * speed
                    + u64::from(*fraction);
                *fraction = (flux % 3000) as u16;
                let mut amount = (flux / 3000).min(u64::from(left[k].saturating_sub(1))) as u32;
                if k == 2 {
                    amount = amount.min(64 - other[k]);
                }
                if k == 0 && other[2] != 0 {
                    amount = amount
                        .min(64 - other[2])
                        .min((64 - other[2]).saturating_sub(other[0]));
                }
                if amount == 0 {
                    continue;
                }
                left[k] -= amount;
                if border {
                    self.totals[3][k] += u64::from(amount);
                    self.totals[0][k] -= u64::from(amount);
                } else {
                    self.cells[j as usize].value[k] += amount;
                    self.mark(j);
                }
            }
        }
        let cell = &mut self.cells[i as usize];
        let elapsed = if cell.last == 0 {
            1
        } else {
            tick.saturating_sub(cell.last).max(1)
        };
        cell.last = tick;
        for k in 0..3 {
            let value = u64::from(left[k]) * u64::from(elapsed) + u64::from(cell.remainder[k]);
            let divisor = [180, 76, 55][k];
            let loss = (value / divisor).min(u64::from(left[k]));
            left[k] -= loss as u32;
            cell.remainder[k] = if left[k] == 0 {
                0
            } else {
                (value % divisor) as u8
            };
            self.totals[0][k] -= loss;
            self.totals[2][k] += loss;
        }
        cell.value = left;
        cell.queued = false;
        if left != old && !cell.dirty {
            cell.dirty = true;
            self.dirty.push(i);
        }
        if left != [0; 3] {
            cell.queued = true;
            self.active.push_back(i);
        } else {
            cell.last = 0;
            cell.fraction = [0; 3];
        }
    }
    pub fn advance(&mut self, map: &Air, tick: u32, budget: u32) -> u32 {
        let mut work = 0;
        while !self.waves.is_empty() && work + 8 <= budget {
            self.expand(map);
            work += 8;
        }
        let count = self.active.len().min(((budget - work) / 8) as usize);
        for _ in 0..count {
            self.transport(map, tick);
            work += 8;
        }
        work
    }
    pub fn pending(&self) -> usize {
        self.active.len() + self.waves.iter().map(|w| w.front.len()).sum::<usize>()
    }
    pub fn age(&self, tick: u32) -> u32 {
        self.waves
            .front()
            .map_or(0, |w| tick.saturating_sub(w.start))
    }
    pub fn changes(&mut self) -> Vec<u32> {
        let mut out = Vec::with_capacity(self.dirty.len() * 2);
        for i in self.dirty.drain(..) {
            let c = &mut self.cells[i as usize];
            c.dirty = false;
            let [s, d, g] = c.value;
            out.extend([
                i,
                (s.min(32) * 255 / 32) | ((d.min(32) * 255 / 32) << 8) | ((g * 255 / 64) << 16),
            ]);
        }
        out
    }
    pub fn save(&self, out: &mut Vec<u8>) {
        for v in self.totals.iter().flatten() {
            out.extend(v.to_le_bytes());
        }
        put(out, self.active.len() as u32);
        for &i in &self.active {
            put(out, i);
            let cell = self.cells[i as usize];
            for v in cell.value {
                put(out, v);
            }
            out.extend(cell.remainder);
            put(out, cell.last);
            for f in cell.fraction {
                out.extend(f.to_le_bytes());
            }
        }
        put(out, self.waves.len() as u32);
        for w in &self.waves {
            for n in [w.origin, w.radius, w.start] {
                put(out, n);
            }
            out.extend(w.reserve.to_le_bytes());
            put(out, w.visited.len() as u32);
            for &i in &w.visited {
                put(out, i);
            }
            put(out, w.front.len() as u32);
            for &(d, i) in &w.front {
                put(out, d);
                put(out, i);
            }
        }
    }
    pub fn load(&mut self, r: &mut Reader<'_>, tick: u32) -> Result<(), String> {
        fn num(r: &mut Reader<'_>) -> Result<u64, String> {
            Ok(u64::from_le_bytes(
                r.0.split_off(..8)
                    .ok_or("short gas ledger")?
                    .try_into()
                    .unwrap(),
            ))
        }
        fn index(r: &mut Reader<'_>) -> Result<u32, String> {
            let i = r.number()?;
            if i >= N as u32 {
                return Err("invalid aerosol index".into());
            }
            Ok(i)
        }
        for v in self.totals.iter_mut().flatten() {
            *v = num(r)?;
        }
        let mut sum = [0u64; 3];
        for _ in 0..r.number()? {
            let i = index(r)?;
            let cell = &mut self.cells[i as usize];
            if cell.queued {
                return Err("duplicate aerosol cell".into());
            }
            for (k, v) in cell.value.iter_mut().enumerate() {
                *v = r.number()?;
                sum[k] += u64::from(*v);
            }
            cell.remainder =
                r.0.split_off(..3)
                    .ok_or("short aerosol cell")?
                    .try_into()
                    .unwrap();
            cell.last = r.number()?;
            if cell.last > tick {
                return Err("future gas step".into());
            }
            for f in &mut cell.fraction {
                *f = u16::from_le_bytes(
                    r.0.split_off(..2)
                        .ok_or("short aerosol transfer")?
                        .try_into()
                        .unwrap(),
                );
            }
            if cell.value[2] > 64 || cell.fraction.iter().any(|&v| v >= 3000) {
                return Err("gas over capacity".into());
            }
            self.mark(i);
        }
        for _ in 0..r.number()? {
            let mut w = Wave {
                origin: index(r)?,
                radius: r.number()?,
                start: r.number()?,
                reserve: num(r)?,
                ..Wave::default()
            };
            if w.start > tick + u32::from(tick < u32::MAX) || w.radius > 32 {
                return Err("invalid pulse".into());
            }
            sum[0] = sum[0]
                .checked_add(w.reserve)
                .ok_or("invalid smoke reserve")?;
            for _ in 0..r.number()? {
                w.visited.insert(index(r)?);
            }
            for _ in 0..r.number()? {
                w.front.insert((r.number()?, index(r)?));
            }
            if w.front.is_empty() {
                return Err("empty gas front".into());
            }
            self.waves.push_back(w);
        }
        if sum != self.totals[0]
            || (0..3).any(|k| {
                sum[k]
                    .checked_add(self.totals[2][k])
                    .and_then(|n| n.checked_add(self.totals[3][k]))
                    != Some(self.totals[1][k])
            })
        {
            return Err("invalid gas balance".into());
        }
        Ok(())
    }
}
