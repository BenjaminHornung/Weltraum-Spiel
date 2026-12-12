//! Integer-only first-hit rays for one exposed voxel column.
//!
//! The ray starts just above y=128. A direction `(dx, dz)` is vertical `(0, 0)`
//! or one cardinal horizontal step per two downward cells. Four quarter-offset
//! samples form a 2x2 footprint. The column callback uses bit y for solid voxel
//! `(x, y, z)`; any set bit blocks the ray. Simultaneous horizontal/vertical
//! crossings advance together and choose the upper-face normal.
//!
//! shortcut: only vertical and cardinal 1:2 directions are covered; add held
//! diagonal kernels when the caller needs them.

pub const WIDTH: u16 = 512;
pub const HEIGHT: u16 = 128;
pub const DEPTH: u16 = 512;
pub const MAX_HORIZONTAL_TRAVEL: u16 = HEIGHT / 2;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Hit {
    pub x: u16,
    pub y: u16,
    pub z: u16,
    /// Outward face normal in voxel axes.
    pub normal: [i8; 3],
}

/// Inclusive rectangle of possible ray starts for one changed column.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StartRange {
    pub x_min: u16,
    pub x_max: u16,
    pub z_min: u16,
    pub z_max: u16,
}

/// Trace four 2x2 midpoint rays from above `(x, z)` to the first solid voxel.
///
/// Directions are `(0,0)`, `(+/-1,0)`, or `(0,+/-1)`. Invalid coordinates or
/// directions return four misses. Only in-bounds columns are passed to `solid`.
pub fn trace(x: u16, z: u16, dx: i8, dz: i8, solid: impl Fn(u16, u16) -> u128) -> [Option<Hit>; 4] {
    let hits = [None; 4];
    if x >= WIDTH || z >= DEPTH || !valid_direction(dx, dz) {
        return hits;
    }

    if dx == 0 && dz == 0 {
        let stack = solid(x, z);
        let a = (stack != 0).then(|| Hit {
            x,
            y: 127 - stack.leading_zeros() as u16,
            z,
            normal: [0, 1, 0],
        });
        return [a; 4];
    }
    // Both quarter rays traverse the same columns. Their vertical intervals
    // differ by one voxel. Read the union once, including both end columns.
    let (mut x, mut z) = (x, z);
    let (mut upper, mut lower) = (None, None);
    for step in 0..=64 {
        let base = (126i32 - 2 * step).max(0);
        let bits = ((solid(x, z) >> base) as u8) & 15;
        if bits != 0 {
            let hit = |mask: u8, top: i32| {
                let occupied = bits & mask;
                (occupied != 0).then(|| {
                    let y = base + 7 - occupied.leading_zeros() as i32;
                    let normal = if step != 0 && y == top {
                        [-dx, 0, -dz]
                    } else {
                        [0, 1, 0]
                    };
                    Hit {
                        x,
                        y: y as u16,
                        z,
                        normal,
                    }
                })
            };
            if upper.is_none() {
                upper = hit(if step == 64 { 3 } else { 14 }, 129 - step * 2);
            }
            if lower.is_none() {
                lower = hit(if step == 64 { 1 } else { 7 }, 128 - step * 2);
            }
            if upper.is_some() && lower.is_some() {
                break;
            }
        }
        x = x.wrapping_add_signed(i16::from(dx));
        z = z.wrapping_add_signed(i16::from(dz));
        if x >= WIDTH || z >= DEPTH {
            break;
        }
    }
    let (a, b) = if dx + dz > 0 {
        (lower, upper)
    } else {
        (upper, lower)
    };
    if dx != 0 { [a, b, a, b] } else { [a, a, b, b] }
}

/// Return all start columns whose 1:2 ray could cross a changed column.
/// The range is conservative and clipped to the 512x512 horizontal bounds.
pub fn reverse_affected_start_range(
    changed_x: u16,
    changed_z: u16,
    dx: i8,
    dz: i8,
) -> Option<StartRange> {
    if changed_x >= WIDTH || changed_z >= DEPTH || !valid_direction(dx, dz) {
        return None;
    }

    let mut range = StartRange {
        x_min: changed_x,
        x_max: changed_x,
        z_min: changed_z,
        z_max: changed_z,
    };
    match (dx, dz) {
        (1, 0) => range.x_min = changed_x.saturating_sub(MAX_HORIZONTAL_TRAVEL),
        (-1, 0) => {
            range.x_max = changed_x
                .saturating_add(MAX_HORIZONTAL_TRAVEL)
                .min(WIDTH - 1)
        }
        (0, 1) => range.z_min = changed_z.saturating_sub(MAX_HORIZONTAL_TRAVEL),
        (0, -1) => {
            range.z_max = changed_z
                .saturating_add(MAX_HORIZONTAL_TRAVEL)
                .min(DEPTH - 1)
        }
        _ => {}
    }
    Some(range)
}

