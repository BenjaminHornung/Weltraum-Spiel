//! Integer-only occupancy and wind-map probe for a 0.5 m air grid.
//!
//! Each coarse cell contains 64 candidate 0.25 m air parts. A part is open
//! only if all eight 0.125 m voxels in its cube are empty. A horizontal
//! potential field bends the flow. A separate directional wake slows it.

use std::collections::{BTreeSet, VecDeque};

const Q: u64 = 4096;
const WAKE_CELLS: u32 = 16; // 8 m on the 0.5 m grid.
const PHASE_SEED: u8 = 0;
const PHASE_REACH: u8 = 1;
const PHASE_MAP: u8 = 2;
const PHASE_IDLE: u8 = 3;
const PHASE_RELAX: u8 = 4;
const SWEEPS: usize = 8;
const SAVE_MAGIC: &[u8; 4] = b"AIR2";

/// Deterministic air occupancy and a bounded, blended wind-map approximation.
///
/// `set_solid` receives the 4x4x4 fixed-voxel mask for a 0.5 m cell. Bit order
/// is x + 4*y + 16*z. One call to `advance` is one simulation tick: it visits
/// no more than `budget` seed/connection/shadow candidates and advances the
/// 60-tick blend by at most one tick.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Air {
    nx: u16,
    ny: u16,
    nz: u16,
    solid: Vec<u64>,
    parts: Vec<u64>,
    reach_stamp: Vec<u32>,
    reach_generation: u32,
    pressure: Vec<i32>,
    relax: usize,
    pressure_sum: i64,
    pressure_count: u8,
    current: Vec<[i32; 2]>,
    target: Vec<[i32; 2]>,
    ambient: [i32; 2],
    solid_cells: usize,
    building: bool,
    rebuild_pending: bool,
    phase: u8,
    seed_cursor: usize,
    queue: VecDeque<usize>,
    queue_node: Option<usize>,
    queue_dir: u8,
    map_cursor: usize,
    ray_step: u8,
    best_deficit: u16,
    blend: u8,
}

impl Air {
    /// Create an empty grid. Dimensions are 0.5 m cells and must be nonzero.
    pub fn new(nx: u16, ny: u16, nz: u16) -> Self {
        assert!(
            nx != 0 && ny != 0 && nz != 0,
            "air grid dimensions must be nonzero"
        );
        let count = usize::from(nx)
            .checked_mul(usize::from(ny))
            .and_then(|n| n.checked_mul(usize::from(nz)))
            .expect("air grid dimensions overflow usize");
        assert!(count <= u32::MAX as usize, "air cell indices exceed u32");
        let mut air = Self {
            nx,
            ny,
            nz,
            solid: vec![0; count],
            parts: vec![0; count],
            reach_stamp: vec![0; count],
            reach_generation: 0,
            pressure: vec![0; count],
            relax: 0,
            pressure_sum: 0,
            pressure_count: 0,
            current: vec![[0, 0]; count],
            target: vec![[0, 0]; count],
            ambient: [0, 0],
            solid_cells: 0,
            building: false,
            rebuild_pending: false,
            phase: PHASE_IDLE,
            seed_cursor: 0,
            queue: VecDeque::new(),
            queue_node: None,
            queue_dir: 0,
            map_cursor: 0,
            ray_step: 0,
            best_deficit: 0,
            blend: 60,
        };
        for i in 0..count {
            air.parts[i] = air.possible_parts(i);
        }
        air
    }

    /// Replace the solid 4x4x4 fixed-voxel mask of one coarse cell.
    pub fn set_solid(&mut self, x: u16, y: u16, z: u16, solid: u64) -> u32 {
        let index = self.index(x, y, z);
        let old = self.solid[index];
        if old == solid {
            return 0;
        }
        if old == 0 {
            self.solid_cells += 1;
        } else if solid == 0 {
            self.solid_cells -= 1;
        }
        self.solid[index] = solid;

        // A 0.25 m part can cross only the positive face of its coarse cell.
        for dz in 0..=1 {
            for dy in 0..=1 {
                for dx in 0..=1 {
                    if x < dx || y < dy || z < dz {
                        continue;
                    }
                    let affected = self.index(x - dx, y - dy, z - dz);
                    self.parts[affected] = self.compute_parts(affected);
                }
            }
        }
        if self.reach_generation != 0 {
            self.request_rebuild();
        }
        (old & !solid).count_ones()
    }

    /// Set exterior wind in centimetres per second.
    pub fn set_wind(&mut self, x: i32, z: i32) {
        if self.ambient == [x, z] && self.reach_generation != 0 {
            return;
        }
        self.ambient = [x, z];
        self.request_rebuild();
    }

