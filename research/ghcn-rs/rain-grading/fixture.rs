use anyhow::{Context, Result, ensure};
use chrono::{Datelike, NaiveDate};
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
include!("../src/national_input.rs");
#[allow(dead_code)]
mod screen {
    include!("../src/screen.rs");
    pub(super) fn rain(mut s: Station) -> Vec<f64> {
        for (i, x) in s.ending.values.into_iter().enumerate() {
            if x.is_finite() {
                s.vars[1].observe(i, 7200, x);
            }
        }
        std::mem::take(&mut s.vars[1].values)
    }
}
include!("spike.rs");
fn mode(d: NaiveDate, phase: u32) -> i32 {
    match (d.month0() + d.year() as u32 + phase) % 4 {
        0 => 30,
        1 if (10..=16).contains(&d.day()) => 7,
        2 if d.day() == 15 => 1,
        _ => 0,
    }
}
fn date(hr: usize) -> NaiveDate {
    NaiveDate::from_ymd_opt(1980, 1, 1).unwrap() + chrono::Duration::days((hr / 24) as i64)
}
fn stage(s: &csv::StringRecord, inv: &BTreeMap<String, Vec<Input>>) -> Result<[usize; 5]> {
    let id = &s[0];
    let zone = s[2].parse::<i32>()?.unsigned_abs() as usize;
    let a: usize = s[3].parse()?;
    let b: usize = s[4].parse()?;
    ensure!(a < b && b <= HOURS && (a - zone).is_multiple_of(24) && (b - zone).is_multiple_of(24));
    let mut st = screen::Station::new();
    for file in &inv[id] {
        if (date(a).year()..=date(b).year()).contains(&file.year) {
            st.ingest(file, id)?;
        }
    }
    let x = screen::rain(st);
    let obs = &x[a..b];
    ensure!(
        obs.iter().filter(|v| v.is_finite()).count() == s[6].parse::<usize>()?
            && obs
                .chunks_exact(24)
                .filter(|d| d.iter().all(|v| v.is_finite()))
                .count()
                == s[5].parse::<usize>()?,
        "presence mismatch {id}"
    );
    let phase = u32::from(Sha256::digest(id)[0]);
    let mut key = Vec::new();
    let mut visible = Vec::new();
    let mut gaps = Vec::new();
    let mut counts = [0; 5];
    for (i, &v) in obs.iter().enumerate() {
        let g = mode(date(a + i - zone), phase);
        gaps.push(g);
        let y = v.is_finite().then_some(v).filter(|y| !spike(id, *y));
        visible.push(y.filter(|_| g == 0));
        key.push(y.filter(|_| g != 0));
        counts[match (y, g) {
            (None, _) => 0,
            (_, 0) => 1,
            (_, 1) => 2,
            (_, 7) => 3,
            _ => 4,
        }] += 1;
    }
    let hr = (a as i32..b as i32).collect::<Vec<_>>();
    write(
        Path::new(&format!("inputs/{id}.parquet")),
        df!("hr"=>hr.clone(),"observed"=>visible,"gap"=>gaps)?,
    )?;
    write(
        Path::new(&format!("keys/{id}.parquet")),
        df!("hr"=>hr,"truth"=>key)?,
    )?;
    Ok(counts)
}
fn main() -> Result<()> {
    let inv = inventory(Path::new("hourly"), &[])?;
    let rows = csv::Reader::from_path("sites.csv")?
        .records()
        .collect::<csv::Result<Vec<_>>>()?;
    ensure!(rows.len() == 1077);
    let counts: Vec<_> = rows
        .par_iter()
        .map(|s| stage(s, &inv))
        .collect::<Result<_>>()?;
    println!("station,missing,visible,day,week,month");
    for (s, n) in rows.iter().zip(counts) {
        println!("{},{},{},{},{},{}", &s[0], n[0], n[1], n[2], n[3], n[4]);
    }
    Ok(())
}
#[test]
fn leap_and_phase() {
    let leap = NaiveDate::from_ymd_opt(2020, 2, 29).unwrap();
    assert_eq!(mode(leap, 3), 30);
    assert_eq!(mode(leap, 0), 0);
    assert_eq!(mode(leap.with_day(10).unwrap(), 0), 7);
    assert_eq!(mode(leap.with_day(15).unwrap(), 1), 1);
    assert_eq!(date(368184).year(), 2022);
}
