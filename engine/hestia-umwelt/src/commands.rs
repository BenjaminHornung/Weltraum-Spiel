//! Deterministic Wetterfeld_3 command log and application, using only std.
//!
//! `insert` accepts 22 signed i64 values in this order:
//! `seq,start,fade_in,hold,fade_out,x,z,radius_x,radius_z,inner_bp,
//! cosine,sine,rotation_denominator,drift,target[7],temperature_centi_c`.
//! Commands are sorted by `(start_tick, seq)` and blended in that order.
//!
//! `save`/`load` use a canonical private format: 8-byte magic `HESTIAWC`,
//! little-endian u16 version 1, u8 command count, then 22 little-endian i64s
//! per command. Noncanonical order, malformed lengths, unknown versions and
//! invalid commands are rejected. The eighth target is restricted to i32
//! because `apply` writes into `[i32; 8]`; its unit is 1/100 °C.

const MAGIC: [u8; 8] = *b"HESTIAWC";
const SAVE_VERSION: u16 = 1;
const HEADER_BYTES: usize = MAGIC.len() + 2 + 1;
const FIELD_COUNT: usize = 22;
const COMMAND_BYTES: usize = FIELD_COUNT * core::mem::size_of::<i64>();
const MAX_COMMANDS: usize = 64;

const Q: i64 = 65_536;
const BP: i64 = 10_000;
const CELL_CM: i64 = 25_000;
const KEY_TICKS: i64 = 3_600;
const HZ: i64 = 60;
const DAY_TICKS: i64 = 86_400 * HZ;
const MAX_TICK: i64 = DAY_TICKS * 365 * 100;
const MAX_COORD_CM: i64 = 1_000_000_000_000;

const SEQ: usize = 0;
const START: usize = 1;
const FADE_IN: usize = 2;
const HOLD: usize = 3;
const FADE_OUT: usize = 4;
const CENTER_X: usize = 5;
const CENTER_Z: usize = 6;
const RADIUS_X: usize = 7;
const RADIUS_Z: usize = 8;
const INNER_BP: usize = 9;
const COSINE: usize = 10;
const SINE: usize = 11;
const ROTATION_DENOMINATOR: usize = 12;
const DRIFT: usize = 13;
const TARGET: usize = 14;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Command {
    fields: [i64; FIELD_COUNT],
    end_tick: i64,
}

impl Command {
    fn new(fields: [i64; FIELD_COUNT]) -> Result<Self, String> {
        let seq = fields[SEQ];
        let start = fields[START];
        let fade_in = fields[FADE_IN];
        let hold = fields[HOLD];
        let fade_out = fields[FADE_OUT];
        if !(0..(1_i64 << 32)).contains(&seq) {
            return Err("invalid command sequence".into());
        }
        if !(0..=MAX_TICK).contains(&start)
            || !(KEY_TICKS..=MAX_TICK).contains(&fade_in)
            || !(0..=MAX_TICK).contains(&hold)
            || !(KEY_TICKS..=MAX_TICK).contains(&fade_out)
        {
            return Err("invalid command time field".into());
        }
        let end_tick = start
            .checked_add(fade_in)
            .and_then(|v| v.checked_add(hold))
            .and_then(|v| v.checked_add(fade_out))
            .filter(|&v| v <= MAX_TICK)
            .ok_or_else(|| "command end exceeds time domain".to_owned())?;

        if !(-MAX_COORD_CM..=MAX_COORD_CM).contains(&fields[CENTER_X])
            || !(-MAX_COORD_CM..=MAX_COORD_CM).contains(&fields[CENTER_Z])
        {
            return Err("invalid command centre".into());
        }
        if !(CELL_CM..=100_000_000).contains(&fields[RADIUS_X])
            || !(CELL_CM..=100_000_000).contains(&fields[RADIUS_Z])
            || !(0..BP).contains(&fields[INNER_BP])
        {
            return Err("invalid command ellipse".into());
        }
        if fields[RADIUS_X].min(fields[RADIUS_Z]) * (BP - fields[INNER_BP]) / BP < CELL_CM {
            return Err("command edge is thinner than one weather cell".into());
        }
        let denominator = fields[ROTATION_DENOMINATOR];
        let cosine = fields[COSINE];
        let sine = fields[SINE];
        if !(1..=32_767).contains(&denominator)
            || !(-denominator..=denominator).contains(&cosine)
            || !(-denominator..=denominator).contains(&sine)
        {
            return Err("invalid command rotation components".into());
        }
        if cosine * cosine + sine * sine != denominator * denominator {
            return Err("command rotation is not a Pythagorean triple".into());
        }
        if fields[DRIFT] != 0 && fields[DRIFT] != 1 {
            return Err("invalid command drift selector".into());
        }

        const MINIMUM: [i64; 7] = [0, 400, 0, 0, -3_000, -3_000, 0];
        const MAXIMUM: [i64; 7] = [BP, 3_000, 60_000, BP, 3_000, 3_000, BP];
        for channel in 0..7 {
            let target = fields[TARGET + channel];
            if !(MINIMUM[channel]..=MAXIMUM[channel]).contains(&target) {
                return Err("cell target outside documented bounds".into());
            }
        }
        if !(i64::from(i32::MIN)..=i64::from(i32::MAX)).contains(&fields[TARGET + 7]) {
            return Err("temperature target must fit the i32 output field".into());
        }
        Ok(Self { fields, end_tick })
    }

