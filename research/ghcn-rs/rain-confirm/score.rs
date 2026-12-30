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
struct Day {
    date: i32,
    model: i32,
    gap: i32,
    known: i32,
    hidden: i32,
    ae: f64,
    actual: f64,
    depth: f64,
    peak: f64,
    high: f64,
}
fn score(s: &csv::StringRecord) -> Result<(usize, usize)> {
    let id = &s[0];
    let a = s[3].parse::<i32>()?;
    let b = s[4].parse::<i32>()?;
    let local = a + s[2].parse::<i32>()?;
    ensure!(local % 24 == 0 && (b - a) % 24 == 0);
    let obs = input("inputs", id, a, b)?;
    let key = input("keys", id, a, b)?;
    let out = input("out", id, a, b)?;
    let mask = obs.column("gap")?.i32()?;
    let answers = key.column("truth")?.f64()?;
    let shown = obs.column("observed")?.f64()?;
    let mut rows = Vec::new();
    for j in [0, 1, 4, 6] {
        let pred = out.column(&format!("F{j}"))?.f64()?;
        for d in 0..obs.height() / 24 {
            let mut r = Day {
                date: local / 24 + d as i32,
                model: j,
                ..Default::default()
            };
            let mut slots = 0;
            for i in d * 24..d * 24 + 24 {
                let g = mask.get(i).context("mask")?;
                let keep = shown.get(i);
                let hide = answers.get(i);
                let v = pred.get(i).context("prediction")?;
                ensure!(v.is_finite() && v >= 0. && keep.is_none_or(|y| v == y));
                ensure!(if g == 0 {
                    hide.is_none()
                } else {
                    keep.is_none()
                });
                if g > 0 {
                    ensure!(r.gap == 0 || (g == r.gap && mask.get(i - 1) == Some(g)));
                    r.gap = g;
                    slots += 1;
                }
                if let Some(t) = hide {
                    r.hidden += 1;
                    r.ae += (t - v).abs();
                }
                if let Some(t) = keep.or(hide) {
                    r.actual += t;
                    r.peak = r.peak.max(t);
                    r.known += 1;
                }
                r.depth += v;
                r.high = r.high.max(v);
            }
            ensure!(matches!(r.gap, 0 | 1 | 6 | 12 | 30) && slots == r.gap.min(24));
            if r.gap > 0 {
                rows.push(r);
            }
        }
    }
    let mut df = df!("station"=>vec![id;rows.len()])?;
    macro_rules! fields{($($k:ident),*)=>{$(df.with_column(Column::new(stringify!($k).into(),rows.iter().map(|m|m.$k).collect::<Vec<_>>()))?;)*}}
    fields!(
        date, model, gap, known, hidden, ae, actual, depth, peak, high
    );
    ParquetWriter::new(File::create(format!("scores/{id}.parquet"))?)
        .set_parallel(false)
        .finish(&mut df)?;
    Ok((
        shown.len() - shown.null_count(),
        answers.len() - answers.null_count(),
    ))
}
fn main() -> Result<()> {
    let rows = csv::Reader::from_path("sites.csv")?
        .records()
        .collect::<csv::Result<Vec<_>>>()?;
    ensure!(rows.len() == 698);
    let totals: Vec<_> = rows.par_iter().map(score).collect::<Result<_>>()?;
    ensure!(totals.iter().fold((0, 0), |(a, b), (u, v)| (a + u, b + v)) == (20915577, 7083792));
    Ok(())
}
