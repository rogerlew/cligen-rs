// Keep all gaps at a station together. Preserve the USC/USW station counts.
use anyhow::{Result, ensure};
use std::collections::BTreeMap;
#[path = "../src/rng.rs"]
mod rng;
type Errors = BTreeMap<String, [f64; 4]>;
type Sites = BTreeMap<String, Errors>;
fn interval(groups: &[Vec<f64>]) -> (f64, f64) {
    let mut rng = rng::Pcg::new("local-c3-v1/paired");
    let n = groups.iter().map(Vec::len).sum::<usize>();
    let mut draws = Vec::with_capacity(2000);
    for _ in 0..2000 {
        let mut total = 0.;
        for g in groups {
            for _ in 0..g.len() {
                total += g[rng.index(g.len())];
            }
        }
        draws.push(total / n as f64);
    }
    draws.sort_by(f64::total_cmp);
    (draws[49], draws[1949])
}
fn report(network: &str, sites: &[&Sites]) -> Result<()> {
    for reference in ["C3", "F0", "F4", "L0", "C6"] {
        for (k, m) in ["imbalance", "hourly", "block_depth", "daily_peak"]
            .iter()
            .enumerate()
        {
            let groups: Vec<Vec<_>> = sites
                .iter()
                .map(|s| s.values().map(|v| v["C5"][k] - v[reference][k]).collect())
                .collect();
            let z = groups.iter().flatten();
            ensure!(z.clone().all(|v| v.is_finite()));
            let n = z.clone().count();
            let lower = z.clone().filter(|&&v| v < 0.).count();
            let mean = z.sum::<f64>() / n as f64;
            let (lo, hi) = interval(&groups);
            println!("{network},C5,{reference},{m},{n},{lower},{mean:.7},{lo:.7},{hi:.7}");
        }
    }
    Ok(())
}
fn main() -> Result<()> {
    let mut groups: BTreeMap<String, Sites> = BTreeMap::new();
    for row in csv::Reader::from_path("per-site.csv")?.records() {
        let r = row?;
        let s = groups
            .entry(r[0].to_owned())
            .or_default()
            .entry(r[1].to_owned())
            .or_default();
        ensure!(
            s.insert(
                r[2].to_owned(),
                [r[3].parse()?, r[4].parse()?, r[5].parse()?, r[6].parse()?]
            )
            .is_none()
        );
    }
    ensure!(groups.len() == 2 && groups["USC"].len() == 256 && groups["USW"].len() == 93);
    println!("network,model,reference,measure,stations,lower_error,mean_change,lo_95,hi_95");
    for (network, sites) in &groups {
        report(network, &[sites])?;
    }
    report("all", &[&groups["USC"], &groups["USW"]])
}
#[test]
fn stratified() {
    assert_eq!(interval(&[vec![1.; 3], vec![-1.]]), (0.5, 0.5));
}