    fn key(&self) -> (i64, i64) {
        (self.fields[START], self.fields[SEQ])
    }

    fn command_weight(&self, x: i64, z: i64, tick: i64) -> i64 {
        let f = &self.fields;
        let elapsed = (tick - f[START]).clamp(0, self.end_tick - f[START]);
        let center_x = f[CENTER_X] + f[DRIFT] * (300 * elapsed / HZ);
        let center_z = f[CENTER_Z] + f[DRIFT] * (90 * elapsed / HZ);
        let dx = x - center_x;
        let dz = z - center_z;
        let u = floor_div(dx * f[COSINE] + dz * f[SINE], f[ROTATION_DENOMINATOR]);
        let v = floor_div(-dx * f[SINE] + dz * f[COSINE], f[ROTATION_DENOMINATOR]);
        let abs_u = u.abs();
        let abs_v = v.abs();
        if abs_u > f[RADIUS_X] || abs_v > f[RADIUS_Z] {
            return 0;
        }
        let nx = abs_u.min(f[RADIUS_X]) * Q / f[RADIUS_X];
        let nz = abs_v.min(f[RADIUS_Z]) * Q / f[RADIUS_Z];
        let radius_squared = nx * nx + nz * nz;
        let inner = f[INNER_BP] * Q / BP;
        let spatial = smooth(floor_div(
            (Q * Q - radius_squared) * Q,
            Q * Q - inner * inner,
        ));
        let incoming = smooth(ramp(tick - f[START], 0, f[FADE_IN]));
        let outgoing = smooth(ramp(self.end_tick - tick, 0, f[FADE_OUT]));
        incoming.min(outgoing) * spatial / Q
    }
}

/// A sorted, bounded sequence of immutable weather commands.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Commands {
    entries: Vec<Command>,
}

impl Commands {
    /// Validate and insert one 22-field command, preserving the canonical
    /// `(start_tick, seq)` order. Rejected inserts do not mutate the log.
    pub fn insert(&mut self, values: &[i64]) -> Result<(), String> {
        if values.len() != FIELD_COUNT {
            return Err("command must contain exactly 22 integer fields".into());
        }
        if self.entries.len() >= MAX_COMMANDS {
            return Err("command log outside 64-entry limit".into());
        }
        let mut fields = [0_i64; FIELD_COUNT];
        fields.copy_from_slice(values);
        let command = Command::new(fields)?;
        if self
            .entries
            .iter()
            .any(|entry| entry.fields[SEQ] == fields[SEQ])
        {
            return Err("duplicate command sequence".into());
        }
        let index = self
            .entries
            .partition_point(|entry| entry.key() < command.key());
        self.entries.insert(index, command);
        Ok(())
    }

