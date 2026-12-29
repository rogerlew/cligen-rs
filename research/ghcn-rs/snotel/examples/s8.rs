//! S8 temperature overlay. The upstream S7 run validates axes, units, grids and QC.
use anyhow::{Context, Result, ensure};
use chrono::{Datelike, Days, NaiveDate};
use polars_core::prelude::*;
use polars_io::prelude::*;
use rayon::prelude::*;
use std::{
    fs::{self, File},
    path::Path,
};

type Pair = [f64; 2];
const FIRST: usize = 140256; // Hours from 1980 to 1996 UTC
const FIT_END: usize = 368184; // 2022-01-01, exclusive
fn read(path: impl AsRef<Path>) -> Result<DataFrame> {
    Ok(ParquetReader::new(File::open(path)?)
        .read_parallel(ParallelStrategy::None)
        .finish()?)
}
fn save(path: String, mut df: DataFrame) -> Result<()> {
    ParquetWriter::new(File::create_new(path)?)
        .set_parallel(false)
        .finish(&mut df)?;
    Ok(())
}
fn integer(df: &DataFrame, k: &str, i: usize) -> Result<i32> {
    df.column(k)?.i32()?.get(i).context("integer")
}
fn month(day: usize) -> usize {
    (NaiveDate::from_ymd_opt(1980, 1, 1).unwrap() + Days::new(day as u64)).month0() as usize
}
fn extrema(x: &[f64]) -> Pair {
    [
        x.iter().copied().fold(f64::INFINITY, f64::min),
        x.iter().copied().fold(f64::NEG_INFINITY, f64::max),
    ]
}
struct Control {
    day: usize,
    pair: Pair,
    estimated: bool,
}
fn controls(sid: usize) -> Result<Vec<Control>> {
    let d = read(format!("controls/{sid}.parquet"))?;
    let l = d.column("low")?.f64()?;
    let h = d.column("high")?.f64()?;
    let mut days = Vec::new();
    for i in 0..d.height() {
        if let (Some(a), Some(b)) = (l.get(i), h.get(i))
            && a <= b
        {
            let q = integer(&d, "ql", i)?.min(integer(&d, "qh", i)?);
            ensure!((1..=3).contains(&q) && a >= -65. && b <= 60.);
            days.push(Control {
                day: integer(&d, "day", i)? as usize,
                pair: [a, b],
                estimated: q == 1,
            });
        }
    }
    Ok(days)
}

// Retain all original masks. Removing a day also prevents selecting its successor.
fn challenge(sid: usize, lo: usize, df: &DataFrame, days: &[Control]) -> Result<()> {
    let mut x = df.column("temp")?.f64()?.iter().collect::<Vec<_>>();
    let mut qc = df
        .column("qc")?
        .i32()?
        .into_no_null_iter()
        .collect::<Vec<_>>();
    let mut ticks = vec![];
    let mut truth = vec![];
    let mut grades = vec![];
    for c in days.iter().filter(|c| c.estimated) {
        let i = c.day * 24 - lo;
        if i == 0 || i + 24 >= x.len() || x[i - 1..=i + 24].iter().any(Option::is_none) {
            continue;
        }
        for j in i..i + 24 {
            ticks.push((j + lo) as i32);
            truth.push(x[j].take().context("challenge target")?);
            grades.push(std::mem::take(&mut qc[j]));
        }
    }
    let n = ticks.len();
    save(
        format!("challenge/key/{sid}.parquet"),
        df!("sid"=>vec![sid as i32;n],"t"=>ticks,"truth"=>truth,"grade"=>grades,"width"=>vec![24i32;n])?,
    )?;
    let mut masked = df.clone();
    masked.replace("temp", Column::new("temp".into(), x))?;
    masked.replace("qc", Column::new("qc".into(), qc))?;
    save(format!("challenge/masked/{sid}.parquet"), masked)
}

#[derive(Default, Clone, Copy)]
struct Fit {
    sum: Pair,
    count: usize,
}
impl Fit {
    fn adjusted(self, pair: Pair) -> Option<Pair> {
        (self.count >= 30)
            .then(|| std::array::from_fn(|k| pair[k] + self.sum[k] / self.count as f64))
    }
}
fn fit(days: &[Control], lo: usize, x: &[f64]) -> [Fit; 12] {
    let mut fits = [Fit::default(); 12];
    for c in days.iter().filter(|c| !c.estimated && c.day * 24 < FIT_END) {
        let i = c.day * 24 - lo;
        let visible = &x[i..i + 24];
        if visible.iter().all(|v| v.is_finite()) {
            let f = &mut fits[month(c.day)];
            for (k, v) in extrema(visible).iter().enumerate() {
                f.sum[k] += v - c.pair[k];
            }
            f.count += 1;
        }
    }
    fits
}

