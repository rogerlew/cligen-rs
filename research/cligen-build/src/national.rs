//! Whole-network GHCN and SNOTEL stages. Only declared outputs survive the private attempt.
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
const GHCN: &[Stage] = &[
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

// A parent exposes only its declared payloads to the next recipe. The
// historical precipitation fixture and climate archives are never mounted.
const SNOTEL: &[Stage] = &[
    stage!(
        "screen",
        [],
        [
            "preflight.duckdb",
            "screening.duckdb",
            "sites",
            "inputs",
            "windows",
            "stations.parquet",
            "expected.parquet",
            "counts.csv"
        ]
    ),
    stage!(
        "project",
        ["screen"],
        ["observed", "precip", "controls", "aux"]
    ),
    stage!(
        "temperature",
        ["screen", "project"],
        ["filled", "pred", "s8"]
    ),
    stage!(
        "panel",
        ["screen", "project", "temperature"],
        [
            "panel.parquet",
            "factors.parquet",
            "clip.csv",
            "pulse.parquet",
            "rain/hours.parquet",
            "rain/days.parquet",
            "solar/source",
            "wind/source",
            "humidity/source",
            "humidity/temperature"
        ]
    ),
    stage!(
        "precipitation",
        ["screen", "project", "panel"],
        ["rain/filled"]
    ),
    stage!("solar", ["panel"], ["solar/filled"]),
    stage!("wind", ["panel"], ["wind/filled"]),
    stage!("humidity", ["panel"], ["humidity/filled"]),
    stage!(
        "archive",
        [
            "screen",
            "project",
            "temperature",
            "panel",
            "precipitation",
            "solar",
            "wind",
            "humidity"
        ],
        [
            "candidate.duckdb",
            "predictors.csv",
            "i7/parallel/factors.csv",
            "i7/parallel/months.csv",
            "clock.csv",
            "actions.csv",
            "years.csv",
            "checks.txt",
            "scope.txt"
        ]
    ),
];

struct Network {
    name: &'static str,
    adapter: &'static str,
    stages: &'static [Stage],
    file: &'static str,
    schema: &'static str,
    budget: u64,
    workers: u8,
}
const WEATHER: Network = Network {
    name: "ghcn",
    adapter: "ghcn-b3-v1",
    stages: GHCN,
    file: "rain/output/build.duckdb",
    schema: "station-climate-v4",
    budget: 46 * GIB,
    workers: 8,
};
const SNOW: Network = Network {
    name: "snotel",
    adapter: "snotel-b4-v1",
    stages: SNOTEL,
    file: "candidate.duckdb",
    schema: "snotel-climate-v3",
    budget: 52 * GIB,
    workers: 10,
};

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
    network: &'a Network,
    workers: u8,
    kit: &'a Path,
    root: &'a Path,
    input: &'a Path,
    objects: BTreeMap<&'static str, PathBuf>,
}