    /// Apply sorted target blends to the seven weather values and the eighth
    /// centi-degree Celsius value. The caller must pass a valid weather query
    /// coordinate/tick; out-of-domain coordinates or ticks leave `values`
    /// unchanged because this API has no error return.
    pub fn apply(&self, x_cm: i64, z_cm: i64, tick: i64, values: &mut [i32; 8]) {
        if !(0..=MAX_TICK).contains(&tick)
            || !(-MAX_COORD_CM..=MAX_COORD_CM).contains(&x_cm)
            || !(-MAX_COORD_CM..=MAX_COORD_CM).contains(&z_cm)
        {
            return;
        }
        for command in &self.entries {
            let weight = command.command_weight(x_cm, z_cm, tick);
            for (channel, value) in values.iter_mut().enumerate() {
                let target = command.fields[TARGET + channel];
                *value = mix(i64::from(*value), target, weight) as i32;
            }
        }
    }

    /// Canonical version-1 little-endian command bytes.
    pub fn save(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(HEADER_BYTES + self.entries.len() * COMMAND_BYTES);
        bytes.extend_from_slice(&MAGIC);
        bytes.extend_from_slice(&SAVE_VERSION.to_le_bytes());
        bytes.push(self.entries.len() as u8);
        for command in &self.entries {
            for value in command.fields {
                bytes.extend_from_slice(&value.to_le_bytes());
            }
        }
        bytes
    }

    /// Load and validate canonical version-1 command bytes.
    pub fn load(bytes: &[u8]) -> Result<Self, String> {
        if bytes.len() < HEADER_BYTES || bytes[..MAGIC.len()] != MAGIC {
            return Err("invalid command save magic or truncated header".into());
        }
        let version = u16::from_le_bytes([bytes[8], bytes[9]]);
        if version != SAVE_VERSION {
            return Err("unsupported command save version".into());
        }
        let count = usize::from(bytes[10]);
        if count > MAX_COMMANDS {
            return Err("command log outside 64-entry limit".into());
        }
        let expected_len = HEADER_BYTES + count * COMMAND_BYTES;
        if bytes.len() != expected_len {
            return Err("command save has an invalid byte length".into());
        }

        let mut result = Self::default();
        let mut cursor = HEADER_BYTES;
        for _ in 0..count {
            let mut fields = [0_i64; FIELD_COUNT];
            for field in &mut fields {
                let end = cursor + core::mem::size_of::<i64>();
                *field = i64::from_le_bytes(bytes[cursor..end].try_into().unwrap());
                cursor = end;
            }
            result.insert(&fields)?;
        }
        if result.save() != bytes {
            return Err("command save is not in canonical sorted order".into());
        }
        Ok(result)
    }
}

fn floor_div(numerator: i64, denominator: i64) -> i64 {
    numerator.div_euclid(denominator)
}

fn mix(a: i64, b: i64, weight: i64) -> i64 {
    floor_div(a * (Q - weight) + b * weight, Q)
}

fn smooth(weight: i64) -> i64 {
    let w = weight.clamp(0, Q);
    w * w * (3 * Q - 2 * w) / (Q * Q)
}

