// Keep all gaps at a station together. Preserve the USC/USW station counts.
use anyhow::{Result, ensure};
use std::collections::BTreeMap;
#[path = "../src/rng.rs"]
mod rng;
type Errors = BTreeMap<String, [f64; 4]>;
type Sites = BTreeMap<String, Errors>;
fn interval(groups: &[Vec<f64>]) -> (f64, f64) {
    let mut rng = rng::Pcg::new("clock-c5-v1/paired");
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
    for reference in ["C3", "F0", "F4", "C5", "C8"] {
        for (k, m) in ["imbalance", "hourly", "block_depth", "daily_peak"]
            .iter()
            .enumerate()
        {
            let groups: Vec<Vec<_>> = sites
                .iter()
                .map(|s| s.values().map(|v| v["C7"][k] - v[reference][k]).collect())
                .collect();
            let z = groups.iter().flatten();
            ensure!(z.clone().all(|v| v.is_finite()));
            let n = z.clone().count();
            let lower = z.clone().filter(|&&v| v < 0.).count();
            let mean = z.sum::<f64>() / n as f64;
            let (lo, hi) = interval(&groups);
            println!("{network},C7,{reference},{m},{n},{lower},{mean:.7},{lo:.7},{hi:.7}");
        }
    }
    Ok(())
}
fn paired() -> Result<()> {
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

// Keep both models' numerator and the common denominator together when sampling.
#[derive(Clone, Copy)]
struct Totals {
    obs: f64,
    err: f64,
}
type Rows = BTreeMap<String, BTreeMap<String, Totals>>;
fn contrasts(obs: f64, a: f64, b: f64) -> [f64; 4] {
    let reference = 100. * a / obs;
    let trial = 100. * b / obs;
    [
        reference,
        trial,
        trial - reference,
        trial.abs() - reference.abs(),
    ]
}
fn compare(
    network: &str,
    midnight: bool,
    rows: &Rows,
    model: &str,
    out: &mut impl std::io::Write,
) -> Result<()> {
    ensure!(rows.len() == if network == "USC" { 256 } else { 93 });
    let mut values = Vec::new();
    for row in rows.values() {
        let a = row["C5"];
        let b = row[model];
        ensure!(a.obs == b.obs && a.obs >= 0. && a.err.is_finite() && b.err.is_finite());
        values.push([a.obs, a.err, b.err]);
    }
    let estimate = |indices: &[usize]| {
        let (mut obs, mut e5, mut e) = (0., 0., 0.);
        for &i in indices {
            let x = values[i];
            obs += x[0];
            e5 += x[1];
            e += x[2];
        }
        contrasts(obs, e5, e)
    };
    let mut ids: Vec<_> = (0..rows.len()).collect();
    let point = estimate(&ids);
    let mut rng = rng::Pcg::new(&format!("clock-v1/{network}"));
    let mut samples: [Vec<f64>; 4] = std::array::from_fn(|_| Vec::with_capacity(2000));
    for _ in 0..2000 {
        for i in &mut ids {
            *i = rng.index(rows.len());
        }
        for (sample, x) in samples.iter_mut().zip(estimate(&ids)) {
            ensure!(x.is_finite());
            sample.push(x);
        }
    }
    for ((metric, mut draws), value) in [
        "baseline_pct",
        "model_pct",
        "signed_change_pp",
        "absolute_change_pp",
    ]
    .into_iter()
    .zip(samples)
    .zip(point)
    {
        draws.sort_by(f64::total_cmp);
        writeln!(
            out,
            "{network},{midnight},{model},C5,{metric},{},{value:.5},{:.5},{:.5}",
            rows.len(),
            draws[49],
            draws[1949]
        )?;
    }
    Ok(())
}
fn main() -> Result<()> {
    let mut sets: BTreeMap<(String, bool), Rows> = BTreeMap::new();
    for record in csv::Reader::from_path("bias.csv")?.records() {
        let r = record?;
        let row = sets
            .entry((r[0].to_owned(), r[2].parse()?))
            .or_default()
            .entry(r[1].to_owned())
            .or_default();
        ensure!(
            row.insert(
                r[3].to_owned(),
                Totals {
                    obs: r[4].parse()?,
                    err: r[5].parse()?
                }
            )
            .is_none()
        );
    }
    ensure!(sets.len() == 4);
    let mut out = csv_output()?;
    for ((network, midnight), rows) in sets {
        for model in ["C7", "C8", "C3"] {
            compare(&network, midnight, &rows, model, &mut out)?;
        }
    }
    paired()
}
fn csv_output() -> Result<std::fs::File> {
    use std::io::Write;
    let mut out = std::fs::File::create("../artifacts/bias.csv")?;
    writeln!(
        out,
        "network,midnight,model,reference,measure,stations,estimate,lo_95,hi_95"
    )?;
    Ok(out)
}
#[test]
fn opposite_signs() {
    assert_eq!(contrasts(200., -10., 4.), [-5., 2., 7., -3.]);
}
