//! Retrospective comparison on a pinned 50-site development sample.
use anyhow::{Context, Result, bail, ensure};
use rayon::prelude::*;
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::Write,
    path::Path,
    time::Instant,
};

#[path = "ghcn-regions/model.rs"]
mod model;
#[path = "ghcn-regions/score.rs"]
mod score;

const START: usize = 341888;
const LEN: usize = 26304;
const STOP: usize = START + LEN;
const SPOKANE: &str = "USW00004136";
const FIELDS: [&str; 2] = ["temperature", "precipitation"];
const EDGES: &str = include_str!(
    "../../../../docs/work-packages/20261228-ghcnh-imputation/artifacts/regional-edges.csv"
);
const SITES: &str = include_str!(
    "../../../../docs/work-packages/20261228-ghcnh-imputation/artifacts/regional-sites.csv"
);
const ROSTER: &str = "d5f389353f1ec0e79333bf18f952d22ea458cf44ec4d6c77bb28692d0e33397b";
const PRIVATE: &str = "c7c76b36ba50dcd089f6daf22650aa7654843fd33c12c23d153698280c0fd09d";
const PACK: &str = "aba9866c9780a83d181c01dfdc93be3850c0f89af9548dbb5be225f17d014474";
fn hash(x: &[u8]) -> String {
    format!("{:x}", Sha256::digest(x))
}
fn checked(path: &Path, expected: &str) -> Result<Vec<u8>> {
    ensure!(path.symlink_metadata()?.is_file(), "expected regular file");
    let data = fs::read(path)?;
    ensure!(
        hash(&data) == expected,
        "digest mismatch at {}",
        path.display()
    );
    Ok(data)
}
fn ids() -> BTreeSet<&'static str> {
    SITES
        .lines()
        .skip(1)
        .map(|s| s.split_once(',').unwrap().0)
        .collect()
}
fn int(x: &[u8]) -> usize {
    u32::from_le_bytes(x[..4].try_into().unwrap()) as usize
}
fn num(x: &[u8]) -> f64 {
    f64::from_le_bytes(x[..8].try_into().unwrap())
}
fn key(id: &str, field: usize) -> String {
    format!("{id}.{}", FIELDS[field])
}
fn series_key(id: &str, k: usize, grid: bool) -> String {
    format!("{id}.{k}.{}", usize::from(grid))
}
fn append(data: &mut Vec<u8>, label: &str, values: &[f64]) -> Result<()> {
    ensure!(label.len() == 15 && values.len() == LEN);
    data.extend(label.as_bytes());
    for &x in values {
        data.extend(x.to_le_bytes());
    }
    Ok(())
}

// Work only with the masked development projection. No truth or original panels.
fn pack(inputs: &Path, cache: &Path) -> Result<()> {
    let era = checked(
        &cache.join("era.csv"),
        "ef85a119ddc674d05dee0acb3783670a86cccdaf7780fd581313260e3adfe17a",
    )?;
    let mut grid: BTreeMap<String, [Vec<f64>; 2]> = BTreeMap::new();
    for row in csv::Reader::from_reader(era.as_slice()).records() {
        let r = row?;
        let pair = grid.entry(r[0].to_owned()).or_default();
        ensure!(r[1].parse::<usize>()? == START + pair[0].len());
        for k in 0..2 {
            let x = r[k + 2].parse::<f64>()?;
            ensure!(x.is_finite() && (k == 0 || x >= 0.));
            pair[k].push(x);
        }
    }
    let sites = ids();
    ensure!(sites.len() == 50 && grid.keys().map(String::as_str).eq(sites.iter().copied()));
    let mut data = Vec::new();
    for (id, pair) in grid {
        for (k, values) in pair.iter().enumerate() {
            append(&mut data, &series_key(&id, k, true), values)?;
        }
    }
    let mut native = BTreeSet::new();
    let mut short = BTreeSet::new();
    for id in &sites {
        native.insert((id.to_string(), 0));
        native.insert((id.to_string(), 1));
    }
    for line in csv::Reader::from_reader(EDGES.as_bytes()).records() {
        let r = line?;
        ensure!(sites.contains(&r[0]) && r[0] != r[1]);
        if r[3].parse::<bool>()? {
            native.insert((r[1].to_owned(), 1));
        } else {
            ensure!(!sites.contains(&r[1]));
            short.insert(r[1].to_owned());
        }
    }
    let extra = checked(
        &cache.join("observations.bin"),
        "2d0313e174c6bdea04c91e3908010ed00a5144c065ad3cc36c64c16105dd6c3a",
    )?;
    let stride = 11 + LEN * 8;
    ensure!(extra.len() == short.len() * stride);
    for row in extra.chunks_exact(stride) {
        let id = std::str::from_utf8(&row[..11])?;
        ensure!(short.remove(id));
        data.extend(series_key(id, 1, false).as_bytes());
        data.extend(&row[11..]);
    }
    let roster = checked(&inputs.join("roster.csv"), ROSTER)?;
    let mut hashes = BTreeMap::new();
    for line in csv::Reader::from_reader(roster.as_slice()).records() {
        let r = line?;
        ensure!(sites.contains(&r[0]) == (&r[2] == "1"));
        hashes.insert(format!("{}.{}", &r[0], &r[1]), r[3].to_owned());
    }
    let masked = native
        .par_iter()
        .map(|(id, k)| -> Result<_> {
            let name = key(id, *k);
            let bytes = checked(
                &inputs.join(&name),
                hashes.get(&name).context("unapproved series")?,
            )?;
            let a = int(&bytes);
            let b = a + (bytes.len() - 4) / 8;
            if sites.contains(id.as_str()) {
                ensure!(a <= START && b >= STOP);
            }
            let mut values = vec![f64::NAN; LEN];
            for t in START.max(a)..STOP.min(b) {
                values[t - START] = num(&bytes[4 + 8 * (t - a)..]);
            }
            Ok((series_key(id, *k, false), values))
        })
        .collect::<Result<Vec<_>>>()?;
    for (name, values) in masked {
        append(&mut data, &name, &values)?;
    }
    let digest = hash(&data);
    eprintln!("{} bytes, {digest}", data.len());
    ensure!(digest == PACK, "unexpected feature pack");
    let p = inputs.join("regions.bin");
    if p.exists() {
        checked(&p, PACK)?;
    } else {
        let tmp = inputs.join("regions.part");
        fs::File::create_new(&tmp)?.write_all(&data)?;
        fs::rename(tmp, p)?;
    }
    Ok(())
}
fn main() -> Result<()> {
    let start = Instant::now();
    rayon::ThreadPoolBuilder::new()
        .num_threads(std::thread::available_parallelism()?.get())
        .build_global()?;
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .as_slice()
    {
        ["pack", inputs, cache] => pack(Path::new(inputs), Path::new(cache))?,
        ["predict", inputs, out, "regions"] => model::run(Path::new(inputs), Path::new(out))?,
        ["score", private, out] => score::run(Path::new(private), Path::new(out), false)?,
        ["events", private, out] => score::run(Path::new(private), Path::new(out), true)?,
        _ => bail!(
            "pack INPUTS CACHE | predict INPUTS OUTPUT regions | score PRIVATE OUTPUT | events PRIVATE OUTPUT"
        ),
    }
    eprintln!(
        "{} workers, {:.4}s",
        rayon::current_num_threads(),
        start.elapsed().as_secs_f64()
    );
    Ok(())
}
