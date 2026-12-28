//! Development experiment on the measured USCRN shortwave channel.
use anyhow::{Context, Result, bail, ensure};
use chrono::{Duration, NaiveDate};
use polars_core::prelude::*;
use polars_io::prelude::{ParallelStrategy, ParquetReader, ParquetWriter, SerReader};
use rayon::prelude::*;
use sha2::{Digest, Sha256};
use std::{fs, io::Cursor, path::Path, time::Instant};
#[path = "solar/stage.rs"]
mod stage;
const N: usize = 26304;
const FIRST: i32 = 341888;
const SITES: &str = include_str!("../../solar/stations");
fn write(dir: &Path, id: &str, kind: &str, mut df: DataFrame) -> Result<()> {
    let file = dir.join(format!("{id}.parquet"));
    ParquetWriter::new(fs::File::create_new(&file)?)
        .with_row_group_size(Some(N))
        .finish(&mut df)?;
    let digest = Sha256::digest(fs::read(file)?);
    fs::write(
        dir.join(format!("{id}.json")),
        format!(
            "{{\"station\":\"{id}\",\"role\":\"{kind}\",\"source\":\"NOAA USCRN hourly02 and Open-Meteo Copernicus ERA5\",\"axis\":\"UTC interval start since 1980-01-01\",\"units\":\"W/m2\",\"sha256\":\"{digest:x}\"}}\n"
        ),
    )?;
    Ok(())
}
fn axis() -> Vec<i32> {
    (FIRST..FIRST + N as i32).collect()
}
fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("stage") if args.len() == 4 => stage::stage(Path::new(&args[2]), Path::new(&args[3])),
        Some("predict") if args.len() == 5 && args[4] == "all" => {
            run(Path::new(&args[2]), Path::new(&args[3]))
        }
        _ => bail!("expected stage RAW NATIONAL_DEV or predict INPUTS OUT all"),
    }
}

#[path = "solar/model.rs"]
mod model;
fn run(inputs: &Path, dest: &Path) -> Result<()> {
    let start = Instant::now();
    let pins =
        include_str!("../../../../docs/work-packages/20261228-solar/artifacts/fixture.sha256");
    fs::create_dir(dest)?;
    SITES.par_lines().try_for_each(|line| -> Result<()> {
        let id = line.split_once(' ').context("station")?.0;
        let mut data = vec![];
        for ext in ["json", "parquet"] {
            let file = format!("{id}.{ext}");
            data = fs::read(inputs.join(&file))?;
            let pin = format!("{:x}  inputs/{file}", Sha256::digest(&data));
            ensure!(pins.lines().any(|s| s == pin), "fixture changed {file}");
        }
        let df = ParquetReader::new(Cursor::new(data))
            .read_parallel(ParallelStrategy::None)
            .finish()?;
        let obs: Vec<_> = df
            .column("obs")?
            .f64()?
            .iter()
            .map(|x| x.unwrap_or(f64::NAN))
            .collect();
        let era: Vec<_> = df.column("era")?.f64()?.into_no_null_iter().collect();
        write(dest, id, "predictions", model::predict(id, &obs, &era)?)
    })?;
    eprintln!(
        "{} workers {:.6} s",
        rayon::current_num_threads(),
        start.elapsed().as_secs_f64()
    );
    Ok(())
}
