//! Class probabilities and their downstream value on fixed trajectories.
use super::*;

struct Score {
    p: Triple,
    brier: f64,
    burst: f64,
    unsupported: f64,
    median: f64,
    crps: f64,
    coverage: bool,
    tail: f64,
}
fn score(f: &Forecast, label: usize, p: Triple) -> Score {
    let mut e = p;
    e[label] -= 1.;
    let unsupported = p
        .iter()
        .zip(f.count)
        .filter(|(_, n)| *n == 0)
        .map(|(v, _)| v)
        .sum::<f64>();
    let mut mass = 0.;
    let mut moment = 0.;
    let mut tail = 0.;
    let mut ranks = [None; 3];
    let mut crps = 0.;
    for &(v, c) in &f.members {
        let w = p[c] / f.count[c] as f64 + unsupported / f.members.len() as f64;
        // Sorted support reduces the independent-pair term to one prefix sum.
        crps += w * ((v - f.actual).abs() - (v * mass - moment));
        mass += w;
        moment += w * v;
        if v > 28. {
            tail += w;
        }
        for (q, t) in ranks.iter_mut().zip([0.05, 0.50, 0.95]) {
            if q.is_none() && mass >= t {
                *q = Some(v);
            }
        }
    }
    assert!((mass - 1.).abs() < 1e-10);
    let [lo, median, hi] = ranks.map(Option::unwrap);
    Score {
        p,
        brier: e.iter().map(|v| v * v).sum(),
        burst: e[0] * e[0],
        unsupported,
        median,
        crps,
        coverage: lo <= f.actual && f.actual <= hi,
        tail: (tail - f64::from(f.actual > 28.)).powi(2),
    }
}
type Scores = [Score; 7];
pub(super) fn run(
    out: &Path,
    sites: &[Site],
    cases: &[Case],
    forecasts: &[Forecast],
    probs: &[[Triple; 6]],
) -> Result<()> {
    let scores: Vec<Scores> = cases
        .iter()
        .zip(forecasts)
        .zip(probs)
        .map(|((r, f), models)| {
            std::array::from_fn(|i| {
                let p = if i == 0 {
                    f.count.map(|n| n as f64 / N as f64)
                } else {
                    models[i - 1]
                };
                score(f, r.label, p)
            })
        })
        .collect();
    let rows: Vec<_> = scores
        .iter()
        .enumerate()
        .flat_map(|(i, set)| set.iter().enumerate().map(move |(j, s)| (i, j, s)))
        .collect();
    macro_rules! col {
        ($expr:expr) => {
            rows.iter().copied().map($expr).collect::<Vec<_>>()
        };
    }
    let mut df = df!(
        "key" => col!(|(i, _, _)| cases[i].key),
        "station" => col!(|(i, _, _)| sites[cases[i].site].id.as_str()),
        "model" => col!(|(_, j, _)| NAMES[j]),
        "active" => col!(|(i, j, _)| j < 2 || cases[i].x[GROUPS[j - 1].clone()].iter().any(Option::is_some)),
        "truth" => col!(|(i, _, _)| ["burst", "separated", "connected"][cases[i].label]),
        "p_burst" => col!(|(_, _, s)| s.p[0]),
        "p_separated" => col!(|(_, _, s)| s.p[1]),
        "p_connected" => col!(|(_, _, s)| s.p[2]),
        "brier" => col!(|(_, _, s)| s.brier),
        "burst_brier" => col!(|(_, _, s)| s.burst),
        "unsupported" => col!(|(_, _, s)| s.unsupported),
        "actual" => col!(|(i, _, _)| forecasts[i].actual),
        "peak" => col!(|(_, _, s)| s.median),
        "crps" => col!(|(_, _, s)| s.crps),
        "coverage" => col!(|(_, _, s)| s.coverage),
        "tail_brier" => col!(|(_, _, s)| s.tail)
    )?;
    ParquetWriter::new(File::create_new(out.join("predictions.parquet"))?)
        .set_parallel(false)
        .finish(&mut df)?;
    bootstrap(out, sites, cases, &scores)
}

