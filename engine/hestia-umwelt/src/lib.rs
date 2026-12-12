pub mod air;
mod atmos;
mod climate;
pub mod commands;
mod gas;
mod hydro;
mod rain;
pub mod rays;
pub mod water;
pub mod weather;
use hydro::Hydro;
use std::collections::{BTreeMap, VecDeque};
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

pub const CELL: u32 = 16_711_680;
const MAGIC: &[u8; 8] = b"HENV0005";
const BUDGET: u32 = 65_536;
type Key = [i32; 3];

struct Block {
    bits_hash: u64,
    material_hash: u64,
    bits: Vec<u8>,
    material: Vec<u8>,
}

struct Change {
    tick: u32,
    key: Key,
    bytes: Vec<u8>,
}

fn digest(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf29ce484222325, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(0x100000001b3)
    })
}

fn put(out: &mut Vec<u8>, value: u32) {
    out.extend(value.to_le_bytes());
}

fn write_key(out: &mut Vec<u8>, key: Key) {
    for coord in key {
        out.extend(coord.to_le_bytes());
    }
}

fn data(out: &mut Vec<u8>, bytes: &[u8]) {
    put(out, bytes.len() as u32);
    out.extend_from_slice(bytes);
}

struct Reader<'a>(&'a [u8]);

impl Reader<'_> {
    fn number(&mut self) -> Result<u32, String> {
        let (word, rest) = self.0.split_first_chunk().ok_or("truncated integer")?;
        self.0 = rest;
        Ok(u32::from_le_bytes(*word))
    }

    fn key(&mut self) -> Result<Key, String> {
        Ok([
            self.number()? as i32,
            self.number()? as i32,
            self.number()? as i32,
        ])
    }

    fn bytes(&mut self, sizes: &[usize]) -> Result<Vec<u8>, String> {
        let n = self.number()? as usize;
        if !sizes.contains(&n) {
            return Err("invalid block length".into());
        }
        Ok(self.0.split_off(..n).ok_or("truncated block")?.to_vec())
    }
}

/// A single 64 m domain. The only clock is the completed core tick.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen)]
pub struct Environment {
    site: u32,
    seed: u32,
    tick: Option<u32>,
    blocks: BTreeMap<Key, Block>,
    pending: VecDeque<Change>,
    occupied: u32,
    work: u32,
    hydro: Option<Hydro>,
    water_work: u32,
    climate: climate::Climate,
    air: atmos::Atmos,
    rain: rain::Rain,
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen)]
impl Environment {
    #[cfg_attr(target_arch = "wasm32", wasm_bindgen(constructor))]
    pub fn new(site: u32, seed: u32) -> Self {
        Self {
            site,
            seed,
            tick: None,
            blocks: BTreeMap::new(),
            pending: VecDeque::new(),
            occupied: 0,
            work: 0,
            hydro: Some(Hydro::new(if site == 1 { hydro::SEA } else { 0 })),
            rain: rain::Rain::new(),
            water_work: 0,
            climate: climate::Climate::new(seed, site),
            air: atmos::Atmos::new(),
        }
    }

    pub fn configure_weather(
        &mut self,
        start_seconds: u32,
        speed: u32,
        profile: u32,
    ) -> Result<(), String> {
        if self.tick.is_some() {
            return Err("clock already started".into());
        }
        self.climate.configure(start_seconds, speed, profile)
    }
    pub fn weather_command(&mut self, values: &[i64]) -> Result<(), String> {
        if self.tick.is_some_and(|t| {
            values
                .get(1)
                .is_some_and(|&start| start <= self.climate.time(t))
        }) {
            return Err("retroactive weather command".into());
        }
        self.climate.insert(values)
    }
    pub fn weather(&self) -> Vec<i32> {
        self.climate.local.to_vec()
    }
    pub fn weather_tick(&self) -> i64 {
        self.climate.time(self.tick.unwrap_or(0))
    }
    pub fn clouds(&self) -> Vec<i32> {
        self.climate.clouds()
    }

