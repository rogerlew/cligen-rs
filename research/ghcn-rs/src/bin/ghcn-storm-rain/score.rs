//! Paired verification on serialized forecasts.
use super::*;
use std::io::{BufWriter, Write};

pub(super) const NAMES: [&str; 3] = ["uniform", "single", "multi"];
const RATE: f64 = 2. / (SCALE as f64 * 100.);
const B: usize = 2000;
type Member = [i32; 4];
type Metrics = [f64; 12];

fn quantile(sorted: &[i32], p: usize) -> i32 {
    sorted[(sorted.len() * p).div_ceil(100) - 1]
}
fn median(mut x: [f64; N]) -> f64 {
    *x.select_nth_unstable_by(N / 2 - 1, f64::total_cmp).1
}
// Discrete empirical CRPS, including the diagonal of the independent pair.
pub(super) fn crps(sorted: &[i32], y: i32) -> f64 {
    let n = sorted.len() as i64;
    let score: i64 = sorted
        .iter()
        .enumerate()
        .map(|(i, &v)| n * i64::from((v - y).abs()) - (2 * i as i64 + 1 - n) * i64::from(v))
        .sum();
    score as f64 / (n * n) as f64
}
fn metrics(m: &[Member; N], obs: Member, ties: &[i32], h: i32) -> Metrics {
    let mut peaks = m.map(|v| v[0]);
    peaks.sort_unstable();
    let (lo, mid, hi) = (
        quantile(&peaks, 5),
        quantile(&peaks, 50),
        quantile(&peaks, 95),
    );
    let err = f64::from(mid - obs[0]) * RATE;
    let prob = peaks.iter().filter(|&&v| v > TAIL).count() as f64 / N as f64;
    let time = median(m.map(|x| f64::from(x[2])));
    let nearest = ties
        .iter()
        .map(|&t| (time - f64::from(t)).abs())
        .fold(f64::INFINITY, f64::min);
    let concentration = |v: Member| 2. * f64::from(v[0]) / f64::from(v[1]);
    let alignment = |v: Member| f64::from(v[1]) / f64::from(h);
    let wet = median(m.map(|v| f64::from(v[3]))) - f64::from(obs[3]);
    [
        crps(&peaks, obs[0]) * RATE,
        err.abs(),
        err,
        f64::from((lo..=hi).contains(&obs[0])),
        f64::from(hi - lo) * RATE,
        (prob - f64::from(obs[0] > TAIL)).powi(2),
        (time - f64::from(obs[2])).abs(),
        nearest,
        wet.abs(),
        wet,
        (median(m.map(concentration)) - concentration(obs)).abs(),
        (median(m.map(alignment)) - alignment(obs)).abs(),
    ]
}

pub(super) fn evaluate(
    q: &Storm,
    observation: &Observation,
    serialized: &[i32],
    first: &[i32],
    rain: Option<Vec<i32>>,
) -> Result<(Member, [Metrics; 3])> {
    let h = q.max() * SCALE;
    let u = uniform(q);
    ensure!(valid(q, &u) && serialized.len() == N * 8 && first.len() == 2 * u.len());
    let truth = observation.values;
    let ties = observation.ties.as_slice();
    ensure!(ties.first() == Some(&truth[2]));
    let mut scores = [[0.; 12]; 3];
    let base = if let Some(r) = rain {
        ensure!(r.len() == N * 8);
        std::array::from_fn(|i| r[8 * i + 4..8 * i + 8].try_into().unwrap())
    } else {
        [summary(&u); N]
    };
    scores[0] = metrics(&base, truth, ties, h);
    for k in 0..2 {
        let values: [Member; N] = std::array::from_fn(|i| {
            let j = 8 * i + 4 * k;
            serialized[j..j + 4].try_into().unwrap()
        });
        let sample = &first[k * u.len()..(k + 1) * u.len()];
        ensure!(valid(q, sample) && summary(sample) == values[0]);
        let bound = q.h.windows(2).map(|w| w[0] + w[1]).max().unwrap() * SCALE;
        ensure!(values.iter().all(|&[a, b, t, w]| a <= b
            && b >= h
            && b <= bound
            && b <= 2 * a
            && t >= 0
            && t % 5 == 0
            && t + 30 <= q.h.len() as i32 * 60
            && w > 0
            && w <= q.wet.len() as i32 * 60));
        scores[k + 1] = metrics(&values, truth, ties, h);
    }
    Ok((truth, scores))
}
pub(super) type Row = (Member, [Metrics; 3]);

