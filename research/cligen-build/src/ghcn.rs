//! Whole-network GHCN stages. Only declared outputs survive the private attempt.
//! All reads of historical databases belong to separate reference verification.
use crate::{Action, Args, available, graph::sha, store};
use anyhow::{Context, Result, ensure};
use rayon::prelude::*;
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    fs,
    os::unix::fs::symlink,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::Instant,
};

const GIB: u64 = 1 << 30;
const ACCEPTED: &str =
    include_str!("../../../docs/work-packages/20261230-cligen-build-b2/artifacts/acceptance.json");
struct Stage {
    name: &'static str,
    requires: &'static [&'static str],
    outputs: &'static [&'static str],
}
macro_rules! stage {
 ($id:literal,[$($p:literal),*],[$($o:literal),*])=>{Stage{name:$id,requires:&[$($p),*],outputs:&[$($o),*]}}
}
const STAGES: &[Stage] = &[
    stage!("screen", [], ["screening"]),
    stage!(
        "intake",
        [],
        [
            "weather/stations.csv",
            "weather/daily.csv",
            "weather/factors.parquet",
            "weather/lookup.csv"
        ]
    ),
    stage!(
        "population",
        ["screen", "intake"],
        [
            "weather/national.duckdb",
            "weather/roster.duckdb",
            "weather/sites.csv",
            "weather/edges.csv",
            "weather/station-records.csv",
            "weather/expected.csv",
            "weather/cases.csv",
            "weather/base.csv"
        ]
    ),
    stage!(
        "stage",
        ["population"],
        ["weather/obs", "weather/pairs", "weather/reports.csv"]
    ),
    stage!(
        "vectors",
        ["population", "stage"],
        [
            "weather/spans.parquet",
            "weather/vectors",
            "weather/inventory.csv"
        ]
    ),
    stage!(
        "solar",
        ["population", "stage", "vectors"],
        ["weather/energy"]
    ),
    stage!("wind", ["population", "stage", "vectors"], ["weather/wind"]),
    stage!(
        "thermal",
        ["screen", "population", "stage", "vectors"],
        ["weather/thermal"]
    ),
    stage!(
        "controls",
        ["screen", "population", "stage"],
        [
            "rain/sites.csv",
            "rain/edges.csv",
            "rain/files.csv",
            "rain/excluded.csv",
            "rain/daily.parquet",
            "rain/donors.parquet",
            "rain/budgets.parquet",
            "rain/reported.parquet",
            "rain/baseline"
        ]
    ),
    stage!("extract", ["controls"], ["rain/extract"]),
    stage!(
        "ingest",
        ["stage", "controls", "extract"],
        [
            "rain/ingested",
            "rain/alignment.parquet",
            "rain/control.parquet",
            "rain/ids"
        ]
    ),
    stage!(
        "model",
        ["stage", "controls", "ingest"],
        [
            "rain/fits.csv",
            "rain/receipts",
            "rain/rain",
            "rain/blocks.csv"
        ]
    ),
    stage!(
        "publish",
        [
            "screen",
            "population",
            "stage",
            "vectors",
            "solar",
            "wind",
            "thermal"
        ],
        ["weather/output/weather.duckdb", "weather/inputs.csv"]
    ),
    stage!(
        "i7",
        [
            "intake",
            "population",
            "stage",
            "publish",
            "controls",
            "model"
        ],
        ["rain/i7"]
    ),
    stage!(
        "archive",
        [
            "intake",
            "population",
            "stage",
            "controls",
            "extract",
            "ingest",
            "model",
            "publish",
            "i7"
        ],
        ["rain/output/build.duckdb", "rain/inputs.csv"]
    ),
];

