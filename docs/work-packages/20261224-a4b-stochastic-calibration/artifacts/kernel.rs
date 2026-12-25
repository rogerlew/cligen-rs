// Offline study harness. Use the exact repository functions in setup.sh.
use cligen::cbk7::Cbk7State;
use cligen::libm_pinned::{acosf_pinned, cosf_pinned, sinf_pinned, tanf_pinned};
use cligen::modes::CLT;
include!(env!("SOLAR_RS"));
include!(env!("PRESSURE_RS"));

fn main() {
    if let Some(lat) = std::env::args().nth(1) {
        let xx = lat.parse::<f32>().unwrap() / CLT;
        let state = Cbk7State {
            pit: 58.13,
            yls: sinf_pinned(xx),
            ylc: cosf_pinned(xx),
            ..Default::default()
        };
        for day in 1..=366 {
            let r = solar_rmx(day, &state);
            assert!(r.is_finite() && r > 0.0);
            println!("{day} {:08x} {}", r.to_bits(), f64::from(r) * 0.04184);
        }
    } else {
        for line in std::io::stdin().lines() {
            for x in line.unwrap().split_whitespace() {
                print!("{} ", saturation(x.parse().unwrap()).unwrap());
            }
            println!();
        }
    }
}
