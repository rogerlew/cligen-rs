//! Plan from declared keys under the writer lock. No filesystem search for inputs.
use crate::{
    Action, Args, available, error, fixture,
    graph::*,
    store::{self, Mapping, Run},
};
use anyhow::{Result, bail, ensure};
use rayon::prelude::*;
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    process::Command,
    time::Instant,
};

const MEMORY_PER_WORKER: u64 = 128 * MIB;
const SCRATCH_PER_WORKER: u64 = 8 * MIB;
fn pool_size(args: &Args) -> usize {
    let cpus = std::thread::available_parallelism().map_or(1, usize::from);
    args.threads
        .unwrap_or(cpus)
        .min(cpus)
        .min((args.memory_bytes / MEMORY_PER_WORKER) as usize)
        .min((args.scratch_bytes / SCRATCH_PER_WORKER) as usize)
}
struct Plan {
    work: Vec<usize>,
    expected: Mapping,
    additional: u64,
    workers: usize,
}

fn plan(args: &Args, g: &Graph, old: &Mapping, report: &mut Value) -> Result<Plan> {
    let mut expected = Mapping::new();
    let mut stack = vec![];
    let mut additional = 0;
    let mut work = Vec::new();
    let mut peak = 0;
    let mut limiting = None;
    for (i, n) in g.releases() {
        let p = store::publication(g, i);
        let dir = store::release(&p);
        let good = store::check(&args.store, &dir, n).is_ok();
        let action = if !good {
            "publish"
        } else if old.get(&n.part) == Some(&p) {
            "reuse"
        } else {
            "activate"
        };
        report["releases"][&n.part] = json!({
            "release_id": p.release_id, "path": store::data(&dir,n),
            "action": action, "estimated_write_bytes": if good {0} else {n.stage.budget()}
        });
        if !good {
            stack.push(i);
            additional += n.stage.budget();
        }
        expected.insert(n.part.clone(), p);
    }
    let mut invalid = BTreeMap::new();
    let mut sizes = vec![0; g.nodes.len()];
    for (i, n) in g.nodes.iter().enumerate() {
        let dir = store::object(n);
        match store::check(&args.store, &dir, n) {
            Ok(r) => sizes[i] = r.bytes,
            Err(e) => {
                let reason = if crate::cleanup::retired(&args.store.join(&dir), n.stage.file())? {
                    "retired intermediate".into()
                } else if args.store.join(&dir).try_exists()? {
                    // Damaged receipt or bytes. Repair present but invalid objects even if a later stage survived.
                    stack.push(i);
                    format!("repair: {e:#}")
                } else if old.values().any(|p| p.lineage.get(&n.id) == Some(&n.key)) {
                    "object absent".into()
                } else if old.values().any(|p| p.lineage.contains_key(&n.id)) {
                    let deps = n
                        .parents
                        .iter()
                        .map(|&j| &g.nodes[j])
                        .filter(|d| !old.values().any(|p| p.lineage.get(&d.id) == Some(&d.key)))
                        .map(|d| d.id.as_str())
                        .collect::<Vec<_>>();
                    if n.stage == Stage::Normalize {
                        format!("source or policy changed: {}", n.part)
                    } else if deps.is_empty() {
                        "dependency set, order or implementation changed".into()
                    } else {
                        format!("changed parents: {}", deps.join(", "))
                    }
                } else {
                    "new partition".into()
                };
                invalid.insert(i, reason);
            }
        }
    }
    // A valid downstream result can be reused after pruning its inputs.
    let mut required = BTreeSet::new();
    while let Some(i) = stack.pop() {
        if invalid.contains_key(&i) && required.insert(i) {
            stack.extend(&g.nodes[i].parents);
        }
    }
    let mut stages = vec![];
    for (i, n) in g.nodes.iter().enumerate() {
        let (action, reason, write) = if required.contains(&i) {
            work.push(i);
            let amount = n.stage.budget();
            additional += amount;
            if amount >= peak {
                peak = amount;
                limiting = Some(&n.id);
            }
            sizes[i] = amount;
            ("build", invalid[&i].as_str(), amount)
        } else if invalid.contains_key(&i) {
            ("skip", "verified descendant already available", 0)
        } else {
            ("reuse", "matching receipt and file digest", 0)
        };
        let read = if write == 0 {
            0
        } else {
            n.parents.iter().map(|&j| sizes[j]).sum::<u64>()
                + n.material["inputs"][0]["bytes"].as_u64().unwrap_or(0)
        };
        stages.push(json!({
            "id": n.id, "stage": n.stage, "partition": n.part, "key": n.key,
            "action": action, "reason": reason, "inputs": n.material["inputs"],
            "dependencies": n.material["parents"], "estimated_read_bytes": read,
            "estimated_write_bytes": write
        }));
    }
    let free = available(&args.store)?;
    let width = [Stage::Normalize, Stage::Fill, Stage::Assemble]
        .map(|s| work.iter().filter(|&&i| g.nodes[i].stage == s).count())
        .into_iter()
        .max()
        .unwrap_or(0)
        .max(usize::from(additional > 0));
    let disk_workers = free
        .saturating_sub(args.reserve_bytes)
        .saturating_sub(additional)
        / SCRATCH_PER_WORKER;
    let workers = pool_size(args).min(width).min(disk_workers as usize);
    let peak_bytes =
        additional + SCRATCH_PER_WORKER * workers.max(usize::from(additional > 0)) as u64;
    if additional > 0 && limiting.is_none() {
        limiting = g
            .releases()
            .find(|(_, n)| report["releases"][&n.part]["action"] == "publish")
            .map(|(_, n)| &n.id);
    }
    report["stages"] = json!(stages);
    report["resources"] = json!({
        "free_bytes": free, "estimated_peak_additional_bytes": peak_bytes,
        "reserve_bytes": args.reserve_bytes, "memory_bytes": args.memory_bytes,
        "scratch_bytes": args.scratch_bytes, "worker_limit": pool_size(args),
        "workers": workers, "limiting_stage": limiting, "planned_partitions": work.len(),
        "admissible": (additional==0||workers>0) && free.saturating_sub(peak_bytes)>=args.reserve_bytes
    });
    Ok(Plan {
        work,
        expected,
        additional,
        workers,
    })
}

