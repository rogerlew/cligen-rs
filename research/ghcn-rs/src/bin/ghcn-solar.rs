//! Development and validation on the measured USCRN shortwave channel.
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
#[derive(Clone, Copy, PartialEq)]
enum Window {
    Development,
    Validation,
}
impl Window {
    fn first(self) -> i32 {
        match self {
            Self::Development => 341888,
            Self::Validation => 306824,
        }
    }
    fn year(self) -> i32 {
        match self {
            Self::Development => 2019,
            Self::Validation => 2015,
        }
    }
    fn sites(self) -> &'static str {
        match self {
            Self::Development => SITES,
            Self::Validation => include_str!("../../solar-validation/targets"),
        }
    }
    fn axis(self) -> Vec<i32> {
        (self.first()..self.first() + N as i32).collect()
    }
}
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
fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("pack-forcing") if args.len() == 3 => stage::pack_forcing(Path::new(&args[2])),
        Some("stage") if args.len() == 4 => stage::stage(
            Path::new(&args[2]),
            Path::new(&args[3]),
            Window::Development,
        ),
        Some("stage-validation") if args.len() == 4 => {
            stage::stage(Path::new(&args[2]), Path::new(&args[3]), Window::Validation)
        }
        Some("predict") if args.len() == 5 && args[4] == "validation" => {
            run(Path::new(&args[2]), Path::new(&args[3]), Window::Validation)
        }
        Some("predict") if args.len() == 5 && args[4] == "all" => run(
            Path::new(&args[2]),
            Path::new(&args[3]),
            Window::Development,
        ),
        _ => bail!(
            "expected pack-forcing RAW, stage RAW NATIONAL_DEV, stage-validation RAW MASK_ROOT, or predict INPUTS OUT all|validation"
        ),
    }
}

#[path = "solar/model.rs"]
mod model;
fn run(inputs: &Path, dest: &Path, window: Window) -> Result<()> {
    let start = Instant::now();
    let pins = match window {
        Window::Development => {
            include_str!("../../../../docs/work-packages/20261228-solar/artifacts/fixture.sha256")
        }
        Window::Validation => include_str!(
            "../../../../docs/work-packages/20261228-solar-validation/artifacts/inputs.sha256"
        ),
    };
    fs::create_dir(dest)?;
    let selected: Vec<_> = window
        .sites()
        .lines()
        .filter(|line| {
            window == Window::Development
                || pins.contains(&format!("inputs/{}.parquet", &line[..11]))
        })
        .collect();
    ensure!(!selected.is_empty());
    selected.par_iter().try_for_each(|line| -> Result<()> {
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
        write(
            dest,
            id,
            "predictions",
            model::predict(id, &obs, &era, window)?,
        )
    })?;
    eprintln!(
        "{} workers {:.6} s",
        rayon::current_num_threads(),
        start.elapsed().as_secs_f64()
    );
    Ok(())
}
