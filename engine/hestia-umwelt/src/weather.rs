//! Integer weather field. Apply sorted local commands after interpolation.
//!
//! `sample_v3` preserves Wetterfeld_3's seven channels and exact arithmetic.
//! Inputs use a 60 Hz simulation tick and world coordinates in centimetres.
//! Weather nodes are 250 m apart and keyed once per game minute.
//!
//! `sample_v4` is a separately versioned profile surface: temperate uses the
//! v3 temperate profile, cold uses v3 humid, and desert uses v3 dry. It adds
//! an eighth temperature in 1/100 °C. Its deliberately simple assumptions
//! are: a 365-day year with the cold minimum at day 0 and warm maximum halfway
//! through the year; a daily triangle with minimum at 00:00 and maximum at
//! 14:00; independent seasonal and daily offsets. These are game curves, not
//! a latitude, astronomy, or physical climate model.

use core::fmt;

pub const MODEL_V3_VERSION: &str = "hestia-weather-integer-v3";
pub const MODEL_V4_VERSION: &str = "hestia-weather-integer-v4";
pub const TICKS_PER_SECOND: i64 = 60;
pub const WEATHER_CELL_CM: i64 = 25_000;
pub const WEATHER_KEY_TICKS: i64 = 3_600;
pub const DAY_TICKS: i64 = 86_400 * TICKS_PER_SECOND;
pub const MAX_TICK: i64 = DAY_TICKS * 365 * 100;
pub const MAX_COORD_CM: i64 = 1_000_000_000_000;

const Q: i64 = 65_536;
const BP: i64 = 10_000;
const MASK: u64 = (1_u64 << 31) - 1;
const SUB: i64 = 65_536;
const REGIME_SCALE_CM: i64 = 40_000_000;
const REGIME_PERIOD_S: i64 = 259_200;
const YEAR_TICKS: i64 = DAY_TICKS * 365;

/// Canonical seven-channel order used by Wetterfeld_3.
pub const CHANNELS_V3: [&str; 7] = [
    "cloud_bp",
    "cloud_base_m",
    "rain_um_h",
    "fog_potential_bp",
    "wind_x_cm_s",
    "wind_z_cm_s",
    "storm_bp",
];
pub const CHANNELS_V4: [&str; 8] = [
    "cloud_bp",
    "cloud_base_m",
    "rain_um_h",
    "fog_potential_bp",
    "wind_x_cm_s",
    "wind_z_cm_s",
    "storm_bp",
    "temperature_centi_c",
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WeatherError {
    SeedOutOfRange,
    TickOutOfRange,
    CoordinateOutOfRange,
}

impl fmt::Display for WeatherError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SeedOutOfRange => f.write_str("seed must be an unsigned 31-bit integer"),
            Self::TickOutOfRange => f.write_str("tick is outside the versioned weather domain"),
            Self::CoordinateOutOfRange => {
                f.write_str("world coordinate is outside the versioned weather domain")
            }
        }
    }
}