fn admission(args: &Args, bytes: u64) -> Result<()> {
    let free = available(&args.store)?;
    ensure!(
        args.reserve_bytes
            .checked_add(bytes)
            .is_some_and(|need| free >= need),
        "insufficient space for {} bytes and {} reserve",
        bytes,
        args.reserve_bytes
    );
    Ok(())
}
fn execute(
    args: &Args,
    g: &Graph,
    p: &Plan,
    inputs: &fixture::Data,
    run: &Run,
    report: &mut Value,
    code: &mut u8,
) -> Result<()> {
    *code = 4;
    admission(args, p.additional + SCRATCH_PER_WORKER * p.workers as u64)?;
    if p.work.is_empty() {
        return Ok(());
    }
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(p.workers)
        .build()?;
    for stage in [Stage::Normalize, Stage::Fill, Stage::Assemble] {
        let level = p
            .work
            .iter()
            .copied()
            .filter(|&i| g.nodes[i].stage == stage)
            .collect::<Vec<_>>();
        for batch in level.chunks(p.workers) {
            *code = 4;
            admission(
                args,
                (stage.budget() + SCRATCH_PER_WORKER) * batch.len() as u64,
            )?;
            *code = 5;
            let outcomes = pool.install(|| {
                batch
                    .par_iter()
                    .map(|&i| {
                        let start = Instant::now();
                        let result = run.execute(g, &g.nodes[i], inputs);
                        (i, start.elapsed().as_millis(), result)
                    })
                    .collect::<Vec<_>>()
            });
            let mut failed = false;
            for (i, ms, result) in outcomes {
                let step = &mut report["stages"][i];
                step["elapsed_ms"] = json!(ms);
                if let Err(e) = result {
                    step["action"] = json!("failed");
                    error(report, 5, &g.nodes[i].id, format!("{e:#}"));
                    failed = true;
                } else {
                    step["action"] = json!("rebuilt");
                    let r = store::check(&args.store, &store::object(&g.nodes[i]), &g.nodes[i])?;
                    step["written_bytes"] = json!(r.bytes);
                    let n = &g.nodes[i];
                    let mut bytes = n.material["inputs"][0]["bytes"].as_u64().unwrap_or(0);
                    for &j in &n.parents {
                        let parent = &g.nodes[j];
                        bytes += args
                            .store
                            .join(store::data(&store::object(parent), parent))
                            .metadata()?
                            .len();
                    }
                    step["input_bytes"] = json!(bytes);
                }
            }
            if failed {
                bail!("stage failed");
            }
        }
    }
    Ok(())
}

