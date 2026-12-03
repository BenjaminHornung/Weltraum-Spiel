// Native Gegenprobe zu Regel 3. Ebene 512 x 512 wie der Sprengplatz,
// Punktquelle in der Mitte. Alle Bodenplätze sind über freie/lose Zellen erreichbar.
// Solange einer frei ist, kann bei globalem Höhenvorrang kein höherer Platz gewinnen.
use std::collections::BTreeSet;

fn main() {
    let mut floor = Vec::new();
    for x in -256_i32..256 {
        for z in -256_i32..256 {
            floor.push((x * x + z * z, x, z));
        }
    }
    floor.sort_unstable();
    let mut sites = floor.into_iter();
    let mut loose = BTreeSet::new();
    for _packet in 0..625 {
        for _cell in 0..64 {
            let (_, x, z) = sites.next().unwrap();
            assert!(loose.insert((x, z)));
        }
    }
    println!("packets=625 cells={} layers=1 height_m=0.125", loose.len());
    println!("dx,dz,occupied_ray_cells_with_center,flat_surface_deg,angle_to_first_bare_floor_deg");
    for (dx, dz) in [(1,0),(1,1),(0,1),(-1,1),(-1,0),(-1,-1),(0,-1),(1,-1)] {
        let count = (0..).take_while(|i| loose.contains(&(dx*i, dz*i))).count();
        let run = count as f64 * f64::from(dx*dx + dz*dz).sqrt();
        let angle = 1.0_f64.atan2(run).to_degrees();
        println!("{dx},{dz},{count},0,{angle:.4}");
    }
}