// Same visible-only station month-hour correction as temperature_model::Station.
fn baseline(roster: &DataFrame, sid: usize, lo: usize, x: &[f64]) -> Result<Vec<f64>> {
    let key = roster.column("cell")?.str()?.get(sid).context("cell")?;
    let grid = read(format!("grid/{key}.parquet"))?;
    let start = lo - FIRST + (-integer(roster, "utc_offset", sid)?) as usize;
    let mut base = grid
        .column("temp")?
        .f32()?
        .into_no_null_iter()
        .skip(start)
        .take(x.len())
        .map(f64::from)
        .collect::<Vec<_>>();
    ensure!(base.len() == x.len());
    let mut bins = [(0., 0usize); 288];
    let bin = |i: usize| month((lo + i) / 24) * 24 + (lo + i) % 24;
    for (i, v) in x
        .iter()
        .take(FIT_END.saturating_sub(lo))
        .enumerate()
        .filter(|(_, v)| v.is_finite())
    {
        let b = &mut bins[bin(i)];
        b.0 += v - base[i];
        b.1 += 1;
    }
    ensure!(bins.iter().all(|b| b.1 >= 30));
    for (i, v) in base.iter_mut().enumerate() {
        let (sum, n) = bins[bin(i)];
        *v += sum / n as f64;
    }
    Ok(base)
}

struct Day<'a> {
    visible: &'a [f64],
    base: &'a [f64],
    peer: [f64; 24],
    grid: [f64; 24],
}
impl Day<'_> {
    // Return the entire proposal or a rejection code. Never partially apply a rejected day.
    fn propose(&self, raw: Pair, adjusted: Pair) -> std::result::Result<[f64; 24], i32> {
        let [low, high] = adjusted;
        let [a, b] = extrema(&self.grid);
        if low > high
            || self
                .visible
                .iter()
                .any(|&x| x < raw[0] - 1. || x > raw[1] + 1.)
            || [
                (extrema(self.base), 8.),
                (extrema(&self.peer), 6.),
                ([a, b], 5.),
            ]
            .iter()
            .any(|(p, tol)| (p[0] - low).abs() > *tol || (p[1] - high).abs() > *tol)
        {
            return Err(2);
        }
        let whole = self.visible.iter().all(|v| v.is_nan());
        let mut out = self.grid;
        for (j, v) in out.iter_mut().enumerate() {
            if self.visible[j].is_finite() {
                continue;
            }
            let y = *v;
            if (y.clamp(-65., 60.) - self.base[j]).abs() > 15. {
                return Err(3);
            }
            *v = if whole {
                let q = if b > a { (y - a) / (b - a) } else { 0.5 };
                y + 0.85 * (low + q * (high - low) - y)
            } else {
                y.clamp(raw[0], raw[1])
            };
            if (*v - y).abs() > 10. || (*v - self.base[j]).abs() > 15. || !(-65.0..=60.).contains(v)
            {
                return Err(3);
            }
        }
        Ok(out)
    }
}

