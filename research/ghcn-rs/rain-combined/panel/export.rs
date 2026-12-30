use anyhow::{Context, Result, ensure};
use chrono::{Datelike, NaiveDate};
use polars_core::prelude::*;
use polars_io::prelude::*;
use std::{
    fs::{self, File},
    io::{BufWriter, Write},
    path::Path,
};
include!("chunk.rs");

fn field(key: &str, axis: &str, a: usize, b: usize) -> Result<Vec<f64>> {
    let mut values = vec![];
    while values.len() < b - a {
        let (part, skip, size) =
            chunk(a + values.len() + usize::from(axis == "shortwave_radiation"));
        let file = format!("era/{axis}_{part}/{key}");
        let bytes = fs::read(&file).with_context(|| file.clone())?;
        ensure!(bytes.len() == size * 4);
        for item in bytes[skip * 4..].chunks_exact(4).take(b - a - values.len()) {
            let x = f32::from_le_bytes(item.try_into()?) as f64;
            ensure!(
                x.is_finite()
                    && x.abs()
                        <= if axis == "shortwave_radiation" {
                            1600.
                        } else {
                            150.
                        }
            );
            values.push(x);
        }
    }
    Ok(values)
}
fn stage(root: &Path) -> Result<()> {
    let open =
        |f: &str| -> Result<BufWriter<File>> { Ok(BufWriter::new(File::create(root.join(f))?)) };
    let mut sites = open("bundle/sites.csv")?;
    let mut keys = open("scorer/truth.csv")?;
    let mut frozen = open("scorer/native.csv")?;
    writeln!(sites, "site,lat,lon,elevation_m,utc_offset_hours")?;
    for f in [&mut keys, &mut frozen] {
        writeln!(f, "site,end_local,rain_mm")?;
    }
    let epoch = NaiveDate::from_ymd_opt(1980, 1, 1)
        .unwrap()
        .and_hms_opt(0, 0, 0)
        .unwrap();
    let mut count = 0;
    for record in csv::Reader::from_path("panel.csv")?.records() {
        let r = record?;
        let id = &r[0];
        let a = r[3].parse::<usize>()?;
        let b = r[4].parse::<usize>()?;
        let zone = r[2].parse::<i64>()?;
        let first = epoch + chrono::Duration::hours(a as i64 + zone);
        ensure!((a as i64 + zone) % 24 == 0 && (b - a).is_multiple_of(24));
        let cell = format!("{}_{}", &r[7], &r[8]);
        let data = [
            "temperature_2m",
            "dew_point_2m",
            "wind_u_component_10m",
            "wind_v_component_10m",
            "shortwave_radiation",
        ]
        .map(|axis| field(&cell, axis, a, b))
        .into_iter()
        .collect::<Result<Vec<_>>>()?;
        let mut weather = open(&format!("bundle/{id}.weather.csv"))?;
        writeln!(
            weather,
            "date,tmax_c,tmin_c,solar_mj_m2,wind_m_s,wind_deg,dewpoint_c"
        )?;
        for d in 0..(b - a) / 24 {
            let date = first.date() + chrono::Duration::days(d as i64);
            let range = d * 24..d * 24 + 24;
            let t = &data[0][range.clone()];
            let low = t.iter().copied().fold(f64::INFINITY, f64::min);
            let high = t.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            let mean = |k: usize| data[k][range.clone()].iter().sum::<f64>() / 24.;
            let speed = range
                .clone()
                .map(|j| data[2][j].hypot(data[3][j]))
                .sum::<f64>()
                / 24.;
            let deg = (-mean(2)).atan2(-mean(3)).to_degrees().rem_euclid(360.);
            let solar = data[4][range.clone()]
                .iter()
                .map(|v| v.max(0.))
                .sum::<f64>()
                * 0.0036;
            writeln!(
                weather,
                "{date},{high:.4},{low:.4},{solar:.6},{speed:.6},{deg:.6},{:.4}",
                mean(1)
            )?;
        }
        weather.flush()?;
        let frame = |dir: &str| -> Result<DataFrame> {
            let d = ParquetReader::new(File::open(format!("{dir}/{id}.parquet"))?).finish()?;
            ensure!(
                d.column("hr")?
                    .i32()?
                    .iter()
                    .eq((a as i32..b as i32).map(Some))
            );
            Ok(d)
        };
        let (input, answers, output) = (frame("inputs")?, frame("keys")?, frame("out")?);
        let obs = input.column("observed")?.f64()?;
        let gap = input.column("gap")?.i32()?;
        let truth = answers.column("truth")?.f64()?;
        let pred = output.column("D5")?.f64()?;
        let mut rain = open(&format!("bundle/{id}.rain.csv"))?;
        writeln!(rain, "end_local,rain_mm")?;
        let mut held = 0;
        for i in 0..b - a {
            let end = first + chrono::Duration::hours(i as i64 + 1);
            let stamp = end.format("%Y-%m-%dT%H:%M:%S");
            if let Some(x) = obs.get(i) {
                ensure!(pred.get(i) == Some(x) && gap.get(i) == Some(0));
                writeln!(rain, "{stamp},{x:.1}")?;
            } else {
                writeln!(rain, "{stamp},")?;
            }
            if let Some(x) = truth.get(i) {
                let y = pred.get(i).context("incomplete native")?;
                ensure!(
                    gap.get(i).is_some_and(|g| g > 0)
                        && obs.get(i).is_none()
                        && y.is_finite()
                        && y >= 0.
                );
                writeln!(keys, "{id},{stamp},{x:.1}")?;
                writeln!(frozen, "{id},{stamp},{y}")?;
                held += 1;
            }
        }
        rain.flush()?;
        ensure!(held > 0);
        count += held;
        writeln!(sites, "{id},{},{},{},{zone}", &r[11], &r[12], &r[13])?;
    }
    sites.flush()?;
    keys.flush()?;
    frozen.flush()?;
    println!("{count} answers");
    Ok(())
}
fn main() -> Result<()> {
    stage(Path::new(
        &std::env::args().nth(1).context("disposable root")?,
    ))
}