pub(super) struct Observation {
    pub values: Member,
    pub ties: Vec<i32>,
}

impl Observation {
    pub fn five(x: &[i32]) -> Self {
        let values = summary(&x.iter().map(|&v| v * SCALE).collect::<Vec<_>>());
        let ties = x
            .windows(6)
            .enumerate()
            .filter_map(|(i, w)| {
                (w.iter().sum::<i32>() * SCALE == values[0]).then_some(i as i32 * 5)
            })
            .collect();
        Self { values, ties }
    }
}
pub(super) fn run(
    out: &Path,
    sites: &[Site],
    all: &[Storm],
    obs: &[Vec<i32>],
    rain: Option<DataFrame>,
    labels: Option<[&str; 3]>,
) -> Result<()> {
    let names = if let Some(ref frame) = rain {
        ensure!(frame.height() == all.len());
        labels.unwrap_or(["rain", "local", "pressure"])
    } else {
        NAMES
    };
    let df = read(&out.join("draws.parquet"))?;
    ensure!(df.height() == all.len());
    if let Some([_, a, b]) = labels {
        for arm in [a, b] {
            df.column(&format!("use_{arm}"))?;
            df.column(&format!("ess_{arm}"))?;
        }
    }
    let mut p: Vec<_> = obs.iter().map(|x| summary(x)[0] * SCALE).collect();
    p.sort_unstable();
    ensure!(quantile(&p, 95) == TAIL && p.iter().filter(|&&v| v > TAIL).count() == 1588);
    let rows: Vec<Row> = all
        .par_iter()
        .enumerate()
        .map(|(i, q)| {
            ensure!(df.column("key")?.u64()?.get(i) == Some(q.key));
            evaluate(
                q,
                &Observation::five(&obs[i]),
                &list(&df, "summaries", i)?,
                &list(&df, "first", i)?,
                if let Some(ref frame) = rain {
                    ensure!(frame.column("key")?.u64()?.get(i) == Some(q.key));
                    Some(list(frame, "summaries", i)?)
                } else {
                    None
                },
            )
        })
        .collect::<Result<_>>()?;
    publish(out, sites, all, &rows, names, 0..35016)
}