fn predict(
    sid: usize,
    lo: usize,
    df: &DataFrame,
    days: &[Control],
    roster: &DataFrame,
) -> Result<()> {
    let x = df
        .column("temp")?
        .f64()?
        .iter()
        .map(|v| v.unwrap_or(f64::NAN))
        .collect::<Vec<_>>();
    let fits = fit(days, lo, &x);
    let base = baseline(roster, sid, lo, &x)?;
    let first = lo + x.iter().position(|v| v.is_finite()).context("first")?;
    let stop = lo + x.iter().rposition(|v| v.is_finite()).context("last")? + 1;
    let p = read(format!("pred/{sid}.parquet"))?;
    let ticks = p
        .column("t")?
        .i32()?
        .into_no_null_iter()
        .collect::<Vec<_>>();
    ensure!(
        ticks.iter().copied().eq((first..stop)
            .filter(|t| x[t - lo].is_nan())
            .map(|t| t as i32))
    );
    let s2 = p.column("s2")?.f64()?;
    let s3 = p.column("s3")?.f64()?;
    let s6 = p.column("s6")?.f64()?;
    let mut out = p
        .column("s7")?
        .f64()?
        .into_no_null_iter()
        .collect::<Vec<_>>();
    ensure!(out.len() == ticks.len());
    let mut route = vec![0i32; ticks.len()];
    for c in days.iter().filter(|c| c.estimated) {
        let t = c.day * 24;
        let start = ticks.partition_point(|&v| v < t as i32);
        let end = ticks.partition_point(|&v| v < (t + 24) as i32);
        if start == end {
            continue;
        }
        route[start..end].fill(1);
        if t < first || t + 24 > stop {
            continue;
        }
        let Some(adj) = fits[month(c.day)].adjusted(c.pair) else {
            continue;
        };
        let i = t - lo;
        let visible = &x[i..i + 24];
        let mut day = Day {
            visible,
            base: &base[i..i + 24],
            peer: visible.try_into()?,
            grid: visible.try_into()?,
        };
        for (k, &tick) in ticks.iter().enumerate().take(end).skip(start) {
            let j = tick as usize - t;
            day.peer[j] = s2.get(k).context("S2")?;
            day.grid[j] = s3.get(k).context("S3")?;
            ensure!(
                s6.get(k) == Some(day.grid[j].clamp(-65., 60.)),
                "unexpected native update"
            );
        }
        if (start..end).any(|k| s6.get(k) != Some(out[k])) {
            route[start..end].fill(3);
            continue;
        }
        match day.propose(c.pair, adj) {
            Err(reason) => route[start..end].fill(reason),
            Ok(y) => {
                route[start..end].fill(if end - start == 24 { 5 } else { 4 });
                for k in start..end {
                    out[k] = y[ticks[k] as usize - t];
                }
            }
        }
    }
    save(
        format!("s8/{sid}.parquet"),
        df!("sid"=>vec![sid as i32;ticks.len()],"t"=>ticks,"s8"=>out,"route"=>route)?,
    )
}
fn main() -> Result<()> {
    let (mask, n) = match std::env::args().nth(1).as_deref() {
        Some("challenge") => (true, 534),
        Some("predict") => (false, 534),
        Some("validate") => (false, 693),
        _ => anyhow::bail!("expected challenge, predict or validate"),
    };
    if mask {
        for d in ["challenge", "challenge/masked", "challenge/key"] {
            fs::create_dir(d)?;
        }
    } else {
        fs::create_dir("s8")?;
    }
    let r = read("stations.parquet")?;
    ensure!(r.height() == n);
    (0..r.height()).into_par_iter().try_for_each(|sid| {
        let df = read(format!("masked/{sid}.parquet"))?;
        let lo = integer(&r, "lo", sid)? as usize;
        let days = controls(sid)?;
        if mask {
            challenge(sid, lo, &df, &days)
        } else {
            predict(sid, lo, &df, &days, &r)
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn calibration_ignores_estimates_and_incomplete_days() {
        let mut days = (0..31)
            .map(|day| Control {
                day,
                pair: [-1., 1.],
                estimated: false,
            })
            .collect::<Vec<_>>();
        let mut x = vec![0.; 31 * 24];
        days[1].estimated = true;
        days[1].pair = [-20., 10.];
        assert_eq!(fit(&days, 0, &x)[0].adjusted([-2., 2.]), Some([-1., 1.]));
        x[0] = f64::NAN;
        assert!(fit(&days, 0, &x)[0].adjusted([-2., 2.]).is_none());
    }
    #[test]
    fn future_days_never_enter_the_monthly_fit() {
        let days = (0..31)
            .map(|d| Control {
                day: FIT_END / 24 + d,
                pair: [0., 1.],
                estimated: false,
            })
            .collect::<Vec<_>>();
        assert_eq!(fit(&days, FIT_END, &[1.; 744])[0].count, 0);
    }
    #[test]
    fn whole_day_checks_each_profile_and_each_hour() {
        let mut d = Day {
            visible: &[f64::NAN; 24],
            base: &[0.; 24],
            peer: [0.; 24],
            grid: [0.; 24],
        };
        assert_eq!(d.propose([0., 4.], [1., 3.]), Ok([1.7; 24]));
        assert_eq!(d.propose([0., 8.], [0., 5.1]), Err(2));
        d.peer[23] = 10.;
        assert_eq!(d.propose([0., 4.], [1., 3.]), Err(2));
        d.peer[23] = 0.;
        let mut grid = [0.; 24];
        grid[0] = 10.;
        grid[23] = -10.;
        d.grid = grid;
        d.peer = grid;
        grid.swap(0, 23);
        d.base = &grid;
        assert_eq!(d.propose([-10., 10.], [-10., 10.]), Err(3));
    }
    #[test]
    fn partial_clamp_and_visible_veto() {
        let mut x = [2.; 24];
        x[0] = f64::NAN;
        let mut d = Day {
            visible: &x,
            base: &[2.; 24],
            peer: [2.; 24],
            grid: [2.; 24],
        };
        d.grid[0] = -1.;
        let y = d.propose([0., 4.], [1., 3.]).unwrap();
        assert_eq!(y[0], 0.);
        assert_eq!(y[1], 2.);
        assert_eq!(d.propose([3.1, 4.], [3.1, 4.]), Err(2));
    }
}