fn publish(
    args: &Args,
    g: &Graph,
    p: &Plan,
    run: &Run,
    old: &Mapping,
    report: &mut Value,
    code: &mut u8,
) -> Result<()> {
    let mut next = old.clone();
    for (_, n) in g.releases() {
        let published = &p.expected[&n.part];
        *code = 4;
        if report["releases"][&n.part]["action"] == "publish" {
            admission(args, n.stage.budget() + SCRATCH_PER_WORKER)?;
            *code = 5;
            run.stage_release(g, n, published)?;
            report["releases"][&n.part]["copied_bytes"] = json!(
                args.store
                    .join(store::data(&store::release(published), n))
                    .metadata()?
                    .len()
            );
        }
        *code = 5;
        let receipt = store::check(&args.store, &store::release(published), n)?;
        report["releases"][&n.part]["logical_sha256"] = json!(receipt.stats.logical_sha256);
        next.insert(n.part.clone(), published.clone());
    }
    run.publish(old, &next)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Baseline {
    schema: String,
    snapshot_id: String,
    networks: BTreeMap<String, String>,
}
fn verify(args: &Args, g: &Graph, old: &Mapping, report: &mut Value) -> Result<()> {
    let baseline = if let Some(path) = &args.baseline {
        ensure!(
            !path.canonicalize()?.starts_with(&args.store),
            "baseline must be outside store"
        );
        let b: Baseline = store::read_json(path)?;
        ensure!(
            b.schema == CONTRACT && report["snapshot_id"] == b.snapshot_id,
            "wrong baseline identity"
        );
        Some(b)
    } else {
        None
    };
    for (i, n) in g.releases() {
        let published = store::publication(g, i);
        ensure!(
            old.get(&n.part) == Some(&published),
            "{}: no matching current release",
            n.part
        );
        let dir = store::release(&published);
        let receipt = store::check(&args.store, &dir, n)?;
        let path = store::data(&dir, n);
        let stats = fixture::inspect(&args.store, g, n, &path)?;
        ensure!(
            stats == receipt.stats,
            "{}: release receipt differs",
            n.part
        );
        if let Some(b) = &baseline {
            ensure!(
                b.networks.get(&n.part) == Some(&stats.logical_sha256),
                "{}: baseline differs",
                n.part
            );
        }
        report["releases"][&n.part] = json!({"action":"verified","release_id":published.release_id,"path":path,"stats":stats});
    }
    Ok(())
}

fn preview(args: &Args, g: &Graph, old: &Mapping, report: &mut Value) -> Result<()> {
    let mut plan = crate::cleanup::Plan::default();
    let selected = args.networks();
    let mut retain = BTreeSet::new();
    for (net, p) in old {
        if !selected.contains(net) {
            retain.extend(p.lineage.values().cloned());
        }
    }
    for (i, n) in g.releases() {
        let p = store::publication(g, i);
        ensure!(
            old.get(&n.part) == Some(&p),
            "{}: build and verify before preview",
            n.part
        );
        store::check(&args.store, &store::release(&p), n)?;
    }
    for n in &g.nodes {
        if n.stage == Stage::Assemble || retain.contains(&n.key) {
            continue;
        }
        let dir = store::object(n);
        let folder = args.store.join(&dir);
        ensure!(!folder.is_symlink(), "linked object");
        if !folder.try_exists()? || crate::cleanup::retired(&folder, n.stage.file())? {
            continue;
        }
        let r = store::check(&args.store, &dir, n)?;
        plan.add(&args.store, &n.key, n.stage.file(), r.bytes, &r.sha256)?;
    }
    plan.finish(args, old, report)
}

fn git(args: &[&str]) -> Option<String> {
    let out = Command::new("git").args(args).output().ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}
fn finish(report: &mut Value) {
    let steps = report["stages"].as_array_mut().unwrap();
    for s in steps.iter_mut() {
        if s["action"] == "build" {
            s["action"] = json!("blocked");
        }
    }
    let mut counts = BTreeMap::<String, usize>::new();
    for step in steps {
        *counts
            .entry(step["action"].as_str().unwrap().into())
            .or_default() += 1;
    }
    report["counts"] = json!(counts);
}
pub fn run(args: &Args, report: &mut Value, code: &mut u8) -> Result<()> {
    let snapshot = Snapshot::load(&args.snapshot)?;
    report["snapshot_id"] = json!(snapshot.id());
    let g = snapshot.graph(&args.networks())?;
    *code = 4;
    let _guard = if args.command == Action::Build || args.apply.is_some() {
        Some(store::lock(&args.store)?)
    } else if args.command == Action::Clean {
        Some(crate::cleanup::preview_lock(&args.store)?)
    } else {
        None
    };
    *code = 6;
    let old = store::current(&args.store)?;
    if _guard.is_some() {
        *code = 2;
        ensure!(
            Snapshot::load(&args.snapshot)?.id() == snapshot.id(),
            "manifest changed while acquiring lock"
        );
    }
    let mut inputs = fixture::Data::new();
    if args.command != Action::Verify || args.full {
        *code = 3;
        for f in &snapshot.inputs {
            if !args.full
                && !g
                    .nodes
                    .iter()
                    .any(|n| n.stage == Stage::Normalize && n.part == f.id)
            {
                continue;
            }
            match fixture::input(args.snapshot.parent().unwrap(), f) {
                Ok(v) => {
                    inputs.insert(f.id.clone(), v);
                }
                Err(e) => error(report, 3, &f.id, format!("expected {}: {e:#}", f.sha256)),
            }
        }
        if !report["errors"].as_array().unwrap().is_empty() {
            bail!("invalid inputs");
        }
    }
    match args.command {
        Action::Verify => {
            *code = 6;
            fixture::tool()?;
            verify(args, &g, &old, report)
        }
        Action::Clean => {
            *code = 6;
            let live = snapshot.graph(&old.keys().cloned().collect::<Vec<_>>())?;
            for (i, n) in live.releases() {
                let p = store::publication(&live, i);
                ensure!(old.get(&n.part) == Some(&p), "unverified live lineage");
                store::check(&args.store, &store::release(&p), n)?;
            }
            verify(args, &g, &old, report)?;
            preview(args, &g, &old, report)
        }
        Action::Plan | Action::Build => {
            *code = 4;
            let p = plan(args, &g, &old, report)?;
            if args.command == Action::Plan {
                return Ok(());
            }
            *code = 5;
            let exe_hash = store::hash_file(&std::env::current_exe()?)?;
            let run = Run::new(&args.store)?;
            let mut paths = vec![run.dir()];
            for &i in &p.work {
                paths.push(args.store.join(store::object(&g.nodes[i])));
            }
            for (net, published) in &p.expected {
                if report["releases"][net]["action"] == "publish" {
                    paths.push(args.store.join(store::release(published)));
                }
            }
            let monitor = crate::telemetry::Monitor::start(paths);
            report["run_id"] = json!(run.id);
            let start = Instant::now();
            let outcome = (|| {
                if p.additional > 0 {
                    *code = 4;
                    ensure!(p.workers > 0, "cannot admit a worker under current limits");
                    *code = 5;
                    report["duckdb"] = json!(fixture::tool()?);
                }
                execute(args, &g, &p, &inputs, &run, report, code)?;
                publish(args, &g, &p, &run, &old, report, code)
            })();
            monitor.record(report);
            finish(report);
            report["status"] = json!(if outcome.is_ok() { "ok" } else { "failed" });
            report["elapsed_ms"] = json!(start.elapsed().as_millis());
            let provenance = json!({
                "report":report, "error":outcome.as_ref().err().map(|e|format!("{e:#}")),
                "revision":git(&["rev-parse","HEAD"]),
                "changes":git(&["status","--porcelain","--untracked-files=normal"]),
                "compiler":env!("COMPILER"), "platform":[std::env::consts::OS,std::env::consts::ARCH],
                "executable_sha256":exe_hash, "rng":null
            });
            if let Err(e) = store::write_new(&run.dir().join("run.json"), &provenance)
                .and_then(|_| store::sync_dir(&run.dir()))
            {
                report["warnings"] = json!([format!("could not persist run log: {e:#}")]);
            }
            outcome
        }
    }
}
