//! Station diagnostics on the frozen I6 event draws. No generator dependencies.
#[path = "ghcn-intensity/climate.rs"]
mod climate;
#[allow(dead_code)]
#[path = "ghcn-storm-rain/model.rs"]
mod model;
#[path = "ghcn-storm-station/stats.rs"]
mod stats;

use anyhow::{Context, Result, ensure};
use chrono::NaiveDate;
use model::*;
use polars_core::prelude::*;
use polars_io::prelude::{ParquetReader, ParquetWriter, SerReader};
use rayon::prelude::*;
use std::{collections::BTreeMap, fs::File, path::Path, time::Instant};

const HOURS: usize = 61368;
const MONTHS: usize = 84;
const PANELS: [&str; 3] = ["spatial", "temporal", "external"];
struct Gauge {
    station: String,
    state: String,
    offset: i32,
    class: &'static str,
    factor: Option<f64>,
    panel: &'static str,
    n: usize,
    first: usize,
}

fn read(path: &Path) -> Result<DataFrame> {
    let df = ParquetReader::new(File::open(path)?).finish()?;
    ensure!(df.columns().iter().all(|c| c.null_count() == 0));
    Ok(df)
}
fn list(df: &DataFrame, col: &str, i: usize) -> Result<Vec<i32>> {
    let x = df
        .column(col)?
        .list()?
        .get_as_series(i)
        .context("missing list")?;
    ensure!(x.null_count() == 0);
    Ok(x.i32()?.into_no_null_iter().collect())
}
fn gauges(stage: &Path, grid: &[u8]) -> Result<Vec<Gauge>> {
    ensure!(grid.len() == 4320 * 2160);
    let table = climate::factors()?;
    let mut meta = BTreeMap::new();
    for name in ["us.csv", "de.csv"] {
        for r in csv::Reader::from_path(stage.join(name))?.records() {
            let r = r?;
            if matches!(&r[1], "USCRN" | "DWD") {
                meta.insert(r[0].to_owned(), r);
            }
        }
    }
    let mut jobs = Vec::new();
    for (panel, col, events) in [
        ("spatial", 10, 9785),
        ("temporal", 9, 24490),
        ("external", 11, 22176),
    ] {
        let mut first = 0;
        for r in csv::Reader::from_path(stage.join("events.csv"))?.records() {
            let r = r?;
            let n = r[col].parse::<usize>()?;
            if n == 0 {
                continue;
            }
            let m = &meta[&r[0]];
            let idx = climate::pixel(m[3].parse()?, m[4].parse()?)?;
            let class = *climate::CODES
                .get(grid[idx] as usize)
                .context("unknown cell")?;
            jobs.push(Gauge {
                station: r[0].to_string(),
                state: m[2].to_string(),
                offset: m[5].parse()?,
                class,
                factor: table.get(class).map(|x| x.1),
                panel,
                n,
                first,
            });
            first += n;
        }
        ensure!(first == events);
    }
    ensure!(jobs.len() == 164);
    Ok(jobs)
}
fn events(stage: &Path, role: &str, id: &str) -> Result<Vec<Storm>> {
    let df = read(&stage.join(role).join(format!("{id}.parquet")))?;
    let code = id[2..].parse::<u64>()? + if id.starts_with("DE") { 100000 } else { 0 };
    let starts = df.column("start_hour")?.i32()?;
    (0..df.height())
        .map(|i| {
            Ok(Storm::new(
                0,
                code,
                starts.get(i).context("start")?,
                list(&df, "depth", i)?,
            ))
        })
        .collect()
}
struct Donor {
    storm: Storm,
    bins: Vec<i32>,
}
fn donors(stage: &Path) -> Result<Vec<Donor>> {
    let mut train = Vec::new();
    for r in csv::Reader::from_path(stage.join("events.csv"))?.records() {
        let r = r?;
        if &r[8] == "0" {
            continue;
        }
        let df = read(&stage.join("reference").join(format!("{}.parquet", &r[0])))?;
        for (i, storm) in events(stage, "hourly", &r[0])?.into_iter().enumerate() {
            ensure!(df.column("start_hour")?.i32()?.get(i) == Some(storm.span.start));
            train.push(Donor {
                storm,
                bins: list(&df, "five", i)?,
            });
        }
    }
    ensure!(train.len() == 31818);
    Ok(train)
}

