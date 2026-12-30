//! Black-box checks on small, disposable copies of the synthetic input.
use fs2::FileExt;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicUsize, Ordering},
};

static ID: AtomicUsize = AtomicUsize::new(0);
struct Case {
    dir: PathBuf,
}
fn read(path: impl AsRef<Path>) -> Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}
fn save(path: impl AsRef<Path>, v: &Value) {
    fs::write(path, serde_json::to_vec(v).unwrap()).unwrap();
}
impl Case {
    fn new() -> Self {
        let dir = std::env::temp_dir().canonicalize().unwrap().join(format!(
            "cligen-b1-{}-{}",
            std::process::id(),
            ID.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&dir).unwrap();
        fs::create_dir(dir.join("inputs")).unwrap();
        for entry in fs::read_dir("fixtures/inputs").unwrap() {
            let e = entry.unwrap();
            fs::copy(e.path(), dir.join("inputs").join(e.file_name())).unwrap();
        }
        fs::copy("fixtures/baseline.json", dir.join("baseline.json")).unwrap();
        Self { dir }
    }
    fn file(&self, path: &str) -> PathBuf {
        self.dir.join(path)
    }
    fn command(&self, args: &str) -> Command {
        let mut c = Command::new(env!("CARGO_BIN_EXE_cligen-build"));
        c.current_dir(&self.dir)
            .args(args.split_whitespace())
            .args([
                "--snapshot",
                "inputs/snapshot.json",
                "--store",
                "store",
                "--json",
            ]);
        if !args.contains("--network") {
            c.arg("--all");
        }
        c
    }
    fn run(&self, args: &str, code: i32) -> Value {
        check(self.command(args), code)
    }
    fn mutate(&self, id: &str, idx: usize, val: Value) {
        let file = self.file("inputs/snapshot.json");
        let mut s = read(&file);
        let entry = s["inputs"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|f| f["id"] == id)
            .unwrap();
        let p = self.file("inputs").join(entry["path"].as_str().unwrap());
        let mut v = read(&p);
        v[idx] = val;
        let bytes = serde_json::to_vec(&v).unwrap();
        entry["bytes"] = json!(bytes.len());
        entry["sha256"] = json!(format!("{:x}", Sha256::digest(&bytes)));
        fs::write(p, bytes).unwrap();
        save(file, &s)
    }
    fn current(&self) -> Value {
        read(self.file("store/current.json"))
    }
    fn rebuild(&self, expected: &[&str]) -> Value {
        let r = self.run("build", 0);
        let changed: Vec<_> = r["stages"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|s| s["action"] == "rebuilt")
            .map(|s| s["id"].as_str().unwrap())
            .collect();
        assert_eq!(changed, expected);
        r
    }
}
impl Drop for Case {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.dir).unwrap();
    }
}
fn check(mut cmd: Command, expected: i32) -> Value {
    let out = cmd.output().unwrap();
    assert_eq!(
        out.status.code(),
        Some(expected),
        "{cmd:?} {} {}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["status"], if expected == 0 { "ok" } else { "failed" });
    v
}
fn stamps(root: &Path) -> Vec<(PathBuf, std::time::SystemTime)> {
    let mut all = Vec::new();
    for entry in fs::read_dir(root).unwrap() {
        let p = entry.unwrap().path();
        if p.is_dir() {
            all.extend(stamps(&p));
        } else {
            all.push((p.clone(), fs::metadata(p).unwrap().modified().unwrap()));
        }
    }
    all.sort();
    all
}
#[test]
fn cold_warm_verify_and_preview() {
    let c = Case::new();
    let plan = c.run("plan", 0);
    assert_eq!(plan["resources"]["planned_partitions"], 12);
    assert!(!c.file("store").exists());
    let cold = c.run("build --threads 1", 0);
    assert_eq!(cold["counts"]["rebuilt"], 12);
    let pub_files = || {
        ["store/current.json", "store/objects", "store/releases"].map(|name| {
            let p = c.file(name);
            if p.is_file() {
                vec![(p.clone(), p.metadata().unwrap().modified().unwrap())]
            } else {
                stamps(&p)
            }
        })
    };
    let before = pub_files();
    assert_eq!(c.run("plan", 0)["resources"]["planned_partitions"], 0);
    c.rebuild(&[]);
    assert_eq!(before, pub_files());
    let store = stamps(&c.file("store"));
    let verify = c.run("verify --full --baseline baseline.json", 0);
    assert_eq!(verify["releases"]["ghcn"]["stats"]["rows"], 78);
    assert_eq!(verify["releases"]["ghcn"]["stats"]["filled"], 4);
    assert_eq!(verify["releases"]["snotel"]["stats"]["rows"], 26);
    assert_eq!(
        c.run("clean --intermediates", 0)["cleanup"]["files"]
            .as_array()
            .unwrap()
            .len(),
        10
    );
    assert_eq!(
        c.run("clean --network snotel --intermediates", 0)["cleanup"]["files"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    c.run("clean --intermediates --apply bad", 2);
    let baseline = c.file("baseline.json");
    let mut wrong = read(&baseline);
    wrong["networks"]["ghcn"] = json!("bad");
    save(baseline, &wrong);
    c.run("verify --full --baseline baseline.json", 6);
    assert_eq!(store, stamps(&c.file("store")));
}
#[test]
fn transitive_invalidation_and_isolated_networks() {
    let c = Case::new();
    c.run("build", 0);
    let first = c.current();
    c.mutate("ghcn/A/rh", 1, json!(57));
    c.rebuild(&["normalize/ghcn/A/rh", "fill/ghcn/A/rh", "assemble/ghcn"]);
    assert_eq!(first["snotel"], c.current()["snotel"]);
    c.mutate("ghcn/B/rain", 2, json!(99));
    c.rebuild(&[
        "normalize/ghcn/B/rain",
        "fill/ghcn/A/rain",
        "fill/ghcn/B/rain",
        "assemble/ghcn",
    ]);
    c.mutate("shared/grid/rain", 3, json!(37));
    c.rebuild(&[
        "normalize/shared/grid/rain",
        "fill/ghcn/A/rain",
        "fill/ghcn/B/rain",
        "fill/snotel/C/rain",
        "assemble/ghcn",
        "assemble/snotel",
    ]);
    let m = c.current();
    c.mutate("ghcn/A/rh", 2, json!(12));
    c.run("build --network ghcn", 0);
    assert_eq!(m["snotel"], c.current()["snotel"]);
    c.run("verify", 0);
    let manifest = c.file("inputs/snapshot.json");
    let mut s = read(&manifest);
    s["targets"][0]["fallbacks"]
        .as_array_mut()
        .unwrap()
        .reverse();
    save(manifest, &s);
    c.rebuild(&["fill/ghcn/A/rain", "assemble/ghcn"]);
}
#[test]
fn damage_and_recovery() {
    let c = Case::new();
    let built = c.run("build", 0);
    let key = built["stages"][0]["key"].as_str().unwrap();
    let obj = c.file(&format!("store/objects/{key}"));
    fs::write(obj.join("part.parquet"), "bad").unwrap();
    c.rebuild(&["normalize/ghcn/A/rain"]);
    fs::write(obj.join("receipt.json"), "{}").unwrap();
    c.rebuild(&["normalize/ghcn/A/rain"]);
    let release = c
        .file("store")
        .join(built["releases"]["ghcn"]["path"].as_str().unwrap());
    fs::write(release, "broken").unwrap();
    assert_eq!(
        c.run("plan --memory-bytes 1", 0)["resources"]["admissible"],
        false
    );
    c.run("build --memory-bytes 1", 4);
    c.run("build --scratch-bytes 1", 4);
    c.run("verify", 6);
    c.rebuild(&[]);
    c.run("verify --full --baseline baseline.json", 0);
    fs::remove_dir_all(&obj).unwrap();
    c.rebuild(&[]);
    let old = c.current();
    c.mutate("shared/grid/rain", 3, Value::Null);
    c.run("build", 5);
    assert_eq!(c.current(), old);
}
#[cfg(debug_assertions)]
#[test]
fn commit_boundaries_and_atomic_pair() {
    let c = Case::new();
    c.run("build", 0);
    let old = c.current();
    c.mutate("shared/grid/rain", 3, json!(91));
    for point in [
        "before:normalize/shared/grid/rain",
        "after:normalize/shared/grid/rain",
        "publish:current",
    ] {
        let mut cmd = c.command("build --threads 1");
        cmd.env("CLIGEN_BUILD_TEST_FAULT", point);
        check(cmd, 5);
        assert_eq!(old, c.current());
        let planned = c.run("plan", 0);
        assert_eq!(
            planned["resources"]["planned_partitions"],
            if point.starts_with("before") {
                6
            } else if point.starts_with("after") {
                5
            } else {
                0
            }
        );
    }
    c.rebuild(&[]);
    assert_ne!(old, c.current());
    c.run("verify", 0);
}
#[test]
fn bad_inputs_locks_and_limits() {
    let c = Case::new();
    c.run("build --scratch-bytes 1", 4);
    c.run("build --memory-bytes 1", 4);
    c.run("build --reserve-bytes 18446744073709551615", 4);
    assert!(!c.file("store/current.json").exists());
    let lock = fs::File::open(c.file("store/writer.lock")).unwrap();
    FileExt::try_lock_exclusive(&lock).unwrap();
    c.run("build", 4);
    drop(lock);
    c.run("plan --threads 0", 2);
    let p = c.file("inputs/snapshot.json");
    let valid = read(&p);
    for bad in ["/absolute", "../escape", "nested/../input"] {
        let mut m = valid.clone();
        m["inputs"][0]["path"] = json!(bad);
        save(&p, &m);
        c.run("plan", 2);
    }
    let mut m = valid.clone();
    m["inputs"][1]["id"] = m["inputs"][0]["id"].clone();
    save(&p, &m);
    c.run("plan", 2);
    m = valid.clone();
    m["targets"][0]["fallbacks"] = json!(["missing"]);
    save(&p, &m);
    c.run("plan", 2);
    save(&p, &valid);
    fs::remove_file(c.file("inputs/ghcn-A-rh.json")).unwrap();
    fs::write(c.file("inputs/ghcn-A-rain.json"), "bad").unwrap();
    assert_eq!(c.run("build", 3)["errors"].as_array().unwrap().len(), 2);
    c.run("build --network snotel", 0);
    c.run("verify --network snotel", 0);
    c.run("verify --network snotel --full --baseline baseline.json", 3);
}
#[cfg(unix)]
#[test]
fn linked_inputs_and_managed_directories_fail_closed() {
    use std::os::unix::fs::symlink;
    let c = Case::new();
    let p = c.file("inputs/ghcn-A-rain.json");
    let outside = c.file("outside");
    fs::rename(&p, &outside).unwrap();
    symlink(&outside, &p).unwrap();
    c.run("plan", 3);
    fs::create_dir(c.file("store")).unwrap();
    symlink(c.file("inputs"), c.file("store/objects")).unwrap();
    c.run("build", 2);
}

#[test]
fn schema_is_checked_even_with_consistent_byte_hashes() {
    let c = Case::new();
    let built = c.run("build --network snotel", 0);
    let release = c
        .file("store")
        .join(built["releases"]["snotel"]["path"].as_str().unwrap());
    let db = std::env::var_os("CLIGEN_BUILD_DUCKDB").unwrap_or_else(|| "duckdb".into());
    assert!(
        Command::new(db)
            .args(["-no-agent", "-init", "/dev/null", "-bail"])
            .arg(&release)
            .arg("ALTER TABLE hourly ALTER COLUMN value SET DATA TYPE BIGINT; CHECKPOINT")
            .status()
            .unwrap()
            .success()
    );
    let folder = release.parent().unwrap();
    let path = folder.join("receipt.json");
    let mut receipt = read(&path);
    let data = fs::read(&release).unwrap();
    receipt["sha256"] = json!(format!("{:x}", Sha256::digest(&data)));
    receipt["bytes"] = json!(data.len());
    save(&path, &receipt);
    fs::write(
        folder.join("receipt.sha256"),
        format!("{:x}", Sha256::digest(fs::read(path).unwrap())),
    )
    .unwrap();
    let err = c.run("verify --network snotel", 6);
    assert!(
        err["errors"][0]["message"]
            .as_str()
            .unwrap()
            .contains("unexpected release schema")
    );
}

#[test]
fn parallel_and_serial_builds_have_the_same_keys_and_logical_rows() {
    let a = Case::new();
    let b = Case::new();
    let serial = a.run("build --threads 1", 0);
    let manifest = b.file("inputs/snapshot.json");
    let mut v = read(&manifest);
    v["targets"].as_array_mut().unwrap().reverse();
    v["inputs"].as_array_mut().unwrap().reverse();
    save(manifest, &v);
    let parallel = b.run("build --threads 4", 0);
    assert_eq!(serial["snapshot_id"], parallel["snapshot_id"]);
    assert_eq!(a.current(), b.current());
    for case in [a, b] {
        case.run("verify --full --baseline baseline.json", 0);
    }
}

#[test]
fn national_kit_must_match_network_before_any_execution() {
    let c = Case::new();
    let kit = c.file("tools");
    fs::create_dir_all(kit.join("tools")).unwrap();
    fs::create_dir_all(kit.join("adapter")).unwrap();
    fs::write(kit.join("tools/ghcn-hourly"), b"wrong network").unwrap();
    fs::write(kit.join("adapter/dispatch.sh"), b"exit 1").unwrap();
    c.run("build --network ghcn --snotel-kit tools", 2);
    c.run("build --network snotel --ghcn-kit tools", 2);
    c.run("build --network snotel --snotel-kit tools", 3);
    let both = c
        .command("plan --network snotel --snotel-kit tools --ghcn-kit tools")
        .output()
        .unwrap();
    assert_eq!(both.status.code(), Some(2));
    fs::create_dir_all(c.file("snow")).unwrap();
    c.run("build --ghcn-kit tools --snotel-kit snow", 3);
    assert!(!c.file("store").exists());
}

#[test]
fn cleanup_binds_store_input_and_identity_before_deletion() {
    let c = Case::new();
    c.run("build", 0);
    let preview = c.run("clean --intermediates", 0);
    let plan = &preview["cleanup"];
    let apply = format!(
        "clean --intermediates --apply {}",
        plan["plan_id"].as_str().unwrap()
    );
    let files = plan["files"].as_array().unwrap();
    assert_eq!(files.len(), 10);
    let paths = files
        .iter()
        .map(|e| c.file("store").join(e["path"].as_str().unwrap()))
        .collect::<Vec<_>>();
    let first = &paths[0];
    let last = paths.last().unwrap();
    let flag = last.with_file_name("retired.json");
    fs::write(&flag, "{}").unwrap();
    c.run(&apply, 6);
    assert!(paths.iter().all(|p| p.is_file()));
    fs::remove_file(&flag).unwrap();
    let lock = fs::File::open(c.file("store/writer.lock")).unwrap();
    lock.try_lock_exclusive().unwrap();
    c.run(&apply, 4);
    c.run("clean --intermediates", 4);
    drop(lock);
    let foreign = Case::new();
    foreign.run("build", 0);
    foreign.run(&apply, 6);
    let spare = c.file("spare");
    fs::hard_link(last, &spare).unwrap();
    c.run(&apply, 6);
    fs::remove_file(&spare).unwrap();
    fs::rename(last, &spare).unwrap();
    std::os::unix::fs::symlink(&spare, last).unwrap();
    c.run(&apply, 6);
    fs::remove_file(last).unwrap();
    fs::copy(&spare, last).unwrap();
    c.run(&apply, 6);
    assert!(first.is_file());
    let p = c.run("clean --intermediates", 0);
    let id = p["cleanup"]["plan_id"].as_str().unwrap();
    let cmd = format!("clean --intermediates --apply {id}");
    let unknown = first.with_file_name("notes");
    fs::write(&unknown, "keep").unwrap();
    let r = c.run(&cmd, 0);
    assert_eq!(r["cleanup"]["removed_bytes"], plan["bytes"]);
    assert_eq!(r["cleanup"]["removed_files"], 10);
    assert!(
        paths
            .iter()
            .all(|p| !p.exists() && p.with_file_name("receipt.json").is_file())
    );
    assert!(unknown.is_file());
    c.run(&cmd, 6);
    c.rebuild(&[]);
    c.run("verify --full --baseline baseline.json", 0);
    assert_eq!(c.run("clean --intermediates", 0)["cleanup"]["bytes"], 0);
    c.mutate("ghcn/A/rh", 1, json!(55));
    let r = c.run("build", 0);
    // The complete GHCN assembly now needs all five pruned inputs and
    // three fills. The intact SNOTEL terminal still needs no execution.
    assert_eq!(r["counts"]["rebuilt"], 9);
    assert_eq!(r["releases"]["snotel"]["action"], "reuse");
}

#[test]
fn shared_grid_survives_one_network_cleanup() {
    let c = Case::new();
    c.run("build", 0);
    let map = c.current();
    let pointer = c.file("store/current.json");
    let key = map["snotel"]["lineage"]["normalize/shared/grid/rain"]
        .as_str()
        .unwrap();
    let shared = c.file(&format!("store/objects/{key}/part.parquet"));
    let mut bad = map.clone();
    bad["snotel"]["lineage"]
        .as_object_mut()
        .unwrap()
        .remove("normalize/shared/grid/rain");
    save(&pointer, &bad);
    let cmd = "clean --network ghcn --intermediates";
    c.run(cmd, 6);
    save(&pointer, &map);
    let plan = c.run(cmd, 0);
    let id = plan["cleanup"]["plan_id"].as_str().unwrap();
    c.run(&format!("{cmd} --apply {id}"), 0);
    assert!(shared.is_file());
    c.run("verify --full --baseline baseline.json", 0);
}
