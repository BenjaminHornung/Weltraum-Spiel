//! One quarter-ray at 1 µm/h supplies 1/1728 of a 1/32 µl unit per tick.
//! 4,320,000 subdivisions also represent linear drying and thaw without floats.
use crate::{
    CELL, Reader,
    hydro::{Hydro, SIDE},
    put, rays,
};
const AREA: usize = SIDE * SIDE;
const PERIOD: usize = 256;
const Q: u64 = 4_320_000;
const VOLUME: u128 = 62_500_000 * Q as u128;
const CAP: u64 = 65_536 * Q;
const BASIN: u64 = 500_000 * Q;

#[derive(Default, Clone, Copy)]
struct Face {
    y: u8,
    normal: u8, // 0 up, 1..4 sides, 5 crown
    film: u64,
    snow: u64,
}
impl Face {
    fn hash(&self, col: usize) -> u64 {
        if self.film == 0 && self.snow == 0 {
            return 0;
        }
        let key = ((col as u64) << 10) | (self.y as u64) << 3 | self.normal as u64;
        let v = (key.wrapping_mul(0x9e3779b97f4a7c15) ^ self.film).wrapping_mul(0xbf58476d1ce4e5b9)
            ^ self.snow;
        (v ^ (v >> 30)).wrapping_mul(0x94d049bb133111eb)
    }
}
pub struct Rain {
    faces: Vec<Vec<Face>>,
    crowns: Vec<u128>,
    pub changes: Vec<u32>,
    // Integrated µm/h ticks for liquid and solid, positive degree-ticks.
    integral: [u64; 3],
    last: [[u64; 3]; PERIOD],
    pub runoff: u64,
    pub fraction: u128,
    // input, pending, film incl puddles, snow, evaporated, missed, melted
    pub ledger: [u128; 7],
    hash: u64,
    crown_hash: u64,
    pub work: u32,
    pub strike: Vec<u32>,
}

fn column(x: u16, z: u16) -> usize {
    x as usize + SIDE * z as usize
}
fn wall(n: [i8; 3]) -> u8 {
    match n {
        [-1, 0, 0] => 1,
        [1, 0, 0] => 2,
        [0, 0, -1] => 3,
        [0, 0, 1] => 4,
        _ => 0,
    }
}
fn basin(solid: &[u128], i: usize, y: u8) -> bool {
    i % SIDE > 0
        && i % SIDE < SIDE - 1
        && i >= SIDE
        && i < AREA - SIDE
        && y < 127
        && [i - 1, i + 1, i - SIDE, i + SIDE]
            .iter()
            .all(|&j| solid[j] & (1u128 << (y + 1)) != 0)
}

