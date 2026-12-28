//! Development fixture, masked inference and scoring are separate invocations.
use anyhow::{Context, Result, bail, ensure};
use chrono::{Datelike, NaiveDate};
use rayon::prelude::*;
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::Write,
    path::{Path, PathBuf},
    time::Instant,
};

#[path = "ghcn-impute/export.rs"]
mod export;
#[path = "ghcn-impute/model.rs"]
mod model;
#[path = "ghcn-impute/score.rs"]
mod score;

const HOURS: usize = 403248;
const FIELDS: [&str; 6] = [
    "temperature",
    "precipitation",
    "dew_point_temperature",
    "relative_humidity",
    "wind_speed",
    "wind_direction",
];
const PILOTS: [&str; 9] = [
    "USW00004136",
    "USW00024157",
    "USW00024114",
    "USW00094176",
    "USW00094119",
    "USW00024136",
    "USW00094129",
    "USW00024149",
    "USW00004129",
];
const LENGTHS: [usize; 5] = [1, 6, 24, 168, 720];

fn digest(data: &[u8]) -> String {
    format!("{:x}", Sha256::digest(data))
}
fn date(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).unwrap()
}
fn axis() -> Vec<usize> {
    date(1980, 1, 1)
        .iter_days()
        .take(HOURS / 24)
        .map(|d| d.month0() as usize)
        .collect()
}
fn station(s: &str) -> bool {
    s.len() == 11
        && s.starts_with("US")
        && s.bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
}
fn create(dir: &Path) -> Result<PathBuf> {
    ensure!(!dir.exists(), "output already exists");
    let mut staging = dir.as_os_str().to_owned();
    staging.push(".building");
    let work = PathBuf::from(staging);
    fs::create_dir(&work)?;
    Ok(work)
}
fn put_u32(bytes: &mut Vec<u8>, x: usize) {
    bytes.extend((x as u32).to_le_bytes());
}
fn int(b: &[u8]) -> usize {
    u32::from_le_bytes(b[..4].try_into().unwrap()) as usize
}
fn number(b: &[u8]) -> f64 {
    f64::from_le_bytes(b[..8].try_into().unwrap())
}
fn field(key: &str) -> Result<usize> {
    FIELDS
        .iter()
        .position(|&f| f == key)
        .context("unknown field")
}
fn keys(root: &Path, selection: &str) -> Result<Vec<String>> {
    let roster = fs::read_to_string(root.join("roster.csv"))?;
    ensure!(
        digest(roster.as_bytes())
            == "d5f389353f1ec0e79333bf18f952d22ea458cf44ec4d6c77bb28692d0e33397b",
        "unrecognized development fixture"
    );
    let mut keys = vec![];
    for line in roster.lines().skip(1) {
        let parts: Vec<_> = line.split(',').collect();
        ensure!(
            parts.len() == 4 && station(parts[0]) && field(parts[1])? < 2,
            "bad roster"
        );
        let chosen = match selection {
            "all" => true,
            "pilot" => PILOTS.contains(&parts[0]),
            "fifty" => parts[2] == "1",
            id => id == parts[0],
        };
        if chosen {
            keys.push(format!("{}.{}", parts[0], parts[1]));
        }
    }
    ensure!(
        !keys.is_empty() && keys.iter().collect::<BTreeSet<_>>().len() == keys.len(),
        "no matching series or duplicate key"
    );
    Ok(keys)
}
fn main() -> Result<()> {
    let t = Instant::now();
    let args: Vec<_> = std::env::args().skip(1).collect();
    rayon::ThreadPoolBuilder::new()
        .num_threads(std::thread::available_parallelism()?.get())
        .build_global()?;
    match args
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .as_slice()
    {
        ["export", hourly, out] => export::run(Path::new(hourly), Path::new(out))?,
        ["predict", inputs, out, selection] => {
            model::run(Path::new(inputs), Path::new(out), selection)?
        }
        ["score", fixture, pred, selection] => {
            score::run(Path::new(fixture), Path::new(pred), selection)?
        }
        _ => bail!(
            "export HOURLY NEW_FIXTURE | predict INPUTS NEW_OUTPUT SCOPE | score FIXTURE OUTPUT SCOPE"
        ),
    }
    eprintln!(
        "{} workers, {:.4}s",
        rayon::current_num_threads(),
        t.elapsed().as_secs_f64()
    );
    Ok(())
}
