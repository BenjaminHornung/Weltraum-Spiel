//! Initial assembly geometry for an intact HCIT asset. The caller checks the
//! whole components' centres of mass separately.

use super::{VoxelRun, VoxelScene};
use crate::material;
use crate::stability::{contains, convex_hull, hull_distance_squared, projected_center, projected_face};
use crate::structure::{CELL_METERS, Cell, Face};

// Each run is face-connected. Union touching runs only when their labels match.
fn root(parents: &mut [usize], mut i: usize) -> usize {
    while parents[i] != i {
        parents[i] = parents[parents[i]];
        i = parents[i];
    }
    i
}

#[derive(Clone, Copy)]
struct Strip {
    lower: Cell,
    axis: usize,
    length: u16,
}

impl Strip {
    fn corners(self) -> [[i32; 2]; 4] {
        let mut corners = projected_face(Face { lower: self.lower, axis: self.axis });
        corners[1][0] += i32::from(self.length - 1);
        corners[2][0] += i32::from(self.length - 1);
        corners
    }
}

fn touching_runs(runs: &[VoxelRun], mut touch: impl FnMut(usize, usize, Strip)) {
    for (i, &r) in runs.iter().enumerate() {
        let end = r.x + r.length;
        if runs.get(i + 1).is_some_and(|s| (s.z, s.y, s.x) == (r.z, r.y, end)) {
            touch(i, i + 1, Strip { lower: Cell([(end - 1).into(), r.y.into(), r.z.into()]), axis: 0, length: 1 });
        }
        for (axis, y, z) in [(1, r.y + 1, r.z), (2, r.y, r.z + 1)] {
            let start = runs.partition_point(|s| (s.z, s.y, s.x + s.length) <= (z, y, r.x));
            for (j, s) in runs[start..].iter().enumerate() {
                if (s.z, s.y) != (z, y) || s.x >= end { break; }
                let x = r.x.max(s.x);
                touch(i, start + j, Strip {
                    lower: Cell([x.into(), r.y.into(), r.z.into()]), axis, length: end.min(s.x + s.length) - x,
                });
            }
        }
    }
}

#[derive(Default)]
struct Part {
    runs: Vec<VoxelRun>,
    supports: Vec<(Option<usize>, Strip)>,
}

pub(super) fn has_supported_parts(scene: &VoxelScene<'_>, bearing_groups: &[bool], palette: &[u8]) -> bool {
    let runs: Vec<_> = scene.runs().collect();
    if runs.iter().any(|r| usize::from(r.group) >= bearing_groups.len()
        || !palette.get(usize::from(r.material)).is_some_and(|&id| id > 0 && usize::from(id) < material::COUNT)) {
        return false;
    }
    let mut parents: Vec<_> = (0..runs.len()).collect();
    let mut seams = Vec::new();
    touching_runs(&runs, |i, j, strip| {
        if runs[i].group == runs[j].group {
            let a = root(&mut parents, i);
            let b = root(&mut parents, j);
            parents[b] = a;
        } else {
            seams.push((i, j, strip));
        }
    });
    let mut parts = Vec::<Part>::new();
    let mut part_of_root = vec![None; runs.len()];
    let mut part_of_run = Vec::with_capacity(runs.len());
    for (i, &r) in runs.iter().enumerate() {
        let component = root(&mut parents, i);
        let index = *part_of_root[component].get_or_insert_with(|| {
            parts.push(Part::default());
            parts.len() - 1
        });
        part_of_run.push(index);
        parts[index].runs.push(r);
        if r.y == 0 {
            parts[index].supports.push((None, Strip {
                lower: Cell([r.x.into(), -1, r.z.into()]), axis: 1, length: r.length,
            }));
        }
    }
    let bearing = |r: VoxelRun| bearing_groups[usize::from(r.group)];
    for (i, j, strip) in seams {
        let (a, b) = (part_of_run[i], part_of_run[j]);
        if bearing(runs[i]) {
            parts[b].supports.push((Some(a), strip));
        }
        // A bearing part can stand on or join a support at its side; only an
        // attached decoration can hang from the face above it.
        if bearing(runs[j]) && (strip.axis != 1 || !bearing(runs[i])) {
            parts[a].supports.push((Some(b), strip));
        }
    }
    let mut accepted = vec![false; parts.len()];
    loop {
        let mut progress = false;
        for (index, part) in parts.iter().enumerate() {
            if accepted[index] { continue; }
            let mut contacts = part.supports.iter().filter(|(other, _)| other.is_none_or(|i| accepted[i]));
            if !bearing(part.runs[0]) {
                if contacts.next().is_none() { continue; }
            } else {
                let hull = convex_hull(contacts.flat_map(|(_, strip)| strip.corners()).collect());
                if hull.is_empty() || !part.runs.iter().all(|r| {
                    let reach = material::material(palette[usize::from(r.material)]).cantilever_m / CELL_METERS;
                    // A convex footprint expanded by a fixed radius is convex;
                    // both endpoints suffice for this single-material X run.
                    [r.x, r.x + r.length - 1].into_iter().all(|x| {
                        let point = projected_center(Cell([x.into(), r.y.into(), r.z.into()]));
                        contains(&hull, point) || hull_distance_squared(&hull, point) <= reach * reach
                    })
                }) { continue; }
            }
            accepted[index] = true;
            progress = true;
        }
        if !progress { return accepted.into_iter().all(|v| v); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(rows: &[[u16; 5]], bearing: &[bool]) -> bool {
        let mut data = b"HCIT".to_vec();
        for word in [1u16, 32, 8, 8, 8, 0, 0, 0] { data.extend(word.to_le_bytes()); }
        data.extend((rows.len() as u32).to_le_bytes());
        for row in rows {
            for word in row { data.extend(word.to_le_bytes()); }
            data.push(1);
        }
        has_supported_parts(&VoxelScene::read(&data).unwrap(), bearing, &[0, material::material_id("lightFill").unwrap()])
    }

    #[test]
    fn bearing_parts_use_only_accepted_faces_and_the_game_presets_reach() {
        let flags = [false, true, true, true];
        let floor = [0, 0, 0, 1, 1];
        let middle = [1, 0, 0, 8, 2];
        assert!(check(&[floor, middle, [2, 0, 7, 8, 3]], &flags));
        assert!(!check(&[floor, [1, 0, 0, 11, 2]], &flags));
        assert!(!check(&[[1, 0, 0, 1, 2], [1, 0, 1, 1, 3]], &flags));
        assert!(!check(&[floor, [1, 0, 0, 1, 2], [1, 0, 3, 1, 2]], &flags));
    }

    #[test]
    fn only_decorations_hang_and_they_do_not_support_other_parts() {
        let floor = [0, 0, 0, 1, 1];
        let pillar = [1, 0, 0, 1, 1];
        let hanging = [1, 0, 3, 1, 2];
        let shelf = [2, 0, 0, 4, 1];
        assert!(check(&[floor, pillar, hanging, shelf], &[false, true, false]));
        assert!(!check(&[floor, pillar, hanging, shelf], &[false, true, true]));
        assert!(!check(&[floor, [1, 0, 0, 1, 2], [2, 0, 0, 1, 3]], &[false, true, false, true]));
    }
}
