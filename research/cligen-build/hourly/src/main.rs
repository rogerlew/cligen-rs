//! Downstream adapter for the private B5 pair. Never mutates the B5 store.
mod source;
mod store;
use anyhow::{Context, Result, ensure};
use clap::{Parser, ValueEnum};
use cligen_hourly_parquet::{PROFILE, SCHEMA};
use rayon::prelude::*;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
    sync::LazyLock,
    time::Instant,
};

const REVISION: &str = "qp3-1";
#[derive(Clone, Copy, PartialEq, Eq, ValueEnum)]
enum Action {
    Plan,
    Build,
    Verify,
}
#[derive(Parser)]
struct Args {
    #[arg(value_enum)]
    action: Action,
    #[arg(long)]
    b5: PathBuf,
    #[arg(long)]
    records: PathBuf,
    #[arg(long)]
    catalog: PathBuf,
    #[arg(long)]
    store: PathBuf,
    #[arg(long)]
    threads: Option<usize>,
    #[arg(long, default_value_t = 2048)]
    memory_mib: usize,
    #[arg(long, default_value_t = 10240)]
    reserve_mib: u64,
}
fn sha(data: &[u8]) -> String {
    format!("{:x}", Sha256::digest(data))
}
fn digest(v: &Value) -> String {
    sha(&serde_json::to_vec(v).unwrap())
}
fn implementation() -> &'static str {
    static KEY: LazyLock<String> = LazyLock::new(|| {
        let mut h = Sha256::new();
        for part in [
            include_str!("main.rs"),
            include_str!("source.rs"),
            include_str!("store.rs"),
            include_str!("../Cargo.toml"),
            include_str!("../Cargo.lock"),
            include_str!("../../../quantized-parquet/Cargo.toml"),
            include_str!("../../../../crates/cligen-hourly-parquet/Cargo.toml"),
            include_str!("../../../quantized-parquet/src/lib.rs"),
            include_str!("../../../quantized-parquet/src/codec.rs"),
            include_str!("../../../quantized-parquet/src/input.rs"),
            include_str!("../../../quantized-parquet/src/precision/mod.rs"),
            include_str!("../../../quantized-parquet/src/precision/model.rs"),
            include_str!("../../../../crates/cligen-hourly-parquet/src/lib.rs"),
            include_str!("../../../../crates/cligen-hourly-parquet/src/codec.rs"),
            include_str!("../../../../crates/cligen-hourly-parquet/src/reader.rs"),
            include_str!("../../../../crates/cligen-hourly-parquet/src/reader/meta.rs"),
            include_str!("../../../../crates/cligen-hourly-parquet/src/reader/pages.rs"),
            include_str!("../../../../crates/cligen-hourly-parquet/src/reader/rows.rs"),
        ] {
            h.update(Sha256::digest(part.as_bytes()))
        }
        format!("{:x}", h.finalize())
    });
    &KEY
}
fn directory(p: &Path) -> Result<()> {
    ensure!(
        p.is_dir() && !p.is_symlink(),
        "missing or linked directory {}",
        p.display()
    );
    Ok(())
}
fn plain(p: &Path) -> Result<()> {
    ensure!(
        p.is_file() && !p.is_symlink(),
        "missing or linked file {}",
        p.display()
    );
    Ok(())
}
fn regular(p: &Path) -> Result<Vec<u8>> {
    plain(p)?;
    Ok(fs::read(p)?)
}
fn hash_file(p: &Path) -> Result<String> {
    plain(p)?;
    let mut file = fs::File::open(p)?;
    let mut hash = Sha256::new();
    let mut buf = vec![0; 256 * 1024];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hash.update(&buf[..n]);
    }
    Ok(format!("{:x}", hash.finalize()))
}
fn paths(args: &mut Args) -> Result<()> {
    for dir in [&args.b5, &args.records] {
        directory(dir)?
    }
    plain(&args.catalog)?;
    let mut root = std::env::current_dir()?;
    for c in args.store.components() {
        ensure!(c != std::path::Component::ParentDir, "avoid .. in store");
        root.push(c);
        ensure!(!root.is_symlink(), "linked store ancestor");
    }
    ensure!(!args.store.as_os_str().is_empty(), "empty store");
    for path in [&args.b5, &args.records, &args.catalog] {
        let p = path.canonicalize()?;
        ensure!(
            !root.starts_with(&p) && !p.starts_with(&root),
            "store overlaps inputs"
        );
    }
    for name in [
        "current.json",
        "previous.json",
        "objects",
        "work",
        "releases",
        "writer.lock",
    ] {
        ensure!(!root.join(name).is_symlink(), "linked store component");
    }
    args.store = root;
    store::ownership(&args.store)
}
fn execute(args: &Args, jobs: &[source::Job]) -> Result<Value> {
    let root = &args.store;
    let action = args.action;
    let _guard = if action == Action::Build {
        Some(store::acquire(root)?)
    } else {
        None
    };
    let planned = jobs
        .par_iter()
        .map(|j| -> Result<_> {
            let hit = store::cache(root, j, action == Action::Verify);
            if action == Action::Verify {
                return hit.map(Ok);
            }
            if action == Action::Plan || hit.is_ok() {
                j.check_inputs().with_context(|| j.id.clone())?
            }
            Ok(hit)
        })
        .collect::<Result<Vec<_>>>()?;
    let misses: Vec<_> = jobs
        .iter()
        .zip(&planned)
        .filter_map(|(j, v)| {
            v.as_ref()
                .err()
                .map(|e| json!({"station":j.id,"key":j.key,"reason":e.to_string()}))
        })
        .collect();
    let count = misses.len();
    let needed = count as u64 * 4 + 16;
    let reserve = args
        .reserve_mib
        .checked_add(needed)
        .context("storage overflow")?;
    let free = fs2::available_space(
        root.ancestors()
            .find(|p| p.is_dir())
            .context("store volume")?,
    )? >> 20;
    let mut result = json!({"stations":jobs.len(),"reused":jobs.len()-count,"missing":count,"implementation":implementation(),
    "workers":rayon::current_num_threads(),"free_mib":free,"required_mib":reserve,"fits":free>=reserve});
    if action == Action::Plan {
        result["partitions"] = json!(misses);
        if count != 0 {
            result["publication_needed"] = json!(true);
            return Ok(result);
        }
    }
    if action == Action::Build && count != 0 {
        ensure!(free >= reserve, "insufficient space or reserve")
    }
    let entries = jobs
        .par_iter()
        .zip(planned)
        .map(|(j, v)| match v {
            Ok(hit) => Ok(hit),
            Err(_) => store::build(root, j, args.reserve_mib).with_context(|| j.id.clone()),
        })
        .collect::<Result<Vec<_>>>()?;
    let catalog = serde_json::to_vec(
        &json!({"contract":"cligen-hourly-catalog-v1","schema":SCHEMA,"profile":PROFILE,
 "clock":"fixed-offset-start-v1","encoder_revision":REVISION,"implementation":implementation(),
 "distribution_approved":false,"source_release":jobs[0].info["release"],
 "b5":source::B5,"e2_catalog_sha256":source::E2.trim(),"stations":entries}),
    )?;
    let (id, changed) = store::publish(root, &catalog, &entries, action, args.reserve_mib)?;
    result["release_id"] = json!(id);
    result["catalog_bytes"] = json!(catalog.len());
    result["publication_needed"] = json!(changed);
    result["file_bytes"] = json!(
        entries
            .iter()
            .map(|e| e["bytes"].as_u64().unwrap())
            .sum::<u64>()
    );
    result["exact_dates"] = json!(
        entries
            .iter()
            .map(|e| e["exact_dates"].as_u64().unwrap())
            .sum::<u64>()
    );
    Ok(result)
}
fn main() -> Result<()> {
    let start = Instant::now();
    let mut args = Args::parse();
    paths(&mut args)?;
    let workers = args
        .threads
        .unwrap_or(std::thread::available_parallelism()?.get())
        .min(args.memory_mib / 128);
    ensure!(workers > 0, "need at least one worker and 128 MiB");
    rayon::ThreadPoolBuilder::new()
        .num_threads(workers)
        .build_global()?;
    let jobs = source::load(&args)?;
    let mut result = execute(&args, &jobs)?;
    result["seconds"] = json!(start.elapsed().as_secs_f64());
    println!("{}", serde_json::to_string_pretty(&result)?);
    Ok(())
}

#[cfg(test)]
mod tests;
