//! Offline B2 export and intake. Only export opens historical workspaces.
use anyhow::{Context, Result, ensure};
use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    time::Instant,
};

#[path = "../portable/catalog.rs"]
mod catalog;
#[path = "../portable/daily.rs"]
mod daily;
#[path = "../portable/entry.rs"]
mod entry;
#[path = "../portable/layout.rs"]
mod layout;
#[path = "../portable/manifest.rs"]
mod manifest;
#[path = "../portable/migrate.rs"]
mod migrate;
use entry::Entry;

#[derive(Parser)]
#[command(
    version,
    about = "Offline climate snapshot migration and integrity checks"
)]
struct Args {
    #[command(subcommand)]
    action: Action,
    #[arg(long, global = true)]
    threads: Option<usize>,
}
#[derive(Subcommand)]
enum Action {
    /// Import only B0 input and decision groups. APFS clones by default.
    Export {
        #[arg(long)]
        repo: PathBuf,
        #[arg(long)]
        index: PathBuf,
        #[arg(long)]
        output: PathBuf,
        #[arg(long)]
        copy: bool,
        #[arg(long,default_value_t=10<<30)]
        reserve_bytes: u64,
    },
    /// Rehash each declared file, validate sidecars, absences and calendar probes.
    Verify {
        #[arg(long)]
        snapshot: PathBuf,
        #[arg(long)]
        expect: Option<String>,
    },
    /// Make a real, non-production relocation fixture using only snapshot inputs.
    Sample {
        #[arg(long)]
        snapshot: PathBuf,
        #[arg(long)]
        output: PathBuf,
    },
}

fn read<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T> {
    ensure!(
        path.is_file() && !path.is_symlink(),
        "missing or linked {}",
        path.display()
    );
    Ok(serde_json::from_reader(std::io::BufReader::new(
        fs::File::open(path)?,
    ))?)
}
fn source(file: &Path) -> Result<PathBuf> {
    ensure!(
        file.file_name() == Some("snapshot.json".as_ref()) && !file.is_symlink(),
        "expected snapshot.json"
    );
    Ok(file.canonicalize()?.parent().unwrap().to_owned())
}
fn publish<F>(dest: &Path, input: Option<&Path>, create: F) -> Result<Value>
where
    F: FnOnce(&Path) -> Result<manifest::Manifest>,
{
    let parent = dest.parent().context("missing destination")?;
    let parent = if parent.as_os_str().is_empty() {
        Path::new(".")
    } else {
        parent
    };
    let name = dest
        .file_name()
        .and_then(|s| s.to_str())
        .context("missing name")?;
    let parent = parent.canonicalize()?;
    let dest = parent.join(name);
    if let Some(src) = input {
        ensure!(
            !parent.starts_with(src),
            "cannot write inside the source snapshot"
        );
    }
    ensure!(
        !dest.is_symlink() && !dest.try_exists()?,
        "destination exists, use verify"
    );
    let tmp = parent.join(format!("{name}.partial"));
    fs::create_dir(&tmp)
        .with_context(|| format!("need fresh staging directory {}", tmp.display()))?;
    ensure!(!tmp.is_symlink() && tmp.is_dir(), "unsafe staging path");
    let lock = fs::File::open(&tmp)?;
    fs2::FileExt::try_lock_exclusive(&lock).context("staging area busy")?;
    let manifest = create(&tmp).inspect_err(|_| {
        // Only remove our own directory when empty. Keep failed data for inspection.
        let _ = fs::remove_dir(&tmp);
    })?;
    let (loaded, entries) = manifest::load(&tmp, Some(&manifest.snapshot_id))?;
    manifest::check_layout(&tmp, &loaded, &entries)?;
    lock.sync_all()?;
    fs::rename(&tmp, &dest)?;
    fs::File::open(parent)?.sync_all()?;
    Ok(manifest::report(&loaded))
}

