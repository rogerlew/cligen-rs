// Keep each station's set of paired absolute errors together.
use anyhow::{Result, ensure};
use std::collections::BTreeMap;
#[path = "../src/rng.rs"]
mod rng;
type Errors = BTreeMap<usize, [f64; 3]>;
fn interval(z: &[f64], network: &str) -> (f64, f64) {
    let mut rng = rng::Pcg::new(&format!("station-confirm-v1/{network}"));
    let mut draws = Vec::with_capacity(2000);
    for _ in 0..2000 {
        let s: f64 = (0..z.len()).map(|_| z[rng.index(z.len())]).sum();
        draws.push(s / z.len() as f64);
    }
    draws.sort_by(f64::total_cmp);
    (draws[49], draws[1949])
}
fn main() -> Result<()> {
    let mut networks: BTreeMap<String, BTreeMap<String, Errors>> = BTreeMap::new();
    for r in csv::Reader::from_path("per-site.csv")?.records() {
        let r = r?;
        let station = networks
            .entry(r[0].to_owned())
            .or_default()
            .entry(r[1].to_owned())
            .or_default();
        ensure!(
            station
                .insert(r[2].parse()?, [r[4].parse()?, r[5].parse()?, r[6].parse()?])
                .is_none()
        );
    }
    ensure!(networks.len() == 2);
    println!("network,model,reference,measure,stations,lower_error,mean_change,lo_95,hi_95");
    for (network, sites) in networks {
        for (a, b) in [(6, 0), (6, 1), (4, 0), (4, 1), (4, 6)] {
            for (k, m) in ["mm", "days", "mmh"].iter().enumerate() {
                let z: Vec<_> = sites.values().map(|v| v[&a][k] - v[&b][k]).collect();
                let mean = z.iter().sum::<f64>() / z.len() as f64;
                let lower = z.iter().filter(|&&x| x < 0.).count();
                let (lo, hi) = interval(&z, &network);
                println!(
                    "{network},F{a},F{b},{m},{},{lower},{mean:.5},{lo:.5},{hi:.5}",
                    z.len()
                );
            }
        }
    }
    Ok(())
}
#[test]
fn fixed() {
    assert_eq!(interval(&[-0.5; 30], "fixture"), (-0.5, -0.5));
}