fn boundary(month: usize, offset: i32) -> i32 {
    let date =
        |m: usize| NaiveDate::from_ymd_opt(2019 + (m / 12) as i32, (m % 12 + 1) as u32, 1).unwrap();
    ((date(month) - date(0)).num_days() * 24) as i32 - offset
}
struct Calendar {
    status: Vec<&'static str>,
    month: Vec<usize>,
    hourly: Vec<i32>,
    observed: Vec<i32>,
    matched: Vec<i32>,
}
fn calendar(g: &Gauge, native: &[i32], storms: &[Storm]) -> Result<Calendar> {
    let step = if g.panel == "external" { 60 } else { 12 };
    ensure!(native.len() == HOURS * step);
    let mut covered = vec![0; HOURS];
    for q in storms {
        for (i, &v) in q.h.iter().enumerate() {
            let k = q.span.start as usize + i;
            ensure!(covered[k] == 0 || v == 0);
            covered[k] += v;
        }
    }
    let hours: Vec<_> = native
        .chunks_exact(step)
        .map(|s| {
            if s.iter().any(|v| *v < 0) {
                -1
            } else {
                s.iter().sum::<i32>()
            }
        })
        .collect();
    ensure!(covered.iter().zip(&hours).all(|(&v, &h)| v == 0 || v == h));
    let mut result = Calendar {
        status: vec!["edge"; MONTHS],
        month: vec![MONTHS; HOURS],
        hourly: vec![0; MONTHS],
        observed: vec![0; MONTHS],
        matched: vec![0; MONTHS],
    };
    let first = if g.panel == "temporal" { 35112 } else { 0 };
    for m in 0..MONTHS {
        let (a, b) = (boundary(m, g.offset), boundary(m + 1, g.offset));
        if a < first || b >= HOURS as i32 {
            continue;
        }
        let (a, b) = (a as usize, b as usize);
        if hours[a..=b].contains(&-1) {
            result.status[m] = "gap";
            continue;
        }
        if hours[a..=b] != covered[a..=b] {
            result.status[m] = "excluded_wet";
            continue;
        }
        result.status[m] = "ok";
        result.month[a..b].fill(m);
        result.hourly[m] = *hours[a..b].iter().max().unwrap();
        let start = a * step;
        let stop = b * step;
        let width = step / 2;
        let mut sum = native[start..start + width].iter().sum::<i32>();
        for i in start..stop {
            result.observed[m] = result.observed[m].max(sum);
            if i % (step / 12) == 0 {
                result.matched[m] = result.matched[m].max(sum);
            }
            sum += native[i + width] - native[i];
        }
        ensure!(
            result.observed[m] >= result.matched[m] && result.matched[m] * 2 >= result.hourly[m]
        );
    }
    Ok(result)
}

struct Data {
    storms: Vec<Storm>,
    native: Vec<i32>,
    cal: Calendar,
}
fn load(g: &Gauge, stage: &Path, raw: &Path) -> Result<Data> {
    let region = if g.panel == "external" { "de" } else { "us" };
    let df = read(&raw.join(region).join(format!("{}.parquet", g.station)))?;
    let native = list(&df, "native", 0)?;
    let storms = events(stage, g.panel, &g.station)?;
    ensure!(storms.len() == g.n);
    let cal = calendar(g, &native, &storms)?;
    Ok(Data {
        storms,
        native,
        cal,
    })
}
fn audit(out: &Path, sites: &[Gauge], data: &[Data]) -> Result<()> {
    let mut log = csv::Writer::from_writer(File::create_new(out.join("inventory.csv"))?);
    log.write_record([
        "panel",
        "station",
        "state",
        "class",
        "factor",
        "events",
        "edge",
        "gap",
        "excluded_wet",
        "months",
        "dry",
        "cells",
        "max_years",
    ])?;
    for (g, d) in sites.iter().zip(data) {
        let count = |label| d.cal.status.iter().filter(|&&s| s == label).count();
        let dry = (0..MONTHS)
            .filter(|&i| d.cal.status[i] == "ok" && d.cal.hourly[i] == 0)
            .count();
        let years: Vec<_> = (0..12)
            .map(|m| {
                (m..MONTHS)
                    .step_by(12)
                    .filter(|&i| d.cal.status[i] == "ok")
                    .count()
            })
            .collect();
        log.serialize((
            g.panel,
            &g.station,
            &g.state,
            g.class,
            g.factor,
            g.n,
            count("edge"),
            count("gap"),
            count("excluded_wet"),
            count("ok"),
            dry,
            years.iter().filter(|&&n| n > 0).count(),
            years.iter().max(),
        ))?;
    }
    log.flush()?;
    Ok(())
}
fn main() -> Result<()> {
    let start = Instant::now();
    let args: Vec<_> = std::env::args().collect();
    ensure!(
        args.len() == 6,
        "inventory|compare I6_RUN NATIVE_CACHE GRID OUTPUT"
    );
    let stage = Path::new(&args[2]).join("stage");
    let out = Path::new(&args[5]);
    let sites = gauges(&stage, &std::fs::read(&args[4])?)?;
    let data = sites
        .par_iter()
        .map(|g| load(g, &stage, Path::new(&args[3])))
        .collect::<Result<Vec<_>>>()?;
    audit(out, &sites, &data)?;
    match args[1].as_str() {
        "inventory" => (),
        "compare" => stats::compare(
            out,
            &sites,
            &data,
            &donors(&stage)?,
            &Path::new(&args[2]).join("parallel"),
        )?,
        _ => anyhow::bail!("unknown operation"),
    }
    println!(
        "{} {} workers {:.3}s",
        args[1],
        rayon::current_num_threads(),
        start.elapsed().as_secs_f64()
    );
    Ok(())
}