fn export(
    root: &Path,
    repo: &Path,
    index: &Path,
    copy: bool,
    reserve: u64,
) -> Result<manifest::Manifest> {
    let jobs = migrate::read_index(index)?;
    let old = jobs
        .iter()
        .find(|j| j.file.path.starts_with("data/ghcn.daily/"))
        .context("missing daily")?;
    let required = if copy {
        jobs.iter().map(|t| t.file.bytes).sum::<u64>()
    } else {
        0
    };
    ensure!(
        fs2::available_space(root)?.saturating_sub(reserve) >= required + (4 << 30),
        "need room for input staging and 4 GiB daily workspace above reserve"
    );
    let db = repo.join(&old.original);
    let bounds = "docs/work-packages/20261230-ghcn-climate/raw/sites.csv";
    ensure!(
        Entry::measure(repo, &old.original)?.sha256 == old.file.sha256,
        "wrong daily vintage"
    );
    ensure!(
        Entry::measure(repo, bounds)?.sha256
            == "23f023621b1aa17db185b225774405bbbe5ef57027a15718bf0423ac0e5c247b",
        "changed control validation bounds"
    );
    let daily = daily::export(root, &db, &repo.join(bounds))?;
    eprintln!("daily checks {daily}");
    migrate::transfer(repo, root, &jobs, copy, reserve)?;
    let mut files: Vec<_> = jobs
        .into_iter()
        .filter(|j| !j.file.path.starts_with("data/ghcn.daily/"))
        .map(|j| j.file)
        .collect();
    for obj in fs::read_dir(root.join("data/ghcn.daily"))? {
        let name = obj?.file_name();
        files.push(Entry::measure(
            root,
            &format!(
                "data/ghcn.daily/{}",
                name.to_str().context("invalid filename")?
            ),
        )?);
    }
    manifest::create(root, files, Some(daily), None)
}
fn sample(root: &Path, src: &Path) -> Result<manifest::Manifest> {
    let (parent, list) = manifest::load(src, None)?;
    ensure!(parent.content.scope == "full", "need a full snapshot");
    let files: Vec<_> = list
        .into_iter()
        .filter(|e| catalog::SAMPLE.contains(&e.path.as_str()))
        .collect();
    ensure!(files.len() == catalog::SAMPLE.len(), "incomplete sample");
    for e in &files {
        e.check(src)?;
        let dst = root.join(&e.path);
        fs::create_dir_all(dst.parent().unwrap())?;
        let mut out = fs::File::create_new(&dst)?;
        std::io::copy(&mut fs::File::open(src.join(&e.path))?, &mut out)?;
        out.sync_all()?;
        e.check(root)?;
    }
    manifest::create(root, files, None, Some(parent.snapshot_id))
}
fn run(args: Args) -> Result<Value> {
    if let Some(n) = args.threads {
        ensure!(
            n > 0 && n <= std::thread::available_parallelism()?.get(),
            "invalid thread count"
        );
        rayon::ThreadPoolBuilder::new()
            .num_threads(n)
            .build_global()?;
    }
    match args.action {
        Action::Export {
            repo,
            index,
            output,
            copy,
            reserve_bytes,
        } => publish(&output, None, |tmp| {
            export(tmp, &repo.canonicalize()?, &index, copy, reserve_bytes)
        }),
        Action::Verify { snapshot, expect } => {
            manifest::verify(&source(&snapshot)?, expect.as_deref())
        }
        Action::Sample { snapshot, output } => {
            let input = source(&snapshot)?;
            publish(&output, Some(&input), |tmp| sample(tmp, &input))
        }
    }
}
fn main() -> Result<()> {
    let start = Instant::now();
    let mut report = run(Args::parse())?;
    report["elapsed_ms"] = serde_json::json!(start.elapsed().as_millis());
    println!("{report}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    static ID: AtomicUsize = AtomicUsize::new(0);
    struct Scratch(PathBuf);
    impl Scratch {
        fn new() -> Self {
            let p = std::env::temp_dir().canonicalize().unwrap().join(format!(
                "cligen-snapshot-test-{}-{}",
                std::process::id(),
                ID.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&p).unwrap();
            Self(p)
        }
    }
    impl Drop for Scratch {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).unwrap();
        }
    }
    #[test]
    fn physical_copies_of_pairs_are_independent() {
        let scratch = Scratch::new();
        let src = scratch.0.join("original");
        let dst = scratch.0.join("copy");
        fs::create_dir(&src).unwrap();
        fs::create_dir(&dst).unwrap();
        let mut jobs = Vec::new();
        for ext in ["json", "parquet"] {
            let name = format!("cell.{ext}");
            fs::write(src.join(&name), ext).unwrap();
            let mut file = Entry::measure(&src, &name).unwrap();
            file.path = format!("data/ghcn.era/{name}");
            jobs.push(migrate::Transfer {
                original: name,
                file,
            });
        }
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(2)
            .build()
            .unwrap();
        pool.install(|| migrate::transfer(&src, &dst, &jobs, true, 0))
            .unwrap();
        fs::write(src.join("cell.json"), "changed").unwrap();
        let entries = jobs.into_iter().map(|j| j.file).collect::<Vec<_>>();
        manifest::validate_payloads(&dst, &entries).unwrap();
        fs::remove_file(dst.join(&entries[0].path)).unwrap();
        let err = manifest::validate_payloads(&dst, &entries)
            .unwrap_err()
            .to_string();
        assert!(
            err.contains("restore 1 file")
                && err.contains("cell.json")
                && !err.contains("cell.parquet")
        );
    }
    #[test]
    fn never_adopt_prior_staging_or_write_inside_source() {
        let scratch = Scratch::new();
        let root = &scratch.0;
        let dest = root.join("out");
        assert!(publish(&dest, Some(root), |_| panic!("unexpected write")).is_err());
        assert!(!root.join("out.partial").exists());
        fs::create_dir(root.join("out.partial")).unwrap();
        assert!(
            publish(&dest, None, |_| panic!(
                "adopted a foreign staging directory"
            ))
            .is_err()
        );
        fs::create_dir(&dest).unwrap();
        assert!(publish(&dest, None, |_| panic!("overwrote an existing destination")).is_err());
    }
    #[test]
    fn undeclared_payloads_are_rejected() {
        let scratch = Scratch::new();
        fs::write(scratch.0.join("snapshot.json"), "{}").unwrap();
        layout::check(&scratch.0, &[], std::iter::empty()).unwrap();
        fs::write(scratch.0.join("rogue.parquet"), "").unwrap();
        assert!(layout::check(&scratch.0, &[], std::iter::empty()).is_err());
    }
    #[cfg(unix)]
    #[test]
    fn linked_parents_are_rejected() {
        let scratch = Scratch::new();
        let p = &scratch.0;
        fs::write(p.join("part"), "values").unwrap();
        std::os::unix::fs::symlink(p, p.join("link")).unwrap();
        assert!(Entry::measure(p, "link/part").is_err());
    }
}
