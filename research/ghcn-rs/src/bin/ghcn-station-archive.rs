//! Re-screen only the fixed development pilot for station climatology.
//! Never use these unmasked observations as benchmark inputs.
use anyhow::{Context, Result, ensure};
use chrono::{NaiveDate, NaiveDateTime};
use polars_core::prelude::*;
use polars_io::prelude::*;
use rayon::prelude::*;
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs::{self, File},
    io::Write,
    path::{Path, PathBuf},
};

include!("../national_input.rs");
// The national publisher also provides Station::save, unused for the pilot.
#[allow(dead_code)]
mod screen {
    pub(super) fn channels(mut station: Station) -> [Vec<f64>; 6] {
        for (i, x) in station.ending.values.into_iter().enumerate() {
            if x.is_finite() {
                station.vars[1].observe(i, 7200, x);
            }
        }
        station.vars.map(|c| c.values)
    }
    include!("../screen.rs");
}

const FULL: u32 = (1 << 24) - 1;
#[derive(Default)]
struct Day {
    mask: [u32; 6],
    tmin: Option<f64>,
    tmax: Option<f64>,
    rain: Option<f64>,
    peak: Option<f64>,
    dew: Option<f64>,
    rhmin: Option<f64>,
    rhmax: Option<f64>,
}
fn summarize(v: &[Vec<f64>; 6], midnight: usize, lo: usize, hi: usize) -> Day {
    let mut d = Day::default();
    for (k, x) in v.iter().enumerate() {
        let mut min = f64::INFINITY;
        let mut max = f64::NEG_INFINITY;
        let mut sum = 0.;
        for (i, &y) in x
            .iter()
            .enumerate()
            .take(hi.min(midnight + 24))
            .skip(lo.max(midnight))
        {
            if y.is_finite() {
                d.mask[k] |= 1 << (i - midnight);
                sum += y;
                min = min.min(y);
                max = max.max(y);
            }
        }
        if d.mask[k] == FULL {
            match k {
                0 => {
                    d.tmin = Some(min);
                    d.tmax = Some(max);
                }
                1 => {
                    d.rain = Some(sum);
                    d.peak = Some(max);
                }
                2 => d.dew = Some(sum / 24.),
                3 => {
                    d.rhmin = Some(min);
                    d.rhmax = Some(max);
                }
                _ => {}
            }
        }
    }
    d
}
fn hour(local: &str, offset: i32) -> Result<usize> {
    let t = NaiveDateTime::parse_from_str(local, "%Y-%m-%d %H:%M:%S")?;
    let epoch = NaiveDate::from_ymd_opt(1980, 1, 1)
        .unwrap()
        .and_hms_opt(0, 0, 0)
        .unwrap();
    Ok(((t - epoch).num_hours() - i64::from(offset)).try_into()?)
}

fn stage(row: &csv::StringRecord, files: &[Input]) -> Result<()> {
    let id = &row[1];
    let offset: i32 = row[4].parse()?;
    let lo = hour(&row[8], offset)?;
    let hi = hour(&row[9], offset)? + 1;
    ensure!(hi <= HOURS && hi - lo == row[12].parse::<usize>()?);
    let mut station = screen::Station::new();
    for file in files.iter().filter(|f| f.year >= 1996) {
        station.ingest(file, id)?;
    }
    let v = screen::channels(station);
    ensure!(v.iter().all(|x| x.len() == HOURS));
    let first = lo - (lo as i32 + offset).rem_euclid(24) as usize;
    let days: Vec<_> = (first..hi)
        .step_by(24)
        .map(|midnight| summarize(&v, midnight, lo, hi))
        .collect();
    let masks = |k: usize| days.iter().map(|d| d.mask[k]).collect::<Vec<_>>();
    let values = |get: fn(&Day) -> Option<f64>| days.iter().map(get).collect::<Vec<_>>();
    write(
        &PathBuf::from(format!("days/{id}.parquet")),
        df!(
            "station"=>vec![id;days.len()],"day_index"=>(0..days.len() as i32).collect::<Vec<_>>(),
            "t_mask"=>masks(0),"p_mask"=>masks(1),"dew_mask"=>masks(2),"rh_mask"=>masks(3),
            "speed_mask"=>masks(4),"direction_mask"=>masks(5),
            "tmin_c"=>values(|d|d.tmin),"tmax_c"=>values(|d|d.tmax),
            "precip_mm"=>values(|d|d.rain),"max_hour_mm"=>values(|d|d.peak),
            "dew_c"=>values(|d|d.dew),"rhmin_pct"=>values(|d|d.rhmin),"rhmax_pct"=>values(|d|d.rhmax)
        )?,
    )?;
    let hours: Vec<usize> = (lo..hi)
        .filter(|&i| v[4][i].is_finite() && (v[4][i] == 0. || v[5][i].is_finite()))
        .collect();
    write(
        &PathBuf::from(format!("pairs/{id}.parquet")),
        df!(
            "station"=>vec![id;hours.len()],
            "hr"=>hours.iter().map(|&i|i as i32).collect::<Vec<_>>(),
            "speed"=>hours.iter().map(|&i|v[4][i]).collect::<Vec<_>>(),
            "bearing"=>hours.iter().map(|&i|if v[4][i]==0.{0.}else{v[5][i]}).collect::<Vec<_>>()
        )?,
    )
}

fn main() -> Result<()> {
    let root = PathBuf::from(std::env::args().nth(1).context("expected hourly root")?);
    let pilot = fs::read("pilot.csv")?;
    ensure!(
        format!("{:x}", Sha256::digest(&pilot))
            == "49904c6440fea960e5c74cef21e59e288d7d63877500a803b6fc94c993a6a798"
    );
    let rows: Vec<_> = csv::Reader::from_reader(pilot.as_slice())
        .records()
        .collect::<csv::Result<_>>()?;
    let ids: Vec<_> = rows.iter().map(|r| r[1].to_owned()).collect();
    let data = inventory(&root, &ids)?;
    fs::create_dir("days")?;
    fs::create_dir("pairs")?;
    let mut sources = csv::Writer::from_path("reports.csv")?;
    sources.write_record(["station", "year", "path", "sha256"])?;
    for (id, files) in &data {
        for f in files.iter().filter(|f| f.year >= 1996) {
            sources.serialize((id, f.year, &f.path, &f.sha))?;
        }
    }
    sources.flush()?;
    rows.par_iter().try_for_each(|r| {
        stage(r, data.get(&r[1]).context("missing station")?).with_context(|| r[1].to_owned())
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn local_leap_and_endpoints() -> Result<()> {
        let first = hour("2000-02-28 00:00:00", -9)?;
        assert_eq!(first % 24, 9);
        assert_eq!(hour("2000-03-01 00:00:00", -9)? - first, 48);
        assert_eq!(hour("2025-12-31 14:00:00", -9)?, HOURS - 1);
        assert_eq!(hour("1996-01-01 00:00:00", -5)?, 140261);
        Ok(())
    }
    #[test]
    fn independent_support() {
        let mut v: [Vec<f64>; 6] = std::array::from_fn(|_| vec![0.; 48]);
        v[3][23] = 100.;
        v[3][26] = f64::NAN;
        let a = summarize(&v, 0, 0, 48);
        assert_eq!((a.rhmin, a.rhmax), (Some(0.), Some(100.)));
        assert_eq!(summarize(&v, 0, 1, 48).rhmin, None);
        let b = summarize(&v, 24, 0, 48);
        assert_eq!((b.rhmax, b.rain, b.mask[3]), (None, Some(0.), FULL - 4));
        assert_eq!(summarize(&v, 24, 0, 47).rain, None);
    }
}