impl Rain {
    pub fn new() -> Self {
        Self {
            faces: vec![vec![]; AREA],
            crowns: vec![0; AREA],
            changes: vec![],
            integral: [0; 3],
            last: [[0; 3]; PERIOD],
            runoff: 0,
            fraction: 0,
            ledger: [0; 7],
            hash: 0,
            crown_hash: 0,
            work: 0,
            strike: vec![],
        }
    }
    pub fn dry_ground(&self, col: usize) -> bool {
        self.faces[col]
            .iter()
            .all(|face| face.normal != 0 || (face.film == 0 && face.snow == 0))
    }
    pub fn canopy(&mut self, indices: &[u32]) -> Result<(), String> {
        if indices.iter().any(|&i| i as usize >= 128 * AREA) {
            return Err("invalid crown".into());
        }
        for &v in indices {
            let stack = &mut self.crowns[v as usize % AREA];
            let flag = 1u128 << (v as usize / AREA);
            if *stack & flag == 0 {
                self.crown_hash ^= u64::from(v + 1)
                    .wrapping_mul(0x9e3779b97f4a7c15)
                    .rotate_left(v % 63);
            }
            *stack |= flag;
        }
        Ok(())
    }
    fn drain(&mut self, h: &mut Hydro, col: usize, y: u8, q: u64) {
        if q == 0 {
            return;
        }
        let gaps = !h.solid[col];
        if gaps == 0 {
            self.ledger[5] += q as u128;
            return;
        }
        let below = gaps & (u128::MAX >> (127 - y));
        let level = if below != 0 {
            127 - below.leading_zeros()
        } else {
            gaps.trailing_zeros()
        };
        let value = self.fraction + q as u128 * u128::from(CELL);
        let parts = (value / VOLUME) as u64;
        self.fraction = value % VOLUME;
        if parts > 0 {
            h.water.rain(
                (col % SIDE) as u16,
                (col / SIDE) as u16,
                level as u16,
                parts,
            );
            self.runoff += parts;
        }
    }
    fn draw(&mut self, col: usize, face: Face) {
        let key = col as u32 + (u32::from(face.y) << 18) + (u32::from(face.normal) << 25);
        let wet = (face.film.min(CAP) * 255 / CAP) as u32;
        let snow = (face.snow.min(CAP) * 255 / CAP) as u32;
        let pool = (face.film.saturating_sub(CAP).min(BASIN) * 255 / BASIN) as u32;
        self.changes.extend([key, wet | (snow << 8) | (pool << 16)]);
    }
    fn receive(&mut self, h: &mut Hydro, hit: Option<rays::Hit>, rain: u64, snow: u64) {
        let Some(p) = hit else {
            self.ledger[5] += (rain + snow) as u128;
            return;
        };
        let col = column(p.x, p.z);
        let y = p.y as u8;
        let crown = (self.crowns[col] >> y) & 1 != 0;
        let normal = if crown { 5 } else { wall(p.normal) };
        if (1..=4).contains(&normal) && snow != 0 {
            // Snow slides down the exposed side, never into a wall voxel.
            let x = p.x.checked_add_signed(p.normal[0] as i16);
            let z = p.z.checked_add_signed(p.normal[2] as i16);
            let outside = x
                .zip(z)
                .filter(|&(x, z)| x < rays::WIDTH && z < rays::DEPTH);
            let floor = outside.map_or(0, |(x, z)| h.solid[column(x, z)] & ((1u128 << y) - 1));
            if floor == 0 {
                self.ledger[5] += snow as u128;
            } else {
                let (x, z) = outside.unwrap();
                self.receive(
                    h,
                    Some(rays::Hit {
                        x,
                        z,
                        y: (127 - floor.leading_zeros()) as u16,
                        normal: [0, 1, 0],
                    }),
                    0,
                    snow,
                );
            }
            if rain == 0 {
                return;
            }
        }
        let snow = if (1..=4).contains(&normal) { 0 } else { snow };
        if normal == 0 && y < 127 && h.water.wet_mask(p.x, p.z) & (1u128 << (y + 1)) != 0 {
            self.ledger[6] += snow as u128;
            self.drain(h, col, y + 1, rain + snow);
            return;
        }
        let faces = &mut self.faces[col];
        let f = if let Some(j) = faces.iter().position(|f| f.y == y && f.normal == normal) {
            &mut faces[j]
        } else {
            faces.push(Face {
                y,
                normal,
                ..Face::default()
            });
            faces.last_mut().unwrap()
        };
        self.hash ^= f.hash(col);
        f.film += rain;
        f.snow += snow;
        self.ledger[2] += rain as u128;
        self.ledger[3] += snow as u128;
        self.hash ^= f.hash(col);
        let next = *f;
        self.draw(col, next);
    }
    fn settle(&mut self, h: &mut Hydro, col: usize, heat: u64) {
        if self.faces[col].is_empty() {
            return;
        }
        let mut faces = std::mem::take(&mut self.faces[col]);
        for f in &mut faces {
            let old = *f;
            self.hash ^= f.hash(col);
            let gone = f.normal != 5 && (h.solid[col] >> f.y) & 1 == 0;
            let melt = if gone {
                f.snow
            } else {
                f.snow.min(heat * 12500)
            };
            f.snow -= melt;
            self.ledger[6] += melt as u128;
            f.film += melt;
            let dry = if gone { 0 } else { f.film.min(heat * 4608) };
            f.film -= dry;
            self.ledger[4] += dry as u128;
            let cap = if gone {
                0
            } else if f.normal == 0 && basin(&h.solid, col, f.y) {
                CAP + BASIN
            } else {
                CAP
            };
            let excess = f.film.saturating_sub(cap);
            f.film -= excess;
            self.ledger[2] = self.ledger[2] - old.film as u128 + f.film as u128;
            self.ledger[3] -= melt as u128;
            self.hash ^= f.hash(col);
            if old.film != f.film || old.snow != f.snow {
                self.draw(col, *f);
            }
            let dest = match f.normal {
                1 => col.checked_sub(1),
                2 => Some(col + 1),
                3 => col.checked_sub(SIDE),
                4 => Some(col + SIDE),
                _ => Some(col),
            }
            .filter(|&j| j < AREA && (j % SIDE).abs_diff(col % SIDE) <= 1)
            .unwrap_or(col);
            self.drain(
                h,
                dest,
                if f.normal == 0 && !gone {
                    (f.y + 1).min(127)
                } else {
                    f.y
                },
                excess,
            );
        }
        faces.retain(|f| f.film != 0 || f.snow != 0);
        self.faces[col] = faces;
    }
    pub fn advance(
        &mut self,
        h: &mut Hydro,
        tick: u32,
        w: [i32; 8],
        seed: u32,
    ) -> Result<u32, String> {
        self.changes.clear();
        self.strike.clear();
        self.work = 0;
        if tick == 0 {
            return Ok(0);
        }
        let mix = |n: u32| {
            let v = (n ^ (n >> 16)).wrapping_mul(0x7feb352d);
            let v = (v ^ (v >> 15)).wrapping_mul(0x846ca68b);
            v ^ (v >> 16)
        };
        let event = mix(seed ^ tick);
        if w[6] > 5000 && event % 2_400_000 < w[6] as u32 {
            let i = mix(event) as usize % AREA;
            let level = 128 - (h.solid[i] | self.crowns[i]).leading_zeros();
            self.strike
                .extend([tick, (i % SIDE) as u32, level, (i / SIDE) as u32]);
        }
        let p = w[2].max(0) as u64;
        self.integral[usize::from(w[7] <= 0)] += p;
        self.integral[2] += w[7].max(0) as u64;
        let input = p as u128 * 10_000 * AREA as u128;
        self.ledger[0] += input;
        self.ledger[1] += input;
        let phase = tick as usize % PERIOD;
        let delta: [u64; 3] = std::array::from_fn(|i| self.integral[i] - self.last[phase][i]);
        self.last[phase] = self.integral;
        let [rain, snow, heat] = delta;
        if self.ledger[1] + self.ledger[2] + self.ledger[3] == 0 {
            return Ok(0);
        }
        let wx = w[4].unsigned_abs();
        let wz = w[5].unsigned_abs();
        let width = (wx + wz).max(1250);
        self.ledger[1] -= (rain + snow) as u128 * 10_000 * (AREA / PERIOD) as u128;
        // Interleave positions so a new shower wets the entire domain gradually.
        for j in 0..AREA / PERIOD {
            let col = j * PERIOD + ((phase + j * 47) % PERIOD);
            self.settle(h, col, heat);
            if rain + snow == 0 {
                continue;
            }
            let x = (col % SIDE) as u16;
            let z = (col / SIDE) as u16;
            let roll = mix(col as u32 ^ seed ^ (tick / PERIOD as u32).wrapping_mul(137)) % width;
            let (dx, dz) = if roll < wx {
                (w[4].signum() as i8, 0)
            } else if roll < wx + wz {
                (0, w[5].signum() as i8)
            } else {
                (0, 0)
            };
            let hits = rays::trace(x, z, dx, dz, |a, b| {
                let i = column(a, b);
                h.solid[i] | self.crowns[i]
            });
            let (a, b) = if dz != 0 {
                (hits[0], hits[2])
            } else {
                (hits[0], hits[1])
            };
            if a == b {
                self.receive(h, a, rain * 10000, snow * 10000);
            } else {
                for target in [a, b] {
                    self.receive(h, target, rain * 5000, snow * 5000);
                }
            }
        }
        self.work = 16384;
        let l = self.ledger;
        if l[0] * u128::from(CELL)
            != (l[1] + l[2] + l[3] + l[4] + l[5]) * u128::from(CELL)
                + self.fraction
                + u128::from(self.runoff) * VOLUME
        {
            return Err("precipitation budget mismatch".into());
        }
        Ok(self.work)
    }
    pub fn save(&self, out: &mut Vec<u8>, full: bool) {
        for v in self.integral.iter().chain(self.last.iter().flatten()) {
            out.extend(v.to_le_bytes());
        }
        for v in self.ledger {
            out.extend(v.to_le_bytes());
        }
        out.extend(self.fraction.to_le_bytes());
        out.extend(self.runoff.to_le_bytes());
        out.extend(self.hash.to_le_bytes());
        out.extend(self.crown_hash.to_le_bytes());
        if !full {
            return;
        }
        for (i, (faces, &c)) in self.faces.iter().zip(&self.crowns).enumerate() {
            if faces.is_empty() && c == 0 {
                continue;
            }
            put(out, i as u32);
            out.extend(c.to_le_bytes());
            put(out, faces.len() as u32);
            for f in faces {
                out.extend([f.y, f.normal]);
                out.extend(f.film.to_le_bytes());
                out.extend(f.snow.to_le_bytes());
            }
        }
        put(out, AREA as u32);
    }
    pub fn load(&mut self, r: &mut Reader<'_>) -> Result<(), String> {
        fn read<const N: usize>(r: &mut Reader<'_>) -> Result<[u8; N], String> {
            Ok(r.0
                .split_off(..N)
                .ok_or("short rain data")?
                .try_into()
                .unwrap())
        }
        for v in self
            .integral
            .iter_mut()
            .chain(self.last.iter_mut().flatten())
        {
            *v = u64::from_le_bytes(read(r)?);
        }
        for row in self.last {
            if (0..3).any(|i| row[i] > self.integral[i]) {
                return Err("invalid rain time".into());
            }
        }
        for v in &mut self.ledger {
            *v = u128::from_le_bytes(read(r)?);
        }
        self.fraction = u128::from_le_bytes(read(r)?);
        self.runoff = u64::from_le_bytes(read(r)?);
        let hash = u64::from_le_bytes(read(r)?);
        let crown_hash = u64::from_le_bytes(read(r)?);
        let mut next = 0;
        let mut sums = [0u128; 2];
        loop {
            let i = r.number()? as usize;
            if i == AREA {
                break;
            }
            if i < next || i >= AREA {
                return Err("invalid wet column".into());
            }
            next = i + 1;
            let mut c = u128::from_le_bytes(read(r)?);
            while c != 0 {
                self.canopy(&[(i + AREA * c.trailing_zeros() as usize) as u32])?;
                c &= c - 1;
            }
            let count = r.number()?;
            if count > 6 * 128 {
                return Err("invalid rain count".into());
            }
            for _ in 0..count {
                let [y, normal] = read(r)?;
                if y >= 128 || normal > 5 {
                    return Err("invalid rain face".into());
                }
                let f = Face {
                    y,
                    normal,
                    film: u64::from_le_bytes(read(r)?),
                    snow: u64::from_le_bytes(read(r)?),
                };
                sums[0] += f.film as u128;
                sums[1] += f.snow as u128;
                self.hash ^= f.hash(i);
                self.faces[i].push(f);
                self.draw(i, f);
            }
        }
        if sums != self.ledger[2..4]
            || self.fraction >= VOLUME
            || hash != self.hash
            || crown_hash != self.crown_hash
        {
            return Err("rain state mismatch".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn snow_slides_to_ground_in_front_of_wall_without_wrapping_edges() {
        let mut h = Hydro::new(0);
        h.solid[column(8, 9)] = (1 << 60) - 1;
        h.solid[column(7, 9)] = 1 << 2;
        h.advance(0, 0).unwrap();
        let mut a = Rain::new();
        let side = rays::Hit {
            x: 8,
            y: 25,
            z: 9,
            normal: [-1, 0, 0],
        };
        a.receive(&mut h, Some(side), 100, 220);
        let ground = a.faces[column(7, 9)][0];
        assert_eq!((ground.y, ground.normal, ground.snow), (2, 0, 220));
        let wall = a.faces[column(8, 9)][0];
        assert_eq!((wall.film, wall.snow), (100, 0));
        a.receive(&mut h, Some(rays::Hit { x: 0, ..side }), 0, 77);
        assert_eq!(a.ledger[5], 77);
    }
    #[test]
    fn roof_shields_then_melt_and_demolition_return_the_volume() {
        let mut h = Hydro::new(0);
        let i = column(8, 9);
        h.solid[i] = (1 << 40) | 1;
        h.advance(0, 0).unwrap();
        let mut rain = Rain::new();
        let [hit, ..] = rays::trace(8, 9, 0, 0, |x, z| h.solid[column(x, z)]);
        rain.receive(&mut h, hit, 0, CAP * 2);
        assert_eq!(rain.faces[i][0].y, 40);
        rain.settle(&mut h, i, 10_000_000);
        assert!(rain.ledger[6] > 0 && rain.ledger[3] > 0);
        h.change(
            [0, 2, 0],
            &{
                let mut layer = [0; 512];
                layer[(8 + 16 * 8 + 256 * 9) / 8] = 1;
                layer
            },
            &[0; 512],
            false,
        );
        h.advance(1, 8192).unwrap();
        assert_eq!(h.solid[i], 1);
        rain.settle(&mut h, i, 0);
        assert_eq!((rain.ledger[2], rain.ledger[3]), (0, 0));
        assert_eq!(
            u128::from(h.water.volume()) * VOLUME + rain.fraction,
            (u128::from(CAP * 2) - rain.ledger[4]) * u128::from(CELL)
        );
    }
    #[test]
    fn crown_intercepts_and_mid_shower_save_recovers() {
        let mut a = Rain::new();
        let mut h = Hydro::new(0);
        h.advance(0, 0).unwrap();
        a.canopy(&[(1 + AREA * 40) as u32]).unwrap();
        a.advance(&mut h, 1, [0, 0, 15000, 0, 0, 0, 0, -12], 0)
            .unwrap();
        assert_eq!(a.faces[1][0].normal, 5);
        let mut bytes = vec![];
        a.save(&mut bytes, true);
        let mut b = Rain::new();
        b.load(&mut Reader(&bytes)).unwrap();
        let mut check = vec![];
        b.save(&mut check, true);
        assert_eq!(bytes, check);
    }
}
