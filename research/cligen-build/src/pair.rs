//! Serial, local publication. External equivalence is a separate gate.
use crate::{
    Action, Args, available,
    graph::{digest, valid_hash},
    national,
    store::{self, Mapping, Published, Run},
};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::{collections::BTreeMap, fs, path::Path, time::Instant};

const GIB: u64 = 1 << 30;

// Measured payloads plus work, WAL, spill and SNOTEL's intermediate copy.
// Publishing uses the same inode. Never assume copy-on-write savings.
pub(super) fn budget(name: &str) -> u64 {
    if name == "snotel" { 37 * GIB } else { 32 * GIB }
}

fn publication(name: &str, report: &Value) -> Result<(Published, Value)> {
    let mut lineage = BTreeMap::new();
    for stage in report["stages"].as_array().context("stage list")? {
        let key = stage["key"].as_str().context("stage key")?;
        let id = stage["stage"].as_str().context("stage name")?;
        ensure!(
            valid_hash(key) && lineage.insert(id.to_owned(), key.to_owned()).is_none(),
            "invalid stage"
        );
    }
    let terminal = lineage.get("archive").context("missing archive")?.clone();
    let file = &report["candidate"];
    let receipt = json!({"contract":"private-station-release-v1","network":name,
        "snapshot":report["snapshot_id"],"terminal":terminal,"schema":file["schema"],
        "sha256":file["sha256"],"lineage":lineage,"distribution_approved":false});
    let release_id = digest(&receipt);
    Ok((
        Published {
            release_id,
            terminal,
            lineage,
        },
        receipt,
    ))
}

fn check(root: &Path, name: &str, entry: &Published) -> Result<Value> {
    check_dir(&root.join(store::release(entry)), name, entry)
}
fn check_dir(dir: &Path, name: &str, entry: &Published) -> Result<Value> {
    ensure!(
        dir.is_dir() && !dir.is_symlink(),
        "missing or linked {name} release"
    );
    let receipt: Value = store::read_json(&dir.join("receipt.json"))?;
    ensure!(
        digest(&receipt) == entry.release_id
            && receipt["network"] == name
            && receipt["contract"] == "private-station-release-v1"
            && receipt["distribution_approved"] == false
            && receipt["terminal"] == entry.terminal
            && receipt["lineage"] == json!(entry.lineage),
        "invalid {name} release receipt"
    );
    let file = dir.join("climate.duckdb");
    ensure!(
        fs::read_dir(dir)?
            .collect::<std::io::Result<Vec<_>>>()?
            .len()
            == 2
            && file.metadata()?.permissions().readonly()
            && receipt["sha256"] == store::hash_file(&file)?,
        "changed {name} release"
    );
    Ok(receipt)
}

fn stage(
    run: &Run<'_>,
    name: &str,
    entry: &Published,
    receipt: &Value,
    source: &Path,
) -> Result<()> {
    let dest = run.root.join(store::release(entry));
    if !dest.try_exists()? {
        ensure!(
            !dest.is_symlink()
                && source.is_file()
                && !source.is_symlink()
                && source.canonicalize()? == source,
            "invalid publication path"
        );
        let temp = run.dir().join(name);
        fs::create_dir(&temp)?;
        let file = temp.join("climate.duckdb");
        fs::hard_link(source, &file)?;
        let mut mode = file.metadata()?.permissions();
        mode.set_readonly(true);
        fs::set_permissions(&file, mode)?;
        fs::File::open(&file)?.sync_all()?;
        store::write_new(&temp.join("receipt.json"), receipt)?;
        store::sync_dir(&temp)?;
        check_dir(&temp, name, entry)?;
        fs::rename(&temp, &dest)?;
        store::sync_dir(dest.parent().unwrap())?;
    } else {
        check(run.root, name, entry)?;
    }
    Ok(())
}

fn commit(args: &Args, out: &mut Value, old: &Mapping, requested: &[&str]) -> Result<()> {
    let root = &args.store;
    let mut next = old.clone();
    let mut pending = Vec::new();
    for &name in requested {
        let report = &out["results"][name];
        let (entry, receipt) = publication(name, report)?;
        let source = root.join(
            report["candidate"]["path"]
                .as_str()
                .context("candidate path")?,
        );
        if old.get(name) != Some(&entry) {
            ensure!(args.command == Action::Build, "{name} is not current");
            pending.push((name, receipt, source));
        } else {
            check(root, name, &entry)?;
        }
        next.insert(name.to_owned(), entry);
    }
    if !pending.is_empty() {
        for (name, entry) in old {
            if !requested.contains(&name.as_str()) {
                check(root, name, entry)?;
            }
        }
        let run = Run::new(root)?;
        for (name, receipt, source) in pending {
            stage(&run, name, &next[name], &receipt, &source)?;
        }
        run.publish(old, &next)?;
    }
    out["releases"] = json!(next);
    for name in requested {
        out["files"][name] = json!(format!("{}/climate.duckdb", store::release(&next[*name])));
    }
    out["pointer_changed"] = json!(old != &next);
    Ok(())
}