    /// Visit at most `budget` deterministic work units and return the count.
    pub fn advance(&mut self, budget: u32) -> u32 {
        let mut used = 0_u32;
        let mut completed_map = false;
        while self.building && used < budget {
            match self.phase {
                PHASE_SEED => {
                    let index = self.seed_cursor;
                    self.pressure[index] = 0;
                    self.seed_cursor += 1;
                    if self.is_boundary(index) && self.parts[index] != 0 {
                        self.reach_stamp[index] = self.reach_generation;
                        self.queue.push_back(index);
                    }
                    used += 1;
                    if self.seed_cursor == self.solid.len() {
                        self.phase = PHASE_REACH;
                    }
                }
                PHASE_REACH => {
                    if self.queue_node.is_none() {
                        if let Some(index) = self.queue.pop_front() {
                            self.queue_node = Some(index);
                            self.queue_dir = 0;
                        } else {
                            self.phase = if self.ambient == [0, 0] {
                                PHASE_MAP
                            } else {
                                PHASE_RELAX
                            };
                            continue;
                        }
                    }
                    if self.queue_dir == 6 {
                        self.queue_node = None;
                        continue;
                    }
                    let from = self.queue_node.expect("reach cursor has a cell");
                    let direction = self.queue_dir;
                    self.queue_dir += 1;
                    if let Some(to) = self.neighbor(from, direction) {
                        if self.reach_stamp[to] != self.reach_generation
                            && self.parts[to] != 0
                            && self.connected(from, to)
                        {
                            self.reach_stamp[to] = self.reach_generation;
                            self.queue.push_back(to);
                        }
                    }
                    used += 1;
                }
                PHASE_RELAX => {
                    // Four open faces of one 0.5 m layer, alternating sweep
                    // order. Potential is stored relative to the imposed wind.
                    let n = self.solid.len();
                    let cursor = self.relax / 4;
                    let cell = if cursor / n % 2 == 0 {
                        cursor % n
                    } else {
                        n - 1 - cursor % n
                    };
                    let (x, _, z) = self.coords(cell);
                    if x == 0
                        || x + 1 == self.nx
                        || z == 0
                        || z + 1 == self.nz
                        || !self.is_outside(cell)
                        || self.parts[cell] == 0
                    {
                        self.relax = (cursor + 1) * 4;
                        self.pressure_count = 0;
                        self.pressure_sum = 0;
                    } else {
                        let d = self.relax % 4;
                        if let Some(value) = self.flux(cell, d) {
                            self.pressure_sum += value + i64::from(self.pressure[cell]);
                            self.pressure_count += 1;
                        }
                        self.relax += 1;
                        if self.relax % 4 == 0 {
                            if self.pressure_count > 0 {
                                let mean = self.pressure_sum / i64::from(self.pressure_count);
                                // Fixed over-relaxation helps information cross an entire street in eight sweeps.
                                self.pressure[cell] =
                                    ((7 * mean - 3 * i64::from(self.pressure[cell])) / 4) as i32;
                            }
                            self.pressure_count = 0;
                            self.pressure_sum = 0;
                        }
                    }
                    used += 1;
                    if self.relax == n * 4 * SWEEPS {
                        self.phase = PHASE_MAP;
                    }
                }
                PHASE_MAP => {
                    if self.map_cursor == self.solid.len() {
                        self.building = false;
                        self.phase = PHASE_IDLE;
                        self.blend = 0;
                        completed_map = true;
                        break;
                    }
                    let cell = self.map_cursor;
                    if self.ambient == [0, 0] {
                        self.target[cell] = [0, 0];
                        self.map_cursor += 1;
                        used += 1;
                    } else if self.solid_cells == 0 {
                        self.target[cell] = if self.parts[cell] == 0 {
                            [0, 0]
                        } else {
                            self.ambient
                        };
                        self.map_cursor += 1;
                        used += 1;
                    } else if self.parts[cell] == 0 || !self.is_outside(cell) {
                        self.target[cell] = [0, 0];
                        self.map_cursor += 1;
                        self.ray_step = 0;
                        self.best_deficit = 0;
                        used += 1;
                    } else {
                        let step = u32::from(self.ray_step) + 1;
                        if let Some(source) = self.upwind_cell(cell, step) {
                            let blocked = self.blocked_projection_q(self.solid[source]);
                            let deficit = blocked * wake_kernel_q(step) / Q;
                            self.best_deficit = self.best_deficit.max(deficit as u16);
                        }
                        self.ray_step += 1;
                        used += 1;
                        if u32::from(self.ray_step) == WAKE_CELLS {
                            self.finish_map_cell(cell);
                            self.map_cursor += 1;
                            self.ray_step = 0;
                            self.best_deficit = 0;
                        }
                    }
                }
                _ => {
                    self.building = false;
                    self.phase = PHASE_IDLE;
                    break;
                }
            }
        }
        if !self.building && !completed_map && self.blend < 60 {
            self.blend += 1;
            if self.blend == 60 {
                std::mem::swap(&mut self.current, &mut self.target);
                if self.rebuild_pending {
                    self.rebuild_pending = false;
                    self.begin_rebuild();
                }
            }
        }
        used
    }