fn inventory(root: &Path) -> Result<Value> {
    let mut pending = vec![root.to_owned()];
    let mut files = Vec::new();
    while let Some(dir) = pending.pop() {
        ensure!(
            dir.is_dir() && !dir.is_symlink(),
            "invalid directory {}",
            dir.display()
        );
        for child in fs::read_dir(dir)? {
            let item = child?;
            let ty = item.file_type()?;
            ensure!(
                ty.is_dir() || ty.is_file(),
                "unexpected link or special file {}",
                item.path().display()
            );
            if ty.is_dir() {
                pending.push(item.path());
            } else {
                files.push(item.path());
            }
        }
    }
    files.sort();
    ensure!(!files.is_empty(), "empty object");
    let rows = files
        .par_iter()
        .map(|file| -> Result<_> {
            Ok((
                file.strip_prefix(root)?.to_str().context("non-UTF8 path")?,
                file.metadata()?.len(),
                store::hash_file(file)?,
            ))
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(
        json!({"sha256":sha(serde_json::to_vec(&rows)?),"bytes":rows.iter().map(|r|r.1).sum::<u64>(),"files":rows.len()}),
    )
}

struct Job<'a> {
    kit: &'a Path,
    root: &'a Path,
    input: &'a Path,
    objects: BTreeMap<&'static str, PathBuf>,
}

impl Job<'_> {
    fn mount(&self, s: &Stage, dir: &Path) -> Result<()> {
        for part in ["hourly", "weather", "rain", "artifacts", "temp"] {
            fs::create_dir(dir.join(part))?;
        }
        let data = self.input.join("data");
        for (file, name) in [
            ("ghcn.catalog/manifest.csv", "hourly/manifest.csv"),
            ("ghcn.catalog/receipts.csv", "hourly/receipts.csv"),
            ("ghcn.hourly", "hourly/parquet"),
            ("ghcn.catalog/ghcnh-station-list.txt", "weather/noaa.txt"),
            ("ghcn.daily", "weather/daily"),
            ("ghcn.donors/dev_ids", "weather/dev_ids"),
            ("ghcn.clocks/offsets.csv", "weather/offsets.csv"),
            ("common.climate/kg.bin", "weather/kg.bin"),
            ("ghcn.era/grid", "weather/grid"),
            ("ghcn.solar/sun", "weather/sun"),
            ("ghcn.solar/solar", "weather/solar"),
            ("ghcn.terrain/dem", "weather/dem"),
            ("ghcn.prism/prism", "weather/prism"),
            ("ghcn.prism/tail.parquet", "weather/tail.parquet"),
            ("ghcn.prism/tail.json", "weather/tail.json"),
            ("ghcn.obstime/cache", "rain/cache"),
            ("ghcn.exceptions/extremes.csv", "artifacts/extremes.csv"),
            ("ghcn.exceptions/clusters.csv", "artifacts/clusters.csv"),
        ] {
            symlink(data.join(file), dir.join(name))?;
        }
        symlink("../hourly", dir.join("weather/hourly"))?;
        symlink("../weather", dir.join("rain/weather"))?;
        symlink(
            "../weather/output/weather.duckdb",
            dir.join("rain/weather.duckdb"),
        )?;
        symlink(
            "../weather/factors.parquet",
            dir.join("rain/factors.parquet"),
        )?;
        symlink(self.kit.join("rain/code"), dir.join("rain/code"))?;
        for parent in s.requires {
            let node = STAGES
                .iter()
                .find(|x| x.name == *parent)
                .context("unknown stage")?;
            for output in node.outputs {
                let target = dir.join(output);
                fs::create_dir_all(target.parent().unwrap())?;
                symlink(self.objects[parent].join("data").join(output), target)?;
            }
        }
        if s.requires.contains(&"screen") {
            let mut screens =
                fs::read_dir(dir.join("screening"))?.collect::<std::io::Result<Vec<_>>>()?;
            screens.retain(|x| x.file_name().to_string_lossy().starts_with("screen-"));
            ensure!(screens.len() == 1, "ambiguous screening cache");
            symlink(screens[0].path(), dir.join("weather/screen"))?;
        }
        Ok(())
    }
    fn execute(&self, s: &Stage, dest: &Path, key: &str, material: &Value) -> Result<Value> {
        let run = self.root.join("runs").join(format!(
            "{}-{}",
            s.name,
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_nanos()
        ));
        fs::create_dir(&run)?;
        self.mount(s, &run)?;
        let log = fs::File::create_new(run.join("stage.log"))?;
        let sandbox = profile(self.kit, self.input, self.root, &run)?;
        let status = Command::new("/usr/bin/sandbox-exec")
            .current_dir(&run)
            .args(["-p", &sandbox, "/bin/bash"])
            .arg(self.kit.join("adapter/dispatch.sh"))
            .arg(self.kit)
            .arg(self.input.join("data"))
            .arg(s.name)
            .env_clear()
            .env("PATH", "/usr/bin:/bin:/usr/sbin:/sbin")
            .stdin(Stdio::null())
            .stdout(log.try_clone()?)
            .stderr(log)
            .status()?;
        ensure!(
            status.success(),
            "{} failed, inspect {}/stage.log",
            s.name,
            run.display()
        );
        let staged = run.join("complete");
        let data = staged.join("data");
        for output in s.outputs {
            let from = run.join(output);
            ensure!(!from.is_symlink(), "linked stage output");
            let to = data.join(output);
            fs::create_dir_all(to.parent().unwrap())?;
            fs::rename(from, to)?;
        }
        if s.name == "i7" {
            fs::remove_file(data.join("rain/i7/stage"))?;
        }
        let receipt = json!({"key":key,"material":material,"payload":inventory(&data)?});
        store::write_new(&staged.join("receipt.json"), &receipt)?;
        store::sync_dir(&staged)?;
        fs::rename(staged, dest)?;
        store::sync_dir(dest.parent().unwrap())?;
        Ok(receipt)
    }
}

