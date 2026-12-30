//! Catalog semantics are checked against the receipts, separately from byte integrity.
use super::*;
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};

pub const SAMPLE: &[&str] = &[
    "data/ghcn.hourly/2024/GHCNh_USW00003047_2024.parquet",
    "data/ghcn.daily/monthly-09.parquet",
    "data/snotel.primary/parquet/HOURLY/1067_CA_SNTL_HOURLY_0_0_2022_2024.parquet",
    "data/snotel.primary/parquet/HOURLY/1067_CA_SNTL_HOURLY_0_0_2022_2024.json",
    "data/snotel.catalog/roster.parquet",
    "data/ghcn.era/grid/438_98.parquet",
    "data/ghcn.era/grid/438_98.json",
    "data/snotel.precip/grid/518_250.parquet",
    "data/snotel.precip/grid/518_250.json",
];
pub const ABSENT: &str = "data/snotel.catalog/no-response.json";

pub fn calendar(root: &Path) -> Result<Value> {
    let v = daily::duck(root, include_str!("calendar.sql"))?;
    let expected: Value = serde_json::from_str(include_str!("calendar.json"))?;
    ensure!(v == expected, "calendar or observation mask changed: {v}");
    Ok(v)
}

pub fn receipts(root: &Path, entries: &[Entry], full: bool) -> Result<(Value, Vec<String>)> {
    let by_name: BTreeMap<_, _> = entries.iter().map(|e| (e.path.as_str(), e)).collect();
    let mut queue = BTreeMap::new();
    if full {
        for (kind, file) in [("primary", "queue"), ("supplement", "weather/queue")] {
            for line in fs::read_to_string(root.join("data/snotel.catalog").join(file))?.lines() {
                let job = line
                    .split_whitespace()
                    .next()
                    .context("missing AWDB job")?
                    .to_owned();
                ensure!(
                    queue.insert(job, (kind, line.to_owned())).is_none(),
                    "duplicate AWDB job"
                );
            }
        }
    }
    let mut partial = 0;
    let mut jobs = 0;
    let mut pairs = BTreeMap::<&str, usize>::new();
    for e in entries {
        let Some(stem) = e.path.strip_suffix(".parquet") else {
            continue;
        };
        let group = e.path.split('/').nth(1).unwrap();
        let awdb = matches!(group, "snotel.primary" | "snotel.supplement");
        if !awdb
            && !matches!(
                group,
                "ghcn.era"
                    | "ghcn.prism"
                    | "ghcn.obstime"
                    | "snotel.thermal"
                    | "snotel.precip"
                    | "snotel.forcing"
            )
        {
            continue;
        }
        let side = format!("{stem}.json");
        ensure!(
            by_name.contains_key(side.as_str()),
            "missing declared sidecar {side}"
        );
        let meta: Value = read(&root.join(&side))?;
        let hash = meta.get("parquet_sha256").unwrap_or(&meta["sha256"]);
        ensure!(hash == &e.sha256, "sidecar payload digest differs: {side}");
        *pairs.entry(group).or_default() += 1;
        if !awdb {
            continue;
        }
        jobs += 1;
        let is_partial = side.contains("/partial/");
        partial += usize::from(is_partial);
        if full {
            let job = stem.rsplit('/').next().unwrap();
            let (kind, request) = queue
                .remove(job)
                .with_context(|| format!("unlisted AWDB job {job}"))?;
            let actual = meta["request"].as_str().context("missing request")?;
            ensure!(group == format!("snotel.{kind}"), "wrong queue {job}");
            let a: Vec<_> = actual.split_whitespace().collect();
            let b: Vec<_> = request.split_whitespace().collect();
            ensure!(
                a.len() == 6 && b.len() == 6 && a[..5] == b[..5],
                "wrong request for {job}"
            );
            let allowed: BTreeSet<_> = b[5].split(',').collect();
            ensure!(
                if is_partial {
                    a[5].split(',').all(|s| allowed.contains(s))
                } else {
                    a == b
                },
                "invalid AWDB elements {job}"
            );
        }
    }
    if full {
        ensure!(
            jobs == 11812 && partial == 800 && queue.len() == 16008,
            "AWDB coverage changed"
        );
    }
    let absent = queue.into_keys().collect::<Vec<_>>();
    Ok((
        json!({"pairs":pairs,"responses":jobs,"partial":partial,"no_response":if full{Some(absent.len())}else{None}}),
        absent,
    ))
}

pub fn interpretation(id: &str) -> &'static str {
    match id {
        "ghcn.hourly" | "ghcn.catalog" => {
            "NOAA GHCNh 1980-2025. UTC report times and original element units, quality codes and remarks. No resampling."
        }
        "ghcn.daily" | "ghcn.metadata" => {
            "GHCNd 3.35-upd-2026122518, US 1980-2025. Civil dates, native 269-byte lines. PRCP tenths of mm including M/Q/S flags."
        }
        "ghcn.obstime" => {
            "NOAA by-station PRCP dates, tenths of mm and original report HHMM. Retain source and flags."
        }
        "ghcn.crn" | "ghcn.solar" => {
            "USCRN hourly products. Keep native clocks, raw text, packed fields and source receipts."
        }
        "ghcn.era" | "snotel.thermal" | "snotel.precip" | "snotel.forcing" | "ghcn.prism" => {
            "Copernicus ERA5 via Open-Meteo or PRISM. Read grid ID, time origin, offsets, accumulation shifts and units from paired JSON. Retain next-day PRISM boundary."
        }
        "snotel.catalog" | "snotel.primary" | "snotel.supplement" => {
            "NRCS AWDB. Preserve requested periods, sensor ordinals, quality flags and stored units. Hourly and daily period keys use local epoch hours and roster offsets."
        }
        "ghcn.clocks" => "Fixed winter offsets in hours, 2025-01-15.",
        "ghcn.terrain" => "USGS 2024 NED sampled support only. No live DEM paths.",
        "common.i7" => {
            "Paired development files and inventory only. Retain I2 donor IDs and native event clocks."
        }
        "common.climate" => "Koppen-Geiger class grid with header and Fullhart factors.",
        _ => {
            "Frozen membership, exclusions or review decisions. Apply the versioned network policy."
        }
    }
}
