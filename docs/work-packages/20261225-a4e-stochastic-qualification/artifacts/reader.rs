//! Offline readback and source trace using the unchanged crate.
//! Origin-Class: CLIGEN-5.32.3-Public-Domain
//! Migration-Method: source-authority-port (ADR-0001)
//! Replaces: reference/cligen532/cligen.f:2094-2101,3104 (north sector only)
//! Precision-Map: REAL*4. Faithful-Acceptance: A4d archived angle bits.
//! fx is RANDN stream 6, g is fractional first-sector position, th is radians.
use cligen::rng::{randn, SeedState};
fn main() {
    let a: Vec<_> = std::env::args().skip(1).collect();
    if a[0] == "read" {
        let table =
            cligen::parquet_output::read_stochastic_cli_parquet_v2(std::path::Path::new(&a[1]))
                .unwrap();
        println!("{}", table.rows.len());
        return;
    }
    let mut k = SeedState([51, 78, 648, 0]);
    let north = a[1].parse::<f32>().unwrap() * 0.01;
    for i in 1..=a[0].parse::<usize>().unwrap() {
        let fx = randn(&mut k);
        let g = fx / north;
        if g < 0.5 {
            let th = 6.283185_f32 + (6.283185_f32 * (g - 0.5) / 16.);
            let deg = th * cligen::modes::CLT;
            if deg.to_bits() == a[2].parse::<u32>().unwrap() {
                println!("{i} {fx} {g} {th} {deg}");
            }
        }
    }
}