pub(super) fn run(args: &Args, out: &mut Value, code: &mut u8) -> Result<()> {
    let root = &args.store;
    let requested = match args.network.as_deref() {
        Some(name) => vec![name],
        None => vec!["snotel", "ghcn"],
    };
    ensure!(!args.full, "use external audits separately");
    let max_workers = if requested.contains(&"ghcn") { 8 } else { 10 };
    ensure!(
        args.rayon_workers
            .is_none_or(|n| (1..=max_workers).contains(&n)),
        "invalid Rayon count"
    );
    *code = 3;
    for &name in &requested {
        let (kit, program) = if name == "ghcn" {
            (args.ghcn_kit.as_ref().unwrap(), "tools/ghcn-hourly")
        } else {
            (args.snotel_kit.as_ref().unwrap(), "tools/snotel-climate")
        };
        ensure!(
            kit.join(program).is_file() && kit.join("adapter/dispatch.sh").is_file(),
            "wrong or incomplete {name} kit"
        );
    }
    if args.all {
        let duck = |kit: &Option<std::path::PathBuf>| {
            store::hash_file(&kit.as_ref().unwrap().join("tools/duckdb"))
        };
        ensure!(
            duck(&args.ghcn_kit)? == duck(&args.snotel_kit)?,
            "different DuckDB tools"
        );
    }
    *code = 4;
    let _lock = if args.command == Action::Build || args.apply.is_some() {
        Some(store::lock(root)?)
    } else if args.command == Action::Clean {
        Some(crate::cleanup::preview_lock(root)?)
    } else {
        None
    };
    let old = store::current(root)?;
    let free = available(root)?;
    let reserve = args.reserve_bytes.max(10 * GIB);
    let empty =
        !root.join("objects").try_exists()? || fs::read_dir(root.join("objects"))?.next().is_none();
    let peak = if args.all {
        54 * GIB
    } else {
        budget(requested[0])
    };
    out["resources"] = json!({"available_bytes":free,"reserve_bytes":reserve,"cold_bytes":reserve.saturating_add(peak),
        "serial":true,"empty":empty});
    if empty && args.command == Action::Build {
        ensure!(
            free >= reserve.saturating_add(peak),
            "insufficient space for clean build"
        );
    }
    out["results"] = json!({});
    let mut id = None;
    let mut need = 0;
    let mut retained = 0;
    for &name in &requested {
        let started = Instant::now();
        let mut report = json!({"schema_version":1,"command":args.command,"networks":[name],"stages":[],"errors":[],"status":"failed"});
        let result = national::execute(args, name, &mut report, code, id.as_deref());
        report["elapsed_ms"] = json!(started.elapsed().as_millis());
        for stage in report["stages"].as_array().unwrap() {
            let mut row = stage.clone();
            row["network"] = json!(name);
            out["stages"].as_array_mut().unwrap().push(row);
        }
        if result.is_err() {
            out["results"][name] = report;
            return result;
        }
        report["status"] = json!("ok");
        id = Some(report["snapshot_id"].as_str().unwrap().to_owned());
        out["snapshot_id"] = json!(id);
        let local = report["resources"]["required_bytes"].as_u64().unwrap();
        if local > 0 {
            need = need.max(local.saturating_add(retained));
            if name == "snotel" {
                retained = 22 * GIB;
            }
        }
        out["results"][name] = report;
    }
    out["resources"]["required_bytes"] = json!(need);
    out["resources"]["admissible"] = json!(free >= need);
    out["distribution_approved"] = json!(false);
    if args.command == Action::Plan {
        out["releases"] = json!(old);
        *code = 6;
        for name in requested {
            let report = &out["results"][name];
            let state = if report["candidate"].is_null() {
                "pending"
            } else if old.get(name) != Some(&publication(name, report)?.0) {
                "publish"
            } else {
                check(root, name, &old[name])?;
                "current"
            };
            out["publication"][name] = json!(state);
        }
    } else {
        *code = 6;
        if args.command == Action::Clean || args.restore.is_some() {
            for name in &requested {
                let report = &out["results"][name];
                ensure!(
                    old.get(*name) == Some(&publication(name, report)?.0),
                    "maintenance requires the current {name} release"
                );
            }
        }
        commit(args, out, &old, &requested)?;
        if args.command == Action::Clean {
            let mut plan = crate::cleanup::Plan::default();
            let mut excluded = std::collections::BTreeSet::new();
            for (name, p) in &old {
                if !requested.contains(&name.as_str()) {
                    check(root, name, p)?;
                    excluded.extend(p.lineage.values().cloned());
                }
            }
            for row in out["stages"].as_array().unwrap() {
                let key = row["key"].as_str().unwrap();
                if row["stage"] != "archive" && row["state"] == "reuse" && !excluded.contains(key) {
                    plan.add(
                        root,
                        key,
                        "data",
                        row["output"]["bytes"].as_u64().unwrap(),
                        row["output"]["sha256"].as_str().unwrap(),
                    )?;
                }
            }
            plan.finish(args, &old, out)?;
        }
        if let Some(stage) = &args.restore {
            *code = 5;
            national::restore(args, requested[0], stage, out)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;
    use std::os::unix::fs::MetadataExt;

    fn report(root: &Path, tag: &str) -> Result<Value> {
        fs::write(root.join(tag), tag)?;
        let hash = store::hash_file(&root.join(tag))?;
        Ok(
            json!({"snapshot_id":"fixture","stages":[{"stage":"archive","key":hash}],
            "candidate":{"sha256":hash,"schema":"fixture","path":tag}}),
        )
    }

    #[test]
    fn publish_both_or_neither_and_preserve_sibling() -> Result<()> {
        let root = std::env::temp_dir()
            .canonicalize()?
            .join(format!("pair-{}", std::process::id()));
        fs::create_dir(&root)?;
        let mut args = Args::try_parse_from([
            "build-test",
            "build",
            "--all",
            "--store",
            root.to_str().unwrap(),
            "--snapshot",
            "input",
        ])?;
        let both = ["snotel", "ghcn"];
        let mut out = json!({"results":{"snotel":report(&root,"s1")?,"ghcn":report(&root,"g1")?}});
        commit(&args, &mut out, &Mapping::new(), &both)?;
        let first = store::current(&root)?;
        let pointer = root.join("current.json");
        let inode = pointer.metadata()?.ino();
        let runs = || fs::read_dir(root.join("runs")).unwrap().count();
        let count = runs();
        commit(&args, &mut out, &first, &both)?;
        assert_eq!(runs(), count);
        assert_eq!(pointer.metadata()?.ino(), inode);
        assert_eq!(out["pointer_changed"], false);
        out["results"]["snotel"] = report(&root, "s2")?;
        out["results"]["ghcn"] = report(&root, "g2")?;
        fs::remove_file(root.join("g2"))?;
        assert!(commit(&args, &mut out, &first, &both).is_err());
        assert!(store::current(&root)? == first);
        assert_eq!(pointer.metadata()?.ino(), inode);
        for name in both {
            check(&root, name, &first[name])?;
        }
        fs::write(root.join("g2"), "wrong data")?;
        assert!(commit(&args, &mut out, &first, &both).is_err());
        assert_eq!(pointer.metadata()?.ino(), inode);
        fs::remove_file(root.join("g2"))?;
        out["results"]["ghcn"] = report(&root, "g2")?;
        commit(&args, &mut out, &first, &both)?;
        let second = store::current(&root)?;
        assert!(both.iter().all(|name| second[*name] != first[*name]));
        out["results"]["ghcn"] = report(&root, "g3")?;
        commit(&args, &mut out, &second, &["ghcn"])?;
        let third = store::current(&root)?;
        assert!(second["ghcn"] != third["ghcn"] && second["snotel"] == third["snotel"]);
        args.command = Action::Verify;
        commit(&args, &mut out, &third, &both)?;
        let dir = root.join(store::release(&third["ghcn"]));
        let file = dir.join("climate.duckdb");
        assert_eq!(file.metadata()?.ino(), root.join("g3").metadata()?.ino());
        fs::write(dir.join("climate.duckdb.wal"), "uncommitted")?;
        assert!(commit(&args, &mut out, &third, &both).is_err());
        fs::remove_file(dir.join("climate.duckdb.wal"))?;
        fs::remove_file(&file)?;
        fs::write(&file, "damaged")?;
        assert!(commit(&args, &mut out, &third, &both).is_err());
        fs::remove_dir_all(root)?;
        Ok(())
    }
}
