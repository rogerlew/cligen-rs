//! Opt-in B6 scheduler benchmark. No acquisition or new scientific inference.
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    env, fs,
    os::unix::process::CommandExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{Duration, Instant},
};

fn read(path: impl AsRef<Path>) -> Result<Value> {
    Ok(serde_json::from_slice(&fs::read(path)?)?)
}
fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn inputs(root: &Path, store: &Path) -> Result<Value> {
    let releases = read(store.join("current.json"))?;
    let mut values = json!({});
    for (net, id, series) in [
        ("ghcn", "USW00004141", "ghcn/A"),
        ("ghcn", "USW00004237", "ghcn/B"),
        ("ghcn", "USW00004223", "shared/grid"),
        ("snotel", "1109:WA:SNTL", "snotel/C"),
    ] {
        let release = releases[net]["release_id"]
            .as_str()
            .context("missing release")?;
        ensure!(
            release.len() == 64 && release.bytes().all(|b| b.is_ascii_hexdigit()),
            "bad release"
        );
        let db = store.join("releases").join(release).join("climate.duckdb");
        let sql=format!("SELECT epoch(utc_start)::BIGINT//3600 AS h,round(precip_mm*1000)::INTEGER AS rain,
        round(rh_pct*100)::INTEGER AS rh,temp_c IS NOT NULL AS valid FROM hourly WHERE station='{id}'
        AND utc_start BETWEEN '2024-02-28 23:00' AND '2024-03-01 00:00' ORDER BY utc_start");
        let output =
            Command::new(env::var_os("CLIGEN_BUILD_DUCKDB").unwrap_or_else(|| "duckdb".into()))
                .args([
                    "-readonly",
                    "-no-agent",
                    "-init",
                    "/dev/null",
                    "-bail",
                    "-json",
                ])
                .arg(db)
                .args(["-c", &sql])
                .output()?;
        ensure!(
            output.status.success(),
            "fixture extraction failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let rows: Vec<Value> = serde_json::from_slice(&output.stdout)?;
        ensure!(
            rows.len() == 26
                && rows
                    .iter()
                    .enumerate()
                    .all(|(i, v)| v["h"] == 474767 + i && v["valid"] == true),
            "calendar or temperature support changed"
        );
        for name in ["rain", "rh"] {
            if name == "rh" && !["ghcn/A", "shared/grid"].contains(&series) {
                continue;
            }
            let key = format!("{series}/{name}");
            let mut data: Vec<Value> = rows.iter().map(|r| r[name].clone()).collect();
            ensure!(data.iter().all(Value::is_i64), "incomplete source");
            let gaps: &[usize] = match key.as_str() {
                "ghcn/A/rain" => &[2, 3],
                "ghcn/B/rain" | "snotel/C/rain" => &[3],
                "ghcn/A/rh" => &[0],
                _ => &[],
            };
            for &i in gaps {
                data[i] = Value::Null;
            }
            values[key] = json!(data);
        }
    }
    fs::create_dir(root.join("inputs"))?;
    Ok(values)
}

fn snapshot(root: &Path, values: &Value) -> Result<String> {
    let mut s: Value = serde_json::from_str(include_str!("../fixtures/inputs/snapshot.json"))?;
    for entry in s["inputs"].as_array_mut().unwrap() {
        let data = &values[entry["id"].as_str().unwrap()];
        ensure!(
            data.as_array().is_some_and(|a| a.len() == 26),
            "missing series"
        );
        let bytes = serde_json::to_vec(data)?;
        entry["sha256"] = json!(hash(&bytes));
        entry["bytes"] = json!(bytes.len());
        fs::write(
            root.join("inputs").join(entry["path"].as_str().unwrap()),
            bytes,
        )?;
    }
    let bytes = serde_json::to_vec(&s)?;
    fs::write(root.join("inputs/snapshot.json"), &bytes)?;
    Ok(hash(&bytes))
}

fn command(root: &Path, store: &str, action: &str) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_cligen-build"));
    cmd.current_dir(root).args([
        action,
        "--snapshot",
        "inputs/snapshot.json",
        "--store",
        store,
        "--all",
        "--json",
    ]);
    cmd
}
fn run(mut cmd: Command) -> Result<Value> {
    let result = cmd.output()?;
    ensure!(
        result.status.success(),
        "{} {}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    Ok(serde_json::from_slice(&result.stdout)?)
}

fn built(out: &Value) -> Vec<&str> {
    out["stages"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|s| s["action"] == "rebuilt")
        .map(|s| s["id"].as_str().unwrap())
        .collect()
}

fn rows(root: &Path, out: &Value) -> Result<Vec<Value>> {
    let mut rows = vec![];
    for net in ["ghcn", "snotel"] {
        let db = root
            .join("store")
            .join(out["releases"][net]["path"].as_str().unwrap());
        let data =
            Command::new(env::var_os("CLIGEN_BUILD_DUCKDB").unwrap_or_else(|| "duckdb".into()))
                .args([
                    "-readonly",
                    "-no-agent",
                    "-init",
                    "/dev/null",
                    "-bail",
                    "-json",
                ])
                .arg(db)
                .args(["-c", "FROM hourly ORDER BY series,utc_hour"])
                .output()?;
        ensure!(data.status.success(), "reader failed");
        rows.extend(serde_json::from_slice::<Vec<Value>>(&data.stdout)?);
    }
    ensure!(rows.len() == 104, "unexpected row count");
    Ok(rows)
}
fn metrics(out: &Value) -> Value {
    let steps = out["stages"].as_array().unwrap();
    let sum = |field: &str| steps.iter().filter_map(|s| s[field].as_u64()).sum::<u64>();
    let copies = out["releases"]
        .as_object()
        .unwrap()
        .values()
        .filter_map(|s| s["copied_bytes"].as_u64())
        .sum::<u64>();
    let r = &out["resources"];
    json!({"elapsed_ms":out["elapsed_ms"],"executed":built(out),"input_bytes":sum("input_bytes")+copies,
        "output_bytes":sum("written_bytes")+copies,"hash_read_bytes":r["hashed_bytes"],"workers":r["workers"],
        "parent_peak_rss":r["parent_peak_rss_bytes"],"largest_child_peak_rss":r["largest_child_peak_rss_bytes"],
        "sampled_peak_temp_bytes":r["sampled_peak_temp_bytes"]})
}

fn same(root: &Path, left: &Value, right: &Value) -> Result<()> {
    ensure!(
        left["snapshot_id"] == right["snapshot_id"],
        "snapshot mismatch"
    );
    let mut baseline = json!({"schema":"cligen-build-fixture-v1","snapshot_id":right["snapshot_id"],"networks":{}});
    for net in ["ghcn", "snotel"] {
        for field in ["logical_sha256", "release_id"] {
            ensure!(
                left["releases"][net][field] == right["releases"][net][field],
                "fresh build mismatch"
            );
        }
        baseline["networks"][net] = right["releases"][net]["logical_sha256"].clone();
    }
    fs::write(root.join("baseline.json"), serde_json::to_vec(&baseline)?)?;
    let mut check = command(root, "store", "verify");
    check.args(["--full", "--baseline", "baseline.json"]);
    run(check)?;
    Ok(())
}

fn scratch_bytes(path: &Path) -> u64 {
    match path.symlink_metadata() {
        Ok(m) if m.is_file() => m.len(),
        Ok(m) if m.is_dir() => fs::read_dir(path)
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| scratch_bytes(&entry.path()))
            .sum(),
        _ => 0,
    }
}

fn interrupt(root: &Path) -> Result<Value> {
    let plan = run(command(root, "store", "plan"))?;
    let key = plan["stages"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["id"] == "normalize/shared/grid/rain")
        .unwrap()["key"]
        .as_str()
        .unwrap();
    let committed = root.join("store/objects").join(key);
    ensure!(!committed.exists(), "expected new partition");
    let pointer = root.join("store/current.json");
    let before = fs::read(&pointer)?;
    let runs = root.join("store/runs");
    let prior = fs::read_dir(&runs)?
        .map(|e| e.map(|v| v.path()))
        .collect::<std::io::Result<std::collections::BTreeSet<_>>>()?;
    let mut peak = 0;
    let start = Instant::now();
    let mut child = command(root, "store", "build")
        .args(["--threads", "1"])
        .process_group(0)
        .stdout(Stdio::null())
        .spawn()?;
    loop {
        if committed.exists() {
            break;
        }
        ensure!(
            child.try_wait()?.is_none(),
            "process exited before interruption"
        );
        let current: u64 = fs::read_dir(&runs)?
            .flatten()
            .map(|e| e.path())
            .filter(|p| !prior.contains(p))
            .map(|p| scratch_bytes(&p))
            .sum();
        peak = peak.max(current);
        if start.elapsed() > Duration::from_secs(60) {
            child.kill()?;
            child.wait()?;
            anyhow::bail!("interruption timeout");
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    let pid = child.id() as i32;
    // SAFETY: only the new private process group for this child. Wait for
    // that exact process and collect its resource use even on SIGKILL.
    let mut usage = std::mem::MaybeUninit::<libc::rusage>::uninit();
    let mut status = 0;
    let rss = unsafe {
        ensure!(libc::kill(-pid, libc::SIGKILL) == 0, "kill failed");
        ensure!(
            libc::wait4(pid, &mut status, 0, usage.as_mut_ptr()) == pid,
            "wait failed"
        );
        usage.assume_init().ru_maxrss as u64
    };
    ensure!(
        libc::WIFSIGNALED(status)
            && libc::WTERMSIG(status) == libc::SIGKILL
            && fs::read(pointer)? == before,
        "interruption changed current release"
    );
    let receipt = read(committed.join("receipt.json"))?;
    Ok(
        json!({"elapsed_ms":start.elapsed().as_millis(),"executed":["normalize/shared/grid/rain"],"signal":"SIGKILL",
        "parent_peak_rss":rss*if cfg!(target_os="macos"){1}else{1024},
        "input_bytes":receipt["material"]["inputs"][0]["bytes"],"output_bytes":receipt["bytes"],
        "sampled_peak_temp_bytes":peak,"committed_temp_lower_bound":receipt["bytes"],"pointer_unchanged":true}),
    )
}

#[test]
#[ignore = "requires the two read-only B5 releases and new scratch"]
fn incremental() -> Result<()> {
    let source = PathBuf::from(env::var("B6_RELEASES")?).canonicalize()?;
    let dir = PathBuf::from(env::var("B6_SCRATCH")?);
    fs::create_dir(&dir)?;
    let root = dir.canonicalize()?;
    let original = inputs(&root, &source)?;
    let mut results = json!({"source":read(source.join("current.json"))?.as_object().unwrap().iter().map(|(k,v)|(k.clone(),v["release_id"].clone())).collect::<serde_json::Map<_,_>>()});
    results["fixture_sha256"] = json!(snapshot(&root, &original)?);
    ensure!(
        results["fixture_sha256"]
            == "c0da55b263cbbb7d2102855f3b7b8c725cc3015c18ad4fdaa2ceb03a0c3b6a3c",
        "B5 fixture identity changed"
    );
    let cold = run(command(&root, "store", "build"))?;
    let initial = rows(&root, &cold)?;
    let warm = run(command(&root, "store", "build"))?;
    assert_eq!(built(&cold).len(), 12);
    assert!(built(&warm).is_empty());
    assert_eq!(metrics(&warm)["output_bytes"], 0);
    same(&root, &warm, &cold)?;
    results["cold"] = metrics(&cold);
    results["noop"] = metrics(&warm);
    for (case, series, hour, expected) in [
        ("local", "ghcn/A/rh", 1, 3),
        ("donor", "ghcn/B/rain", 2, 4),
        ("grid", "shared/grid/rain", 3, 6),
        ("interruption", "shared/grid/rain", 3, 5),
    ] {
        let mut changed = original.clone();
        let increment = if case == "interruption" { 2 } else { 1 };
        changed[series][hour] = json!(changed[series][hour].as_i64().unwrap() + increment);
        snapshot(&root, &changed)?;
        if case == "interruption" {
            results["killed"] = interrupt(&root)?;
        }
        let delta = run(command(&root, "store", "build"))?;
        let fresh = run(command(&root, case, "build"))?;
        assert_eq!(built(&fresh).len(), 12);
        assert_eq!(built(&delta).len(), expected);
        assert_eq!(
            delta["releases"]["snotel"]["action"] == "reuse",
            case == "local" || case == "donor"
        );
        if case != "local" {
            for id in ["fill/ghcn/A/rain", "fill/ghcn/B/rain"] {
                assert!(built(&delta).contains(&id));
            }
        }
        same(&root, &delta, &fresh)?;
        let current = rows(&root, &delta)?;
        let mut affected = vec![];
        for (old, new) in initial.iter().zip(current) {
            if *old != new {
                let mut correct = old.clone();
                correct["value"] = changed[series][hour].clone();
                assert_eq!(new, correct);
                assert_eq!(new["origin"], series);
                assert_eq!(new["utc_hour"], 474767 + hour);
                affected.push(new["series"].clone());
            }
        }
        let expected_rows = match case {
            "local" => json!(["ghcn/A/rh"]),
            "donor" => json!(["ghcn/A/rain", "ghcn/B/rain"]),
            _ => json!(["ghcn/A/rain", "ghcn/B/rain", "snotel/C/rain"]),
        };
        assert_eq!(json!(affected), expected_rows);
        results[case] = json!({"incremental":metrics(&delta),"fresh":metrics(&fresh),"equivalent":true,"changed_rows":affected});
        snapshot(&root, &original)?;
        assert!(built(&run(command(&root, "store", "build"))?).is_empty());
    }
    let n = cold["stages"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["id"] == "fill/ghcn/A/rain")
        .unwrap();
    let path = root
        .join("store/objects")
        .join(n["key"].as_str().unwrap())
        .join("part.parquet");
    fs::rename(&path, root.join("lost.parquet"))?;
    let repaired = run(command(&root, "store", "build"))?;
    assert_eq!(built(&repaired), ["fill/ghcn/A/rain"]);
    same(&root, &repaired, &cold)?;
    results["loss"] = metrics(&repaired);
    let mut clean = command(&root, "store", "clean");
    clean.arg("--intermediates");
    let preview = run(clean)?;
    let mut apply = command(&root, "store", "clean");
    apply.args([
        "--intermediates",
        "--apply",
        preview["cleanup"]["plan_id"].as_str().unwrap(),
    ]);
    let removed = run(apply)?;
    let after = run(command(&root, "store", "build"))?;
    assert!(built(&after).is_empty());
    same(&root, &after, &cold)?;
    results["retired_bytes"] = removed["cleanup"]["removed_bytes"].clone();
    results["after_prune"] = metrics(&after);
    fs::write(
        root.join("measurements.json"),
        serde_json::to_vec_pretty(&results)?,
    )?;
    Ok(())
}