    pub fn step(
        &mut self,
        tick: u32,
        keys: &[i32],
        bits: &[u8],
        materials: &[i32],
        offsets: &[u32],
        values: &[u8],
    ) -> Result<(), String> {
        if self.tick.map_or(Some(0), |t| t.checked_add(1)) != Some(tick) {
            return Err("out-of-order core tick".into());
        }
        if keys.len() % 3 != 0
            || bits.len() != keys.len() / 3 * 512
            || materials.len() % 3 != 0
            || (!materials.is_empty()
                && (offsets.len() != materials.len() / 3 + 1 || offsets[0] != 0))
            || (materials.is_empty() && !(offsets.is_empty() || offsets == [0]))
            || offsets.last().copied().unwrap_or_default() as usize != values.len()
            || offsets
                .windows(2)
                .any(|p| !matches!(p[1].checked_sub(p[0]), Some(1 | 4096)))
        {
            return Err("invalid core block data".into());
        }
        self.work = self.climate.advance(tick, false)?;
        for (k, bytes) in keys.chunks_exact(3).zip(bits.chunks_exact(512)) {
            self.pending.push_back(Change {
                tick,
                key: k.try_into().unwrap(),
                bytes: bytes.to_vec(),
            });
        }
        for (k, p) in materials.chunks_exact(3).zip(offsets.windows(2)) {
            self.pending.push_back(Change {
                tick,
                key: k.try_into().unwrap(),
                bytes: values[p[0] as usize..p[1] as usize].to_vec(),
            });
        }
        // Reserve flow and air visits before accepting the next block.
        // A dry desert samples 16 surface columns per tick, eight units each.
        let dust = self.site == 2 && tick != 0 && self.climate.local[2] == 0;
        let edits = BUDGET - 8192 - 16384 - 8192 - 16384 - if dust { 128 } else { 0 };
        while let Some(item) = self.pending.front() {
            let mut cost = item.bytes.len() as u32;
            if self.hydro.is_some() && cost == 512 {
                cost += 4 * 256;
            }
            if tick != 0 && self.work + cost > edits {
                break;
            }
            let Change { key, bytes, .. } = self.pending.pop_front().unwrap();
            self.work += cost;
            if bytes.len() == 512 {
                self.air.change(key, &bytes);
                if let Some(h) = &mut self.hydro {
                    let old = self.blocks.get(&key).map_or(&[][..], |b| b.bits.as_slice());
                    h.change(key, old, &bytes, tick == 0);
                }
                if let Some(old) = self.blocks.get(&key) {
                    self.occupied -= count(&old.bits);
                }
                let filled = count(&bytes);
                self.occupied += filled;
                if filled == 0 {
                    self.blocks.remove(&key);
                } else {
                    let block = self.blocks.entry(key).or_insert_with(|| Block {
                        bits_hash: 0,
                        material_hash: digest(&[]),
                        bits: vec![],
                        material: vec![],
                    });
                    block.bits_hash = digest(&bytes);
                    block.bits = bytes;
                }
            } else if let Some(block) = self.blocks.get_mut(&key) {
                block.material_hash = digest(&bytes);
                block.material = bytes;
            }
        }
        if let Some(h) = &mut self.hydro {
            self.water_work = h.advance(tick, 8_192.min(BUDGET.saturating_sub(self.work)))?;
            self.work += self.water_work;
            self.work += self.rain.advance(h, tick, self.climate.local, self.seed)?;
            if h.water.volume() as i128
                != i128::from(h.water.boundary()) + i128::from(self.rain.runoff)
            {
                return Err("water transfer error".into());
            }
        }
        if dust {
            self.sand_dust(tick);
            self.work += 128;
        }
        self.work += self.air.advance(tick, self.climate.local);
        self.tick = Some(tick);
        Ok(())
    }

