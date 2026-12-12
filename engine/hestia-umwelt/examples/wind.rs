//! HCIT city-block.bin matches Luftraster_Wind/inputs byte for byte.
use hestia_umwelt::air::Air;
fn main() {
    let data = include_bytes!("../../../apps/weltraum-browser/src/engine-v2/city/city-block.bin");
    assert_eq!(&data[0..6], b"HCIT\x01\0");
    let mut solid = vec![0u64; 128 * 32 * 128];
    for row in data[24..].chunks_exact(11) {
        let word = |i: usize| u16::from_le_bytes([row[i], row[i + 1]]) as usize;
        let (y, z) = (word(0), word(2));
        for x in word(4)..word(4) + word(6) {
            solid[x / 4 + 128 * (y / 4 + 32 * (z / 4))] |=
                1 << ((x % 4) + 4 * (y % 4) + 16 * (z % 4));
        }
    }
    println!("axis,house,layer,x,z,offset_cm,vx_cm_s,vz_cm_s,work,ticks");
    for axis in 0..2 {
        let mut air = Air::new(128, 32, 128);
        for (i, &mask) in solid.iter().enumerate() {
            if mask != 0 {
                air.set_solid(
                    (i % 128) as u16,
                    (i / 128 % 32) as u16,
                    (i / 4096) as u16,
                    mask,
                );
            }
        }
        if axis == 0 {
            air.set_wind(320, 0)
        } else {
            air.set_wind(0, 320)
        }
        let (mut work, mut ticks) = (0, 0);
        while air.pending() > 0 {
            let used = air.advance(16384);
            assert!(used <= 16384);
            work += used;
            ticks += 1;
            assert!(ticks < 2000);
        }
        for (house, y, x0, z0) in if axis == 0 {
            [("A", 4, 26, 18), ("B", 4, 59, 18), ("B", 10, 59, 18)]
        } else {
            [("A", 4, 17, 25), ("B", 4, 50, 26), ("B", 10, 50, 26)]
        } {
            for d in 0..=16 {
                let (x, z) = if axis == 0 {
                    (x0 + d, z0)
                } else {
                    (x0, z0 + d)
                };
                let [vx, vz] = air.wind(x, y, z);
                println!(
                    "{axis},{house},{y},{x},{z},{},{vx},{vz},{work},{ticks}",
                    25 + 50 * d
                );
            }
        }
        for (label, x, y, z) in [
            ("street", 34, 4, 18),
            ("lee", 27, 4, 18),
            ("windward", 8, 4, 18),
            ("north", 17, 4, 10),
            ("south", 17, 4, 27),
            ("inside", 15, 4, 16),
            ("upper", 15, 10, 16),
        ] {
            let [vx, vz] = air.wind(x, y, z);
            println!("{axis},{label},{y},{x},{z},0,{vx},{vz},{work},{ticks}");
        }
    }
}