fn valid_direction(dx: i8, dz: i8) -> bool {
    matches!((dx, dz), (0, 0) | (1, 0) | (-1, 0) | (0, 1) | (0, -1))
}

#[cfg(test)]
fn trace_one(
    start_x: u16,
    start_z: u16,
    dx: i8,
    dz: i8,
    offset_x: u8,
    offset_z: u8,
    solid: &impl Fn(u16, u16) -> u128,
) -> Option<Hit> {
    if dx == 0 && dz == 0 {
        let stack = solid(start_x, start_z);
        if stack == 0 {
            return None;
        }
        return Some(Hit {
            x: start_x,
            y: 127 - stack.leading_zeros() as u16,
            z: start_z,
            normal: [0, 1, 0],
        });
    }
    let along = if dx != 0 { offset_x } else { offset_z };
    let side = if dx + dz > 0 { 4 - along } else { along };
    let (mut x, mut z) = (start_x, start_z);
    // A horizontal crossing falls exactly halfway through a voxel. Check
    // both vertical crossings and the side entry using a single shifted mask.
    let mut top = 127i32;
    let mut exit = 127 - i32::from(side / 2);
    loop {
        let bottom = exit.max(0);
        let bits = ((solid(x, z) >> bottom) as u8) & ((1u8 << (top - bottom + 1)) - 1);
        if bits != 0 {
            let y = bottom + 7 - bits.leading_zeros() as i32;
            let normal = if y == top && (x != start_x || z != start_z) {
                [-dx, 0, -dz]
            } else {
                [0, 1, 0]
            };
            return Some(Hit {
                x,
                y: y as u16,
                z,
                normal,
            });
        }
        if exit < 0 {
            return None;
        }
        x = x.checked_add_signed(i16::from(dx))?;
        z = z.checked_add_signed(i16::from(dz))?;
        if x >= WIDTH || z >= DEPTH {
            return None;
        }
        top = exit;
        exit -= 2;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paired_columns_match_individual_rays_at_all_heights_and_borders() {
        for (dx, dz) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
            for (x, z) in [(0, 0), (100, 200), (511, 511), (4, 502)] {
                for y in 0..128 {
                    for cut in 0..=65 {
                        let solid = |a: u16, b: u16| {
                            if a.abs_diff(x) + b.abs_diff(z) == cut {
                                1u128 << y
                            } else {
                                0u128
                            }
                        };
                        let actual = trace(x, z, dx, dz, solid);
                        for (i, (ox, oz)) in
                            [(1, 1), (3, 1), (1, 3), (3, 3)].into_iter().enumerate()
                        {
                            assert_eq!(actual[i], trace_one(x, z, dx, dz, ox, oz, &solid));
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn vertical_ray_returns_highest_solid_top_face() {
        let hits = trace(7, 9, 0, 0, |x, z| {
            if (x, z) == (7, 9) {
                (1u128 << 12) | (1u128 << 4)
            } else {
                0
            }
        });
        assert_eq!(
            hits,
            [Some(Hit {
                x: 7,
                y: 12,
                z: 9,
                normal: [0, 1, 0]
            }); 4]
        );
    }

    #[test]
    fn four_samples_distribute_a_vertical_wall_hit() {
        let hits = trace(
            10,
            20,
            1,
            0,
            |x, z| {
                if (x, z) == (11, 20) { u128::MAX } else { 0 }
            },
        );
        assert_eq!(hits.map(|hit| hit.unwrap().y), [126, 127, 126, 127]);
        assert!(
            hits.into_iter()
                .all(|hit| hit.unwrap().normal == [-1, 0, 0])
        );
    }

    #[test]
    fn shallow_roof_edge_blocks_only_the_rays_that_reach_its_side() {
        let hits = trace(10, 20, 1, 0, |x, z| {
            if (x, z) == (11, 20) { 1u128 << 127 } else { 0 }
        });
        assert_eq!(
            hits,
            [
                None,
                Some(Hit {
                    x: 11,
                    y: 127,
                    z: 20,
                    normal: [-1, 0, 0]
                }),
                None,
                Some(Hit {
                    x: 11,
                    y: 127,
                    z: 20,
                    normal: [-1, 0, 0]
                }),
            ]
        );
    }

    #[test]
    fn world_edge_misses_and_reverse_range_clips() {
        assert_eq!(trace(511, 20, 1, 0, |_, _| 0), [None; 4]);
        assert_eq!(
            reverse_affected_start_range(100, 20, 1, 0),
            Some(StartRange {
                x_min: 36,
                x_max: 100,
                z_min: 20,
                z_max: 20
            })
        );
        assert_eq!(
            reverse_affected_start_range(0, 20, -1, 0),
            Some(StartRange {
                x_min: 0,
                x_max: 64,
                z_min: 20,
                z_max: 20
            })
        );
    }
}
