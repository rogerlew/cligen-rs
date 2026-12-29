//! I1 synthetic liquid rain. Generate fine and fixed-hour fixtures, then
//! compute scores from their serialized values. No model fitting.
#[path = "ghcn-storm-clock/storm.rs"]
mod storm;
#[cfg(test)]
#[path = "ghcn-storm-clock/tests.rs"]
mod tests;

use anyhow::{Context, Result, ensure};
use polars_core::prelude::*;
use polars_io::prelude::{ParquetReader, ParquetWriter, SerReader};
use rayon::prelude::*;
use std::{
    fs::{self, File},
    path::Path,
    time::Instant,
};
use storm::*;

fn write(dir: &Path, name: &str, mut data: DataFrame) -> Result<()> {
    ParquetWriter::new(File::create_new(dir.join(name))?)
        .set_parallel(false)
        .with_row_group_size(Some(512))
        .finish(&mut data)?;
    Ok(())
}
fn generate(dir: &Path, cases: &[Template]) -> Result<()> {
    let rows: Vec<_> = cases
        .par_iter()
        .map(|t| {
            let x = t.series();
            (
                Series::new("".into(), hourly(&x)),
                Series::new("".into(), cumulative(&x)),
                Series::new("".into(), x),
            )
        })
        .collect();
    let id: Vec<_> = (0..rows.len() as i32).collect();
    let cols = |index: usize| {
        rows.iter()
            .map(|(h, c, x)| [h, c, x][index].clone())
            .collect::<Vec<_>>()
    };
    write(dir, "hourly.parquet", df!("id"=>&id,"fixed"=>cols(0))?)?;
    write(dir, "cumulative.parquet", df!("id"=>&id,"daily"=>cols(1))?)?;
    write(dir, "reference.parquet", df!("id"=>&id,"minutes"=>cols(2))?)?;
    Ok(())
}
fn read(dir: &Path, file: &str, field: &str, n: usize) -> Result<ListChunked> {
    let frame = ParquetReader::new(File::open(dir.join(file))?).finish()?;
    ensure!(
        frame.height() == n
            && frame
                .column("id")?
                .i32()?
                .iter()
                .eq((0..n as i32).map(Some))
    );
    Ok(frame.column(field)?.list()?.clone())
}
fn extract(data: &ListChunked, i: usize) -> Result<Vec<i32>> {
    let v = data.get_as_series(i).context("missing series")?;
    ensure!(v.null_count() == 0);
    Ok(v.i32()?.into_no_null_iter().collect())
}
// A flat or multi-pulse maximum need not have a unique time.
fn maximizing_starts(x: &[i32], width: usize, peak: Peak) -> Vec<i32> {
    let mut starts = Vec::new();
    let mut depth = x[..width].iter().sum::<i32>();
    for i in 0..=x.len() - width {
        if i > 0 {
            depth += x[i + width - 1] - x[i - 1];
        }
        if depth == peak.depth {
            starts.push(i as i32);
        }
    }
    starts
}
struct Score {
    starts30: Vec<i32>,
    starts60: Vec<i32>,
    fixed: i32,
    upper: i32,
    p30: Peak,
    p60: Peak,
    five30: Peak,
    five60: Peak,
}
fn evaluate(x: &[i32], h: &[i32], daily: &[i32]) -> Result<Score> {
    check_export(x, h, daily)?;
    ensure!(support(&x.iter().copied().map(Some).collect::<Vec<_>>(), false) == Support::Complete);
    let (fixed, upper) = limits(h);
    let p30 = rolling(x, 30, 1);
    let p60 = rolling(x, 60, 1);
    let five30 = rolling(x, 30, 5);
    let five60 = rolling(x, 60, 5);
    verify_limits(h)?;
    ensure!(
        from_export(daily, 30) == five30 && from_export(daily, 60) == five60,
        "five-minute readback changed the peak"
    );
    ensure!(fixed > 0 && fixed <= p60.depth && p60.depth <= 2 * fixed);
    ensure!(p30.depth <= p60.depth && p60.depth <= 2 * p30.depth && 2 * p30.depth <= upper);
    ensure!(five30.depth <= p30.depth && five60.depth <= p60.depth);
    ensure!(fixed <= five60.depth && five60.depth <= 2 * five30.depth);
    Ok(Score {
        starts30: maximizing_starts(x, 30, p30),
        starts60: maximizing_starts(x, 60, p60),
        fixed,
        upper,
        p30,
        p60,
        five30,
        five60,
    })
}
fn run(dir: &Path, cases: &[Template]) -> Result<()> {
    let n = cases.len();
    let hours = read(dir, "hourly.parquet", "fixed", n)?;
    let fine = read(dir, "reference.parquet", "minutes", n)?;
    let daily = read(dir, "cumulative.parquet", "daily", n)?;
    let scores = (0..n)
        .into_par_iter()
        .map(|i| -> Result<_> {
            let x = extract(&fine, i)?;
            ensure!(x == cases[i].series(), "case {i} changed");
            evaluate(&x, &extract(&hours, i)?, &extract(&daily, i)?)
        })
        .collect::<Result<Vec<_>>>()?;
    for block in scores[..SWEEP].chunks_exact(60) {
        for (phase, s) in block.iter().enumerate() {
            for (p, q) in [(s.p30, block[0].p30), (s.p60, block[0].p60)] {
                ensure!(
                    p.depth == q.depth && p.start == q.start + phase,
                    "rolling phase invariance"
                );
            }
        }
    }
    let v = |f: fn(&Score) -> i32| scores.iter().map(f).collect::<Vec<_>>();
    let meta = |f: fn(&Template) -> usize| cases.iter().map(|t| f(t) as i32).collect::<Vec<_>>();
    write(
        dir,
        "scores.parquet",
        df!(
            "id"=>(0..n as i32).collect::<Vec<_>>(),
            "shape"=>cases.iter().map(|t|t.name).collect::<Vec<_>>(),
            "width_min"=>meta(|t|t.width),"gap_min"=>meta(|t|t.gap),"phase"=>meta(|t|t.phase),
            "h60"=>v(|s|s.fixed),"upper_rate"=>v(|s|s.upper),
            "p30"=>v(|s|s.p30.depth),"p60"=>v(|s|s.p60.depth),
            "starts30"=>scores.iter().map(|s| Series::new("".into(),&s.starts30)).collect::<Vec<_>>(),
            "starts60"=>scores.iter().map(|s| Series::new("".into(),&s.starts60)).collect::<Vec<_>>(),
            "t30"=>v(|s|s.p30.start as i32),"t60"=>v(|s|s.p60.start as i32),
            "p30_5"=>v(|s|s.five30.depth),"p60_5"=>v(|s|s.five60.depth),
            "t30_5"=>v(|s|s.five30.start as i32),"t60_5"=>v(|s|s.five60.start as i32)
        )?,
    )?;
    Ok(())
}
fn main() -> Result<()> {
    let start = Instant::now();
    let dest = std::env::args().nth(1).context("expected new directory")?;
    let dir = Path::new(&dest);
    fs::create_dir(dir)?;
    let cases = cases();
    generate(dir, &cases)?;
    run(dir, &cases)?;
    println!(
        "{} cases, {} workers, {:.3} s including Parquet checks",
        cases.len(),
        rayon::current_num_threads(),
        start.elapsed().as_secs_f64()
    );
    Ok(())
}
