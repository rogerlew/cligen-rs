//! Verify the frozen inputs before resolving Q1 records to validation results.
//! Invoked in a private staging directory by replay.sh.
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::{self, BufReader},
    thread,
};

fn hash(path: &str) -> Result<String> {
    let mut state = Sha256::new();
    io::copy(
        &mut BufReader::with_capacity(1024 * 1024, File::open(path)?),
        &mut state,
    )?;
    Ok(format!("{:x}", state.finalize()))
}

fn verify(path: &str, expected: &Value) -> Result<()> {
    ensure!(hash(path)? == *expected, "validation input changed: {path}");
    Ok(())
}

fn read(path: &str) -> Result<Value> {
    Ok(serde_json::from_reader(File::open(path)?)?)
}

fn main() -> Result<()> {
    let q0 = read("q0/manifest.json")?;
    let q1 = read("q1/manifest.json")?;
    let release = "ghcn-v2-snotel-v3";
    ensure!(
        q1["format"] == "station-explorer-q1-v1"
            && q0["format"] == "station-explorer-q0-v1"
            && q0["release"] == release
            && q1["release"] == release,
        "unexpected release"
    );
    verify("q0/manifest.json", &q1["q0_manifest_sha256"])?;
    verify(
        "q1/evidence.parquet",
        &q1["assets"]["evidence.parquet"]["sha256"],
    )?;
    let manifest = hash("q1/manifest.json")?;
    let pins = include_str!(
        "../../../../../docs/work-packages/20261230-station-explorer-q2/artifacts/receipts.sha256"
    );
    for row in pins.lines() {
        let (expected, path) = row.split_once("  ").context("invalid receipt pin")?;
        verify(&format!("receipts/{path}"), &json!(expected))?;
    }
    thread::scope(|scope| -> Result<()> {
        let ghcn = scope.spawn(|| verify("g.duckdb", &q0["sources"][0]["file_sha256"]));
        verify("s.duckdb", &q0["sources"][1]["file_sha256"])?;
        ghcn.join()
            .map_err(|_| anyhow::anyhow!("input hash worker"))?
    })?;
    let script = fs::read_to_string("attach.sql")?
        + "\n"
        + include_str!("../../views.sql")
        + "\n"
        + include_str!("../receipts.sql")
        + "\n"
        + include_str!("../links.sql")
        + "\n"
        + include_str!("../export.sql")
        + "\n"
        + include_str!("../check.sql");
    fs::write("pipeline.sql", script)?;
    let status = std::process::Command::new("duckdb")
        .args(["-bail", "-batch", "-list", "-init", "/dev/null", ":memory:"])
        .stdin(File::open("pipeline.sql")?)
        .status()?;
    ensure!(status.success(), "validation pipeline failed");
    let records: Vec<Value> = serde_json::from_reader(File::open("out/receipts.json")?)?;
    ensure!(records.len() == 24);
    for r in records {
        let relative = r["source"]
            .as_str()
            .and_then(|p| p.strip_prefix("docs/work-packages/"))
            .context("unknown source")?;
        ensure!(
            pins.lines()
                .any(|row| row.split_once("  ").is_some_and(|(_, p)| p == relative)),
            "unbound receipt"
        );
    }
    let mut assets = serde_json::Map::new();
    for name in ["links.parquet", "receipts.json"] {
        let path = format!("out/{name}");
        assets.insert(
            name.into(),
            json!({"sha256":hash(&path)?,"bytes":fs::metadata(path)?.len()}),
        );
    }
    verify("q1/manifest.json", &json!(manifest))?;
    let receipt = json!({"format":"station-explorer-q2-v1","release":release,
        "q1_manifest_sha256":manifest,"assets":assets,"grade_policy":null});
    fs::write(
        "out/manifest.json",
        serde_json::to_string_pretty(&receipt)? + "\n",
    )?;
    Ok(())
}
