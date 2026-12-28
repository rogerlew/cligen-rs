use anyhow::{Context, Result, ensure};
use polars_core::prelude::*;
use polars_io::prelude::*;
use rayon::prelude::*;
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs::{self, File},
    io::Write,
    path::{Path, PathBuf},
    sync::atomic::{AtomicUsize, Ordering},
    time::Instant,
};

mod mask;
mod publish;
mod regional;
mod rng;
// Keep the original screen source and its cache identity unchanged. The
// separate pilot exporter needs a clipped view before the full-record filter.
mod screen {
    pub(super) fn pilot_rain(station: Station, start: usize, end: usize) -> Vec<f64> {
        (start..end)
            .map(|i| {
                station
                    .ending
                    .values
                    .get(i)
                    .copied()
                    .filter(|x| x.is_finite())
                    .or_else(|| station.vars[1].values.get(i).copied())
                    .unwrap_or(f64::NAN)
            })
            .collect()
    }
    include!("screen.rs");
}
mod donor;
use screen::Station;

const MANIFEST: &str = "272ed20f3dc151f8e11b4abc9ebb7b0f02082fa1472852355bd08678758b4588";
const FIELDS: [&str; 6] = [
    "temperature",
    "precipitation",
    "dew_point_temperature",
    "relative_humidity",
    "wind_speed",
    "wind_direction",
];
const HOURS: usize = 403248;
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
struct Input {
    path: PathBuf,
    year: i32,
    rows: usize,
    bytes: u64,
    sha: String,
    etag: String,
}

fn inventory(root: &Path, ids: &[String]) -> Result<BTreeMap<String, Vec<Input>>> {
    let manifest = fs::read(root.join("manifest.csv"))?;
    ensure!(
        format!("{:x}", Sha256::digest(&manifest)) == MANIFEST,
        "unexpected manifest"
    );
    let mut counts = BTreeMap::new();
    for row in csv::Reader::from_path(root.join("receipts.csv"))?.records() {
        let row = row?;
        if !ids.is_empty() && !ids.iter().any(|s| s == &row[1]) {
            continue;
        }
        ensure!(
            counts
                .insert(
                    (row[1].to_owned(), row[0].to_owned()),
                    (
                        row[2].parse::<u64>()?,
                        row[4].parse::<usize>()?,
                        row[3].to_owned()
                    )
                )
                .is_none(),
            "duplicate receipt"
        );
    }
    let mut map: BTreeMap<String, Vec<Input>> = BTreeMap::new();
    for row in csv::Reader::from_reader(manifest.as_slice()).records() {
        let row = row?;
        if !ids.is_empty() && !ids.iter().any(|s| s == &row[1]) {
            continue;
        }
        let (bytes, rows, sha) = counts
            .remove(&(row[1].to_owned(), row[0].to_owned()))
            .context("missing receipt")?;
        ensure!(bytes == row[2].parse::<u64>()?, "size disagreement");
        let path = root
            .join("parquet")
            .join(&row[0])
            .join(Path::new(&row[4]).file_name().unwrap());
        map.entry(row[1].to_owned()).or_default().push(Input {
            path,
            year: row[0].parse()?,
            rows,
            bytes,
            sha,
            etag: row[3].to_owned(),
        });
    }
    ensure!(
        counts.is_empty()
            && (!ids.is_empty()
                || (map.len() == 5543
                    && map.values().flatten().map(|p| p.rows).sum::<usize>() == 3690678711)),
        "incomplete archive"
    );
    Ok(map)
}

fn write(path: &Path, mut df: DataFrame) -> Result<()> {
    ParquetWriter::new(File::create(path)?)
        .set_parallel(false)
        .finish(&mut df)?;
    Ok(())
}

fn receipt(folder: &Path) -> Result<String> {
    let mut lines = vec![MANIFEST.to_owned()];
    for file in fs::read_dir(folder)? {
        let entry = file?;
        if entry.file_name() != "complete" && !entry.file_name().to_string_lossy().starts_with('.')
        {
            lines.push(format!(
                "{} {}",
                entry.file_name().to_string_lossy(),
                entry.metadata()?.len()
            ));
        }
    }
    lines.sort();
    Ok(lines.join("\n"))
}

fn ready(folder: &Path) -> Result<bool> {
    if !folder.exists() {
        return Ok(false);
    }
    ensure!(
        fs::read_to_string(folder.join("complete"))? == receipt(folder)?,
        "incomplete cache at {}",
        folder.display()
    );
    Ok(true)
}

fn process(base: &Path, sid: &str, inputs: &[Input]) -> Result<()> {
    let out = base.join(sid);
    if ready(&out)? {
        return Ok(());
    }
    ensure!(!inputs.is_empty(), "no raw inputs");
    let tmp = base.join(format!(".{sid}.tmp"));
    fs::create_dir_all(&tmp)?;
    let mut station = Station::new();
    for input in inputs {
        station
            .ingest(input, sid)
            .with_context(|| input.path.display().to_string())?;
    }
    station.save(sid, &tmp)?;
    fs::write(tmp.join("complete"), receipt(&tmp)?)?;
    fs::rename(tmp, out)?;
    Ok(())
}

fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let root = PathBuf::from(args.next().context("missing hourly root")?);
    let base = PathBuf::from(args.next().context("missing output directory")?);
    let mut ids: Vec<_> = args.collect();
    if ids.len() == 2 && ids[0] == "--annual-donors" {
        return donor::annual(&root, &base, Path::new(&ids[1]));
    }
    if ids == ["--spokane-donors"] {
        return donor::export(&root, &base);
    }
    if ids == ["--regional-gauges"] {
        return regional::export(&root, &base);
    }
    let publish = ids.first().is_some_and(|v| v == "--publish");
    if publish {
        ids.remove(0);
    }
    if ids == ["--pilot"] {
        ids = PILOTS.iter().map(|&s| s.to_string()).collect();
    }
    ensure!(
        !publish || ids.is_empty(),
        "publish requires a national build"
    );
    let start = Instant::now();
    fs::create_dir_all(&base)?;
    let lock = File::create(base.join("screen.lock"))?;
    fs2::FileExt::try_lock_exclusive(&lock)?;
    let screen_key = format!(
        "{:x}",
        Sha256::new()
            .chain_update(MANIFEST)
            .chain_update(include_bytes!("../Cargo.lock"))
            .chain_update(include_bytes!("screen.rs"))
            .chain_update(FIELDS.join(","))
            .chain_update(HOURS.to_le_bytes())
            .finalize()
    );
    let mask_key = format!(
        "{:x}",
        Sha256::new()
            .chain_update(&screen_key)
            .chain_update(include_bytes!("mask.rs"))
            .chain_update(include_bytes!("rng.rs"))
            .chain_update(PILOTS.join(","))
            .finalize()
    );
    let screen = base.join(format!("screen-{}", &screen_key[..16]));
    let masks = base.join(format!("mask-{}", &mask_key[..16]));
    fs::create_dir_all(&screen)?;
    ids.sort();
    ensure!(
        ids.windows(2).all(|p| p[0] != p[1])
            && ids.iter().all(|s| s.starts_with("US")
                && s.len() == 11
                && s.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')),
        "invalid or repeated station"
    );
    // With a pinned archive a hot development run only needs the selected
    // station receipts. A mask-only edit never needs the NOAA files.
    let mut jobs: Vec<_> = if !ids.is_empty()
        && ids
            .iter()
            .all(|s| screen.join(s).join("complete").is_file())
    {
        ids.iter().map(|s| (s.clone(), Vec::new())).collect()
    } else {
        inventory(&root, &ids)?.into_iter().collect()
    };
    ensure!(ids.is_empty() || jobs.len() == ids.len(), "unknown station");
    jobs.sort_by_key(|(_, files)| std::cmp::Reverse(files.iter().map(|p| p.rows).sum::<usize>()));
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(std::thread::available_parallelism()?.get())
        .build()?;
    eprintln!(
        "{} workers, {} stations, inventory {:.3}s",
        pool.current_num_threads(),
        jobs.len(),
        start.elapsed().as_secs_f64()
    );
    eprintln!("screen={} masks={}", screen.display(), masks.display());
    for screening in [true, false] {
        let t = Instant::now();
        let n = AtomicUsize::new(0);
        let rows = AtomicUsize::new(0);
        let hits = AtomicUsize::new(0);
        pool.install(|| {
            jobs.par_iter().try_for_each(|(sid, files)| -> Result<()> {
                if n.load(Ordering::Relaxed).is_multiple_of(32) {
                    ensure!(fs2::available_space(&base)? > 12 << 30, "low disk");
                }
                let cached = if screening {
                    screen.join(sid)
                } else {
                    masks.join(mask::role(sid)).join(sid)
                };
                if cached.join("complete").is_file() {
                    hits.fetch_add(1, Ordering::Relaxed);
                }
                if screening {
                    process(&screen, sid, files)
                } else {
                    mask::build(&screen, &masks, sid)
                }
                .with_context(|| sid.clone())?;
                let count = files.iter().map(|p| p.rows).sum::<usize>();
                let seen = rows.fetch_add(count, Ordering::Relaxed) + count;
                let done = n.fetch_add(1, Ordering::Relaxed) + 1;
                if done.is_multiple_of(250) && screening {
                    eprintln!(
                        "{done} stations, {seen} reports {:.1}s",
                        t.elapsed().as_secs_f64()
                    );
                }
                Ok(())
            })
        })?;
        eprintln!(
            "{} {:.3}s, {} cached",
            if screening { "screen" } else { "mask" },
            t.elapsed().as_secs_f64(),
            hits.load(Ordering::Relaxed)
        );
    }
    if publish {
        let t = Instant::now();
        publish::publish(&base, &screen, &masks)?;
        eprintln!("DuckDB {:.3}s", t.elapsed().as_secs_f64());
    }
    eprintln!("total {:.3}s", start.elapsed().as_secs_f64());
    Ok(())
}
