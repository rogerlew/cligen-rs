//! Pin the native files to the Q0 catalog and bind all output assets to it.
use anyhow::{Result, ensure};
use rayon::prelude::*;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::{self, BufReader},
};

fn hash(path: &str) -> Result<String> {
    let mut state = Sha256::new();
    io::copy(
        &mut BufReader::with_capacity(1024 * 1024, File::open(path)?),
        &mut state,
    )?;
    Ok(format!("{:x}", state.finalize()))
}

pub fn verify() -> Result<()> {
    let q: Value = serde_json::from_reader(File::open("q0/manifest.json")?)?;
    ensure!(q["release"] == "ghcn-v2-snotel-v3" && q["format"] == "station-explorer-q0-v1");
    for name in [
        "fields.json",
        "monthly.parquet",
        "observed_monthly.parquet",
        "support.parquet",
    ] {
        ensure!(
            q["assets"][name]["sha256"] == hash(&format!("q0/{name}"))?,
            "Q0 asset drift: {name}"
        );
    }
    ["g.duckdb", "s.duckdb"]
        .par_iter()
        .enumerate()
        .try_for_each(|(idx, path)| -> Result<()> {
            ensure!(
                q["sources"][idx]["file_sha256"] == hash(path)?,
                "Q0 input drift: {path}"
            );
            Ok(())
        })?;
    fs::write("verified.sha256", hash("q0/manifest.json")?)?;
    Ok(())
}

pub fn publish() -> Result<()> {
    let manifest = hash("q0/manifest.json")?;
    ensure!(manifest == fs::read_to_string("verified.sha256")?);
    let mut assets = serde_json::Map::new();
    for name in [
        "evidence.parquet",
        "wind_sectors.parquet",
        "channels.parquet",
        "dictionary.json",
    ] {
        let path = format!("out/{name}");
        assets.insert(
            name.into(),
            json!({"sha256":hash(&path)?,"bytes":fs::metadata(path)?.len()}),
        );
    }
    let receipt = json!({"format":"station-explorer-q1-v1","release":"ghcn-v2-snotel-v3",
        "q0_manifest_sha256":manifest,"assets":assets,"grade_policy":null,
        "scope":"retrospective research only","profiles":10248,"parameters":21,"records":215208});
    fs::write(
        "out/manifest.json",
        serde_json::to_string_pretty(&receipt)? + "\n",
    )?;
    Ok(())
}