pub(super) fn publish(
    out: &Path,
    sites: &[Site],
    all: &[Storm],
    rows: &[Row],
    names: [&str; 3],
    hours: std::ops::Range<usize>,
) -> Result<()> {
    ensure!(all.len() == rows.len());
    let n = all.len() * 3;
    let keys: Vec<_> = all.iter().flat_map(|q| [q.key; 3]).collect();
    let labels: Vec<_> = names.into_iter().cycle().take(n).collect();
    let info = |f: fn(&Site) -> &str| {
        all.iter()
            .flat_map(|q| [f(&sites[q.site]); 3])
            .collect::<Vec<_>>()
    };
    let mut frame =
        df!("key"=>keys,"station"=>info(|s|&s.name),"state"=>info(|s|&s.state),"model"=>labels)?;
    let field = |f: fn(&Storm, &Member) -> i32| {
        all.iter()
            .zip(rows)
            .flat_map(|(q, r)| [f(q, &r.0); 3])
            .collect::<Vec<_>>()
    };
    frame.with_column(Column::new("h100".into(), field(|q, _| q.max())))?;
    frame.with_column(Column::new("p30_100".into(), field(|_, v| v[0] / SCALE)))?;
    frame.with_column(Column::new("p60_100".into(), field(|_, v| v[1] / SCALE)))?;
    frame.with_column(Column::new("wet_minutes".into(), field(|_, v| v[3])))?;
    for (j, name) in [
        "crps",
        "mae",
        "bias",
        "coverage",
        "width",
        "brier",
        "timing",
        "nearest",
        "wet_mae",
        "wet_bias",
        "concentration",
        "alignment",
    ]
    .into_iter()
    .enumerate()
    {
        let v: Vec<_> = rows.iter().flat_map(|r| r.1.map(|m| m[j])).collect();
        ensure!(v.iter().all(|x| x.is_finite()));
        frame.with_column(Column::new(name.into(), v))?;
    }
    write(&out.join("scores.parquet"), frame)?;
    let errors: Vec<_> = rows.iter().map(|r| r.1.map(|m| m[0])).collect();
    intervals(
        &out.join("bootstrap.csv"),
        sites.len(),
        all,
        &errors,
        names,
        hours,
    )
}
fn intervals(
    path: &Path,
    sites: usize,
    all: &[Storm],
    errors: &[[f64; 3]],
    names: [&str; 3],
    hours: std::ops::Range<usize>,
) -> Result<()> {
    let mut f = BufWriter::new(File::create_new(path)?);
    writeln!(f, "days,weight,model,control,replicates,low_pct,high_pct")?;
    for days in [7, 14] {
        let reps: Vec<_> = (0..B)
            .into_par_iter()
            .map(|i| bootstrap(sites, all, errors, days, i, &hours))
            .collect();
        for (w, name) in ["site", "pooled"].iter().enumerate() {
            for (m, c) in [(1, 0), (2, 0), (2, 1)] {
                let mut gains: Vec<_> = reps
                    .iter()
                    .map(|r| 100. * (1. - r[w][m] / r[w][c]))
                    .collect();
                ensure!(gains.iter().all(|v| v.is_finite()));
                gains.sort_unstable_by(f64::total_cmp);
                // Preserve the historical development receipts. I6 applies
                // the sign gate to the full-precision lower limit.
                if hours.end == 35016 {
                    writeln!(
                        f,
                        "{days},{name},{},{},{B},{:.6},{:.6}",
                        names[m], names[c], gains[49], gains[1949]
                    )?;
                } else {
                    writeln!(
                        f,
                        "{days},{name},{},{},{B},{},{}",
                        names[m], names[c], gains[49], gains[1949]
                    )?;
                }
            }
        }
    }
    f.flush()?;
    Ok(())
}
fn counts(n: usize, stream: u64) -> Vec<u32> {
    let mut result = vec![0; n];
    for i in 0..n {
        let x = mix((1 << 63) ^ SEED ^ ((stream << 32) | i as u64));
        result[((u128::from(x) * n as u128) >> 64) as usize] += 1;
    }
    result
}
fn bootstrap(
    sites: usize,
    all: &[Storm],
    rows: &[[f64; 3]],
    days: usize,
    rep: usize,
    hours: &std::ops::Range<usize>,
) -> [[f64; 3]; 2] {
    let s = counts(sites, 2 * rep as u64 + 1);
    let first = hours.start / (24 * days);
    let t = counts(hours.end.div_ceil(24 * days) - first, 2 * rep as u64 + 2);
    let mut means = vec![[0.; 4]; sites];
    for (q, metrics) in all.iter().zip(rows) {
        let w = f64::from(t[(q.span.start as usize + 6) / (24 * days) - first]);
        let sum = &mut means[q.site];
        for k in 0..3 {
            sum[k] += w * metrics[k];
        }
        sum[3] += w;
    }
    combine(&s, &means)
}
pub(super) fn combine(s: &[u32], means: &[[f64; 4]]) -> [[f64; 3]; 2] {
    let mut sums = [[0.; 3]; 2];
    for (&copies, a) in s.iter().zip(means) {
        if a[3] > 0. {
            for k in 0..3 {
                sums[0][k] += a[k] / a[3] * f64::from(copies);
                sums[1][k] += a[k] * f64::from(copies);
            }
        }
    }
    // Within a replicate the denominator for each weighting cancels in a ratio.
    sums
}
/// Reuse paired block draws for the incremental effect of the new fields.
/// Columns are aligned by event and model before any resampling.
pub(super) fn contrasts(out: &Path, sites: usize, all: &[Storm]) -> Result<()> {
    let frames = [
        "pre_scores.parquet",
        "flat/scores.parquet",
        "scores.parquet",
    ]
    .map(|name| read(&out.join(name)))
    .into_iter()
    .collect::<Result<Vec<_>>>()?;
    for (arm, name) in [(1, "local"), (2, "pressure")] {
        let mut errors = vec![[0.; 3]; all.len()];
        for (j, df) in frames.iter().enumerate() {
            ensure!(df.height() == 3 * all.len());
            let keys = df.column("key")?.u64()?;
            let model = df.column("model")?.str()?;
            let crps = df.column("crps")?.f64()?;
            for (i, q) in all.iter().enumerate() {
                let r = i * 3 + arm;
                ensure!(keys.get(r) == Some(q.key) && model.get(r) == Some(name));
                errors[i][j] = crps.get(r).context("missing CRPS")?;
            }
        }
        intervals(
            &out.join(format!("{name}-increment.csv")),
            sites,
            all,
            &errors,
            ["prestorm", "matched_prestorm", "retro"],
            0..35016,
        )?;
    }
    Ok(())
}
