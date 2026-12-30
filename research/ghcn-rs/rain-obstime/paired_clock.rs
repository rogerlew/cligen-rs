use anyhow::{Result, ensure};
use std::collections::BTreeMap;
#[path = "../src/rng.rs"]
mod rng;
type Metrics = [f64; 3];
#[derive(Default)]
struct Site {
    have_control: bool,
    strict_site: bool,
    metrics: BTreeMap<String, Metrics>,
}
fn paired(data: &[Vec<f64>]) -> [f64; 2] {
    let mut rng = rng::Pcg::new("obstime-v1/stations");
    let n = data.iter().map(Vec::len).sum::<usize>();
    let mut draws = vec![];
    for _ in 0..2000 {
        let mut s = 0.;
        for group in data {
            for _ in 0..group.len() {
                s += group[rng.index(group.len())];
            }
        }
        draws.push(s / n as f64);
    }
    draws.sort_by(f64::total_cmp);
    [draws[49], draws[1949]]
}
fn main() -> Result<()> {
    let mut sites = BTreeMap::<String, BTreeMap<String, Site>>::new();
    for r in csv::Reader::from_path("per-site.csv")?.records() {
        let r = r?;
        let site = sites
            .entry(r[0].to_owned())
            .or_default()
            .entry(r[1].to_owned())
            .or_default();
        let m = [r[3].parse()?, r[4].parse()?, r[5].parse()?];
        let c = r[6].parse()?;
        let s = r[7].parse()?;
        ensure!(site.metrics.is_empty() || (site.have_control == c && site.strict_site == s));
        site.have_control = c;
        site.strict_site = s;
        ensure!(site.metrics.insert(r[2].to_owned(), m).is_none());
    }
    ensure!(sites.len() == 2 && sites["USC"].len() == 1337 && sites["USW"].len() == 159);
    println!("stratum,model,reference,measure,stations,lower,higher,mean_change,lo_95,hi_95");
    for (m, r) in [
        ("O5", "D5"),
        ("O5", "S5"),
        ("O6", "D5"),
        ("O7", "D5"),
        ("O7", "O5"),
    ] {
        for group in ["all", "USC", "USW", "applied"] {
            for (k, measure) in ["block_mae", "hourly_mae", "station_imbalance"]
                .iter()
                .enumerate()
            {
                let data: Vec<Vec<_>> = sites
                    .iter()
                    .filter(|(network, _)| {
                        group == "all" || group == "applied" || network.as_str() == group
                    })
                    .map(|(_, net)| {
                        net.values()
                            .filter(|s| {
                                group != "applied"
                                    || if m == "O6" {
                                        s.strict_site
                                    } else {
                                        s.have_control
                                    }
                            })
                            .map(|s| s.metrics[m][k] - s.metrics[r][k])
                            .collect()
                    })
                    .collect();
                let z = data.iter().flatten();
                let n = z.clone().count();
                ensure!(n > 0 && z.clone().all(|x| x.is_finite()));
                let lower = z.clone().filter(|&&v| v < 0.).count();
                let higher = z.clone().filter(|&&v| v > 0.).count();
                let mean = z.sum::<f64>() / n as f64;
                let [lo, hi] = paired(&data);
                println!(
                    "{group},{m},{r},{measure},{n},{lower},{higher},{mean:.7},{lo:.7},{hi:.7}"
                );
            }
        }
    }
    Ok(())
}
#[test]
fn fixed() {
    assert_eq!(paired(&[vec![1.; 3], vec![-1.]]), [0.5; 2]);
}