    pub fn aerosol(&mut self, index: u32, smoke: u32, radius: u32) -> Result<(), String> {
        if index >= 524288 || smoke > 65536 || radius > 32 || self.tick.is_none() {
            return Err("invalid aerosol event".into());
        }
        if smoke > 0 {
            self.air.gas.source(index, smoke, 0);
        }
        if radius > 0 {
            self.air
                .gas
                .blast(index, radius, self.tick.unwrap().saturating_add(1));
        }
        Ok(())
    }
    pub fn aerosol_changes(&mut self) -> Vec<u32> {
        self.air.gas.changes()
    }
    pub fn aerosol_balance(&self) -> Vec<u64> {
        self.air.gas.totals.iter().flatten().copied().collect()
    }
    pub fn aerosol_pending(&self) -> usize {
        self.air.gas.pending()
    }
    pub fn pulse_age(&self) -> u32 {
        self.air.gas.age(self.tick.unwrap_or_default())
    }
    pub fn canopy(&mut self, cells: &[u32]) -> Result<(), String> {
        if self.tick.is_some() {
            return Err("canopy after step zero".into());
        }
        self.rain.canopy(cells)
    }
    pub fn runoff(&self) -> u64 {
        self.rain.runoff
    }
    pub fn precipitation(&self) -> Vec<u64> {
        self.rain
            .ledger
            .iter()
            .chain(std::iter::once(&self.rain.fraction))
            .flat_map(|&v| [v as u64, (v >> 64) as u64])
            .collect()
    }
    pub fn films(&mut self) -> Vec<u32> {
        std::mem::take(&mut self.rain.changes)
    }
    pub fn lightning(&self) -> Vec<u32> {
        self.rain.strike.clone()
    }
    pub fn open_air(&self) -> Vec<u8> {
        if self.air.publish {
            self.air.map.open_mask()
        } else {
            vec![]
        }
    }
    pub fn wind(&self, x: u16, y: u16, z: u16) -> Vec<i32> {
        self.air.map.wind(x, y, z).to_vec()
    }
    pub fn plant_wind(&self) -> Vec<i16> {
        let mut field = Vec::with_capacity(4096);
        for y in [12, 22] {
            for z in 0..32 {
                for x in 0..32 {
                    for v in self.air.map.wind(4 * x + 2, y, 4 * z + 2) {
                        field.push(v.clamp(-32767, 32767) as i16);
                    }
                }
            }
        }
        field
    }
    pub fn air_work(&self) -> u32 {
        self.air.work
    }
    pub fn air_pending(&self) -> usize {
        self.air.map.pending()
    }
    pub fn air_age(&self) -> u32 {
        self.air.since.map_or(0, |t| self.tick.unwrap() - t + 1)
    }

    pub fn tick(&self) -> Option<u32> {
        self.tick
    }
    pub fn work(&self) -> u32 {
        self.work
    }
    pub fn pending(&self) -> usize {
        self.pending.len()
    }
    pub fn age(&self) -> u32 {
        self.pending
            .front()
            .map_or(0, |c| self.tick.unwrap() - c.tick)
    }
    pub fn occupied(&self) -> u32 {
        self.occupied
    }

    pub fn water_work(&self) -> u32 {
        self.water_work
    }
    pub fn water_pending(&self) -> usize {
        self.hydro.as_ref().map_or(0, |h| h.water.pending())
    }
    pub fn water_active_ticks(&self) -> u32 {
        self.hydro
            .as_ref()
            .and_then(|h| h.active_since)
            .map_or(0, |t| self.tick.unwrap() - t + 1)
    }
    pub fn water_volume(&self) -> u64 {
        self.hydro.as_ref().map_or(0, |h| h.water.volume())
    }
    pub fn water_boundary(&self) -> i64 {
        self.hydro.as_ref().map_or(0, |h| h.water.boundary())
    }
    pub fn surfaces(&mut self, full: bool) -> Vec<u32> {
        self.hydro
            .as_mut()
            .map_or_else(Vec::new, |h| h.surfaces(full))
    }

    pub fn save(&self) -> Result<Vec<u8>, String> {
        let mut out = MAGIC.to_vec();
        for n in [
            self.site,
            self.seed,
            self.tick.ok_or("not initialized")?,
            self.blocks.len() as u32,
        ] {
            put(&mut out, n);
        }
        self.climate.save(&mut out);
        for (&key, b) in &self.blocks {
            write_key(&mut out, key);
            data(&mut out, &b.bits);
            data(&mut out, &b.material);
        }
        put(&mut out, self.pending.len() as u32);
        for c in &self.pending {
            put(&mut out, c.tick);
            write_key(&mut out, c.key);
            data(&mut out, &c.bytes);
        }
        self.air.save(&mut out);
        self.rain.save(&mut out, true);
        if let Some(h) = &self.hydro {
            put(&mut out, h.active_since.unwrap_or(0));
            out.extend(h.water.save());
        }
        out.extend(digest(&out).to_le_bytes());
        Ok(out)
    }

