//! I2 paired rain. Preflight is a separate invocation from event construction.
use anyhow::{Context, Result, bail, ensure};
use chrono::NaiveDate;
use polars_core::prelude::*;
use polars_io::prelude::{ParquetReader, ParquetWriter, SerReader};
use rayon::prelude::*;
use std::{collections::BTreeMap, fs, path::Path, process::Command, time::Instant};
#[path = "ghcn-gauge-pairs/events.rs"]
mod events;
#[path = "ghcn-gauge-pairs/source.rs"]
mod source;
const HOURS: usize = 61_368;
const ABSENT: i32 = -1;
const MISSING: i32 = -2;
const QC: i32 = -3;
const UNKNOWN: i32 = -9999;
fn date(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).unwrap()
}
fn epoch() -> NaiveDate {
    date(2019, 1, 1)
}
fn write(file: &Path, mut df: DataFrame) -> Result<()> {
    ParquetWriter::new(fs::File::create(file)?)
        .set_parallel(false)
        .finish(&mut df)?;
    Ok(())
}
#[derive(Clone)]
struct Gauge {
    id: String,
    lat: f64,
    lon: f64,
    offset: i32,
    state: String,
    network: String,
}
struct Data {
    site: Gauge,
    rain: Vec<i32>,
    temp: Vec<i32>,
}
impl Data {
    fn new(site: Gauge) -> Self {
        let n = if site.network == "DWD" { 60 } else { 12 };
        Self {
            site,
            rain: vec![ABSENT; HOURS * n],
            temp: vec![UNKNOWN; HOURS + 1],
        }
    }
    fn per_hour(&self) -> usize {
        self.rain.len() / HOURS
    }
    fn hourly(&self) -> Vec<i32> {
        self.rain
            .chunks_exact(self.per_hour())
            .map(|x| {
                if x.iter().all(|&v| v >= 0) {
                    x.iter().sum()
                } else {
                    MISSING
                }
            })
            .collect()
    }
    fn local_complete(&self, h: &[i32]) -> (usize, usize) {
        let (mut months, mut years) = (0, 0);
        let hour = |day: NaiveDate| (day - epoch()).num_days() * 24 - i64::from(self.site.offset);
        for y in 2019..=2025 {
            let before = months;
            for m in 1..=12 {
                let start = hour(date(y, m, 1));
                let stop = hour(if m == 12 {
                    date(y + 1, 1, 1)
                } else {
                    date(y, m + 1, 1)
                });
                if start >= 0
                    && stop <= HOURS as i64
                    && h[start as usize..stop as usize].iter().all(|v| *v >= 0)
                {
                    months += 1;
                }
            }
            years += usize::from(months - before == 12);
        }
        (months, years)
    }
    fn save(&self, dir: &Path) -> Result<String> {
        let s = &self.site;
        let h = self.hourly();
        let (months, years) = self.local_complete(&h);
        let counts = |v: i32| self.rain.iter().filter(|&&p| p == v).count();
        let (a, b, c) = (counts(ABSENT), counts(MISSING), counts(QC));
        let n = self.rain.iter().filter(|&&p| p >= 0).count();
        ensure!(
            n + a + b + c == self.rain.len() && n > 0,
            "empty/invalid {}",
            s.id
        );
        let air = self
            .temp
            .iter()
            .take(HOURS)
            .filter(|&&t| t != UNKNOWN)
            .count();
        let complete = h.iter().filter(|&&p| p >= 0).count();
        let wet = h.iter().filter(|&&p| p > 0).count();
        let start = h
            .iter()
            .position(|v| *v >= 0)
            .context("no complete hours")?;
        let end = h.iter().rposition(|v| *v >= 0).unwrap() + 1;
        let file = dir.join(format!("{}.parquet", s.id));
        write(
            &file,
            df!("native"=>vec![Series::new("".into(),&self.rain)],
            "temperature"=>vec![Series::new("".into(),&self.temp)])?,
        )?;
        Ok(format!(
            "{},{},{},{},{},{},{},{},{n},{a},{b},{c},{complete},{wet},{air},{months},{years},{start},{end}",
            s.id,
            s.network,
            s.state,
            s.lat,
            s.lon,
            s.offset,
            60 / self.per_hour(),
            self.rain.len()
        ))
    }
}
fn load(dir: &Path, site: Gauge) -> Result<Data> {
    let file = fs::File::open(dir.join(format!("{}.parquet", site.id)))?;
    let df = ParquetReader::new(file).finish()?;
    let get = |name: &str| -> Result<Vec<i32>> {
        let s = df
            .column(name)?
            .list()?
            .get_as_series(0)
            .context("missing list")?;
        ensure!(s.null_count() == 0);
        Ok(s.i32()?.into_no_null_iter().collect())
    };
    let d = Data {
        site,
        rain: get("native")?,
        temp: get("temperature")?,
    };
    ensure!(
        d.temp.len() == HOURS + 1
            && d.rain.len() == HOURS * if d.site.network == "DWD" { 60 } else { 12 }
    );
    Ok(d)
}
fn main() -> Result<()> {
    let t = Instant::now();
    let args: Vec<_> = std::env::args().collect();
    ensure!(
        args.len() == 4,
        "expected preflight-us|preflight-de|pair SOURCE NEW_OUTPUT"
    );
    let (src, out) = (Path::new(&args[2]), Path::new(&args[3]));
    ensure!((date(2026, 1, 1) - epoch()).num_days() * 24 == HOURS as i64);
    fs::create_dir(out)?;
    match args[1].as_str() {
        "preflight-de" => source::inventory(src, out, true)?,
        "preflight-us" => source::inventory(src, out, false)?,
        "pair" => events::run(src, out)?,
        _ => bail!("unexpected operation"),
    }
    println!(
        "{} {} workers {:.3}s",
        args[1],
        rayon::current_num_threads(),
        t.elapsed().as_secs_f64()
    );
    Ok(())
}
