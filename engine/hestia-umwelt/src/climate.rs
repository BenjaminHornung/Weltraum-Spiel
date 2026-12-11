use crate::{
    Reader,
    commands::Commands,
    weather::{MAX_TICK, V4Profile, sample_v4},
};
const COLUMNS: u32 = 4096;
const CHUNK: u32 = 32;

pub struct Climate {
    seed: u32,
    start: u32,
    speed: u32,
    profile: u32,
    commands: Commands,
    pub local: [i32; 8],
    // Derived presentation cache, independent of the authoritative point sample.
    sky: Vec<i32>,
    ready: bool,
}

impl Climate {
    pub fn new(seed: u32, site: u32) -> Self {
        Self {
            seed: (seed & 0x7fff_ffff) ^ ((seed >> 31) * 0x4ab3_34d1),
            start: 9 * 3600,
            speed: 1,
            profile: if site == 2 { 2 } else { 0 },
            commands: Commands::default(),
            local: [0; 8],
            sky: vec![],
            ready: false,
        }
    }
    pub fn configure(&mut self, start: u32, speed: u32, profile: u32) -> Result<(), String> {
        if profile > 2 || speed > 3600 || i64::from(start) * 60 > MAX_TICK {
            return Err("invalid weather clock or profile".into());
        }
        self.start = start;
        self.speed = speed;
        self.profile = profile;
        Ok(())
    }
    pub fn insert(&mut self, values: &[i64]) -> Result<(), String> {
        self.commands.insert(values)
    }
    pub fn time(&self, tick: u32) -> i64 {
        i64::from(self.start) * 60 + i64::from(tick) * i64::from(self.speed)
    }
    fn sample(&self, tick: u32, x: i64, z: i64) -> Result<[i32; 8], String> {
        let profile = match self.profile {
            1 => V4Profile::Cold,
            2 => V4Profile::Desert,
            _ => V4Profile::Temperate,
        };
        let t = self.time(tick);
        let mut v = sample_v4(self.seed, profile, t, x, z)
            .map_err(|e| e.to_string())?
            .as_array();
        self.commands.apply(x, z, t, &mut v);
        Ok(v)
    }
    pub fn advance(&mut self, tick: u32, restore: bool) -> Result<u32, String> {
        self.local = self.sample(tick, 3200, 3200)?;
        let cycle = COLUMNS / CHUNK;
        let pos = tick % cycle;
        self.ready = false;
        if tick > 0 && self.speed == 0 && !restore {
            return Ok(64);
        }
        // Region is 25.6 km wide to cover distant low-angle solar rays. All
        // strips in a generation have the same timestamp, even on restore.
        let first = tick.saturating_sub(1) / cycle * cycle;
        let end = if pos == 0 { COLUMNS } else { pos * CHUNK };
        let start = if tick == 0 || restore { 0 } else { end - CHUNK };
        if start == 0 {
            self.sky.clear();
        }
        for i in start..end {
            let at = |n: u32| 3200 + (i64::from(n) - 32) * 40000;
            let v = self.sample(first, at(i % 64), at(i / 64))?;
            self.sky.extend([v[0], v[1], v[2], v[6]]);
        }
        self.ready = end == COLUMNS;
        Ok(64 * (1 + end - start))
    }
    pub fn clouds(&self) -> Vec<i32> {
        if self.ready { self.sky.clone() } else { vec![] }
    }
    pub fn save(&self, out: &mut Vec<u8>) {
        for v in [self.start, self.speed, self.profile] {
            super::put(out, v);
        }
        super::data(out, &self.commands.save());
    }
    pub fn load(&mut self, r: &mut Reader<'_>, tick: u32) -> Result<(), String> {
        self.configure(r.number()?, r.number()?, r.number()?)?;
        let n = r.number()? as usize;
        self.commands = Commands::load(r.0.split_off(..n).ok_or("truncated weather commands")?)?;
        self.advance(tick, true)?;
        Ok(())
    }
}