fn profile(kit: &Path, input: &Path, root: &Path, run: &Path) -> Result<String> {
    let path = |p: &Path| -> Result<String> {
        let t = p.to_str().context("path encoding")?;
        ensure!(!t.contains(['"', '\\', '\n', '\r']), "invalid sandbox path");
        Ok(format!("(subpath \"{t}\")"))
    };
    // Default-deny filesystem access outside system libraries, kit, input,
    // immutable stage objects and this private attempt. No network or startup files.
    Ok(format!(
        r#"(version 1)
(allow default)
(deny network*)
(deny file-read* file-write*)
(allow file-read* (subpath "/System") (subpath "/usr") (subpath "/bin") (subpath "/sbin") (subpath "/dev") (subpath "/private/etc") (subpath "/private/var/db/timezone") (subpath "/Library/Apple") (literal "/") {} {} {} {})
(allow file-read-metadata)
(allow file-write* (literal "/dev/null") {})"#,
        path(kit)?,
        path(input)?,
        path(&root.join("objects"))?,
        path(run)?,
        path(run)?
    ))
}

fn check(dir: &Path, material: &Value, key: &str) -> Result<Value> {
    ensure!(dir.is_dir() && !dir.is_symlink(), "invalid stage directory");
    let receipt: Value = store::read_json(&dir.join("receipt.json"))?;
    ensure!(
        receipt["material"] == *material && receipt["key"] == key,
        "wrong stage receipt"
    );
    ensure!(
        inventory(&dir.join("data"))? == receipt["payload"],
        "stage data differs from receipt: {}",
        dir.display()
    );
    Ok(receipt)
}

fn snapshot(args: &Args, kit: &Path) -> Result<String> {
    let expected: Value = serde_json::from_str(ACCEPTED)?;
    let id = expected["receipt"]["snapshot_id"].as_str().unwrap();
    let exe = std::env::current_exe()?.with_file_name("cligen-snapshot");
    let out = Command::new("/usr/bin/sandbox-exec")
        .args(["-p", "(version 1) (allow default) (deny network*)"])
        .arg(exe)
        .args(["verify", "--snapshot"])
        .arg(&args.snapshot)
        .args(["--expect", id])
        .env("CLIGEN_BUILD_DUCKDB", kit.join("tools/duckdb"))
        .stderr(Stdio::inherit())
        .output()?;
    ensure!(out.status.success(), "B2 snapshot verification failed");
    let mut receipt: Value = serde_json::from_slice(&out.stdout)?;
    receipt
        .as_object_mut()
        .context("invalid snapshot receipt")?
        .remove("elapsed_ms");
    ensure!(receipt == expected["receipt"], "wrong B2 receipt");
    Ok(id.to_owned())
}