    /// Return the blended horizontal wind vector in centimetres per second.
    pub fn wind(&self, x: u16, y: u16, z: u16) -> [i32; 2] {
        let index = self.index(x, y, z);
        if self.building || self.blend == 60 {
            return self.current[index];
        }
        let done = i64::from(self.blend);
        let left = 60 - done;
        [
            ((i64::from(self.current[index][0]) * left + i64::from(self.target[index][0]) * done)
                / 60) as i32,
            ((i64::from(self.current[index][1]) * left + i64::from(self.target[index][1]) * done)
                / 60) as i32,
        ]
    }

    /// Number of queued map/connection candidates plus remaining blend ticks.
    pub fn pending(&self) -> usize {
        let build = if !self.building {
            0
        } else {
            match self.phase {
                PHASE_SEED => self.solid.len().saturating_sub(self.seed_cursor),
                PHASE_REACH => {
                    self.queue.len().saturating_mul(6)
                        + self
                            .queue_node
                            .map_or(0, |_| usize::from(6 - self.queue_dir))
                        + 1
                }
                PHASE_RELAX => self.solid.len() * 4 * SWEEPS - self.relax + 1,
                PHASE_MAP => {
                    let remaining = self.solid.len().saturating_sub(self.map_cursor);
                    (if self.ambient == [0, 0] || self.solid_cells == 0 {
                        remaining
                    } else {
                        remaining
                            .saturating_mul(WAKE_CELLS as usize)
                            .saturating_sub(usize::from(self.ray_step))
                    }) + 1
                }
                _ => 1,
            }
        };
        build
            .saturating_add(usize::from(60 - self.blend))
            .saturating_add(usize::from(self.rebuild_pending))
    }

