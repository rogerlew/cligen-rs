//! Pinned B5 -> Q0 metadata and E2 manifests. No path is taken from an
//! unverified catalog. Every E2 partition is hashed even on a cache hit.
use super::*;
use chrono::{Datelike, NaiveDateTime};
use std::collections::HashSet;

const Q0: &str = include_str!(
    "../../../../docs/work-packages/20261231-station-explorer-refresh/artifacts/q0.json"
);
pub const E2: &str = include_str!(
    "../../../../docs/work-packages/20261231-station-explorer-e2/artifacts/catalog.sha256"
);
pub const B5: [(&str, &str); 2] = [
    (
        "ghcn",
        "641550c2b4c175ee7bfff7e82ee5100c76e31749659b5a8f1fc37187021c8d68",
    ),
    (
        "snotel",
        "89e91c7371b1449fcd727666e946912bbd8de2fe3dcb146abcca06bb6cfb16b9",
    ),
];

pub struct Job {
    pub id: String,
    pub dir: PathBuf,
    pub item: Value,
    pub site: Value,
    pub key: String,
    pub first: i64,
    pub end: i64,
    pub dates: usize,
    pub info: Value,
}
fn list(path: &Path, expected: &str) -> Result<Vec<Value>> {
    let bytes = regular(path)?;
    ensure!(sha(&bytes) == expected, "catalog digest {}", path.display());
    Ok(serde_json::from_slice(&bytes)?)
}
fn b5(root: &Path, q: &Value) -> Result<()> {
    let current: Value = serde_json::from_slice(&regular(&root.join("current.json"))?)?;
    let releases = root.join("releases");
    directory(&releases)?;
    B5.par_iter()
        .enumerate()
        .try_for_each(|(i, &(network, id))| -> Result<()> {
            ensure!(current[network]["release_id"] == id, "unexpected B5 pair");
            let path = releases.join(id);
            directory(&path)?;
            let receipt: Value = serde_json::from_slice(&regular(&path.join("receipt.json"))?)?;
            let source = &q["sources"][i];
            ensure!(
                receipt["network"] == network
                    && receipt["schema"] == source["schema_id"]
                    && receipt["terminal"] == current[network]["terminal"]
                    && receipt["sha256"] == source["file_sha256"],
                "B5 receipt {network}"
            );
            ensure!(
                hash_file(&path.join("climate.duckdb"))? == source["file_sha256"],
                "B5 digest {network}"
            );
            Ok(())
        })
}
pub fn load(args: &Args) -> Result<Vec<Job>> {
    let q: Value = serde_json::from_str(Q0)?;
    let records = list(&args.records.join("catalog.json"), E2.trim())?;
    let sites = list(
        &args.catalog,
        q["assets"]["catalog.json"]["sha256"]
            .as_str()
            .context("Q0 SHA")?,
    )?;
    ensure!(
        records.len() == 1729 && sites.len() == records.len(),
        "B5 roster length"
    );
    b5(&args.b5, &q)?;
    let jobs = records
        .into_par_iter()
        .zip(sites)
        .map(|(item, site)| Job::new(&args.records, item, site, &q))
        .collect::<Result<Vec<_>>>()?;
    let mut keys = HashSet::new();
    ensure!(jobs.iter().all(|j| keys.insert(&j.id)), "duplicate station");
    for src in q["sources"].as_array().unwrap() {
        let part = jobs.iter().filter(|j| j.site["network"] == src["network"]);
        ensure!(
            part.clone().count() == src["stations"]
                && part.clone().map(|j| j.end - j.first).sum::<i64>() == src["hours_total"]
                && part.map(|j| j.dates).sum::<usize>() == src["dates"],
            "B5 counts"
        );
    }
    Ok(jobs)
}
fn local(site: &Value, k: &str) -> Result<NaiveDateTime> {
    let dt = NaiveDateTime::parse_from_str(
        site[k].as_str().context("local date")?,
        "%Y-%m-%d %H:%M:%S",
    )?;
    ensure!(dt.and_utc().timestamp() % 3600 == 0, "unaligned hour");
    Ok(dt)
}
impl Job {
    fn new(root: &Path, item: Value, site: Value, q: &Value) -> Result<Self> {
        let network = site["network"].as_str().context("network")?;
        let station = site["station"].as_str().context("station")?;
        let id = format!("{network}-{}", station.replace(':', "-"));
        ensure!(
            id == item["key"] && id.bytes().all(|v| v.is_ascii_alphanumeric() || v == b'-'),
            "station key {id}"
        );
        let dir = root.join(&id);
        directory(&dir)?;
        let bytes = regular(&dir.join("manifest.json"))?;
        ensure!(sha(&bytes) == item["sha256"], "manifest {id}");
        let mut info: Value = serde_json::from_slice(&bytes)?;
        let src = q["sources"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["network"] == network)
            .context("network source")?;
        ensure!(
            info["key"] == id
                && info["release"] == q["release"]
                && info["source"] == *src
                && info["schema"]["id"] == "station-record-v1",
            "source {id}"
        );
        for k in ["network", "station", "offset_hours"] {
            ensure!(info[k] == site[k], "E2 identity {id} {k}")
        }
        let start = local(&site, "first_local")?;
        let last = local(&site, "last_local")?;
        let offset = site["offset_hours"].as_i64().context("offset")?;
        let first = start.and_utc().timestamp() / 3600 - offset;
        let end = last.and_utc().timestamp() / 3600 - offset + 1;
        ensure!(
            first < end && end - first == site["span_hours"] && item["hours"] == site["span_hours"],
            "span {id}"
        );
        let dates = (last.date() - start.date()).num_days() as usize + 1;
        let years = info["years"].as_array_mut().context("years")?;
        ensure!(
            years.len() == item["years"]
                && years.len() == (last.year() - start.year() + 1) as usize,
            "annual count"
        );
        for (y, part) in (start.year()..=last.year()).zip(years) {
            ensure!(part["year"] == y, "year order");
            // The verified E2 digest already covers the explorer's monthly diagnostics.
            part.as_object_mut()
                .context("year object")?
                .remove("months");
            plain(&dir.join(format!("{y}.parquet")))?;
        }
        plain(&dir.join("daily.parquet"))?;
        let mut job = Self {
            id,
            dir,
            item,
            site,
            key: String::new(),
            first,
            end,
            dates,
            info,
        };
        job.key = job.identity();
        Ok(job)
    }
    pub fn identity(&self) -> String {
        digest(
            &json!({"stage":"hourly-export-v1","schema":SCHEMA,"profile":PROFILE,"revision":REVISION,
        "implementation":implementation(),"input":self.item,"site":self.site,"database":self.info["source"]["file_sha256"]}),
        )
    }
    pub fn check_inputs(&self) -> Result<()> {
        for y in self.info["years"].as_array().unwrap() {
            ensure!(
                hash_file(&self.dir.join(format!("{}.parquet", y["year"])))? == y["parquet_sha256"],
                "annual partition {}",
                y["year"]
            );
        }
        ensure!(
            hash_file(&self.dir.join("daily.parquet"))? == self.info["daily_sha256"],
            "daily partition"
        );
        Ok(())
    }
    pub fn entry(&self, hash: &str, size: u64, exact: u64) -> Value {
        let mut v = json!({"key":self.key,"path":format!("stations/{}.parquet",self.id),
        "sha256":hash,"bytes":size,"input_manifest_sha256":self.item["sha256"],
        "database_sha256":self.info["source"]["file_sha256"],"first_utc_hour":self.first,
        "end_utc_hour":self.end,"first_date":&self.site["first_local"].as_str().unwrap()[..10],
        "last_date":&self.site["last_local"].as_str().unwrap()[..10],"hours":self.end-self.first,
        "dates":self.dates,"years":self.item["years"],"exact_dates":exact});
        for k in [
            "network",
            "station",
            "name",
            "latitude",
            "longitude",
            "elevation_m",
            "offset_hours",
        ] {
            v[k] = self.site[k].clone()
        }
        v
    }
}
