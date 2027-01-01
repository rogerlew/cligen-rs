use anyhow::{Context, Result, ensure};
use cligen_hourly_parquet::{Limits, PROFILE, SCHEMA, StationReader};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{collections::HashSet, fs, io::Cursor, path::Path};

#[derive(Deserialize)]
pub struct Entry {
    pub network: String,
    pub station: String,
    path: String,
    sha256: String,
    bytes: u64,
    offset_hours: i64,
    first_utc_hour: i64,
    end_utc_hour: i64,
    database_sha256: String,
    input_manifest_sha256: String,
    pub hours: u64,
    pub dates: u64,
}
#[derive(Deserialize)]
pub struct Catalog {
    contract: String,
    schema: String,
    profile: String,
    clock: String,
    encoder_revision: String,
    source_release: String,
    pub stations: Vec<Entry>,
}

fn checked(path: &Path, digest: &str, limit: u64) -> Result<Vec<u8>> {
    let meta = path
        .symlink_metadata()
        .with_context(|| path.display().to_string())?;
    ensure!(
        meta.is_file() && meta.len() <= limit,
        "invalid input {}",
        path.display()
    );
    let bytes = fs::read(path)?;
    ensure!(
        format!("{:x}", Sha256::digest(&bytes)) == digest,
        "digest mismatch {}",
        path.display()
    );
    Ok(bytes)
}
impl Catalog {
    pub fn open(root: &Path, expected: &str) -> Result<Self> {
        let bytes = checked(&root.join("catalog.json"), expected, 16 << 20)?;
        let c: Self = serde_json::from_slice(&bytes)?;
        ensure!(
            c.contract == "cligen-hourly-catalog-v1"
                && c.schema == SCHEMA
                && c.profile == PROFILE
                && c.clock == "fixed-offset-start-v1"
                && !c.stations.is_empty(),
            "unknown or empty release"
        );
        ensure!(
            root.join("stations").symlink_metadata()?.is_dir(),
            "invalid station directory"
        );
        let mut ids = HashSet::new();
        let mut paths = HashSet::new();
        for s in &c.stations {
            let name = format!("{}-{}", s.network, s.station.replace(':', "-"));
            ensure!(
                name.bytes().all(|x| x.is_ascii_alphanumeric() || x == b'-')
                    && s.path == format!("stations/{name}.parquet"),
                "unexpected station path"
            );
            ensure!(
                ids.insert((&s.network, &s.station)) && paths.insert(&s.path),
                "duplicate station"
            );
        }
        Ok(c)
    }
    pub fn reader(&self, root: &Path, e: &Entry) -> Result<StationReader> {
        let bytes = checked(&root.join(&e.path), &e.sha256, 16 << 20)?;
        ensure!(bytes.len() as u64 == e.bytes, "station length");
        let reader = StationReader::open(Cursor::new(bytes), Limits::default())?;
        let meta = reader.metadata();
        let s = &meta.station;
        ensure!(
            s.network == e.network
                && s.station == e.station
                && s.offset_hours == e.offset_hours
                && s.first_utc_hour == e.first_utc_hour
                && s.end_utc_hour == e.end_utc_hour
                && (s.end_utc_hour - s.first_utc_hour) as u64 == e.hours,
            "station identity or clock"
        );
        let origin = &meta.source;
        ensure!(
            origin.encoder_revision == self.encoder_revision
                && origin.release_id == self.source_release
                && origin.database_sha256 == e.database_sha256
                && origin.input_manifest_sha256.as_ref() == Some(&e.input_manifest_sha256),
            "lineage"
        );
        Ok(reader)
    }
    pub fn select(&self, root: &Path, keys: &[String]) -> Result<Vec<StationReader>> {
        let mut seen = HashSet::new();
        keys.iter()
            .map(|key| {
                ensure!(seen.insert(key), "duplicate site {key}");
                let (net, id) = key.split_once('/').context("expected NETWORK/STATION")?;
                let site = self
                    .stations
                    .iter()
                    .find(|e| e.network == net && e.station == id)
                    .with_context(|| format!("unknown site {key}"))?;
                self.reader(root, site)
            })
            .collect()
    }
}
