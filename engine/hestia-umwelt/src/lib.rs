mod hydro;
pub mod water;
use hydro::Hydro;
use std::collections::{BTreeMap, VecDeque};
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

pub const CELL: u32 = 16_711_680;
const MAGIC: &[u8; 8] = b"HENV0002";
const BUDGET: u32 = 65_536;
type Key = [i32; 3];

struct Block {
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
            hydro: (site == 1).then(Hydro::new),
            water_work: 0,
        }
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
        self.work = 0;
        // Keep a quarter of the tick for flow even under continuous demolition.
        let edits = if self.hydro.is_some() {
            BUDGET * 3 / 4
        } else {
            BUDGET
        };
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
                    self.blocks
                        .entry(key)
                        .or_insert_with(|| Block {
                            bits: vec![],
                            material: vec![],
                        })
                        .bits = bytes;
                }
            } else if let Some(block) = self.blocks.get_mut(&key) {
                block.material = bytes;
            }
        }
        if let Some(h) = &mut self.hydro {
            self.water_work = h.advance(tick, 8_192.min(BUDGET.saturating_sub(self.work)))?;
            self.work += self.water_work;
        }
        self.tick = Some(tick);
        Ok(())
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
        if let Some(h) = &self.hydro {
            put(&mut out, h.active_since.unwrap_or(0));
            out.extend(h.water.save());
        }
        out.extend(digest(&out).to_le_bytes());
        Ok(out)
    }

    pub fn checksum(&self) -> Result<u64, String> {
        let bytes = self.save()?;
        Ok(u64::from_le_bytes(*bytes.last_chunk().unwrap()))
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
        for _ in 0..r.number()? {
            let key = r.key()?;
            let bits = r.bytes(&[512])?;
            let material = r.bytes(&[0, 1, 4096])?;
            let filled = count(&bits);
            state.occupied = state.occupied.checked_add(filled).ok_or("too many cells")?;
            if filled == 0 || state.blocks.insert(key, Block { bits, material }).is_some() {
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
            if h.water.dimensions() != (hydro::SIDE as u16, hydro::SEA) {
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn restart_during_demolition() {
        let mut a = Environment::new(3, 19);
        let keys: Vec<_> = (0..160).flat_map(|x| [x % 16, 0, x / 16]).collect();
        a.step(0, &keys, &vec![255; 160 * 512], &[-1, 0, 0], &[0, 1], &[0])
            .unwrap();
        a.step(1, &keys, &vec![0; 160 * 512], &[], &[], &[])
            .unwrap();
        assert_eq!(
            (a.work(), a.pending(), a.occupied()),
            (BUDGET, 32, 32 * 4096)
        );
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
            assert_eq!(world.occupied(), 512);
        }
        assert_eq!(a.save(), b.save());
    }
}
