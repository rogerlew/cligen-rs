// Keep each station's set of paired absolute errors together.
use anyhow::{Result, ensure};
use std::collections::BTreeMap;
#[path = "../src/rng.rs"]
mod rng;
type Errors = BTreeMap<String, [f64; 3]>;
fn interval(z: &[f64], network: &str) -> (f64, f64) {
    let mut rng = rng::Pcg::new(&format!("partial-v1/{network}"));
    let mut draws = Vec::with_capacity(2000);
    for _ in 0..2000 {
        let s: f64 = (0..z.len()).map(|_| z[rng.index(z.len())]).sum();
        draws.push(s / z.len() as f64);
    }
    draws.sort_by(f64::total_cmp);
    (draws[49], draws[1949])
}
fn main() -> Result<()> {
    let mut groups: BTreeMap<(String, bool), BTreeMap<String, Errors>> = BTreeMap::new();
    for row in csv::Reader::from_path("per-site.csv")?.records() {
        let r = row?;
        let s = groups
            .entry((r[0].to_owned(), r[2].parse()?))
            .or_default()
            .entry(r[1].to_owned())
            .or_default();
        ensure!(
            s.insert(
                r[3].to_owned(),
                [r[4].parse()?, r[5].parse()?, r[6].parse()?]
            )
            .is_none()
        );
    }
    println!(
        "network,midnight,model,reference,measure,stations,lower_error,mean_change,lo_95,hi_95"
    );
    for ((network, midnight), sites) in groups {
        ensure!(sites.len() == if network == "USC" { 256 } else { 93 });
        for reference in ["F0", "F4", "C0", "C1"] {
            for (k, m) in ["hourly", "block_depth", "daily_peak"].iter().enumerate() {
                let z: Vec<_> = sites
                    .values()
                    .map(|v| v["C2"][k] - v[reference][k])
                    .collect();
                ensure!(z.iter().all(|v| v.is_finite()));
                let mean = z.iter().sum::<f64>() / z.len() as f64;
                let lower = z.iter().filter(|&&x| x < 0.).count();
                let (lo, hi) = interval(&z, &network);
                println!(
                    "{network},{midnight},C2,{reference},{m},{},{lower},{mean:.6},{lo:.6},{hi:.6}",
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