fn ramp(value: i64, low: i64, high: i64) -> i64 {
    floor_div((value - low) * Q, high - low).clamp(0, Q)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FULL_TARGET: [i64; 8] = [10_000, 3_000, 60_000, 10_000, 3_000, 3_000, 10_000, 1_250];

    fn fields(
        seq: i64,
        start: i64,
        fade_in: i64,
        hold: i64,
        fade_out: i64,
        center_x: i64,
        center_z: i64,
        radius_x: i64,
        radius_z: i64,
        inner_bp: i64,
        cosine: i64,
        sine: i64,
        rotation_denominator: i64,
        drift: i64,
        target: [i64; 8],
    ) -> [i64; 22] {
        let mut result = [0_i64; 22];
        result[..14].copy_from_slice(&[
            seq,
            start,
            fade_in,
            hold,
            fade_out,
            center_x,
            center_z,
            radius_x,
            radius_z,
            inner_bp,
            cosine,
            sine,
            rotation_denominator,
            drift,
        ]);
        result[14..].copy_from_slice(&target);
        result
    }

    fn native_command() -> [i64; 22] {
        fields(
            10,
            3_599,
            3_600,
            7_200,
            3_600,
            0,
            0,
            100_000,
            100_000,
            2_500,
            1,
            0,
            1,
            0,
            FULL_TARGET,
        )
    }

    #[test]
    fn native_weight_vectors_cover_negative_seam_and_ellipse_edge() {
        let mut commands = Commands::default();
        commands.insert(&native_command()).unwrap();
        let command = commands.entries[0];

        // Raw W3 weather_native.cpp vectors (x, z, tick -> weight, centre x/z).
        assert_eq!(
            command.command_weight(-1_000_000_000_000, 1_000_000_000_000, 0),
            0
        );
        assert_eq!(command.command_weight(-50_000, -50_000, 7_198), 36_038);
        assert_eq!(command.command_weight(-25_001, 0, 7_198), 65_535);
        assert_eq!(command.command_weight(-100_001, 0, 7_198), 0);

        let mut output = [0_i32; 8];
        commands.apply(-25_001, 0, 7_198, &mut output);
        assert_eq!(output[0], 9_999);
        assert_eq!(output[7], 1_249);
    }

    #[test]
    fn rotated_ellipse_agrees_on_the_major_axis_and_clips_the_edge() {
        let unrotated = fields(
            1,
            0,
            3_600,
            7_200,
            3_600,
            0,
            0,
            200_000,
            100_000,
            0,
            1,
            0,
            1,
            0,
            FULL_TARGET,
        );
        let rotated = fields(
            1,
            0,
            3_600,
            7_200,
            3_600,
            0,
            0,
            200_000,
            100_000,
            0,
            3,
            4,
            5,
            0,
            FULL_TARGET,
        );
        let a = Command::new(unrotated).unwrap();
        let b = Command::new(rotated).unwrap();
        assert_eq!(
            a.command_weight(100_000, 0, 3_600),
            b.command_weight(60_000, 80_000, 3_600)
        );
        assert_eq!(b.command_weight(-80_000, 60_000, 3_600), 0);
    }

    #[test]
    fn drift_uses_the_canonical_upper_wind_velocity() {
        let moving = fields(
            1,
            0,
            3_600,
            1_000_000,
            3_600,
            0,
            0,
            400_000,
            400_000,
            0,
            1,
            0,
            1,
            1,
            FULL_TARGET,
        );
        let command = Command::new(moving).unwrap();
        let earlier = command.command_weight(43_000, 5_400, 3_600);
        let later = command.command_weight(1_123_000, 329_400, 219_600);
        assert_eq!(earlier, later);
    }

    #[test]
    fn insertion_and_application_use_start_then_sequence_order() {
        let first = fields(
            1,
            0,
            3_600,
            0,
            3_600,
            0,
            0,
            25_000,
            25_000,
            0,
            1,
            0,
            1,
            0,
            [100, 400, 0, 0, 0, 0, 0, 100],
        );
        let second = fields(
            2,
            0,
            3_600,
            0,
            3_600,
            0,
            0,
            25_000,
            25_000,
            0,
            1,
            0,
            1,
            0,
            [200, 400, 0, 0, 0, 0, 0, 200],
        );
        let mut a = Commands::default();
        a.insert(&second).unwrap();
        a.insert(&first).unwrap();
        let mut b = Commands::default();
        b.insert(&first).unwrap();
        b.insert(&second).unwrap();
        assert_eq!(a.save(), b.save());
        assert_eq!(
            a.entries.iter().map(|c| c.fields[SEQ]).collect::<Vec<_>>(),
            [1, 2]
        );
        let mut va = [0_i32; 8];
        let mut vb = [0_i32; 8];
        a.apply(0, 0, 1_800, &mut va);
        b.apply(0, 0, 1_800, &mut vb);
        assert_eq!(va, vb);
        assert_ne!(va[0], 100);
    }

    #[test]
    fn insertion_is_validated_atomic_and_bounded() {
        let good = native_command();
        let mut commands = Commands::default();
        assert!(commands.insert(&good[..21]).is_err());
        let mut bad = good;
        bad[12] = 2;
        assert!(commands.insert(&bad).is_err());
        assert!(commands.entries.is_empty());
        for (index, value) in [
            (SEQ, -1),
            (FADE_IN, KEY_TICKS - 1),
            (START, MAX_TICK - 1_000),
            (CENTER_X, MAX_COORD_CM + 1),
            (RADIUS_X, CELL_CM - 1),
            (INNER_BP, BP),
            (DRIFT, 2),
            (TARGET, BP + 1),
            (TARGET + 7, i64::from(i32::MAX) + 1),
        ] {
            let mut invalid = good;
            invalid[index] = value;
            assert!(commands.insert(&invalid).is_err(), "field index {index}");
        }
        let mut thin_edge = good;
        thin_edge[RADIUS_X] = CELL_CM;
        thin_edge[RADIUS_Z] = CELL_CM;
        thin_edge[INNER_BP] = 1;
        assert!(commands.insert(&thin_edge).is_err());
        commands.insert(&good).unwrap();
        assert!(commands.insert(&good).is_err());

        let mut full = Commands::default();
        for seq in 0..MAX_COMMANDS as i64 {
            let mut fields = good;
            fields[SEQ] = seq;
            full.insert(&fields).unwrap();
        }
        let mut overflow = good;
        overflow[SEQ] = MAX_COMMANDS as i64;
        assert!(full.insert(&overflow).is_err());
        assert_eq!(full.entries.len(), MAX_COMMANDS);
    }

    #[test]
    fn save_load_roundtrip_is_versioned_canonical_and_strict() {
        let empty = Commands::default().save();
        assert_eq!(&empty[..8], b"HESTIAWC");
        assert_eq!(&empty[8..10], &1_u16.to_le_bytes());
        assert_eq!(empty[10], 0);
        assert_eq!(Commands::load(&empty).unwrap(), Commands::default());

        let mut commands = Commands::default();
        let mut later = native_command();
        later[SEQ] = 2;
        later[START] = 10_000;
        commands.insert(&later).unwrap();
        let mut earlier = native_command();
        earlier[SEQ] = 3;
        earlier[START] = 0;
        commands.insert(&earlier).unwrap();
        let saved = commands.save();
        assert_eq!(Commands::load(&saved).unwrap(), commands);

        assert!(Commands::load(b"short").is_err());
        let mut wrong_version = saved.clone();
        wrong_version[8] = 2;
        assert!(Commands::load(&wrong_version).is_err());
        assert!(Commands::load(&saved[..saved.len() - 1]).is_err());
        let mut noncanonical = saved.clone();
        let first_record = HEADER_BYTES;
        let second_record = first_record + COMMAND_BYTES;
        let first = noncanonical[first_record..second_record].to_vec();
        let second = noncanonical[second_record..second_record + COMMAND_BYTES].to_vec();
        noncanonical[first_record..second_record].copy_from_slice(&second);
        noncanonical[second_record..second_record + COMMAND_BYTES].copy_from_slice(&first);
        assert!(Commands::load(&noncanonical).is_err());
    }
}