impl Job<'_> {
    fn mount_ghcn(&self, dir: &Path) -> Result<()> {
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
        Ok(())
    }
    fn mount(&self, s: &Stage, dir: &Path) -> Result<()> {
        if self.network.name == "ghcn" {
            self.mount_ghcn(dir)?;
        } else {
            fs::create_dir(dir.join("temp"))?;
        }
        for parent in s.requires {
            let node = self
                .network
                .stages
                .iter()
                .find(|x| x.name == *parent)
                .context("unknown stage")?;
            for output in node.outputs {
                let target = dir.join(output);
                fs::create_dir_all(target.parent().unwrap())?;
                symlink(self.objects[parent].join("data").join(output), target)?;
            }
        }
        if self.network.name == "ghcn" && s.requires.contains(&"screen") {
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
        let parents = s
            .requires
            .iter()
            .map(|id| self.objects[id].join("data"))
            .collect::<Vec<_>>();
        let sandbox = profile(self.kit, self.input, &parents, Some(&run))?;
        let status = Command::new("/usr/bin/sandbox-exec")
            .current_dir(&run)
            .args(["-p", &sandbox, "/bin/bash"])
            .arg(self.kit.join("adapter/dispatch.sh"))
            .arg(self.kit)
            .arg(self.input.join("data"))
            .arg(s.name)
            .env_clear()
            .env("CLIGEN_RAYON_WORKERS", self.workers.to_string())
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
        if s.name == "archive" {
            let wal = run.join(format!("{}.wal", self.network.file));
            ensure!(
                !wal.try_exists()? && !wal.is_symlink(),
                "uncheckpointed archive"
            );
        }
        for output in s.outputs {
            let from = run.join(output);
            ensure!(!from.is_symlink(), "linked stage output");
            let to = data.join(output);
            fs::create_dir_all(to.parent().unwrap())?;
            fs::rename(from, to)?;
        }
        if self.network.name == "ghcn" && s.name == "i7" {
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

fn profile(kit: &Path, input: &Path, parents: &[PathBuf], run: Option<&Path>) -> Result<String> {
    let path = |p: &Path| -> Result<String> {
        let t = p.to_str().context("path encoding")?;
        ensure!(!t.contains(['"', '\\', '\n', '\r']), "invalid sandbox path");
        Ok(format!("(subpath \"{t}\")"))
    };
    // Default-deny filesystem access outside system libraries, kit, input,
    // immutable stage objects and this private attempt. No network or startup files.
    let scratch = run.map(path).transpose()?.unwrap_or_default();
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
        parents
            .iter()
            .map(|p| path(p))
            .collect::<Result<Vec<_>>>()?
            .join(" "),
        scratch,
        scratch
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
    let input = args.snapshot.parent().unwrap();
    let policy = profile(kit, input, std::slice::from_ref(&exe), None)?;
    let out = Command::new("/usr/bin/sandbox-exec")
        .current_dir(input)
        .env_clear()
        .env("PATH", "/usr/bin:/bin:/usr/sbin:/sbin")
        .args(["-p", &policy])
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

// Only reuse the explicitly recorded B3 or B4 candidate. A partial old store
// must plan fresh keys for every descendant whose parent key changed.
fn approved_prior(material: &Value, accepted: &Value, objects: &Path) -> Result<Option<Value>> {
    let key = accepted["key"].as_str().context("missing B3 key")?;
    let mut prior = material.clone();
    prior["driver"] = if accepted["driver"].is_string() {
        accepted["driver"].clone()
    } else if material["adapter"] == SNOW.adapter {
        json!("7f54b117d2304e3f1d5e0fff18d90da9e89bb43bb7bfc4aaf2dd73188e799684")
    } else {
        json!("40e095c529f3ab6db3248de10b9ce38743fae20d0981ebee1d9ce7fcb335f612")
    };
    if sha(serde_json::to_vec(&prior)?) == key && objects.join(key).try_exists()? {
        Ok(Some(prior))
    } else {
        Ok(None)
    }
}

pub fn run(args: &Args, out: &mut Value, code: &mut u8) -> Result<()> {
    let name = match (&args.ghcn_kit, &args.snotel_kit) {
        (Some(_), None) => WEATHER.name,
        (None, Some(_)) => SNOW.name,
        _ => anyhow::bail!("select one national kit"),
    };
    ensure!(
        args.network.as_deref() == Some(name),
        "national kit requires its matching --network and plan, build or verify"
    );
    execute(args, name, out, code, None)
}

// A paired caller owns the lock across both networks. Candidate-only
// runs acquire their own lock after validating the inputs.
pub(super) fn execute(
    args: &Args,
    name: &str,
    out: &mut Value,
    code: &mut u8,
    shared: Option<&str>,
) -> Result<()> {
    let (network, kit) = match name {
        "ghcn" => (&WEATHER, args.ghcn_kit.as_ref()),
        "snotel" => (&SNOW, args.snotel_kit.as_ref()),
        _ => anyhow::bail!("unknown network"),
    };
    let kit = kit.context("missing kit")?;
    ensure!(
        args.command != Action::Clean || (args.ghcn_kit.is_some() && args.snotel_kit.is_some()),
        "national cleanup requires both kits"
    );
    ensure!(
        !args.full,
        "use the network comparison script on the completed candidate for independent B0 comparison"
    );
    ensure!(
        args.threads.is_none() && args.memory_bytes == GIB && args.scratch_bytes == GIB / 4,
        "national kits use a fixed resource profile"
    );
    let kit = kit.canonicalize()?;
    let workers = args.rayon_workers.unwrap_or(network.workers);
    ensure!(
        (1..=network.workers).contains(&workers),
        "invalid Rayon worker count for {name}"
    );
    if args.rayon_workers.is_some() {
        ensure!(
            fs::read_to_string(kit.join("adapter/dispatch.sh"))?.contains("CLIGEN_RAYON_WORKERS"),
            "recompile the {name} kit for worker overrides"
        );
    }
    let root = &args.store;
    ensure!(
        !root.starts_with(&kit) && !kit.starts_with(root),
        "keep the kit outside the store"
    );
    let build = args.command == Action::Build && args.restore.is_none();
    *code = 3;
    let tools = inventory(&kit)?;
    let program = if network.name == "ghcn" {
        "tools/ghcn-hourly"
    } else {
        "tools/snotel-climate"
    };
    ensure!(
        kit.join(program).is_file() && kit.join("adapter/dispatch.sh").is_file(),
        "wrong or incomplete {} kit",
        network.name
    );
    let id = match shared {
        Some(id) => id.to_owned(),
        None => snapshot(args, &kit)?,
    };
    out["snapshot_id"] = json!(id);
    out["kit"] = tools.clone();
    let mut job = Job {
        network,
        workers,
        kit: &kit,
        root,
        input: args.snapshot.parent().unwrap(),
        objects: BTreeMap::new(),
    };
    *code = 4;
    let paired = args.ghcn_kit.is_some() && args.snotel_kit.is_some();
    let _lock = (build && !paired).then(|| store::lock(root)).transpose()?;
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
    let driver = sha(include_bytes!("national.rs"));
    // Reuse recorded B3/B4 objects across scheduler refactors only
    // when both their complete key and payload match the accepted run.
    let mut published: Value = serde_json::from_str(if name == "ghcn" {
        include_str!("../../../docs/work-packages/20261230-cligen-build-b3/artifacts/build.json")
    } else {
        include_str!("../../../docs/work-packages/20261230-cligen-build-b4/artifacts/build.json")
    })?;
    // A B5 store is eligible only for its recorded keys, parents, kit
    // and payload hashes. Fresh or changed stages use this driver.
    let b5: Value = serde_json::from_str(include_str!("../paired/b5.json"))?;
    if tools == b5["networks"][name]["kit"] {
        published = b5["networks"][name].clone();
        for entry in published["stages"].as_array_mut().unwrap() {
            entry["driver"] = b5["driver"].clone();
        }
    }
    let budget = if paired {
        crate::pair::budget(name)
    } else {
        network.budget
    };
    for (index, stage) in network.stages.iter().enumerate() {
        let parents = stage
            .requires
            .iter()
            .map(|k| (*k, &keys[k]))
            .collect::<BTreeMap<_, _>>();
        let mut material = json!({"adapter":network.adapter,"stage":stage.name,"snapshot":id,
            "driver":driver,"kit":tools["sha256"],"parents":parents});
        if workers != network.workers {
            material["rayon_workers"] = json!(workers);
        }
        let accepted = &published["stages"][index];
        let prior = if tools == published["kit"]
            && id == published["snapshot_id"]
            && accepted["stage"] == stage.name
        {
            approved_prior(&material, accepted, &objects)?
        } else {
            None
        };
        let old = prior.is_some();
        if let Some(prior) = prior {
            material = prior;
        }
        let key = sha(serde_json::to_vec(&material)?);
        let dest = objects.join(&key);
        let start = Instant::now();
        *code = 6;
        let resolved = parents.values().all(|v| v["payload"].is_string());
        let hit = resolved && (dest.try_exists()? || dest.is_symlink());
        let retired = hit
            && paired
            && stage.name != "archive"
            && (crate::cleanup::retired(&dest, "data")?
                || (args.restore.as_deref() == Some(stage.name)
                    && !dest.join("data").try_exists()?));
        let receipt = if hit {
            let r = if retired {
                let r: Value = store::read_json(&dest.join("receipt.json"))?;
                ensure!(
                    r["material"] == material
                        && r["key"] == key
                        && r["payload"]["sha256"].is_string(),
                    "retired receipt mismatch"
                );
                r
            } else {
                check(&dest, &material, &key)?
            };
            if old {
                ensure!(
                    r["payload"] == accepted["output"],
                    "historical payload changed"
                );
            }
            if !retired {
                cached += r["payload"]["bytes"].as_u64().context("payload length")?;
            }
            r
        } else {
            missing = true;
            ensure!(args.command != Action::Verify, "missing {}", stage.name);
            if build {
                *code = 4;
                if !admitted {
                    ensure!(
                        free >= reserve.saturating_add(budget - cached.min(27 * GIB)),
                        "insufficient space for {}",
                        network.name
                    );
                    admitted = true;
                }
                let stage_space = match (name, stage.name) {
                    ("snotel", "archive") => 25,
                    ("ghcn", "archive" | "publish") => 12,
                    _ => 6,
                };
                ensure!(
                    available(root)? >= reserve.saturating_add(stage_space * GIB),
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
        let state = if retired {
            "retired"
        } else if hit {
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
        reserve.saturating_add(budget - cached.min(27 * GIB))
    };
    out["resources"] = json!({"available_bytes":free,"required_bytes":needed,"admissible":free>=needed,
          "reserve_bytes":reserve,"rayon_workers":workers,"screen_workers":if network.name=="ghcn" {"available CPUs".to_owned()}else{workers.to_string()},"polars_workers":1});
    if !missing || build {
        let path = job.objects["archive"].join("data").join(network.file);
        out["candidate"] = json!({"path":path.strip_prefix(root)?,"sha256":store::hash_file(&path)?,
            "schema":network.schema,"status":"requires B0 comparison"});
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn graph_and_outputs_are_unambiguous() {
        for stages in [GHCN, SNOTEL] {
            let mut names = std::collections::BTreeSet::new();
            let mut outputs = std::collections::BTreeSet::new();
            for s in stages {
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
    }
    #[test]
    fn b3_replay_requires_original_parents() -> Result<()> {
        let dir = std::env::temp_dir().join(format!("b3-parents-{}", std::process::id()));
        fs::create_dir(&dir)?;
        let mut original = json!({"driver":"40e095c529f3ab6db3248de10b9ce38743fae20d0981ebee1d9ce7fcb335f612","parents":{"a":{"key":"old","payload":"digest"}}});
        let key = sha(serde_json::to_vec(&original)?);
        let accepted = json!({"key":key});
        original["driver"] = json!("new");
        assert!(approved_prior(&original, &accepted, &dir)?.is_none());
        fs::create_dir(dir.join(&key))?;
        assert!(approved_prior(&original, &accepted, &dir)?.is_some());
        original["parents"]["a"]["key"] = json!("fresh");
        assert!(approved_prior(&original, &accepted, &dir)?.is_none());
        fs::remove_dir_all(dir)?;
        Ok(())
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
        fs::create_dir(root.join("objects/declared"))?;
        fs::write(root.join("objects/declared/file"), "readable")?;
        fs::write(root.join("objects/other"), "forbidden")?;
        let sb = profile(
            &root.join("kit"),
            &root.join("snap"),
            &[root.join("objects/declared")],
            Some(&run),
        )?;
        let status=Command::new("sandbox-exec").current_dir(&run).args(["-p",&sb,"/bin/bash","-ec",
    r#"cat ../snap/input >copy; cmp ../snap/input copy; cmp ../objects/declared/file copy
       if cat ../objects/other >leak 2>/dev/null || cat ../old >leak 2>/dev/null || touch ../snap/input 2>/dev/null; then exit 1; fi
       shasum -a256 copy >/dev/null"#]).status()?;
        assert!(status.success());
        let policy = profile(&root.join("kit"), &root.join("snap"), &[], None)?;
        let status = Command::new("/usr/bin/sandbox-exec").current_dir(root.join("snap")).args(["-p",&policy,"/bin/bash","-ec",
        "cmp ../snap/input ../snap/input; if touch copy 2>/dev/null || cat ../old >/dev/null 2>&1; then exit 1; fi"]).status()?;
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
        network: &WEATHER,
        workers: WEATHER.workers,
        kit: &kit,
        root: &root,
        input: &input,
        objects: BTreeMap::new(),
    };
    let dest = root.join("objects/intake");
    let material = json!({"stage":"intake"});
    let result = job.execute(&GHCN[1], &dest, "intake", &material)?;
    assert_eq!(result, check(&dest, &material, "intake")?);
    eprintln!(
        "factor hash {}",
        store::hash_file(&dest.join("data/weather/factors.parquet"))?
    );
    fs::remove_dir_all(root)?;
    Ok(())
}

// Recompute only missing predecessors of a requested intermediate. Cached
// descendants, terminal objects, receipts and the publication stay immutable.
pub(super) fn restore(args: &Args, name: &str, target: &str, out: &mut Value) -> Result<()> {
    let (network, kit) = if name == "ghcn" {
        (&WEATHER, args.ghcn_kit.as_ref())
    } else {
        (&SNOW, args.snotel_kit.as_ref())
    };
    ensure!(
        target != "archive" && network.stages.iter().any(|s| s.name == target),
        "select an intermediate stage"
    );
    let root = &args.store;
    let kit = kit.context("missing kit")?.canonicalize()?;
    let mut job = Job {
        network,
        workers: args.rayon_workers.unwrap_or(network.workers),
        kit: &kit,
        root,
        input: args.snapshot.parent().unwrap(),
        objects: BTreeMap::new(),
    };
    let rows = out["stages"].as_array().unwrap();
    let mut needed = std::collections::BTreeSet::from([target]);
    for (s, r) in network.stages.iter().zip(rows).rev() {
        if needed.contains(s.name) && r["state"] == "retired" {
            needed.extend(s.requires.iter().copied());
        }
    }
    let mut restored = vec![];
    for (s, r) in network.stages.iter().zip(rows) {
        let key = r["key"].as_str().context("stage key")?;
        let dest = root.join("objects").join(key);
        if needed.contains(s.name) && r["state"] == "retired" {
            let receipt: Value = store::read_json(&dest.join("receipt.json"))?;
            let bytes = receipt["payload"]["bytes"]
                .as_u64()
                .context("missing size")?;
            ensure!(
                available(root)?
                    >= args
                        .reserve_bytes
                        .max(10 * GIB)
                        .saturating_add(bytes)
                        .saturating_add(5 * GIB),
                "insufficient restoration space"
            );
            let run = store::Run::new(root)?;
            let scratch = run.dir().join("recovered");
            let fresh = job.execute(s, &scratch, key, &receipt["material"])?;
            ensure!(
                fresh == receipt,
                "{} produced different physical bytes. Retaining both receipts without attaching a different object",
                s.name
            );
            ensure!(
                !dest.join("data").try_exists()? && !dest.join("data").is_symlink(),
                "restore destination occupied"
            );
            fs::rename(scratch.join("data"), dest.join("data"))?;
            store::sync_dir(&dest)?;
            check(&dest, &receipt["material"], key)?;
            if dest.join("retired.json").try_exists()? {
                fs::remove_file(dest.join("retired.json"))?;
                store::sync_dir(&dest)?;
            }
            restored.push(json!({"stage":s.name,"key":key,"output":fresh["payload"]}));
        }
        job.objects.insert(s.name, dest);
    }
    out["restored"] = json!(restored);
    Ok(())
}
