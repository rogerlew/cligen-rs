//! Retire only verified, reproducible payloads under an exclusive store lock.
//! Paths come from validated stage contracts, never from a submitted plan.
use crate::{
    Args, available,
    graph::{digest, valid_hash},
    store::{self, Mapping},
};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::{
    fs::{self, File},
    os::unix::fs::MetadataExt,
    path::{Path, PathBuf},
};

pub fn preview_lock(root: &Path) -> Result<File> {
    let file = File::open(root.join("writer.lock"))?;
    fs2::FileExt::try_lock_shared(&file).context("store already has a writer")?;
    Ok(file)
}

fn marker(dir: &Path) -> Result<Value> {
    Ok(json!({"retired_v1":store::hash_file(&dir.join("receipt.json"))?}))
}
pub fn retired(dir: &Path, payload: &str) -> Result<bool> {
    ensure!(!dir.is_symlink(), "linked object");
    let path = dir.join(payload);
    let flag = dir.join("retired.json");
    ensure!(
        !path.is_symlink() && !flag.is_symlink(),
        "linked payload or retirement marker"
    );
    if !flag.try_exists()? {
        return Ok(false);
    }
    ensure!(
        store::read_json::<Value>(&flag)? == marker(dir)?,
        "retired receipt changed"
    );
    Ok(!path.try_exists()?)
}

fn identity(path: &Path) -> Result<Value> {
    let m = path.symlink_metadata()?;
    ensure!(m.is_dir() || m.is_file(), "link or special file");
    Ok(json!([
        m.dev(),
        m.ino(),
        m.len(),
        m.nlink(),
        m.mtime(),
        m.mtime_nsec(),
        m.ctime(),
        m.ctime_nsec()
    ]))
}

// The content digest was verified by the caller. Bind each constituent inode
// as well, so even replacement with equal bytes requires another preview.
fn members(dir: &Path, part: &str) -> Result<Vec<Value>> {
    let mut pending = vec![PathBuf::from(part)];
    let mut rows = Vec::new();
    while let Some(rel) = pending.pop() {
        let path = dir.join(&rel);
        let m = path.symlink_metadata()?;
        ensure!(path.canonicalize()? == path, "linked path");
        if m.is_dir() {
            ensure!(
                fs::read_dir(&path)?.next().is_some(),
                "empty directory in payload"
            );
            for ent in fs::read_dir(&path)? {
                pending.push(rel.join(ent?.file_name()));
            }
        } else {
            ensure!(m.is_file() && m.nlink() == 1, "linked or shared payload");
            rows.push(json!([rel, identity(&path)?]));
        }
    }
    rows.sort_unstable_by(|a, b| a[0].as_str().cmp(&b[0].as_str()));
    Ok(rows)
}

#[derive(Default)]
pub struct Plan {
    files: Vec<Value>,
    bytes: u64,
}
impl Plan {
    pub fn add(&mut self, root: &Path, key: &str, part: &str, bytes: u64, sha: &str) -> Result<()> {
        ensure!(
            valid_hash(key) && matches!(part, "data" | "part.parquet"),
            "invalid cleanup target"
        );
        let dir = root.join("objects").join(key);
        ensure!(dir.canonicalize()? == dir, "linked object");
        let list = members(&dir, part)?;
        let flag = dir.join("retired.json");
        let prior = flag.try_exists()?.then(|| identity(&flag)).transpose()?;
        ensure!(
            !list.is_empty()
                && list.iter().map(|r| r[1][2].as_u64().unwrap()).sum::<u64>() == bytes,
            "payload size changed"
        );
        self.bytes += bytes;
        self.files.push(
            json!({"path":format!("objects/{key}/{part}"),"key":key,"part":part,
            "bytes":bytes,"sha256":sha,"receipt":marker(&dir)?,"prior_marker":prior,"members":list,
            "reason":"regenerable intermediate of verified release"}),
        );
        Ok(())
    }

    pub fn finish(self, args: &Args, old: &Mapping, out: &mut Value) -> Result<()> {
        let root = &args.store;
        let m = root.metadata()?;
        let id = digest(&json!([
            "intermediates-v1",
            root,
            m.dev(),
            m.ino(),
            args.networks(),
            out["snapshot_id"],
            identity(&root.join("current.json"))?,
            old,
            self.files
        ]));
        let preview = args.apply.is_none();
        out["cleanup"] =
            json!({"plan_id":id,"preview_only":preview,"bytes":self.bytes,"files":self.files});
        let Some(requested) = &args.apply else {
            return Ok(());
        };
        ensure!(requested == &id, "stale or foreign cleanup plan");
        ensure!(
            store::current(root)? == *old,
            "release changed during cleanup"
        );
        let before = available(root)?;
        let mut removed = 0;
        if !self.files.is_empty() {
            let run = store::Run::new(root)?;
            for entry in self.files {
                let key = entry["key"].as_str().unwrap();
                let part = entry["part"].as_str().unwrap();
                let dir = root.join("objects").join(key);
                let list = members(&dir, part)?;
                ensure!(
                    entry["members"] == json!(list) && entry["receipt"] == marker(&dir)?,
                    "payload changed"
                );
                let flag = dir.join("retired.json");
                if flag.try_exists()? {
                    ensure!(
                        store::read_json::<Value>(&flag)? == entry["receipt"],
                        "bad retirement marker"
                    );
                } else {
                    store::write_new(&flag, &entry["receipt"])?;
                    store::sync_dir(&dir)?;
                }
                // Detach one complete payload atomically. Even an interrupted
                // sweep leaves its matching receipt and downstream objects usable.
                let retired = run.dir().join(key);
                fs::create_dir(&retired)?;
                fs::rename(dir.join(part), retired.join(part))?;
                store::sync_dir(&dir)?;
                let mut dirs = std::collections::BTreeSet::new();
                for row in list {
                    let rel = Path::new(row[0].as_str().unwrap());
                    for parent in rel
                        .ancestors()
                        .skip(1)
                        .filter(|p| !p.as_os_str().is_empty())
                    {
                        dirs.insert(parent.to_owned());
                    }
                    let path = retired.join(rel);
                    ensure!(path.canonicalize()? == path, "linked cleanup target");
                    let metadata = path.symlink_metadata()?;
                    ensure!(
                        metadata.nlink() == 1
                            && metadata.ino() == row[1][1].as_u64().unwrap()
                            && metadata.dev() == row[1][0].as_u64().unwrap(),
                        "changed cleanup identity"
                    );
                    fs::remove_file(path)?;
                    removed += 1;
                }
                for sub in dirs.into_iter().rev() {
                    fs::remove_dir(retired.join(sub))?;
                }
                fs::remove_dir(retired)?;
            }
        }
        let after = available(root)?;
        out["cleanup"]["removed_files"] = json!(removed);
        out["cleanup"]["removed_bytes"] = json!(self.bytes);
        out["cleanup"]["volume_free_delta"] = json!(after as i128 - before as i128);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unknown_empty_directory_stops_inventory() -> Result<()> {
        let dir = std::env::temp_dir()
            .canonicalize()?
            .join(format!("cligen-unknown-{}", std::process::id()));
        fs::create_dir_all(dir.join("data/foreign"))?;
        fs::write(dir.join("data/part"), b"a")?;
        assert!(members(&dir, "data").is_err());
        fs::remove_dir_all(dir)?;
        Ok(())
    }
}
