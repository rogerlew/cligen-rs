//! Only this module knows how the pre-B2 research directories were laid out.
use super::*;
use rayon::prelude::*;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

const B0: &str = include_str!(
    "../../../../docs/work-packages/20261230-cligen-build-b0/artifacts/dependencies.json"
);

#[derive(Deserialize)]
pub struct Lock {
    pub snapshot_id: String,
    pub dependencies: Vec<Dependency>,
}
#[derive(Deserialize)]
pub struct Dependency {
    pub id: String,
    pub role: String,
    pub sha256: String,
    pub files: usize,
    pub bytes: u64,
    pub producer: String,
}
pub fn pin() -> Lock {
    let mut pin: Lock = serde_json::from_str(B0).unwrap();
    pin.dependencies
        .retain(|d| matches!(d.role.as_str(), "input" | "decision"));
    pin
}

#[derive(Debug)]
pub struct Transfer {
    pub original: String,
    pub file: Entry,
}

fn portable_name(id: &str, path: &str) -> String {
    let short = path.rsplit_once("/raw/").map_or(path, |(_, s)| s);
    let suffix = match id {
        "ghcn.hourly" => short.strip_prefix("hourly/parquet/").unwrap(),
        "ghcn.catalog" => short.strip_prefix("hourly/").unwrap(),
        "snotel.supplement" => short.strip_prefix("weather/").unwrap(),
        "common.i7" => short.strip_prefix("locked/stage/").unwrap(),
        "snotel.porter" | "ghcn.exceptions" | "common.climate" | "ghcn.clocks" | "ghcn.donors" => {
            path.rsplit('/').next().unwrap()
        }
        _ => short,
    };
    format!("data/{id}/{suffix}")
}

// Verify the exact B0 membership and all names before opening any listed path.
pub fn read_index(file: &Path) -> Result<Vec<Transfer>> {
    let text = fs::read_to_string(file)?;
    let mut selected: BTreeMap<String, Vec<(&str, u64, &str)>> = BTreeMap::new();
    let lock = pin();
    for d in &lock.dependencies {
        selected.insert(d.id.clone(), Vec::new());
    }
    for row in text.lines().skip(1) {
        let mut f = row.split('\t');
        if let Some(list) = selected.get_mut(f.next().unwrap()) {
            let path = f.next().context("missing path")?;
            let size = f.next().context("missing length")?.parse()?;
            let hash = f.next().context("missing digest")?;
            ensure!(f.next().is_none(), "unexpected index field");
            list.push((path, size, hash));
        }
    }
    let mut jobs = Vec::new();
    for d in lock.dependencies {
        let rows = selected.get_mut(&d.id).unwrap();
        rows.sort_unstable();
        let mut hash = Sha256::new();
        for (path, size, digest) in rows.iter() {
            hash.update(format!("{path}\t{size}\t{digest}\n"));
        }
        ensure!(
            format!("{:x}", hash.finalize()) == d.sha256
                && d.files == rows.len()
                && d.bytes == rows.iter().map(|r| r.1).sum::<u64>(),
            "B0 index mismatch: {}",
            d.id
        );
        for &(path, bytes, sha256) in rows.iter() {
            // Ignore only six empty transfer placeholders, never an observation.
            if path.ends_with(".json.zst.new") && bytes == 0 {
                continue;
            }
            jobs.push(Transfer {
                original: path.into(),
                file: Entry {
                    path: portable_name(&d.id, path),
                    bytes,
                    sha256: sha256.into(),
                },
            });
        }
    }
    jobs.sort_unstable_by(|a, b| a.file.path.cmp(&b.file.path));
    ensure!(
        jobs.windows(2).all(|w| w[0].file.path != w[1].file.path),
        "duplicate portable path"
    );
    Ok(jobs)
}

#[cfg(target_os = "macos")]
fn clone_file(from: &Path, to: &Path) -> Result<()> {
    use std::{ffi::CString, os::unix::ffi::OsStrExt};
    let from = CString::new(from.as_os_str().as_bytes())?;
    let to = CString::new(to.as_os_str().as_bytes())?;
    // SAFETY: both strings are NUL-terminated and live throughout clonefile.
    if unsafe { libc::clonefile(from.as_ptr(), to.as_ptr(), 0) } != 0 {
        return Err(std::io::Error::last_os_error())
            .context("APFS clone failed; use --copy on a volume with room");
    }
    Ok(())
}
#[cfg(not(target_os = "macos"))]
fn clone_file(_: &Path, _: &Path) -> Result<()> {
    anyhow::bail!("select --copy for physical copies")
}

pub fn transfer(
    repo: &Path,
    root: &Path,
    jobs: &[Transfer],
    copy: bool,
    reserve: u64,
) -> Result<()> {
    for (i, batch) in jobs.chunks(2048).enumerate() {
        let need = if copy {
            batch.iter().map(|t| t.file.bytes).sum()
        } else {
            0
        };
        ensure!(
            fs2::available_space(root)?.saturating_sub(reserve) > need,
            "disk reserve reached"
        );
        batch.par_iter().try_for_each(|t| -> Result<()> {
            let item = &t.file;
            if item.path.starts_with("data/ghcn.daily/") {
                return Ok(());
            }
            let dst = root.join(&item.path);
            if !dst.try_exists()? {
                let src = repo
                    .join(&t.original)
                    .canonicalize()
                    .with_context(|| t.original.clone())?;
                ensure!(
                    src.starts_with(repo) && src.is_file(),
                    "invalid source {}",
                    t.original
                );
                let parent = dst.parent().unwrap();
                fs::create_dir_all(parent)?;
                ensure!(parent.canonicalize()? == parent, "linked staging directory");
                if copy {
                    let tmp = parent.join(format!(
                        "{}.b2-copying",
                        dst.file_name()
                            .unwrap()
                            .to_str()
                            .context("invalid filename")?
                    ));
                    let mut out = fs::File::create_new(&tmp)?;
                    std::io::copy(&mut fs::File::open(src)?, &mut out)?;
                    out.sync_all()?;
                    fs::rename(tmp, &dst)?;
                } else {
                    clone_file(&src, &dst)?;
                }
            }
            item.check(root)
        })?;
        if i % 10 == 0 {
            eprintln!(
                "verified {} of {} entries",
                i * 2048 + batch.len(),
                jobs.len()
            );
        }
    }
    Ok(())
}