    /// Save occupancy, maps, queues, cursors and blend state.
    pub fn save(&self) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(SAVE_MAGIC);
        put_u16(&mut out, self.nx);
        put_u16(&mut out, self.ny);
        put_u16(&mut out, self.nz);
        put_i32(&mut out, self.ambient[0]);
        put_i32(&mut out, self.ambient[1]);
        out.push(self.blend);
        out.push(u8::from(self.building));
        out.push(u8::from(self.rebuild_pending));
        out.push(self.phase);
        put_u64(&mut out, self.solid.len() as u64);
        for &mask in &self.solid {
            put_u64(&mut out, mask);
        }
        for &mask in &self.parts {
            put_u64(&mut out, mask);
        }
        put_u32(&mut out, self.reach_generation);
        put_u64(&mut out, self.relax as u64);
        put_u64(&mut out, self.pressure_sum as u64);
        out.push(self.pressure_count);
        for &p in &self.pressure {
            put_i32(&mut out, p);
        }
        for &stamp in &self.reach_stamp {
            put_u32(&mut out, stamp);
        }
        for wind in &self.current {
            put_i32(&mut out, wind[0]);
            put_i32(&mut out, wind[1]);
        }
        for wind in &self.target {
            put_i32(&mut out, wind[0]);
            put_i32(&mut out, wind[1]);
        }
        put_u64(&mut out, self.seed_cursor as u64);
        put_u64(&mut out, self.queue.len() as u64);
        for &index in &self.queue {
            put_u64(&mut out, index as u64);
        }
        put_u64(&mut out, self.queue_node.map_or(u64::MAX, |v| v as u64));
        out.push(self.queue_dir);
        put_u64(&mut out, self.map_cursor as u64);
        out.push(self.ray_step);
        put_u16(&mut out, self.best_deficit);
        out
    }

    /// Load and validate a save created by [`Air::save`].
    pub fn load(bytes: &[u8]) -> Result<Self, String> {
        let mut input = Reader { bytes, at: 0 };
        if input.take(4)? != SAVE_MAGIC {
            return Err("invalid air save magic".into());
        }
        let nx = input.u16()?;
        let ny = input.u16()?;
        let nz = input.u16()?;
        if nx == 0 || ny == 0 || nz == 0 {
            return Err("air grid dimensions must be nonzero".into());
        }
        let count = usize::from(nx)
            .checked_mul(usize::from(ny))
            .and_then(|n| n.checked_mul(usize::from(nz)))
            .ok_or("air grid dimensions overflow")?;
        if count > u32::MAX as usize {
            return Err("air cell indices exceed u32".into());
        }
        let ambient = [input.i32()?, input.i32()?];
        let blend = input.u8()?;
        let building = input.bool()?;
        let rebuild_pending = input.bool()?;
        let phase = input.u8()?;
        if blend > 60
            || phase > PHASE_RELAX
            || (building && (phase == PHASE_IDLE || blend != 0))
            || (!building && rebuild_pending && blend == 60)
        {
            return Err("invalid air work phase or blend".into());
        }
        if input.u64()? != count as u64 {
            return Err("air cell count does not match dimensions".into());
        }
        input.require_items(count, 8)?;
        let mut solid = Vec::with_capacity(count);
        for _ in 0..count {
            solid.push(input.u64()?);
        }
        input.require_items(count, 8)?;
        let mut parts = Vec::with_capacity(count);
        for _ in 0..count {
            parts.push(input.u64()?);
        }
        let reach_generation = input.u32()?;
        let relax = usize::try_from(input.u64()?).map_err(|_| "invalid sweep")?;
        let pressure_sum = input.u64()? as i64;
        let pressure_count = input.u8()?;
        if relax > count * 4 * SWEEPS
            || (phase == PHASE_RELAX && relax == count * 4 * SWEEPS)
            || pressure_count > 3
        {
            return Err("invalid pressure cursor".into());
        }
        let mut pressure = Vec::with_capacity(count);
        for _ in 0..count {
            pressure.push(input.i32()?);
        }
        input.require_items(count, 4)?;
        let mut reach_stamp = Vec::with_capacity(count);
        for _ in 0..count {
            reach_stamp.push(input.u32()?);
        }
        input.require_items(count, 8)?;
        let mut current = Vec::with_capacity(count);
        for _ in 0..count {
            current.push([input.i32()?, input.i32()?]);
        }
        input.require_items(count, 8)?;
        let mut target = Vec::with_capacity(count);
        for _ in 0..count {
            target.push([input.i32()?, input.i32()?]);
        }
        let seed_cursor = usize::try_from(input.u64()?).map_err(|_| "air seed cursor overflow")?;
        if seed_cursor > count {
            return Err("invalid air seed cursor".into());
        }
        let queue_count = usize::try_from(input.u64()?).map_err(|_| "air queue size overflow")?;
        input.require_items(queue_count, 8)?;
        let mut queue = VecDeque::with_capacity(queue_count);
        let mut queued = BTreeSet::new();
        for _ in 0..queue_count {
            let index = usize::try_from(input.u64()?).map_err(|_| "air queue index overflow")?;
            if index >= count || !queued.insert(index) {
                return Err("invalid or duplicate air queue index".into());
            }
            queue.push_back(index);
        }
        let node_raw = input.u64()?;
        let queue_node = if node_raw == u64::MAX {
            None
        } else {
            let node = usize::try_from(node_raw).map_err(|_| "air work node overflow")?;
            if node >= count {
                return Err("invalid air work node".into());
            }
            Some(node)
        };
        let queue_dir = input.u8()?;
        let map_cursor = usize::try_from(input.u64()?).map_err(|_| "air map cursor overflow")?;
        let ray_step = input.u8()?;
        let best_deficit = input.u16()?;
        if queue_dir > 6
            || map_cursor > count
            || ray_step >= WAKE_CELLS as u8
            || u64::from(best_deficit) > Q
            || (queue_node.is_some() && phase != PHASE_REACH)
            || (phase == PHASE_SEED && seed_cursor >= count)
            || (building && blend != 0)
            || (!building && (!queue.is_empty() || queue_node.is_some()))
        {
            return Err("invalid air cursor state".into());
        }
        if input.at != bytes.len() {
            return Err("trailing bytes in air save".into());
        }
        let solid_cells = solid.iter().filter(|&&m| m != 0).count();
        let air = Self {
            nx,
            ny,
            nz,
            solid,
            parts,
            reach_stamp,
            reach_generation,
            pressure,
            relax,
            pressure_count,
            pressure_sum,
            current,
            target,
            ambient,
            solid_cells,
            building,
            rebuild_pending,
            phase,
            seed_cursor,
            queue,
            queue_node,
            queue_dir,
            map_cursor,
            ray_step,
            best_deficit,
            blend,
        };
        for i in 0..count {
            if air.parts[i] != air.compute_parts(i) {
                return Err("stored air parts disagree with solid voxels".into());
            }
        }
        if air.phase == PHASE_REACH {
            if let Some(node) = air.queue_node {
                if air.reach_stamp[node] != air.reach_generation {
                    return Err("air work cursor references unreachable cell".into());
                }
            }
        }
        Ok(air)
    }

    fn index(&self, x: u16, y: u16, z: u16) -> usize {
        assert!(
            x < self.nx && y < self.ny && z < self.nz,
            "air cell is outside grid"
        );
        usize::from(x)
            + usize::from(self.nx) * (usize::from(y) + usize::from(self.ny) * usize::from(z))
    }

    fn coords(&self, index: usize) -> (u16, u16, u16) {
        let nx = usize::from(self.nx);
        let ny = usize::from(self.ny);
        let x = index % nx;
        let y = index / nx % ny;
        let z = index / (nx * ny);
        (x as u16, y as u16, z as u16)
    }

    fn possible_parts(&self, index: usize) -> u64 {
        let (x, y, z) = self.coords(index);
        let mut valid = u64::MAX;
        if x + 1 == self.nx {
            valid &= 0x7777777777777777;
        }
        if y + 1 == self.ny {
            valid &= 0x0fff0fff0fff0fff;
        }
        if z + 1 == self.nz {
            valid &= 0x0000ffffffffffff;
        }
        valid
    }
    // Separable 2x2x2 OR of solids with the positive halo. Out-of-grid
    // origins are closed, so no artificial air path crosses a boundary.
    fn compute_parts(&self, index: usize) -> u64 {
        let (x, y, z) = self.coords(index);
        let nx = self.nx as usize;
        let nz = nx * self.ny as usize;
        let pair_x = |i: usize| {
            let a = self.solid[i];
            let b = if x + 1 < self.nx {
                self.solid[i + 1]
            } else {
                u64::MAX
            };
            a | ((a >> 1) & 0x7777777777777777) | ((b & 0x1111111111111111) << 3)
        };
        let pair_y = |i: usize| {
            let a = pair_x(i);
            let b = if y + 1 < self.ny {
                pair_x(i + nx)
            } else {
                u64::MAX
            };
            a | ((a >> 4) & 0x0fff0fff0fff0fff) | ((b & 0x000f000f000f000f) << 12)
        };
        let a = pair_y(index);
        let b = if z + 1 < self.nz {
            pair_y(index + nz)
        } else {
            u64::MAX
        };
        let valid = !(a | a >> 16 | b << 48);
        if valid == u64::MAX || valid == 0 {
            return valid;
        }
        // Never join opposite sides of a wall. While there is only one
        // transport slot, retain the largest component, then the lowest bit.
        let mut rest = valid;
        let mut largest = 0u64;
        while rest != 0 {
            let mut part = rest & rest.wrapping_neg();
            loop {
                let grown = (part
                    | ((part & 0x7777777777777777) << 1)
                    | ((part >> 1) & 0x7777777777777777)
                    | ((part & 0x0fff0fff0fff0fff) << 4)
                    | ((part >> 4) & 0x0fff0fff0fff0fff)
                    | part << 16
                    | part >> 16)
                    & valid;
                if grown == part {
                    break;
                }
                part = grown;
            }
            if part.count_ones() > largest.count_ones() {
                largest = part;
            }
            rest &= !part;
        }
        largest
    }

    fn is_boundary(&self, index: usize) -> bool {
        let (x, y, z) = self.coords(index);
        x == 0 || y == 0 || z == 0 || x + 1 == self.nx || y + 1 == self.ny || z + 1 == self.nz
    }

    fn neighbor(&self, index: usize, direction: u8) -> Option<usize> {
        let (x, y, z) = self.coords(index);
        match direction {
            0 if x > 0 => Some(index - 1),
            1 if x + 1 < self.nx => Some(index + 1),
            2 if y > 0 => Some(index - usize::from(self.nx)),
            3 if y + 1 < self.ny => Some(index + usize::from(self.nx)),
            4 if z > 0 => Some(index - usize::from(self.nx) * usize::from(self.ny)),
            5 if z + 1 < self.nz => Some(index + usize::from(self.nx) * usize::from(self.ny)),
            _ => None,
        }
    }

    fn connected(&self, a: usize, b: usize) -> bool {
        let (ax, ay, az) = self.coords(a);
        let (bx, by, bz) = self.coords(b);
        if bx == ax + 1 {
            self.face_open(a, b, 0) != 0
        } else if ax == bx + 1 {
            self.face_open(b, a, 0) != 0
        } else if by == ay + 1 {
            self.face_open(a, b, 1) != 0
        } else if ay == by + 1 {
            self.face_open(b, a, 1) != 0
        } else if bz == az + 1 {
            self.face_open(a, b, 2) != 0
        } else if az == bz + 1 {
            self.face_open(b, a, 2) != 0
        } else {
            false
        }
    }

    // a and b are adjacent in the positive direction of axis.
    fn face_open(&self, a: usize, b: usize, axis: u8) -> u32 {
        let (offset, mask) = match axis {
            0 => (3, 0x1111111111111111u64),
            1 => (12, 0x000f000f000f000f),
            _ => (48, 0xffff),
        };
        ((self.parts[a] >> offset) & self.parts[b] & mask).count_ones()
    }

    fn upwind_cell(&self, cell: usize, step: u32) -> Option<usize> {
        let (x, y, z) = self.coords(cell);
        let wx = i64::from(self.ambient[0]);
        let wz = i64::from(self.ambient[1]);
        let ax = wx.abs() as u64;
        let az = wz.abs() as u64;
        let major = ax.max(az);
        if major == 0 {
            return None;
        }
        let dx = ((ax * u64::from(step) + major / 2) / major) as i64;
        let dz = ((az * u64::from(step) + major / 2) / major) as i64;
        let sx = if wx > 0 {
            -dx
        } else if wx < 0 {
            dx
        } else {
            0
        };
        let sz = if wz > 0 {
            -dz
        } else if wz < 0 {
            dz
        } else {
            0
        };
        let ux = i64::from(x) + sx;
        let uz = i64::from(z) + sz;
        if ux < 0 || uz < 0 || ux >= i64::from(self.nx) || uz >= i64::from(self.nz) {
            None
        } else {
            Some(self.index(ux as u16, y, uz as u16))
        }
    }

    fn blocked_projection_q(&self, solid: u64) -> u64 {
        if solid == 0 {
            return 0;
        }
        let x_blocked = ((solid | solid >> 1 | solid >> 2 | solid >> 3) & 0x1111111111111111)
            .count_ones() as u64;
        let z_blocked =
            ((solid | solid >> 16 | solid >> 32 | solid >> 48) & 0xffff).count_ones() as u64;
        let wx = i64::from(self.ambient[0]).unsigned_abs();
        let wz = i64::from(self.ambient[1]).unsigned_abs();
        let denominator = 16 * (wx + wz);
        if denominator == 0 {
            0
        } else {
            // Partially sheltered openings attenuate both exposed area and speed.
            let open = Q - (x_blocked * wx + z_blocked * wz) * Q / denominator;
            Q - open * open / Q
        }
    }

    pub fn links(&self, i: usize) -> u8 {
        let mut links = 0;
        for dir in 0..6 {
            if self.neighbor(i, dir).is_some_and(|j| self.connected(i, j)) {
                links |= 1 << dir;
            }
        }
        links
    }

    pub fn outdoor(&self, index: usize) -> bool {
        self.parts[index] != 0 && self.is_outside(index)
    }

    pub fn ambient(&self) -> [i32; 2] {
        self.ambient
    }
    pub fn fingerprint(&self) -> u64 {
        let mut h = 0xcbf29ce484222325u64;
        let mut take = |v: u64| {
            h = (h ^ v).wrapping_mul(0x100000001b3).rotate_left(17);
        };
        let pair = |v: [i32; 2]| (v[0] as u32 as u64) << 32 | v[1] as u32 as u64;
        take(pair(self.ambient));
        take(self.blend as u64);
        take(self.reach_generation as u64);
        take(self.phase as u64);
        take(self.seed_cursor as u64);
        take(self.relax as u64);
        take(self.pressure_sum as u64);
        take(self.pressure_count as u64);
        take(self.map_cursor as u64);
        take(self.queue_dir as u64);
        take(self.queue_node.map_or(u64::MAX, |v| v as u64));
        take(self.ray_step as u64);
        take(self.best_deficit as u64);
        take(self.rebuild_pending as u64);
        for &i in &self.queue {
            take(i as u64);
        }
        // Occupancy is covered by the source block hashes.
        for &v in &self.current {
            take(pair(v));
        }
        if self.building || self.blend < 60 {
            for &v in &self.target {
                take(pair(v));
            }
        }
        for (&p, &g) in self.pressure.iter().zip(&self.reach_stamp) {
            take((p as u32 as u64) << 32 | u64::from(g));
        }
        h
    }
    pub fn map_ready(&self) -> bool {
        !self.building && self.blend == 0
    }
    pub fn open_mask(&self) -> Vec<u8> {
        (0..self.solid.len())
            .map(|i| if self.outdoor(i) { 255 } else { 0 })
            .collect()
    }

    fn is_outside(&self, index: usize) -> bool {
        self.solid_cells == 0 || self.reach_stamp[index] == self.reach_generation
    }

    fn flux(&self, cell: usize, d: usize) -> Option<i64> {
        let face = [0, 1, 4, 5][d];
        let v = i64::from(self.ambient[d / 2]) * if d % 2 == 0 { -1 } else { 1 };
        let Some(j) = self.neighbor(cell, face) else {
            return Some(v);
        };
        if !self.connected(cell, j) {
            return None;
        }
        Some(v + i64::from(self.pressure[j]) - i64::from(self.pressure[cell]))
    }

    fn finish_map_cell(&mut self, index: usize) {
        let possible = self.possible_parts(index).count_ones() as u64;
        let open = self.parts[index].count_ones() as u64;
        let porosity = if possible == 0 {
            0
        } else {
            open * Q / possible
        };
        let factor = porosity * (Q - u64::from(self.best_deficit)) / Q;
        self.target[index] = std::array::from_fn(|k| {
            let v = self.flux(index, 2 * k + 1).unwrap_or(0) - self.flux(index, 2 * k).unwrap_or(0);
            (v * factor as i64 / (2 * Q as i64)) as i32
        });
    }

    fn request_rebuild(&mut self) {
        if self.building || self.blend < 60 {
            self.rebuild_pending = true;
        } else {
            self.begin_rebuild();
        }
    }

    fn begin_rebuild(&mut self) {
        self.clear_work();
        self.relax = 0;
        self.pressure_count = 0;
        self.pressure_sum = 0;
        self.building = true;
        self.blend = 0;
        self.rebuild_pending = false;
        self.phase = if self.solid_cells == 0 {
            PHASE_MAP
        } else {
            PHASE_SEED
        };
        self.seed_cursor = 0;
        self.queue.clear();
        self.queue_node = None;
        self.queue_dir = 0;
        self.map_cursor = 0;
        self.ray_step = 0;
        self.best_deficit = 0;
        self.reach_generation = self.reach_generation.wrapping_add(1);
        if self.reach_generation == 0 {
            self.reach_stamp.fill(0);
            self.reach_generation = 1;
        }
    }

    fn clear_work(&mut self) {
        self.building = false;
        self.phase = PHASE_IDLE;
        self.seed_cursor = 0;
        self.queue.clear();
        self.queue_node = None;
        self.queue_dir = 0;
        self.map_cursor = 0;
        self.ray_step = 0;
        self.best_deficit = 0;
    }
}

