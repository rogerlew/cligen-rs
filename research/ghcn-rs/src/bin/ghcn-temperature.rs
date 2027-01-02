//! Development-only local extremes. Inference is isolated from the scoring process.
use anyhow::{Context, Result, bail, ensure};
use chrono::{Datelike, NaiveDate};
use rayon::prelude::*;
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::Write,
    path::Path,
};

const FIRST: usize = 341888;
const N: usize = 26304;
const ROSTER: &str = "d5f389353f1ec0e79333bf18f952d22ea458cf44ec4d6c77bb28692d0e33397b";
const PRIVATE: &str = "c7c76b36ba50dcd089f6daf22650aa7654843fd33c12c23d153698280c0fd09d";
macro_rules! artifact {
    ($name:literal) => {
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/work-packages/20261228-ghcnh-imputation/artifacts/",
            $name
        ))
    };
}
macro_rules! validation_file {
    ($name:literal) => {
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/work-packages/20261228-temperature-validation/artifacts/",
            $name
        ))
    };
}
#[path = "temperature/model.rs"]
mod model;
#[path = "temperature/score.rs"]
mod score;
#[path = "temperature/validation.rs"]
mod validation;
type Map<T> = BTreeMap<String, T>;
fn hash(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn checked(path: &Path, expected: &str) -> Result<Vec<u8>> {
    ensure!(path.symlink_metadata()?.is_file());
    let b = fs::read(path)?;
    ensure!(
        hash(&b) == expected,
        "checksum mismatch at {}",
        path.display()
    );
    Ok(b)
}
fn int(b: &[u8]) -> usize {
    u32::from_le_bytes(b[..4].try_into().unwrap()) as usize
}
fn num(b: &[u8]) -> f64 {
    f64::from_le_bytes(b[..8].try_into().unwrap())
}
fn roster(dir: &Path) -> Result<Map<String>> {
    let b = checked(&dir.join("roster.csv"), ROSTER)?;
    let mut m = Map::new();
    for r in csv::Reader::from_reader(&b[..]).records() {
        let r = r?;
        if &r[1] == "temperature" {
            ensure!(m.insert(r[0].into(), r[3].into()).is_none());
        }
    }
    ensure!(m.len() == 1234);
    Ok(m)
}
fn observations(dir: &Path, roster: &Map<String>, id: &str, target: bool) -> Result<Vec<f64>> {
    let b = checked(
        &dir.join(format!("{id}.temperature")),
        roster.get(id).context("not development")?,
    )?;
    ensure!(b.len() >= 20 && (b.len() - 4).is_multiple_of(8));
    let a = int(&b);
    let end = a + (b.len() - 4) / 8;
    ensure!(
        !target || a <= FIRST && end >= FIRST + N,
        "outside target record"
    );
    let mut x = vec![f64::NAN; N];
    for t in a.max(FIRST)..end.min(FIRST + N) {
        let v = num(&b[4 + 8 * (t - a)..]);
        ensure!(v.is_nan() || v.is_finite());
        x[t - FIRST] = v;
    }
    Ok(x)
}
#[derive(Clone)]
struct Site {
    z: f64,
    west: usize,
    covered: bool,
}
fn sites() -> Result<Map<Site>> {
    let m = read_sites(
        artifact!("temperature-offsets.csv"),
        artifact!("regional-sites.csv"),
    )?;
    ensure!(m.len() == 50 && m.values().filter(|s| s.covered).count() == 41);
    Ok(m)
}
fn read_sites(zone_list: &str, site_list: &str) -> Result<Map<Site>> {
    let mut m = Map::new();
    let mut offsets = Map::new();
    for r in csv::Reader::from_reader(zone_list.as_bytes()).records() {
        let r = r?;
        let west = -r[2].parse::<i32>()?;
        ensure!(
            (5..=10).contains(&west) && offsets.insert(r[0].to_string(), west as usize).is_none()
        );
    }
    for r in csv::Reader::from_reader(site_list.as_bytes()).records() {
        let r = r?;
        let s = Site {
            z: r[3].parse()?,
            west: offsets[&r[0]],
            covered: !matches!(&r[4], "AK" | "HI"),
        };
        ensure!(m.insert(r[0].to_string(), s).is_none());
    }
    ensure!(m.len() == offsets.len());
    Ok(m)
}
fn days(west: usize) -> impl Iterator<Item = usize> {
    let start = (west + 24 - FIRST % 24) % 24;
    (start..=N - 24).step_by(24)
}
fn extremes(x: &[f64]) -> [f64; 2] {
    x.iter()
        .fold([f64::INFINITY, f64::NEG_INFINITY], |[a, b], &v| {
            [a.min(v), b.max(v)]
        })
}
#[cfg(test)]
fn put(out: &mut Vec<u8>, i: usize, v: &[f64]) -> Result<()> {
    put_at(out, FIRST, i, v)
}
fn put_at(out: &mut Vec<u8>, start: usize, i: usize, v: &[f64]) -> Result<()> {
    ensure!(i < N && v.iter().all(|t| t.is_finite()));
    out.extend(((start + i) as u32).to_le_bytes());
    for x in v {
        out.extend(x.to_le_bytes());
    }
    Ok(())
}
fn arm(s: &str) -> Result<usize> {
    let k = s
        .strip_prefix('T')
        .context("expected T0 to T14")?
        .parse::<usize>()?;
    ensure!(k <= 14 && s == format!("T{k}"));
    Ok(k)
}
fn covered_only(k: usize) -> bool {
    matches!(k, 8..=11 | 14)
}
fn isolated(x: &[f64], i: usize) -> bool {
    i > 0 && i + 1 < x.len() && x[i].is_nan() && x[i - 1].is_finite() && x[i + 1].is_finite()
}
fn main() -> Result<()> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    match args.as_slice() {
        [cmd, fx] if cmd == "preflight" => score::preflight(Path::new(fx)),
        [cmd, dir, out, k] if cmd == "predict" => {
            let dir = Path::new(dir);
            let probe = dir.parent().context("inputs")?.join("private/manifest.csv");
            ensure!(
                matches!(fs::File::open(probe),Err(e) if e.kind()==std::io::ErrorKind::PermissionDenied),
                "use isolated launcher"
            );
            if k.starts_with('V') {
                model::validate::predict(dir, Path::new(out), validation::method(k)?)
            } else {
                model::run(dir, Path::new(out), arm(k)?)
            }
        }
        [cmd, fx, out] if cmd == "validate" || cmd == "audit-validation" => {
            score::validate::run(Path::new(fx), Path::new(out), cmd == "validate")
        }
        [cmd, fx, out, k] if cmd == "score" || cmd == "diagnose" => {
            score::run(Path::new(fx), Path::new(out), arm(k)?, cmd == "diagnose")
        }
        _ => {
            bail!("preflight FIXTURE | predict INPUTS OUTPUT Tn | score|diagnose FIXTURE OUTPUT Tn")
        }
    }
}