pub(super) fn counts(n: usize, stream: u64) -> Vec<u32> {
    let mut result = vec![0; n];
    for i in 0..n {
        let x = mix((1 << 63) ^ SEED ^ ((stream << 32) | i as u64));
        result[((u128::from(x) * n as u128) >> 64) as usize] += 1;
    }
    result
}
// Resample contributing gauges and common seven-day blocks. Empty
// gauge replicas are dropped. Within each replicate denominators cancel.
pub(super) type Loss = [[f64; 3]; 7];
pub(super) fn aggregate(
    groups: &[Vec<usize>],
    cases: &[Case],
    scores: &[Loss],
    hours: usize,
    rep: Option<usize>,
) -> Loss {
    let blocks = 35016usize.div_ceil(hours);
    let (a, b) = match rep {
        Some(i) => (
            counts(groups.len(), 2 * i as u64 + 1),
            counts(blocks, 2 * i as u64 + 2),
        ),
        None => (vec![1; groups.len()], vec![1; blocks]),
    };
    let mut total = [[0.; 3]; 7];
    for (group, copies) in groups.iter().zip(a) {
        if copies == 0 {
            continue;
        }
        let mut sum = [[0.; 3]; 7];
        let mut n = 0.;
        for &i in group {
            let w = f64::from(b[(cases[i].start as usize + 6) / hours]);
            if w == 0. {
                continue;
            }
            n += w;
            for (v, s) in sum.iter_mut().zip(&scores[i]) {
                for k in 0..3 {
                    v[k] += w * s[k];
                }
            }
        }
        if n > 0. {
            for (t, m) in total.iter_mut().zip(sum) {
                for (v, x) in t.iter_mut().zip(m) {
                    *v += f64::from(copies) * x / n;
                }
            }
        }
    }
    total
}
fn bootstrap(out: &Path, sites: &[Site], cases: &[Case], scores: &[Scores]) -> Result<()> {
    let mut groups = vec![Vec::new(); sites.len()];
    for (i, c) in cases.iter().enumerate() {
        groups[c.site].push(i);
    }
    groups.retain(|g| !g.is_empty());
    let losses: Vec<Loss> = scores
        .iter()
        .map(|set| {
            std::array::from_fn(|i| {
                let s = &set[i];
                [s.brier, s.burst, s.crps]
            })
        })
        .collect();
    let scores = losses.as_slice();
    let point = aggregate(&groups, cases, scores, 168, None);
    let mut csv = csv::Writer::from_path(out.join("bootstrap.csv"))?;
    csv.write_record([
        "days", "model", "control", "metric", "gain_pct", "lower", "upper",
    ])?;
    for days in [7, 14] {
        let draws: Vec<_> = (0..2000)
            .into_par_iter()
            .map(|i| aggregate(&groups, cases, scores, days * 24, Some(i)))
            .collect();
        for j in 1..7 {
            for k in 0..=usize::from(j > 1) {
                for (m, name) in ["brier", "burst_brier", "crps"].iter().enumerate() {
                    let gain = |loss: &Loss| 100. * (1. - loss[j][m] / loss[k][m]);
                    let mut pct: Vec<_> = draws.iter().map(gain).collect();
                    pct.sort_unstable_by(f64::total_cmp);
                    csv.serialize((
                        days,
                        NAMES[j],
                        NAMES[k],
                        name,
                        gain(&point),
                        pct[49],
                        pct[1949],
                    ))?;
                }
            }
        }
    }
    csv.flush()?;
    Ok(())
}

#[test]
fn unsupported_mass_and_sorted_crps() {
    let f = Forecast {
        actual: 30.,
        members: vec![(10., 0), (20., 0), (40., 1)],
        count: [2, 1, 0],
    };
    let s = score(&f, 1, [0.2, 0.5, 0.3]);
    // Weights 0.2,0.2,0.6. E|X-y|=12, E|X-X'|/2=6.4.
    assert!((s.crps - 5.6).abs() < 1e-10);
    assert_eq!(s.unsupported, 0.3);
    assert_eq!(s.median, 40.);
    assert!(s.coverage);
    assert!((s.tail - 0.16).abs() < 1e-10);
    assert!((s.brier - 0.38).abs() < 1e-10);
}
