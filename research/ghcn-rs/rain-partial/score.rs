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
    boundary: &'static str,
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
fn score(s: &csv::StringRecord) -> Result<[usize; 4]> {
    let id = &s[0];
    let a = s[3].parse::<i32>()?;
    let b = s[4].parse::<i32>()?;
    ensure!((a + s[2].parse::<i32>()?) % 24 == 0 && (b - a) % 24 == 0);
    let x = input("inputs", id, a, b)?;
    let key = input("keys", id, a, b)?;
    let out = input("out", id, a, b)?;
    let obs = x.column("observed")?.f64()?;
    let truth = key.column("truth")?.f64()?;
    let mask = x.column("gap")?.i32()?;
    let mut y = Vec::new();
    for i in 0..x.height() {
        ensure!(if mask.get(i).context("gap")? == 0 {
            truth.get(i).is_none()
        } else {
            obs.get(i).is_none()
        });
        let v = obs.get(i).or_else(|| truth.get(i));
        ensure!(v.is_none_or(|v| v.is_finite() && v >= 0.));
        y.push(v.unwrap_or(f64::NAN));
    }
    let mut ranges = vec![];
    let (mut i, mut blocks) = (0, 0);
    while i < y.len() {
        let n = mask.get(i).unwrap() as usize;
        if n == 0 {
            i += 1;
            continue;
        }
        let end = i + n;
        ensure!(
            matches!(n, 1 | 6 | 12)
                && end <= y.len()
                && (i..end).all(|j| mask.get(j) == Some(n as i32))
        );
        ensure!(
            (i / 24 * 24..end.div_ceil(24) * 24)
                .all(|j| (i..end).contains(&j) || mask.get(j) == Some(0))
        );
        blocks += 1;
        if y[i..end].iter().all(|v| v.is_finite()) {
            let edges = [
                i.checked_sub(1).and_then(|k| obs.get(k)),
                (end < y.len()).then(|| obs.get(end)).flatten(),
            ];
            let edge = if edges.iter().flatten().any(|&v| v > 0.) {
                "wet"
            } else if edges.contains(&None) {
                "unknown"
            } else {
                "dry"
            };
            ranges.push((i, end, edge));
        }
        i = end;
    }
    let mut rows = vec![];
    for model in ["F0", "F4", "C0", "C1", "C2", "C3", "C4"] {
        let pred = out.column(model)?.f64()?;
        ensure!(pred.null_count() == 0);
        let p: Vec<_> = pred.into_no_null_iter().collect();
        for (i, &v) in p.iter().enumerate() {
            ensure!(if let Some(z) = obs.get(i) {
                v == z
            } else if mask.get(i) == Some(0) {
                v.is_nan()
            } else {
                v.is_finite() && v >= 0.
            });
        }
        for &(i, end, boundary) in &ranges {
            let mut r = Block {
                start: a + i as i32,
                model,
                gap: (end - i) as i32,
                midnight: i / 24 != (end - 1) / 24,
                boundary,
                ..Default::default()
            };
            for j in i..end {
                r.ae += (y[j] - p[j]).abs();
                r.actual += y[j];
                r.depth += p[j];
                r.peak = r.peak.max(y[j]);
                r.high = r.high.max(p[j]);
            }
            for d in i / 24..=(end - 1) / 24 {
                r.add_date(&y[d * 24..d * 24 + 24], &p[d * 24..d * 24 + 24]);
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
        boundary,
        ae,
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
    Ok([
        obs.len() - obs.null_count(),
        truth.len() - truth.null_count(),
        blocks,
        ranges.len(),
    ])
}
fn main() -> Result<()> {
    let rows = csv::Reader::from_path("sites.csv")?
        .records()
        .collect::<csv::Result<Vec<_>>>()?;
    ensure!(rows.len() == 349);
    let totals: Vec<_> = rows.par_iter().map(score).collect::<Result<_>>()?;
    let counts: [usize; 4] = std::array::from_fn(|i| totals.iter().map(|r| r[i]).sum());
    let expected = match &rows[0][9] {
        "dev" => [10500717, 743394, 124487, 116641],
        "validation" => [9150230, 1264630, 181610, 169430],
        "midnight" => [9799576, 615284, 72652, 67535],
        _ => anyhow::bail!("unknown set"),
    };
    ensure!(expected == counts, "{counts:?}");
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