pub fn run(args: &Args, out: &mut Value, code: &mut u8) -> Result<()> {
    ensure!(
        args.network.as_deref() == Some("ghcn") && args.command != Action::Clean,
        "B3 requires --network ghcn and plan, build or verify"
    );
    ensure!(
        !args.full,
        "use ghcn/verify.sh on the completed candidate for independent B0 comparison"
    );
    ensure!(
        args.threads.is_none() && args.memory_bytes == GIB && args.scratch_bytes == GIB / 4,
        "B3 uses the fixed national resource profile"
    );
    let kit = args.ghcn_kit.as_ref().unwrap().canonicalize()?;
    let root = &args.store;
    ensure!(
        !root.starts_with(&kit) && !kit.starts_with(root),
        "keep the kit outside the store"
    );
    let build = args.command == Action::Build;
    *code = 3;
    let tools = inventory(&kit)?;
    let id = snapshot(args, &kit)?;
    out["snapshot_id"] = json!(id);
    out["kit"] = tools.clone();
    let mut job = Job {
        kit: &kit,
        root,
        input: args.snapshot.parent().unwrap(),
        objects: BTreeMap::new(),
    };
    *code = 4;
    let _lock = if build {
        Some(store::lock(root)?)
    } else {
        None
    };
    let objects = root.join("objects");
    if build {
        for d in ["objects", "runs"] {
            fs::create_dir_all(root.join(d))?;
        }
    }
    let free = available(root)?;
    let reserve = args.reserve_bytes.max(10 * GIB);
    let mut cached = 0u64;
    let mut admitted = false;
    let mut missing = false;
    let mut keys: BTreeMap<&str, Value> = BTreeMap::new();
    for stage in STAGES {
        let parents = stage
            .requires
            .iter()
            .map(|k| (*k, &keys[k]))
            .collect::<BTreeMap<_, _>>();
        let material = json!({"adapter":"ghcn-b3-v1","stage":stage.name,"snapshot":id,
            "driver":sha(include_bytes!("ghcn.rs")),"kit":tools["sha256"],"parents":parents});
        let key = sha(serde_json::to_vec(&material)?);
        let dest = objects.join(&key);
        let start = Instant::now();
        *code = 6;
        let resolved = parents.values().all(|v| v["payload"].is_string());
        let hit = resolved && (dest.try_exists()? || dest.is_symlink());
        let receipt = if hit {
            let r = check(&dest, &material, &key)?;
            cached += r["payload"]["bytes"].as_u64().unwrap();
            r
        } else {
            missing = true;
            ensure!(args.command != Action::Verify, "missing {}", stage.name);
            if build {
                *code = 4;
                if !admitted {
                    ensure!(
                        free >= reserve.saturating_add(46 * GIB - cached.min(27 * GIB)),
                        "insufficient space for GHCN"
                    );
                    admitted = true;
                }
                ensure!(
                    available(root)? > reserve.saturating_add(6 * GIB),
                    "reserve reached before {}",
                    stage.name
                );
                eprintln!("building {}", stage.name);
                *code = 5;
                job.execute(stage, &dest, &key, &material)?
            } else {
                Value::Null
            }
        };
        let state = if hit {
            "reuse"
        } else if build {
            "built"
        } else {
            "pending"
        };
        out["stages"]
            .as_array_mut()
            .unwrap()
            .push(json!({"stage":stage.name,"key":key,
            "state":state,"elapsed_ms":start.elapsed().as_millis(),"output":receipt["payload"]}));
        job.objects.insert(stage.name, dest);
        keys.insert(
            stage.name,
            json!({"key":key,"payload":receipt["payload"]["sha256"]}),
        );
    }
    let needed = if !missing {
        0
    } else {
        reserve.saturating_add(46 * GIB - cached.min(27 * GIB))
    };
    out["resources"] = json!({"available_bytes":free,"required_bytes":needed,"admissible":free>=needed,
          "reserve_bytes":reserve,"rayon_workers":8,"screen_workers":"available CPUs","polars_workers":1});
    if !missing || build {
        let path = job.objects["archive"].join("data/rain/output/build.duckdb");
        out["candidate"] = json!({"path":path.strip_prefix(root)?,"sha256":store::hash_file(&path)?,
            "schema":"station-climate-v4","status":"requires B0 comparison"});
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn graph_and_outputs_are_unambiguous() {
        let mut names = std::collections::BTreeSet::new();
        let mut outputs = std::collections::BTreeSet::new();
        for s in STAGES {
            assert!(s.requires.iter().all(|p| names.contains(p)));
            assert!(names.insert(s.name));
            for x in s.outputs {
                assert!(outputs.insert(*x));
                assert!(
                    Path::new(x)
                        .components()
                        .all(|c| matches!(c, std::path::Component::Normal(_)))
                );
            }
        }
    }
    #[test]
    fn cache_rejects_damage_and_links() -> Result<()> {
        let dir = std::env::temp_dir().join(format!("ghcn-cache-test-{}", std::process::id()));
        fs::create_dir(&dir)?;
        let data = dir.join("data");
        fs::create_dir(&data)?;
        fs::write(data.join("test"), "abc")?;
        let material = json!({"a":"b"});
        let receipt = json!({"key":"abc","material":material,"payload":inventory(&data)?});
        store::write_new(&dir.join("receipt.json"), &receipt)?;
        check(&dir, &material, "abc")?;
        fs::write(data.join("test"), "abd")?;
        assert!(check(&dir, &material, "abc").is_err());
        symlink("test", data.join("link"))?;
        assert!(inventory(&data).is_err());
        fs::remove_dir_all(&dir)?;
        Ok(())
    }
    #[cfg(target_os = "macos")]
    #[test]
    fn isolate_inputs_and_scratch() -> Result<()> {
        let root = std::env::temp_dir()
            .canonicalize()?
            .join(format!("ghcn-isolation-{}", std::process::id()));
        fs::create_dir(&root)?;
        for d in ["kit", "snap", "run", "objects"] {
            fs::create_dir(root.join(d))?;
        }
        fs::write(root.join("old"), "must not read")?;
        fs::write(root.join("snap/input"), "readable")?;
        let run = root.join("run");
        let sb = profile(&root.join("kit"), &root.join("snap"), &root, &run)?;
        let status=Command::new("sandbox-exec").current_dir(&run).args(["-p",&sb,"/bin/bash","-ec",
    "cat ../snap/input >copy; cmp ../snap/input copy; ! cat ../old >leak 2>/dev/null; ! touch ../snap/input 2>/dev/null; shasum -a256 copy >/dev/null"]).status()?;
        assert!(status.success());
        fs::remove_dir_all(root)?;
        Ok(())
    }
}

#[cfg(test)]
#[test]
#[ignore = "requires a prepared macOS kit and verified B2 data"]
fn portable_intake() -> Result<()> {
    let kit = PathBuf::from(std::env::var("B3_KIT")?).canonicalize()?;
    let input = PathBuf::from(std::env::var("B3_INPUT")?).canonicalize()?;
    let root = std::env::temp_dir()
        .canonicalize()?
        .join(format!("ghcn-intake-{}", std::process::id()));
    fs::create_dir(&root)?;
    fs::create_dir(root.join("objects"))?;
    fs::create_dir(root.join("runs"))?;
    let job = Job {
        kit: &kit,
        root: &root,
        input: &input,
        objects: BTreeMap::new(),
    };
    let dest = root.join("objects/intake");
    let material = json!({"stage":"intake"});
    let result = job.execute(&STAGES[1], &dest, "intake", &material)?;
    assert_eq!(result, check(&dest, &material, "intake")?);
    eprintln!(
        "factor hash {}",
        store::hash_file(&dest.join("data/weather/factors.parquet"))?
    );
    fs::remove_dir_all(root)?;
    Ok(())
}
