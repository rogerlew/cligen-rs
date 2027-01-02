//! Development-only joint moisture experiment. Keep inference isolated from labels.
use anyhow::{Context, Result, bail, ensure};
use chrono::{Datelike, NaiveDate};
use polars_core::prelude::*;
use polars_io::prelude::{ParallelStrategy, ParquetReader, ParquetWriter, SerReader};
use rayon::prelude::*;
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, fs, io::Cursor, path::Path, time::Instant};
macro_rules! record {
    ($file:literal) => {
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/work-packages/20261228-humidity/artifacts/",
            $file
        ))
    };
}
#[path = "humidity/model.rs"]
mod model;
#[path = "humidity/physics.rs"]
mod physics;
#[path = "humidity/score.rs"]
mod score;
use physics::*;
const FIRST: usize = 341888;
const N: usize = 26304;
type Map<T> = BTreeMap<String, T>;
fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn checked(path: &Path, digest: &str) -> Result<Vec<u8>> {
    ensure!(path.symlink_metadata()?.is_file());
    let b = fs::read(path)?;
    ensure!(hash(&b) == digest, "changed input {}", path.display());
    Ok(b)
}
fn pins(text: &str) -> Result<Map<String>> {
    text.lines()
        .map(|line| {
            let (sha, name) = line.split_once("  ").context("manifest")?;
            Ok((name.into(), sha.into()))
        })
        .collect()
}
fn frame(dir: &Path, pins: &Map<String>, base: &str) -> Result<DataFrame> {
    let read = |ext: &str| {
        let f = format!("{base}.{ext}");
        checked(&dir.join(&f), &pins[&f])
    };
    read("json")?;
    parquet(read("parquet")?)
}
fn parquet(bytes: Vec<u8>) -> Result<DataFrame> {
    Ok(ParquetReader::new(Cursor::new(bytes))
        .read_parallel(ParallelStrategy::None)
        .finish()?)
}
fn list(df: &DataFrame, i: usize, col: &str, len: usize) -> Result<Vec<f64>> {
    let Some(s) = df.column(col)?.list()?.get_as_series(i) else {
        return Ok(Vec::new());
    };
    let v: Vec<_> = s.f64()?.iter().map(|x| x.unwrap_or(f64::NAN)).collect();
    ensure!(v.len() == len && v.iter().all(|x| !x.is_infinite()));
    Ok(v)
}
fn row_id(df: &DataFrame, i: usize) -> Result<String> {
    Ok(df.column("station")?.str()?.get(i).context("site")?.into())
}
struct Site {
    west: usize,
    covered: bool,
    z: f64,
}
fn sites() -> Result<Map<Site>> {
    let mut sites = Map::new();
    let mut zone = Map::new();
    let offsets = include_str!(
        "../../../../docs/work-packages/20261228-ghcnh-imputation/artifacts/temperature-offsets.csv"
    );
    for row in csv::Reader::from_reader(offsets.as_bytes()).records() {
        let r = row?;
        zone.insert(r[0].into(), (-r[2].parse::<i32>()?) as usize);
    }
    for row in csv::Reader::from_reader(record!("sites.csv").as_bytes()).records() {
        let r = row?;
        let west = zone[&r[0]];
        ensure!((5..=10).contains(&west));
        sites.insert(
            r[0].into(),
            Site {
                west,
                z: r[3].parse()?,
                covered: !matches!(&r[4], "HI" | "AK"),
            },
        );
    }
    ensure!(sites.len() == 47 && sites.values().filter(|s| s.covered).count() == 38);
    Ok(sites)
}
struct Obs {
    t: Vec<f64>,
    rh: Vec<f64>,
    td: Vec<f64>,
}
fn at(x: &[f64], i: usize) -> f64 {
    x.get(i).copied().unwrap_or(f64::NAN)
}
impl Obs {
    fn missing(&self, i: usize) -> bool {
        self.t[i].is_nan() || self.rh[i].is_nan() || (!self.td.is_empty() && self.td[i].is_nan())
    }
    fn visible(&self, i: usize) -> f64 {
        anchor(at(&self.t, i), at(&self.rh, i), at(&self.td, i))
    }
}
fn channels(dir: &Path) -> Result<Map<Obs>> {
    let df = frame(dir, &pins(record!("input.sha256"))?, "channels")?;
    let mut obs = Map::new();
    for i in 0..df.height() {
        let o = Obs {
            t: list(&df, i, "t", N)?,
            rh: list(&df, i, "rh", N)?,
            td: list(&df, i, "td", N)?,
        };
        ensure!(o.t.len() == N && obs.insert(row_id(&df, i)?, o).is_none());
    }
    ensure!(obs.len() == 319);
    Ok(obs)
}
fn days(west: usize) -> impl Iterator<Item = usize> {
    ((west + 24 - FIRST % 24) % 24..=N - 24).step_by(24)
}
fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [cmd, dir, out, kind] if cmd == "predict" && matches!(kind.as_str(), "C" | "D") => {
            let dir = Path::new(dir);
            let probe = dir
                .parent()
                .context("fixture")?
                .join("private/manifest.csv");
            ensure!(
                matches!(fs::File::open(probe),Err(e) if e.kind()==std::io::ErrorKind::PermissionDenied),
                "isolated launcher required"
            );
            model::run(dir, Path::new(out), kind)
        }
        [cmd, root, c, d] if cmd == "score" => {
            score::run(Path::new(root), Path::new(c), Path::new(d))
        }
        _ => bail!("predict INPUTS OUTPUT C|D or score FIXTURE C_RESULTS D_RESULTS"),
    }
}
