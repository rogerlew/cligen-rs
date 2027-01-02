// Scoring is the first process to join answers and completed series.
use anyhow::{Context, Result, ensure};
use polars_core::prelude::*;
use polars_io::prelude::*;
use rayon::prelude::*;
use std::fs::File;

fn input(dir: &str, id: &str, a: i32, b: i32) -> Result<DataFrame> {
    let f = File::open(format!("{dir}/{id}.parquet"))?;
    let df = ParquetReader::new(f)
        .read_parallel(ParallelStrategy::None)
        .finish()?;
    ensure!(df.column("hr")?.i32()?.iter().eq((a..b).map(Some)));
    Ok(df)
}
#[derive(Default)]
struct Block {
    start: i32,
    model: &'static str,
    gap: i32,
    midnight: bool,
    known: i32,
    used: i32,
    shifted: i32,
    rejected: i32,
    short: i32,
    se: f64,
    ae: f64,
    actual: f64,
    depth: f64,
    peak: f64,
    high: f64,
    dates: i32,
    day_depth_ae: f64,
    day_peak_ae: f64,
}
impl Block {
    fn add_date(&mut self, y: &[f64], p: &[f64]) {
        if y.iter().any(|v| !v.is_finite()) {
            return;
        }
        self.dates += 1;
        let peak = |x: &[f64]| x.iter().copied().fold(0., f64::max);
        self.day_depth_ae += (y.iter().sum::<f64>() - p.iter().sum::<f64>()).abs();
        self.day_peak_ae += (peak(y) - peak(p)).abs();
    }
}
fn score(s: &csv::StringRecord) -> Result<String> {
    let id = &s[0];
    let a = s[3].parse::<i32>()?;
    let b = s[4].parse::<i32>()?;
    ensure!((a + s[2].parse::<i32>()?) % 24 == 0 && (b - a) % 24 == 0);
    let x = input("inputs", id, a, b)?;
    let key = input("keys", id, a, b)?;
    let out = input("out", id, a, b)?;
    let shift = input("shifted", id, a, b)?;
    let obs = x.column("observed")?.f64()?;
    let truth = key.column("truth")?.f64()?;
    let mask = x.column("gap")?.i32()?;
    let width = out.column("width")?.i32()?;
    let route = out.column("route")?.i32()?;
    let extra = shift.column("extra")?.i32()?;
    let mut y = vec![];
    let (mut natural, mut controlled, mut rejected, mut additional) = (0, 0, 0, 0);
    for i in 0..x.height() {
        ensure!(if mask.get(i).context("gap")? == 0 {
            truth.get(i).is_none()
        } else {
            obs.get(i).is_none()
        });
        let v = obs.get(i).or_else(|| truth.get(i));
        ensure!(v.is_none_or(|v| v.is_finite() && v >= 0.));
        y.push(v.unwrap_or(f64::NAN));
        ensure!(width.get(i).context("width")?.is_positive() == obs.get(i).is_none());
        let r = route.get(i).context("status")?;
        let e = extra.get(i).context("extra")?;
        ensure!((-1..=4).contains(&r) && (e == 0 || r == 0));
        if v.is_none() {
            natural += 1;
            controlled += usize::from(r > 0);
            rejected += usize::from(r < 0);
            additional += usize::from(e != 0);
        }
    }
    let mut ranges = vec![];
    let mut i = 0;
    while i < y.len() {
        let n = mask.get(i).unwrap() as usize;
        if n == 0 {
            i += 1;
            continue;
        }
        let end = i + n;
        ensure!(
            matches!(n, 1 | 6 | 12 | 24)
                && end <= y.len()
                && (i..end).all(|j| mask.get(j) == Some(n as i32))
        );
        ensure!(
            (i / 24 * 24..end.div_ceil(24) * 24)
                .all(|j| (i..end).contains(&j) || mask.get(j) == Some(0))
        );
        ranges.push((i, end));
        i = end;
    }
    let mut rows = vec![];
    let u5 = out.column("U5")?.f64()?;
    let d5 = out.column("D5")?.f64()?;
    for model in ["F0", "U5", "D0", "D4", "D5", "S5"] {
        let pred = if model == "S5" {
            shift.column(model)?
        } else {
            out.column(model)?
        }
        .f64()?;
        ensure!(pred.null_count() == 0);
        let p: Vec<_> = pred.into_no_null_iter().collect();
        for (i, &v) in p.iter().enumerate() {
            ensure!(v.is_finite() && v >= 0. && obs.get(i).is_none_or(|z| v == z));
            if model == "D5" && route.get(i).unwrap() <= 0 {
                ensure!(Some(v) == u5.get(i));
            }
            if model == "S5" && extra.get(i) == Some(0) {
                ensure!(Some(v) == d5.get(i));
            }
        }
        for &(i, end) in &ranges {
            let mut r = Block {
                start: a + i as i32,
                model,
                gap: (end - i) as i32,
                midnight: i / 24 != (end - 1) / 24,
                ..Default::default()
            };
            for j in i..end {
                if !y[j].is_finite() {
                    continue;
                }
                r.known += 1;
                r.used += i32::from(route.get(j).unwrap() > 0);
                r.rejected += i32::from(route.get(j).unwrap() < 0);
                r.shifted += i32::from(extra.get(j).unwrap() != 0);
                r.short += i32::from(width.get(j).unwrap() <= 12);
                r.ae += (y[j] - p[j]).abs();
                r.se += (y[j] - p[j]).powi(2);
                r.actual += y[j];
                r.depth += p[j];
                r.peak = r.peak.max(y[j]);
                r.high = r.high.max(p[j]);
            }
            if r.known == r.gap {
                for d in i / 24..=(end - 1) / 24 {
                    r.add_date(&y[d * 24..d * 24 + 24], &p[d * 24..d * 24 + 24]);
                }
            }
            rows.push(r);
        }
    }
    let mut df = df!("station"=>vec![id;rows.len()])?;
    macro_rules! fields{($($k:ident),*)=>{$(df.with_column(Column::new(stringify!($k).into(),rows.iter().map(|m|m.$k).collect::<Vec<_>>()))?;)*}}
    fields!(
        start,
        model,
        gap,
        midnight,
        known,
        used,
        rejected,
        shifted,
        short,
        ae,
        se,
        actual,
        depth,
        peak,
        high,
        dates,
        day_depth_ae,
        day_peak_ae
    );
    ParquetWriter::new(File::create(format!("scores/{id}.parquet"))?)
        .set_parallel(false)
        .finish(&mut df)?;
    Ok(format!(
        "{id},{natural},{controlled},{rejected},{additional}"
    ))
}
fn main() -> Result<()> {
    let rows = csv::Reader::from_path("sites.csv")?
        .records()
        .collect::<csv::Result<Vec<_>>>()?;
    ensure!(rows.len() == 1496);
    let results: Vec<_> = rows.par_iter().map(score).collect::<Result<_>>()?;
    println!("station,natural,controlled,rejected,additional");
    for line in results {
        println!("{line}");
    }
    Ok(())
}
#[test]
fn incomplete_date() {
    let mut r = Block::default();
    let mut y = [0.; 48];
    y[23] = 5.;
    y[24] = 2.;
    y[30] = f64::NAN;
    r.add_date(&y[..24], &[0.; 24]);
    r.add_date(&y[24..], &[0.; 24]);
    assert_eq!((r.dates, r.day_peak_ae, r.day_depth_ae), (1, 5., 5.));
}
