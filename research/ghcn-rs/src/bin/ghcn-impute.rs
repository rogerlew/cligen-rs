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

#[path = "ghcn-impute/era.rs"]
mod era;
#[path = "ghcn-impute/export.rs"]
mod export;
#[path = "ghcn-impute/model.rs"]
mod model;
#[path = "ghcn-impute/score.rs"]
mod score;

const ROSTER: &str = "d5f389353f1ec0e79333bf18f952d22ea458cf44ec4d6c77bb28692d0e33397b";
const PRIVATE: &str = "c7c76b36ba50dcd089f6daf22650aa7654843fd33c12c23d153698280c0fd09d";
fn verified(path: &Path, sha: &str) -> Result<Vec<u8>> {
    ensure!(
        path.symlink_metadata()?.is_file(),
        "not a regular file {}",
        path.display()
    );
    let bytes = fs::read(path)?;
    ensure!(
        digest(&bytes) == sha,
        "unexpected input digest {}",
        path.display()
    );
    Ok(bytes)
}
const GRAPH: &str = "054f6bb477b4d80c7775653c60a28a64b8fcce82c8d0b5ac8a618c329ff5c70d";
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
fn roster(root: &Path) -> Result<BTreeMap<String, (bool, String)>> {
    let text = String::from_utf8(verified(&root.join("roster.csv"), ROSTER)?)?;
    let mut entries = BTreeMap::new();
    for line in text.lines().skip(1) {
        let parts: Vec<_> = line.split(',').collect();
        ensure!(parts.len() == 4 && station(parts[0]) && field(parts[1])? < 2);
        let key = format!("{}.{}", parts[0], parts[1]);
        ensure!(
            entries
                .insert(key, (parts[2] == "1", parts[3].to_owned()))
                .is_none()
        );
    }
    Ok(entries)
}
fn scope(selection: &str) -> &str {
    selection
        .split_once(':')
        .map_or(selection, |(_, scope)| scope)
}
fn spatial(selection: &str) -> bool {
    selection.starts_with("neighbors:")
        || selection.starts_with("taper:")
        || selection == era::HYBRID
        || selection == era::GAUGES
}
fn keys(roster: &BTreeMap<String, (bool, String)>, selection: &str) -> Result<Vec<String>> {
    ensure!(
        !selection.contains(':') || spatial(selection) || selection == era::SELECT,
        "unknown experiment"
    );
    let requested = scope(selection);
    let mut list = Vec::new();
    for (key, (subset, _)) in roster {
        if selection == era::GAUGES && !key.ends_with(".precipitation") {
            continue;
        }
        if selection == era::HYBRID && !key.ends_with(".temperature") {
            continue;
        }
        let id = &key[..11];
        if match requested {
            "all" => true,
            "pilot" => PILOTS.contains(&id),
            "fifty" => *subset,
            x => x == id,
        } {
            list.push(key.clone());
        }
    }
    ensure!(!list.is_empty(), "no matching series");
    Ok(list)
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
        ["score", fixture, pred, selection] => score::run(
            Path::new(fixture),
            Path::new(pred),
            selection,
            *selection == era::SELECT || *selection == era::HYBRID || *selection == era::GAUGES,
        )?,
        ["score-window", fixture, pred, selection] => {
            ensure!(scope(selection) == PILOTS[0]);
            score::run(Path::new(fixture), Path::new(pred), selection, true)?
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

#[test]
fn tamper_rejected_before_decode() -> Result<()> {
    let tmp = std::env::temp_dir().join(format!("ghcn-input-{}", std::process::id()));
    fs::create_dir(&tmp)?;
    let file = tmp.join("input");
    fs::write(&file, b"fixture")?;
    let want = digest(b"fixture");
    assert!(verified(&file, &want).is_ok());
    fs::write(&file, b"changed")?;
    assert!(verified(&file, &want).is_err());
    assert!(verified(&tmp, &want).is_err());
    #[cfg(unix)]
    {
        let link = tmp.join("alias");
        std::os::unix::fs::symlink(&file, &link)?;
        assert!(verified(&link, &digest(b"changed")).is_err());
        fs::remove_file(link)?;
    }
    fs::remove_file(file)?;
    fs::remove_dir(tmp)?;
    Ok(())
}
#[test]
fn hybrid_requests_temperature_only() {
    let roster = BTreeMap::from([
        ("USW00004136.temperature".to_string(), (true, String::new())),
        (
            "USW00004136.precipitation".to_string(),
            (true, String::new()),
        ),
    ]);
    assert_eq!(
        keys(&roster, era::HYBRID).unwrap(),
        ["USW00004136.temperature"]
    );
    assert_eq!(keys(&roster, era::SELECT).unwrap().len(), 2);
    assert_eq!(
        keys(&roster, era::GAUGES).unwrap(),
        ["USW00004136.precipitation"]
    );
}