    pub fn checksum(&self) -> Result<u64, String> {
        let mut out = MAGIC.to_vec();
        for n in [
            self.site,
            self.seed,
            self.tick.ok_or("not initialized")?,
            self.blocks.len() as u32,
        ] {
            put(&mut out, n);
        }
        self.climate.save(&mut out);
        for n in self.climate.local {
            put(&mut out, n as u32);
        }
        for (&key, b) in &self.blocks {
            write_key(&mut out, key);
            out.extend(b.bits_hash.to_le_bytes());
            out.extend(b.material_hash.to_le_bytes());
        }
        put(&mut out, self.pending.len() as u32);
        for c in &self.pending {
            put(&mut out, c.tick);
            write_key(&mut out, c.key);
            data(&mut out, &c.bytes);
        }
        put(&mut out, self.air.since.unwrap_or(0));
        out.extend(self.air.map.fingerprint().to_le_bytes());
        self.air.gas.save(&mut out);
        self.rain.save(&mut out, false);
        if let Some(h) = &self.hydro {
            put(&mut out, h.active_since.unwrap_or(0));
            out.extend(h.water.fingerprint().to_le_bytes());
        }
        Ok(digest(&out))
    }

    pub fn load(&mut self, bytes: &[u8]) -> Result<(), String> {
        if bytes.len() < 36
            || !bytes.starts_with(MAGIC)
            || digest(&bytes[..bytes.len() - 8]) != u64::from_le_bytes(*bytes.last_chunk().unwrap())
        {
            return Err("invalid environment snapshot".into());
        }
        let mut r = Reader(&bytes[8..bytes.len() - 8]);
        let mut state = Self::new(r.number()?, r.number()?);
        if state.site != self.site || state.seed != self.seed {
            return Err("wrong domain".into());
        }
        let tick = r.number()?;
        state.tick = Some(tick);
        let block_count = r.number()?;
        state.climate.load(&mut r, tick)?;
        for _ in 0..block_count {
            let key = r.key()?;
            let bits = r.bytes(&[512])?;
            let material = r.bytes(&[0, 1, 4096])?;
            let filled = count(&bits);
            state.occupied = state.occupied.checked_add(filled).ok_or("too many cells")?;
            let block = Block {
                bits_hash: digest(&bits),
                material_hash: digest(&material),
                bits,
                material,
            };
            if filled == 0 || state.blocks.insert(key, block).is_some() {
                return Err("invalid terrain".into());
            }
        }
        let mut prev = 0;
        for _ in 0..r.number()? {
            let source = r.number()?;
            if source < prev || source > tick {
                return Err("wrong change order".into());
            }
            prev = source;
            state.pending.push_back(Change {
                tick: source,
                key: r.key()?,
                bytes: r.bytes(&[1, 512, 4096])?,
            });
        }
        state.air.load(&mut r, tick)?;
        state.rain.load(&mut r)?;
        if let Some(h) = &mut state.hydro {
            for (&key, block) in &state.blocks {
                h.change(key, &[], &block.bits, true);
            }
            let start = r.number()?;
            if start > tick {
                return Err("invalid water age".into());
            }
            h.active_since = (start != 0).then_some(start);
            h.water = water::Water::load(r.0)?;
            if h.water.dimensions()
                != (
                    hydro::SIDE as u16,
                    if state.site == 1 { hydro::SEA } else { 0 },
                )
            {
                return Err("wrong water domain".into());
            }
        } else if !r.0.is_empty() {
            return Err("trailing bytes".into());
        }
        *self = state;
        Ok(())
    }
}

fn count(bits: &[u8]) -> u32 {
    bits.iter().map(|b| b.count_ones()).sum()
}

