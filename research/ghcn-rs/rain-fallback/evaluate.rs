// The evaluator is the only process joining keys and predictions.
use anyhow::{Context, Result, ensure};
use chrono::{Datelike, NaiveDate};
use polars_core::prelude::*;
use polars_io::prelude::*;
use rayon::prelude::*;
use std::{collections::BTreeMap, fs::File};

fn read(folder: &str, id: &str, a: i32, b: i32) -> Result<DataFrame> {
    let f = File::open(format!("{folder}/{id}.parquet"))?;
    let d = ParquetReader::new(f)
        .read_parallel(ParallelStrategy::None)
        .finish()?;
    ensure!(d.column("hr")?.i32()?.iter().eq((a..b).map(Some)));
    Ok(d)
}
#[derive(Default, Clone, Copy)]
struct Score {
    days: i32,
    observed: i32,
    gap: i32,
    hours: i32,
    ae: f64,
    complete: i32,
    daily_ae: f64,
    depth: f64,
    wet: i32,
    high: f64,
    actual: f64,
    rainy: i32,
    peak: f64,
}
fn run(s: &csv::StringRecord, fit: bool) -> Result<(usize, usize)> {
    let id = &s[0];
    let lo = s[3].parse::<i32>()?;
    let hi = s[4].parse::<i32>()?;
    let start = (lo + s[2].parse::<i32>()?) / 24;
    let key = read("keys", id, lo, hi)?;
    let input = read("inputs", id, lo, hi)?;
    let predictions = read("out", id, lo, hi)?;
    let gap = input.column("gap")?.i32()?;
    let obs = input.column("observed")?.f64()?;
    let truth = key.column("truth")?.f64()?;
    let date =
        |d: i32| NaiveDate::from_ymd_opt(1980, 1, 1).unwrap() + chrono::Duration::days(d as i64);
    let mut rows = BTreeMap::new();
    let models: Vec<_> = (0..7)
        .filter(|j| fit || !matches!(j, 1 | 5))
        .map(|j| Ok((j, predictions.column(&format!("F{j}"))?.f64()?)))
        .collect::<Result<_>>()?;
    for d in 0..input.height() / 24 {
        let dt = date(start + d as i32);
        let month = dt.with_day(1).unwrap();
        let days = month
            .iter_days()
            .take_while(|t| t.month() == dt.month())
            .count() as i32;
        let g = gap.get(d * 24).context("gap")?;
        let mut actual = 0.;
        let mut count = 0;
        let mut peak = 0.0_f64;
        let mut sum = [0.; 7];
        let mut high = [0.0_f64; 7];
        let mut ae = [0.; 7];
        for i in d * 24..d * 24 + 24 {
            ensure!(gap.get(i) == Some(g));
            let keep = obs.get(i);
            let hide = truth.get(i);
            ensure!(if g == 0 {
                hide.is_none()
            } else {
                keep.is_none()
            });
            let y = keep.or(hide);
            if let Some(v) = y {
                actual += v;
                peak = peak.max(v);
                count += 1;
            }
            for &(j, x) in &models {
                let v = x.get(i).context("prediction")?;
                ensure!(v.is_finite() && v >= 0. && keep.is_none_or(|k| v == k));
                sum[j] += v;
                high[j] = high[j].max(v);
                if let Some(t) = hide {
                    ae[j] += (t - v).abs();
                }
            }
        }
        for &(j, _) in &models {
            let m = rows.entry((month, j)).or_insert_with(Score::default);
            m.days = days;
            m.observed += count;
            m.gap = m.gap.max(g);
            if g > 0 {
                m.hours += count;
                m.ae += ae[j];
                if count == 24 {
                    m.complete += 1;
                    m.daily_ae += (sum[j] - actual).abs();
                }
            }
            m.depth += sum[j];
            m.wet += i32::from(sum[j] > 0.);
            m.high = m.high.max(high[j]);
            m.actual += actual;
            m.rainy += i32::from(actual > 0.);
            m.peak = m.peak.max(peak);
        }
    }
    let mut df = df!("station"=>vec![id;rows.len()],"fit"=>vec![fit;rows.len()],
        "month"=>rows.keys().map(|(dt,_)|dt.to_string()).collect::<Vec<_>>(),
        "model"=>rows.keys().map(|(_,j)|format!("F{j}")).collect::<Vec<_>>())?;
    macro_rules! fields{($($k:ident),*)=>{$(df.with_column(Column::new(stringify!($k).into(),rows.values().map(|m|m.$k).collect::<Vec<_>>()))?;)*}}
    fields!(
        days, observed, gap, hours, ae, complete, daily_ae, depth, wet, high, actual, rainy, peak
    );
    ParquetWriter::new(File::create(format!("scores/{id}.parquet"))?)
        .set_parallel(false)
        .finish(&mut df)?;
    Ok((
        obs.len() - obs.null_count(),
        truth.len() - truth.null_count(),
    ))
}
fn main() -> Result<()> {
    let mut fits = BTreeMap::new();
    for r in csv::Reader::from_path("fit.csv")?.records() {
        let r = r?;
        ensure!(
            fits.insert(r[0].to_string(), r[1].parse::<bool>()?)
                .is_none()
        );
    }
    let sites = csv::Reader::from_path("sites.csv")?
        .records()
        .collect::<csv::Result<Vec<_>>>()?;
    ensure!(sites.len() == 1077 && fits.len() == 1077);
    let checks: Vec<_> = sites
        .par_iter()
        .map(|s| run(s, fits[&s[0]]))
        .collect::<Result<_>>()?;
    let actual = checks.iter().fold((0, 0), |(a, b), (u, v)| (a + u, b + v));
    let expected = match std::env::args().nth(1).as_deref() {
        Some("dev") => (30985575, 14297016),
        Some("validation") => (30299970, 13985755),
        _ => anyhow::bail!("expected dev or validation"),
    };
    ensure!(actual == expected);
    Ok(())
}
