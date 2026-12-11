//! Vertical section of a reservoir with a three-cell opening into a dry outlet.
use hestia_umwelt::{CELL, water::Water};
const SIZE: u16 = 32;
const SILL: u16 = 4;
const BUDGET: u32 = 256;

fn main() {
    let mut w = Water::new(SIZE, 0);
    for z in 0..SIZE {
        for x in 0..SIZE {
            // Solid wall on three sides. A one-column channel leads to the open border.
            if ((2..16).contains(&x) && (12..=20).contains(&z)) || (x > 16 && z == 16) {
                w.set_column(x, z, &[(0, 16)]);
            } else {
                w.set_column(x, z, &[]);
            }
        }
    }
    w.fill_sea();
    for x in 2..16 {
        for z in 12..=20 {
            w.add(x, z, 0, u64::from(CELL) * 10);
        }
    }
    let initial = w.volume();
    assert_eq!(initial, 14 * 9 * 10 * u64::from(CELL));
    let before = w.boundary();
    println!("tick,work,pending,volume,net_boundary,section");
    for tick in 0..=36000 {
        if tick == 60 {
            w.set_column(16, 16, &[(SILL, SILL + 3)]);
        }
        let work = w.advance(BUDGET);
        assert!(work <= BUDGET);
        assert_eq!(
            i128::from(w.volume()) - i128::from(initial),
            i128::from(w.boundary()) - i128::from(before)
        );
        if tick < 60 {
            assert_eq!(w.volume(), initial);
        }
        let quiet = tick > 60 && w.pending() == 0;
        if tick <= 120 || tick % 30 == 0 || quiet {
            let section: String = (0..SIZE)
                .map(|x| format!("{:04x}", w.wet_mask(x, 16)))
                .collect();
            println!(
                "{tick},{work},{},{},{},{section}",
                w.pending(),
                w.volume(),
                w.boundary() - before
            );
        }
        if quiet {
            assert_eq!(w.advance(BUDGET), 0);
            let target = 14 * 9 * u64::from(SILL) * u64::from(CELL);
            assert!(
                w.volume().abs_diff(target) < u64::from(CELL),
                "water left above sill"
            );
            return;
        }
    }
    panic!("still active after ten minutes");
}