impl std::error::Error for WeatherError {}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum V3Profile {
    Temperate,
    Dry,
    Humid,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum V4Profile {
    Temperate,
    Cold,
    Desert,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Weather7 {
    pub cloud_bp: i32,
    pub cloud_base_m: i32,
    pub rain_um_h: i32,
    pub fog_potential_bp: i32,
    pub wind_x_cm_s: i32,
    pub wind_z_cm_s: i32,
    pub storm_bp: i32,
}

impl Weather7 {
    pub const fn as_array(self) -> [i32; 7] {
        [
            self.cloud_bp,
            self.cloud_base_m,
            self.rain_um_h,
            self.fog_potential_bp,
            self.wind_x_cm_s,
            self.wind_z_cm_s,
            self.storm_bp,
        ]
    }

    fn from_array(v: [i64; 7]) -> Self {
        Self {
            cloud_bp: v[0] as i32,
            cloud_base_m: v[1] as i32,
            rain_um_h: v[2] as i32,
            fog_potential_bp: v[3] as i32,
            wind_x_cm_s: v[4] as i32,
            wind_z_cm_s: v[5] as i32,
            storm_bp: v[6] as i32,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Weather8 {
    pub weather: Weather7,
    /// Temperature in hundredths of one degree Celsius.
    pub temperature_centi_c: i32,
}

impl Weather8 {
    pub const fn as_array(self) -> [i32; 8] {
        [
            self.weather.cloud_bp,
            self.weather.cloud_base_m,
            self.weather.rain_um_h,
            self.weather.fog_potential_bp,
            self.weather.wind_x_cm_s,
            self.weather.wind_z_cm_s,
            self.weather.storm_bp,
            self.temperature_centi_c,
        ]
    }
}

#[derive(Clone, Copy)]
struct Climate {
    rain_threshold: i64,
    rain_gain: i64,
    regime_threshold: i64,
    carrier_divisor: i64,
    cloud_shift: i64,
    fog_threshold: i64,
}

impl V3Profile {
    const fn climate(self) -> Climate {
        match self {
            Self::Temperate => Climate {
                rain_threshold: 6_420,
                rain_gain: 1_965,
                regime_threshold: 3_500,
                carrier_divisor: 12,
                cloud_shift: 0,
                fog_threshold: 5_800,
            },
            Self::Dry => Climate {
                rain_threshold: 7_000,
                rain_gain: 2_840,
                regime_threshold: 7_300,
                carrier_divisor: 12,
                cloud_shift: 900,
                fog_threshold: 7_650,
            },
            Self::Humid => Climate {
                rain_threshold: 5_850,
                rain_gain: 2_070,
                regime_threshold: 1_000,
                carrier_divisor: 4,
                cloud_shift: -500,
                fog_threshold: 3_700,
            },
        }
    }
}

impl V4Profile {
    /// Profile relationship requested for v4: cold derives from humid and
    /// desert from dry; temperate keeps its existing climate profile.
    pub const fn source_v3_profile(self) -> V3Profile {
        match self {
            Self::Temperate => V3Profile::Temperate,
            Self::Cold => V3Profile::Humid,
            Self::Desert => V3Profile::Dry,
        }
    }

    const fn temperature_parameters(self) -> (i64, i64, i64) {
        // (mean, annual half-range, daily half-range), in centi-degrees C.
        match self {
            Self::Temperate => (1_500, 1_000, 500),
            Self::Cold => (200, 1_600, 400),
            Self::Desert => (2_800, 500, 1_200),
        }
    }
}

/// Query the seven Wetterfeld_3 values. The `tick` clock advances at 60 Hz;
/// `x_cm` and `z_cm` are signed world centimetres. No commands are applied.
pub fn sample_v3(
    seed: u32,
    profile: V3Profile,
    tick: i64,
    x_cm: i64,
    z_cm: i64,
) -> Result<Weather7, WeatherError> {
    validate_query(seed, tick, x_cm, z_cm)?;
    let epoch = tick.div_euclid(WEATHER_KEY_TICKS);
    let remainder = tick.rem_euclid(WEATHER_KEY_TICKS);
    let a = spatial_at_epoch(seed, x_cm, z_cm, epoch, profile);
    let b = spatial_at_epoch(seed, x_cm, z_cm, epoch + 1, profile);
    let weight = remainder * Q / WEATHER_KEY_TICKS;
    let values = core::array::from_fn(|i| lerp(a[i], b[i], weight));
    Ok(Weather7::from_array(values))
}

/// Query the v4 profile surface: seven weather values plus centi-degrees C.
/// `tick` is at 60 Hz; `x_cm` and `z_cm` are signed world centimetres.
pub fn sample_v4(
    seed: u32,
    profile: V4Profile,
    tick: i64,
    x_cm: i64,
    z_cm: i64,
) -> Result<Weather8, WeatherError> {
    let weather = sample_v3(seed, profile.source_v3_profile(), tick, x_cm, z_cm)?;
    let (mean, annual_amplitude, daily_amplitude) = profile.temperature_parameters();
    Ok(Weather8 {
        weather,
        temperature_centi_c: (mean
            + triangle_offset(tick, YEAR_TICKS, YEAR_TICKS / 2, annual_amplitude)
            + triangle_offset(
                tick,
                DAY_TICKS,
                14 * 60 * 60 * TICKS_PER_SECOND,
                daily_amplitude,
            )) as i32,
    })
}

fn validate_query(seed: u32, tick: i64, x_cm: i64, z_cm: i64) -> Result<(), WeatherError> {
    if u64::from(seed) > MASK {
        return Err(WeatherError::SeedOutOfRange);
    }
    if !(0..=MAX_TICK).contains(&tick) {
        return Err(WeatherError::TickOutOfRange);
    }
    if !(-MAX_COORD_CM..=MAX_COORD_CM).contains(&x_cm)
        || !(-MAX_COORD_CM..=MAX_COORD_CM).contains(&z_cm)
    {
        return Err(WeatherError::CoordinateOutOfRange);
    }
    Ok(())
}

fn triangle_offset(tick: i64, period: i64, peak: i64, amplitude: i64) -> i64 {
    let phase = tick.rem_euclid(period);
    if phase <= peak {
        -amplitude + (2 * amplitude * phase).div_euclid(peak)
    } else {
        amplitude - (2 * amplitude * (phase - peak)).div_euclid(period - peak)
    }
}

fn clamp(value: i64, low: i64, high: i64) -> i64 {
    value.max(low).min(high)
}

fn lerp(a: i64, b: i64, weight: i64) -> i64 {
    (a * (Q - weight) + b * weight).div_euclid(Q)
}

fn smooth(weight: i64) -> i64 {
    let w = clamp(weight, 0, Q);
    (w * w * (3 * Q - 2 * w)).div_euclid(Q * Q)
}

fn ramp(value: i64, low: i64, high: i64) -> i64 {
    clamp((value - low) * Q / (high - low), 0, Q)
}

fn hash31(seed: u32, x: i64, z: i64, t: i64, salt: u32) -> u64 {
    let mut h = (u64::from(seed) + u64::from(salt) + ((x as u64 & MASK) * 374_761_393)) & MASK;
    h = (h + ((z as u64 & MASK) * 668_265_263)) & MASK;
    h = (h + ((t as u64 & MASK) * 1_274_126_177)) & MASK;
    h = ((h ^ (h >> 13)).wrapping_mul(1_274_126_177)) & MASK;
    (h ^ (h >> 16)) & MASK
}

fn value_noise(
    seed: u32,
    x_cm: i64,
    z_cm: i64,
    seconds: i64,
    scale_cm: i64,
    period_s: i64,
    salt: u32,
) -> i64 {
    let x = x_cm.div_euclid(scale_cm);
    let z = z_cm.div_euclid(scale_cm);
    let t = seconds.div_euclid(period_s);
    let fx = smooth(x_cm.rem_euclid(scale_cm) * Q / scale_cm);
    let fz = smooth(z_cm.rem_euclid(scale_cm) * Q / scale_cm);
    let ft = smooth(seconds.rem_euclid(period_s) * Q / period_s);
    let mut planes = [0_i64; 2];
    for dt in 0..=1 {
        let mut rows = [0_i64; 2];
        for dz in 0..=1 {
            let a = (hash31(seed, x, z + dz, t + dt, salt) % (BP as u64 + 1)) as i64;
            let b = (hash31(seed, x + 1, z + dz, t + dt, salt) % (BP as u64 + 1)) as i64;
            rows[dz as usize] = lerp(a, b, fx);
        }
        planes[dt as usize] = lerp(rows[0], rows[1], fz);
    }
    lerp(planes[0], planes[1], ft)
}

const GX: [i64; 8] = [Q, 46_341, 0, -46_341, -Q, -46_341, 0, 46_341];
const GZ: [i64; 8] = [0, 46_341, Q, 46_341, 0, -46_341, -Q, -46_341];

fn gradient_plane(
    seed: u32,
    x_cm: i64,
    z_cm: i64,
    time_index: i64,
    scale_cm: i64,
    salt: u32,
) -> i64 {
    let ix = x_cm.div_euclid(scale_cm);
    let iz = z_cm.div_euclid(scale_cm);
    let fx = x_cm.rem_euclid(scale_cm) * Q / scale_cm;
    let fz = z_cm.rem_euclid(scale_cm) * Q / scale_cm;
    let sx = smooth(fx);
    let sz = smooth(fz);
    let mut rows = [0_i64; 2];
    for dz in 0..=1 {
        let mut corners = [0_i64; 2];
        for dx in 0..=1 {
            let index = (hash31(seed, ix + dx, iz + dz, time_index, salt) & 7) as usize;
            let dot = (GX[index] * (fx - dx * Q) + GZ[index] * (fz - dz * Q)).div_euclid(Q);
            corners[dx as usize] = dot;
        }
        rows[dz as usize] = lerp(corners[0], corners[1], sx);
    }
    lerp(rows[0], rows[1], sz)
}

fn gradient_octave(
    seed: u32,
    x_cm: i64,
    z_cm: i64,
    seconds: i64,
    scale_cm: i64,
    period_s: i64,
    salt: u32,
) -> i64 {
    let time_index = seconds.div_euclid(period_s);
    let ft = smooth(seconds.rem_euclid(period_s) * Q / period_s);
    let a = gradient_plane(seed, x_cm, z_cm, time_index, scale_cm, salt);
    let b = gradient_plane(seed, x_cm, z_cm, time_index + 1, scale_cm, salt);
    lerp(a, b, ft)
}

fn gradient_noise(
    seed: u32,
    x_cm: i64,
    z_cm: i64,
    seconds: i64,
    scale_cm: i64,
    period_s: i64,
    salt: u32,
) -> i64 {
    let u = (4 * x_cm + 3 * z_cm).div_euclid(5);
    let v = (-3 * x_cm + 4 * z_cm).div_euclid(5);
    let a = gradient_octave(seed, u, v, seconds, scale_cm, period_s, salt);
    let u2 = (12 * x_cm - 5 * z_cm).div_euclid(13);
    let v2 = (5 * x_cm + 12 * z_cm).div_euclid(13);
    let b = gradient_octave(
        seed,
        u2,
        v2,
        seconds,
        scale_cm / 2,
        period_s / 2,
        salt + 1_009,
    );
    let mixed = (3 * a + b).div_euclid(4);
    clamp(5_000 + (mixed * BP).div_euclid(Q), 0, BP)
}

fn fast_fields(seed: u32, ix: i64, iz: i64, epoch: i64) -> (i64, i64, i64, i64) {
    let seconds = epoch * 60;
    let x = ix * WEATHER_CELL_CM + WEATHER_CELL_CM / 2 - 300 * seconds;
    let z = iz * WEATHER_CELL_CM + WEATHER_CELL_CM / 2 - 90 * seconds;
    let large = gradient_noise(seed, x, z, seconds, 800_000, 21_600, 101);
    let detail = gradient_noise(seed, x, z, seconds, 200_000, 7_200, 211);
    let humid = gradient_noise(seed, x, z, seconds, 500_000, 14_400, 307);
    let conv = gradient_noise(seed, x, z, seconds, 300_000, 10_800, 401);
    (large, detail, humid, conv)
}

fn regime_field(seed: u32, x_cm: i64, z_cm: i64, seconds: i64) -> i64 {
    let x = x_cm - 50 * seconds + 10_700_000;
    let z = z_cm - 15 * seconds + 8_300_000;
    let u = (4 * x + 3 * z).div_euclid(5);
    let v = (-3 * x + 4 * z).div_euclid(5);
    let phase = (hash31(seed, 0, 0, 0, 1_701) % REGIME_PERIOD_S as u64) as i64;
    value_noise(
        seed,
        u,
        v,
        seconds + phase,
        REGIME_SCALE_CM,
        REGIME_PERIOD_S,
        1_703,
    )
}

fn base_node(seed: u32, ix: i64, iz: i64, epoch: i64, profile: V3Profile) -> [i64; 7] {
    let seconds = epoch * 60;
    let x = ix * WEATHER_CELL_CM + WEATHER_CELL_CM / 2;
    let z = iz * WEATHER_CELL_CM + WEATHER_CELL_CM / 2;
    let p = profile.climate();
    let carrier_seconds = seconds.div_euclid(p.carrier_divisor);
    let xx = x - 300 * carrier_seconds;
    let zz = z - 90 * carrier_seconds;
    let large = gradient_noise(seed, xx, zz, carrier_seconds, 800_000, 21_600, 101);
    let small = gradient_noise(seed, xx, zz, carrier_seconds, 200_000, 7_200, 211);
    let moisture = (7 * large + small).div_euclid(8);
    let (_, detail, humid, conv) = fast_fields(seed, ix, iz, epoch);
    let regime = regime_field(seed, x, z, seconds);

    let wetness = smooth(ramp(regime, p.regime_threshold, p.regime_threshold + 600));
    let cloud = clamp(
        (moisture - 2_300 - p.cloud_shift + (regime - 5_000).div_euclid(2)) * 2,
        0,
        BP,
    );
    let excess = (moisture - p.rain_threshold).max(0);
    let mut rain = excess * excess * p.rain_gain / 1_000_000;
    rain = rain * wetness / Q;
    rain = rain * (7_500 + detail / 2) / BP;
    rain = rain.min(60_000);

    let mut storm = smooth(ramp(
        regime,
        p.regime_threshold + 500,
        p.regime_threshold + 2_000,
    ));
    storm = storm * ramp(moisture, p.rain_threshold + 100, p.rain_threshold + 1_100) / Q;
    storm = storm * ramp(conv, 4_800, 6_800) / Q;
    storm = storm * BP / Q;
    let cloud_base = 3_000 - cloud * 2_100 / BP - storm * 500 / BP;
    let adjusted_humid = humid + (regime - 5_000).div_euclid(4);
    let fog = clamp((adjusted_humid - p.fog_threshold) * 3, 0, BP);
    let wx = 120 + ((detail - 5_000) * 300).div_euclid(5_000) + storm * 1_000 / BP;
    let wz = ((conv - 5_000) * 220).div_euclid(5_000) + storm * 250 / BP;
    [cloud, cloud_base, rain, fog, wx, wz, storm]
}

fn limited_tangent(a: i64, b: i64) -> i64 {
    if !((a > 0 && b > 0) || (a < 0 && b < 0)) {
        return 0;
    }
    let magnitude = ((a + b).abs() / 2).min(5 * a.abs().min(b.abs()) / 4);
    a.signum() * magnitude
}

fn hermite(a: i64, b: i64, ma: i64, mb: i64, remainder_cm: i64) -> i64 {
    let d = b - a;
    let u = remainder_cm;
    let mut term = ((6 * d - 3 * ma - 3 * mb) * u).div_euclid(WEATHER_CELL_CM);
    term = ((term - 15 * d + 8 * ma + 7 * mb) * u).div_euclid(WEATHER_CELL_CM);
    term = ((term + 10 * d - 6 * ma - 4 * mb) * u).div_euclid(WEATHER_CELL_CM);
    term = (term * u).div_euclid(WEATHER_CELL_CM);
    a + ((term + ma) * u).div_euclid(WEATHER_CELL_CM)
}

fn spatial_at_epoch(seed: u32, x_cm: i64, z_cm: i64, epoch: i64, profile: V3Profile) -> [i64; 7] {
    let xx = x_cm - WEATHER_CELL_CM / 2;
    let zz = z_cm - WEATHER_CELL_CM / 2;
    let ix = xx.div_euclid(WEATHER_CELL_CM);
    let iz = zz.div_euclid(WEATHER_CELL_CM);
    let rx = xx.rem_euclid(WEATHER_CELL_CM);
    let rz = zz.rem_euclid(WEATHER_CELL_CM);
    let mut nodes = [[[0_i64; 7]; 4]; 4];
    for z in 0..4 {
        for x in 0..4 {
            nodes[z][x] = base_node(seed, ix + x as i64 - 1, iz + z as i64 - 1, epoch, profile);
        }
    }

    let mut result = [0_i64; 7];
    for c in 0..7 {
        let p00 = nodes[1][1][c] * SUB;
        let p01 = nodes[1][2][c] * SUB;
        let p10 = nodes[2][1][c] * SUB;
        let p11 = nodes[2][2][c] * SUB;
        let dx00 = limited_tangent(
            nodes[1][1][c] - nodes[1][0][c],
            nodes[1][2][c] - nodes[1][1][c],
        ) * SUB;
        let dx01 = limited_tangent(
            nodes[1][2][c] - nodes[1][1][c],
            nodes[1][3][c] - nodes[1][2][c],
        ) * SUB;
        let dx10 = limited_tangent(
            nodes[2][1][c] - nodes[2][0][c],
            nodes[2][2][c] - nodes[2][1][c],
        ) * SUB;
        let dx11 = limited_tangent(
            nodes[2][2][c] - nodes[2][1][c],
            nodes[2][3][c] - nodes[2][2][c],
        ) * SUB;
        let dz00 = limited_tangent(
            nodes[1][1][c] - nodes[0][1][c],
            nodes[2][1][c] - nodes[1][1][c],
        ) * SUB;
        let dz01 = limited_tangent(
            nodes[1][2][c] - nodes[0][2][c],
            nodes[2][2][c] - nodes[1][2][c],
        ) * SUB;
        let dz10 = limited_tangent(
            nodes[2][1][c] - nodes[1][1][c],
            nodes[3][1][c] - nodes[2][1][c],
        ) * SUB;
        let dz11 = limited_tangent(
            nodes[2][2][c] - nodes[1][2][c],
            nodes[3][2][c] - nodes[2][2][c],
        ) * SUB;

        let lower = hermite(p00, p01, dx00, dx01, rx);
        let upper = hermite(p10, p11, dx10, dx11, rx);
        let lower_dz = hermite(dz00, dz01, 0, 0, rx);
        let upper_dz = hermite(dz10, dz11, 0, 0, rx);
        let value = hermite(lower, upper, lower_dz, upper_dz, rz);
        let low = p00.min(p01).min(p10).min(p11);
        let high = p00.max(p01).max(p10).max(p11);
        result[c] = clamp(value, low, high).div_euclid(SUB);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_frozen_wetterfeld_3_native_rows() {
        let query = (-12_501, 24_999, 0);
        assert_eq!(
            sample_v3(0, V3Profile::Temperate, query.2, query.0, query.1)
                .unwrap()
                .as_array(),
            [2_690, 2_435, 0, 0, 14, 27, 0]
        );
        assert_eq!(
            sample_v3(0, V3Profile::Dry, query.2, query.0, query.1)
                .unwrap()
                .as_array(),
            [831, 2_825, 0, 0, 14, 27, 0]
        );
        assert_eq!(
            sample_v3(0, V3Profile::Humid, query.2, query.0, query.1)
                .unwrap()
                .as_array(),
            [3_690, 2_225, 0, 4_903, 14, 27, 0]
        );
        assert_eq!(
            sample_v3(
                2_147_483_647,
                V3Profile::Temperate,
                MAX_TICK,
                -12_500,
                MAX_COORD_CM,
            )
            .unwrap()
            .as_array(),
            [5_276, 1_892, 0, 0, 99, -100, 0]
        );
        assert_eq!(
            sample_v3(0, V3Profile::Temperate, 1_944_001, -37_501, -MAX_COORD_CM)
                .unwrap()
                .as_array(),
            [10_000, 500, 4_908, 0, 888, 259, 7_992]
        );
    }

    #[test]
    fn integer_interpolation_respects_asymmetric_one_unit_edges() {
        assert_eq!(wet_span(0, 1), None);
        assert_eq!(wet_span(1, 0), Some((0, 1)));
        assert_eq!(wet_span(0, 10_000), Some((1, WEATHER_KEY_TICKS)));
        assert_eq!(wet_span(10_000, 0), Some((0, WEATHER_KEY_TICKS)));
    }

    #[test]
    fn v4_profiles_have_explicit_temperature_assumptions() {
        let temperate = sample_v4(0, V4Profile::Temperate, 0, 0, 0).unwrap();
        let cold = sample_v4(0, V4Profile::Cold, 0, 0, 0).unwrap();
        let desert = sample_v4(0, V4Profile::Desert, 0, 0, 0).unwrap();
        assert_eq!(temperate.temperature_centi_c, 0);
        assert_eq!(cold.temperature_centi_c, -1_800);
        assert_eq!(desert.temperature_centi_c, 1_100);
        assert_eq!(
            V4Profile::Temperate.source_v3_profile(),
            V3Profile::Temperate
        );
        assert_eq!(V4Profile::Cold.source_v3_profile(), V3Profile::Humid);
        assert_eq!(V4Profile::Desert.source_v3_profile(), V3Profile::Dry);
        assert_eq!(CHANNELS_V4.len(), 8);
        assert_eq!(
            sample_v4(0, V4Profile::Desert, 0, 0, 0).unwrap(),
            sample_v4(0, V4Profile::Desert, 0, 0, 0).unwrap()
        );
    }

    #[test]
    fn temperature_triangles_wrap_and_reach_the_declared_extrema() {
        let daily_peak = 14 * 60 * 60 * TICKS_PER_SECOND;
        assert_eq!(triangle_offset(0, DAY_TICKS, daily_peak, 500), -500);
        assert_eq!(triangle_offset(daily_peak, DAY_TICKS, daily_peak, 500), 500);
        assert_eq!(triangle_offset(DAY_TICKS, DAY_TICKS, daily_peak, 500), -500);
        assert_eq!(
            triangle_offset(0, YEAR_TICKS, YEAR_TICKS / 2, 1_000),
            -1_000
        );
        assert_eq!(
            triangle_offset(YEAR_TICKS / 2, YEAR_TICKS, YEAR_TICKS / 2, 1_000),
            1_000
        );
        assert_eq!(
            triangle_offset(YEAR_TICKS, YEAR_TICKS, YEAR_TICKS / 2, 1_000),
            -1_000
        );
    }

    #[test]
    fn query_domain_is_checked_before_arithmetic() {
        assert_eq!(
            sample_v3(2_147_483_648, V3Profile::Temperate, 0, 0, 0),
            Err(WeatherError::SeedOutOfRange)
        );
        assert_eq!(
            sample_v3(0, V3Profile::Temperate, -1, 0, 0),
            Err(WeatherError::TickOutOfRange)
        );
        assert_eq!(
            sample_v3(0, V3Profile::Temperate, 0, MAX_COORD_CM + 1, 0),
            Err(WeatherError::CoordinateOutOfRange)
        );
    }

    #[derive(Debug, Eq, PartialEq)]
    struct RainMetrics {
        rain_ticks: i64,
        longest_dry_ticks: i64,
        rainy_days: i64,
        event_starts: i64,
        event_overlaps: i64,
    }

    fn interpolated_rain(a: i64, b: i64, offset: i64) -> i64 {
        let weight = offset * Q / WEATHER_KEY_TICKS;
        lerp(a, b, weight)
    }

    /// Exact `[first, end)` wet tick interval in one minute, from the
    /// reference interpolation. A dry tick splits events.
    fn wet_span(a: i64, b: i64) -> Option<(i64, i64)> {
        if a > 0 && b > 0 {
            return Some((0, WEATHER_KEY_TICKS));
        }
        if a == 0 && b == 0 {
            return None;
        }
        if a == 0 {
            let mut low = 0;
            let mut high = WEATHER_KEY_TICKS;
            while high - low > 1 {
                let mid = low + (high - low) / 2;
                if interpolated_rain(a, b, mid) > 0 {
                    high = mid;
                } else {
                    low = mid;
                }
            }
            return (high < WEATHER_KEY_TICKS).then_some((high, WEATHER_KEY_TICKS));
        }
        let mut low = 0;
        let mut high = WEATHER_KEY_TICKS;
        while high - low > 1 {
            let mid = low + (high - low) / 2;
            if interpolated_rain(a, b, mid) > 0 {
                low = mid;
            } else {
                high = mid;
            }
        }
        Some((0, high))
    }

    fn thirty_day_metrics(seed: u32) -> RainMetrics {
        const DAYS: i64 = 30;
        let minutes = DAYS * 24 * 60;
        let window_ticks = DAYS * DAY_TICKS;
        let mut daily_wet = vec![0_i64; DAYS as usize];
        let mut daily_overlaps = vec![0_i64; DAYS as usize];
        let mut last_event_id_by_day = vec![0_i64; DAYS as usize];
        let mut previous_endpoint = spatial_at_epoch(seed, 0, 0, 0, V3Profile::Temperate)[2];
        let mut rain_ticks = 0_i64;
        let mut longest_dry_ticks = 0_i64;
        let mut dry_run = 0_i64;
        let mut event_starts = 0_i64;
        let mut event_id = 0_i64;
        let mut previous_tick_wet = false;

        for minute in 0..minutes {
            let next_endpoint = spatial_at_epoch(seed, 0, 0, minute + 1, V3Profile::Temperate)[2];
            match wet_span(previous_endpoint, next_endpoint) {
                None => {
                    previous_tick_wet = false;
                    dry_run += WEATHER_KEY_TICKS;
                    longest_dry_ticks = longest_dry_ticks.max(dry_run);
                }
                Some((first, end)) => {
                    let absolute_start = minute * WEATHER_KEY_TICKS + first;
                    let day = (absolute_start / DAY_TICKS) as usize;
                    let continues = previous_tick_wet && first == 0;
                    if !continues {
                        event_id += 1;
                        event_starts += 1;
                    }
                    if last_event_id_by_day[day] != event_id {
                        daily_overlaps[day] += 1;
                        last_event_id_by_day[day] = event_id;
                    }
                    let wet = end - first;
                    rain_ticks += wet;
                    daily_wet[day] += wet;
                    dry_run += first;
                    longest_dry_ticks = longest_dry_ticks.max(dry_run);
                    dry_run = WEATHER_KEY_TICKS - end;
                    longest_dry_ticks = longest_dry_ticks.max(dry_run);
                    previous_tick_wet = end == WEATHER_KEY_TICKS;
                }
            }
            previous_endpoint = next_endpoint;
        }
        debug_assert_eq!(minutes * WEATHER_KEY_TICKS, window_ticks);
        RainMetrics {
            rain_ticks,
            longest_dry_ticks,
            rainy_days: daily_wet.iter().filter(|&&ticks| ticks > 0).count() as i64,
            event_starts,
            event_overlaps: daily_overlaps.iter().sum(),
        }
    }

    #[test]
    fn temperate_30_day_reference_metrics_cover_rain_dry_spells_and_events() {
        // Three independent reference seeds keep this a bounded regression
        // check, not the Wetterfeld_3 100-series statistical acceptance run.
        let seeds = [1_173_910_132, 2_002_797_469, 1_359_269_906];
        let mut rows = Vec::new();
        for seed in seeds {
            rows.push(thirty_day_metrics(seed));
        }
        assert_eq!(
            rows,
            [
                RainMetrics {
                    rain_ticks: 18_720_020,
                    longest_dry_ticks: 19_951_199,
                    rainy_days: 18,
                    event_starts: 20,
                    event_overlaps: 25,
                },
                RainMetrics {
                    rain_ticks: 16_848_022,
                    longest_dry_ticks: 21_470_399,
                    rainy_days: 20,
                    event_starts: 23,
                    event_overlaps: 28,
                },
                RainMetrics {
                    rain_ticks: 24_508_829,
                    longest_dry_ticks: 18_439_199,
                    rainy_days: 21,
                    event_starts: 29,
                    event_overlaps: 33,
                },
            ]
        );

        let total_ticks = 30 * DAY_TICKS;
        let rain_ticks: i64 = rows.iter().map(|m| m.rain_ticks).sum();
        assert!(rain_ticks * 100 >= 8 * total_ticks * rows.len() as i64);
        assert!(rain_ticks * 100 <= 15 * total_ticks * rows.len() as i64);

        let longest_dry_ticks: i64 = rows.iter().map(|m| m.longest_dry_ticks).sum();
        assert!(longest_dry_ticks >= 2 * DAY_TICKS * rows.len() as i64);

        // Exact mean of per-series event overlaps / rainy days, with equal
        // series weights as in the reference definition. Three rows keep the
        // unreduced integer rational safely bounded.
        let mut mean_num = 0_i128;
        let mut mean_den = 1_i128;
        let mut event_series = 0_i128;
        for m in &rows {
            if m.rainy_days > 0 {
                mean_num =
                    mean_num * i128::from(m.rainy_days) + i128::from(m.event_overlaps) * mean_den;
                mean_den *= i128::from(m.rainy_days);
                event_series += 1;
            }
        }
        assert_eq!(event_series, rows.len() as i128);
        assert!(mean_num <= 3 * mean_den * event_series);
        assert!(rows.iter().all(|m| m.event_starts > 0));

        let rain_percent_hundredths = rain_ticks * 10_000 / (total_ticks * rows.len() as i64);
        let dry_days_milli = longest_dry_ticks * 1_000 / (DAY_TICKS * rows.len() as i64);
        let events_hundredths = mean_num * 100 / mean_den / event_series;
        eprintln!(
            "30-day E sample: rain={}.{:02}% mean-longest-dry={}.{:03}d mean-events/rainy-day={}.{:02}; rows={:?}",
            rain_percent_hundredths / 100,
            rain_percent_hundredths % 100,
            dry_days_milli / 1_000,
            dry_days_milli % 1_000,
            events_hundredths / 100,
            events_hundredths % 100,
            rows
        );
    }
}