fn wake_kernel_q(distance: u32) -> u64 {
    if distance >= WAKE_CELLS {
        return 0;
    }
    let remaining = u64::from(WAKE_CELLS - distance);
    let distance = u64::from(distance);
    remaining * remaining * (u64::from(WAKE_CELLS) + 2 * distance) * Q
        / u64::from(WAKE_CELLS).pow(3)
}

fn put_u16(out: &mut Vec<u8>, value: u16) {
    out.extend_from_slice(&value.to_le_bytes());
}
fn put_u32(out: &mut Vec<u8>, value: u32) {
    out.extend_from_slice(&value.to_le_bytes());
}
fn put_u64(out: &mut Vec<u8>, value: u64) {
    out.extend_from_slice(&value.to_le_bytes());
}
fn put_i32(out: &mut Vec<u8>, value: i32) {
    out.extend_from_slice(&value.to_le_bytes());
}

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn take(&mut self, count: usize) -> Result<&[u8], String> {
        let end = self
            .at
            .checked_add(count)
            .ok_or("air save offset overflow")?;
        let value = self.bytes.get(self.at..end).ok_or("truncated air save")?;
        self.at = end;
        Ok(value)
    }
    fn require_items(&self, count: usize, bytes_each: usize) -> Result<(), String> {
        let bytes = count
            .checked_mul(bytes_each)
            .ok_or("air save item count overflow")?;
        if bytes > self.bytes.len().saturating_sub(self.at) {
            return Err("truncated air save array".into());
        }
        Ok(())
    }
    fn u8(&mut self) -> Result<u8, String> {
        Ok(self.take(1)?[0])
    }
    fn bool(&mut self) -> Result<bool, String> {
        match self.u8()? {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err("invalid air save boolean".into()),
        }
    }
    fn u16(&mut self) -> Result<u16, String> {
        Ok(u16::from_le_bytes(self.take(2)?.try_into().unwrap()))
    }
    fn u32(&mut self) -> Result<u32, String> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }
    fn u64(&mut self) -> Result<u64, String> {
        Ok(u64::from_le_bytes(self.take(8)?.try_into().unwrap()))
    }
    fn i32(&mut self) -> Result<i32, String> {
        Ok(i32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build_map(air: &mut Air) {
        for _ in 0..100_000 {
            if !air.building {
                return;
            }
            assert!(air.advance(256) <= 256);
        }
        panic!("air map build exceeded test work limit");
    }

    fn finish_blend(air: &mut Air) {
        build_map(air);
        for _ in 0..60 {
            air.advance(0);
        }
        assert_eq!(air.pending(), 0);
    }

    fn wall_plane_x_with_two_by_two_opening() -> u64 {
        let mut mask = 0_u64;
        for z in 0..4_u32 {
            for y in 0..4_u32 {
                for x in 0..4_u32 {
                    let opening = (1..=2).contains(&y) && (1..=2).contains(&z);
                    if !opening {
                        mask |= 1_u64 << (x + 4 * y + 16 * z);
                    }
                }
            }
        }
        mask
    }

    #[test]
    fn one_cell_wall_is_solid_and_a_thin_partition_keeps_two_air_sides() {
        let mut air = Air::new(3, 3, 3);
        air.set_solid(1, 1, 1, u64::MAX);
        assert_eq!(air.parts[air.index(1, 1, 1)], 0);

        let thin_x_plane = (0..4_u32)
            .flat_map(|z| (0..4_u32).map(move |y| 1 + 4 * y + 16 * z))
            .fold(0_u64, |mask, bit| mask | (1_u64 << bit));
        air.set_solid(1, 1, 1, thin_x_plane);
        let clear = air.parts[air.index(1, 1, 1)];
        assert_ne!(clear, 0);
        assert_ne!(clear.count_ones(), 64);
    }

    #[test]
    fn internal_wall_cannot_join_opposite_faces() {
        let mut a = Air::new(4, 4, 4);
        a.set_solid(1, 1, 1, 0x4444444444444444);
        assert_ne!(a.links(a.index(1, 1, 1)) & 3, 3);
    }

    #[test]
    fn two_by_two_voxel_opening_connects_the_neighboring_air_cells() {
        let mut air = Air::new(3, 3, 3);
        air.set_solid(1, 1, 1, wall_plane_x_with_two_by_two_opening());
        assert!(air.face_open(air.index(0, 1, 1), air.index(1, 1, 1), 0) > 0);
        assert!(air.face_open(air.index(1, 1, 1), air.index(2, 1, 1), 0) > 0);
        air.set_wind(320, 0);
        finish_blend(&mut air);
        assert!(air.wind(2, 1, 1)[0] > 0);
    }

    #[test]
    fn closed_room_has_no_exterior_wind() {
        let mut air = Air::new(5, 3, 3);
        for (x, y, z) in [
            (1, 1, 1),
            (3, 1, 1),
            (2, 0, 1),
            (2, 2, 1),
            (2, 1, 0),
            (2, 1, 2),
        ] {
            air.set_solid(x, y, z, u64::MAX);
        }
        air.set_wind(320, -120);
        finish_blend(&mut air);
        assert_eq!(air.wind(2, 1, 1), [0, 0]);
        assert!(!air.outdoor(air.index(2, 1, 1)));
    }

    #[test]
    fn obstacle_shadow_is_strong_at_two_metres_and_recovers_by_eight() {
        let mut air = Air::new(24, 3, 3);
        air.set_solid(4, 1, 1, u64::MAX);
        air.set_wind(320, 0);
        finish_blend(&mut air);
        let near = air.wind(8, 1, 1)[0].unsigned_abs();
        let far = air.wind(20, 1, 1)[0].unsigned_abs();
        assert!(near * 100 <= 320 * 40, "near shadow was {near} cm/s");
        assert!(far * 100 >= 320 * 70, "far wind was {far} cm/s");
    }

    #[test]
    fn blend_is_exactly_sixty_advance_ticks() {
        let mut air = Air::new(1, 1, 1);
        air.set_wind(600, -300);
        build_map(&mut air);
        assert_eq!(air.wind(0, 0, 0), [0, 0]);
        for _ in 0..30 {
            air.advance(0);
        }
        assert_eq!(air.wind(0, 0, 0), [300, -150]);
        for _ in 0..30 {
            air.advance(0);
        }
        assert_eq!(air.wind(0, 0, 0), [600, -300]);
        assert_eq!(air.pending(), 0);
    }

    #[test]
    fn changes_during_blend_queue_a_new_map_without_jumping() {
        let mut air = Air::new(1, 1, 1);
        air.set_wind(600, 0);
        build_map(&mut air);
        for _ in 0..20 {
            air.advance(0);
        }
        let before = air.wind(0, 0, 0);
        air.set_wind(0, 600);
        assert_eq!(air.wind(0, 0, 0), before);
        assert!(air.rebuild_pending);

        for _ in 0..40 {
            air.advance(0);
        }
        assert!(air.building);
        assert_eq!(air.wind(0, 0, 0), [600, 0]);
        build_map(&mut air);
        for _ in 0..60 {
            air.advance(0);
        }
        assert_eq!(air.wind(0, 0, 0), [0, 600]);
        assert_eq!(air.pending(), 0);
    }

    #[test]
    fn restart_during_connection_work_is_bitwise_reproducible() {
        let mut uninterrupted = Air::new(5, 3, 3);
        uninterrupted.set_solid(2, 1, 1, wall_plane_x_with_two_by_two_opening());
        uninterrupted.set_wind(-210, 90);
        uninterrupted.advance(19);
        let bytes = uninterrupted.save();
        let mut resumed = Air::load(&bytes).unwrap();
        assert_eq!(resumed.save(), bytes);
        finish_blend(&mut uninterrupted);
        finish_blend(&mut resumed);
        assert_eq!(uninterrupted.save(), resumed.save());
        for z in 0..3 {
            for y in 0..3 {
                for x in 0..5 {
                    assert_eq!(uninterrupted.wind(x, y, z), resumed.wind(x, y, z));
                }
            }
        }
    }

    #[test]
    fn load_rejects_truncated_or_extended_data() {
        let air = Air::new(1, 1, 1);
        let mut bytes = air.save();
        assert!(Air::load(&bytes[..bytes.len() - 1]).is_err());
        bytes.push(0);
        assert!(Air::load(&bytes).is_err());
    }
}