impl Environment {
    // Atmospheric tracer above exposed sand. The moving grains are not core cells.
    fn sand_dust(&mut self, tick: u32) {
        let Some(h) = &self.hydro else { return };
        for lane in 0..16 {
            // Odd stride visits all 512² columns before repeating.
            let col =
                ((tick as usize * 16 + lane).wrapping_mul(146_573) ^ self.seed as usize) & 262143;
            let level = 128 - h.solid[col].leading_zeros() as usize;
            if level == 0 || level >= 125 || !self.rain.dry_ground(col) {
                continue;
            }
            let (x, y, z) = (col % 512, level - 1, col / 512);
            let key = [(x / 16) as i32, (y / 16) as i32, (z / 16) as i32];
            let Some(b) = self.blocks.get(&key) else {
                continue;
            };
            let offset = if b.material.len() == 1 {
                0
            } else {
                x % 16 + 16 * (y % 16) + 256 * (z % 16)
            };
            if b.material.get(offset) != Some(&3)
                || h.water.wet_mask(x as u16, z as u16) >> level != 0
            {
                continue;
            }
            let (a, b, c) = (x / 4, level.div_ceil(4), z / 4);
            let i = a + 128 * b + 4096 * c;
            if !self.air.map.outdoor(i) {
                continue;
            }
            let [u, v] = self.air.map.wind(a as u16, b as u16, c as u16);
            let speed = (u * u + v * v).isqrt();
            if speed > 650 {
                self.air
                    .gas
                    .source(i as u32, 0, ((speed - 650) as u32 / 16).clamp(1, 64));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dust_follows_exposed_sand_and_local_wind() {
        let mut world = Environment::new(2, 0);
        world.configure_weather(60, 1, 2).unwrap();
        world
            .weather_command(&[
                1, 0, 3600, 10000, 3600, 3200, 3200, 100000, 100000, 5000, 1, 0, 1, 0, 0, 1500, 0,
                0, 1200, 0, 0, 3100,
            ])
            .unwrap();
        let col = (16 * 146573) & 262143;
        let k = [(col % 512) / 16, 0, col / 8192];
        world.step(0, &k, &[255; 512], &k, &[0, 1], &[1]).unwrap();
        world.sand_dust(1);
        assert_eq!(world.aerosol_balance()[4], 0);
        world.step(1, &[], &[], &k, &[0, 1], &[3]).unwrap();
        assert!(world.aerosol_balance()[4] > 0);
        assert!(world.work() <= BUDGET);
    }
    #[test]
    fn restart_in_weather_cycle_with_local_override() {
        let mut a = Environment::new(2, u32::MAX);
        a.configure_weather(60, 4, 1).unwrap();
        a.weather_command(&[
            1, 0, 3600, 10000, 3600, 3200, 3200, 100000, 100000, 5000, 1, 0, 1, 0, 9500, 820, 8500,
            2500, 260, 100, 0, -580,
        ])
        .unwrap();
        for i in 0..117 {
            a.step(i, &[], &[], &[], &[], &[]).unwrap();
        }
        let mut b = Environment::new(2, u32::MAX);
        b.load(&a.save().unwrap()).unwrap();
        assert_eq!(b.weather(), [9500, 820, 8500, 2500, 260, 100, 0, -580]);
        for i in 117..=128 {
            for w in [&mut a, &mut b] {
                w.step(i, &[], &[], &[], &[], &[]).unwrap();
            }
            assert_eq!(a.checksum(), b.checksum());
            assert_eq!(a.clouds(), b.clouds());
        }
        assert_eq!(b.clouds().len(), 4096 * 4);
    }

    #[test]
    fn restart_during_demolition() {
        let mut a = Environment::new(3, 19);
        let keys: Vec<_> = (0..160).flat_map(|x| [x % 16, 0, x / 16]).collect();
        a.step(0, &keys, &vec![255; 160 * 512], &[-1, 0, 0], &[0, 1], &[0])
            .unwrap();
        a.step(1, &keys, &vec![0; 160 * 512], &[], &[], &[])
            .unwrap();
        assert!(a.work() <= BUDGET);
        assert_eq!((a.pending(), a.occupied()), (151, 151 * 4096));
        assert_eq!(a.aerosol_balance()[4], 9 * 4096);
        let mut b = Environment::new(3, 19);
        let mut saved = a.save().unwrap();
        b.load(&saved).unwrap();
        assert_eq!(b.checksum(), a.checksum());
        saved[25] ^= 1;
        assert!(b.load(&saved).is_err());
        assert!(b.step(3, &[], &[], &[], &[], &[]).is_err());
        assert!(b.step(2, &[], &[], &[0, 0, 0], &[1, 2], &[2, 3]).is_err());
        assert_eq!(b.checksum(), a.checksum());
        for world in [&mut a, &mut b] {
            world
                .step(2, &[-1, 0, 0], &[1; 512], &[-1, 0, 0], &[0, 1], &[7])
                .unwrap();
            assert_eq!(world.occupied(), 142 * 4096);
            for tick in 3..=18 {
                world.step(tick, &[], &[], &[], &[], &[]).unwrap();
                assert!(world.work() <= BUDGET);
            }
            assert_eq!(world.occupied(), 512);
        }
        assert_eq!(a.save(), b.save());
    }
}
