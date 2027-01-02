//! Write independent local-year Parquet files and an offline browser projection.
//! Calendar order comes from the hourly key, never from Parquet row order.
use anyhow::{Context, Result, ensure};
use base64::{Engine, engine::general_purpose::STANDARD};
use chrono::{DateTime, Datelike, NaiveDate};
use flate2::{Compression, write::GzEncoder};
use polars_core::prelude::*;
use polars_io::prelude::*;
use rayon::prelude::*;
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::Write,
};

#[derive(Deserialize)]
struct Site {
    network: String,
    station: String,
    site: usize,
    offset_hours: i32,
    lo: i32,
    n: i32,
}

fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn load(dir: &str, site: usize, key: &str, start: i32, n: usize) -> Result<DataFrame> {
    let mut df = DataFrame::empty();
    for entry in fs::read_dir(format!("{dir}/site={site}"))? {
        let batch = ParquetReader::new(File::open(entry?.path())?)
            .read_parallel(ParallelStrategy::None)
            .finish()?;
        df.vstack_mut(&batch)?;
    }
    ensure!(df.height() == n, "{dir} length");
    let mut indices = vec![u32::MAX; n];
    for (i, k) in df.column(key)?.i32()?.iter().enumerate() {
        let j = (k.context("null time")? - start) as usize;
        ensure!(
            j < n && indices[j] == u32::MAX,
            "{dir} duplicate or outside span"
        );
        indices[j] = i as u32;
    }
    let mut sorted = df.take(&IdxCa::from_vec("".into(), indices))?;
    sorted.rechunk_mut();
    Ok(sorted)
}
fn parquet(path: &str, mut df: DataFrame) -> Result<String> {
    let mut buf = Vec::new();
    ParquetWriter::new(&mut buf)
        .set_parallel(false)
        .with_compression(ParquetCompression::Zstd(None))
        .finish(&mut df)?;
    fs::write(path, &buf)?;
    Ok(sha(&buf))
}

const FIELDS: [&str; 7] = [
    "temp_c",
    "rh_pct",
    "dew_c",
    "precip_mm",
    "wind_ms",
    "solar_j_m2",
    "wind_deg",
];
const META: [&str; 13] = [
    "fill_mask",
    "outside_mask",
    "review_mask",
    "temp_grade",
    "rh_grade",
    "dew_grade",
    "rain_grade",
    "speed_grade",
    "solar_grade",
    "bearing_grade",
    "rain_ingest",
    "rain_control",
    "rain_method",
];
type Counts = [[u32; 5]; 6];

fn count(m: &mut Counts, a: &[u8; 13]) {
    for (v, c) in m.iter_mut().enumerate() {
        let bit = 1 << v;
        let k = if a[1] & bit != 0 {
            3
        } else if a[0] & bit != 0 {
            2
        } else if a[3 + v] == 1 {
            1
        } else {
            0
        };
        c[k] += 1;
        c[4] += u32::from(a[2] & bit != 0);
    }
}

fn local_hour(year: i32) -> i32 {
    (NaiveDate::from_ymd_opt(year, 1, 1)
        .unwrap()
        .and_hms_opt(0, 0, 0)
        .unwrap()
        .and_utc()
        .timestamp()
        / 3600) as i32
}
fn year_of(hour: i32) -> i32 {
    DateTime::from_timestamp(i64::from(hour) * 3600, 0)
        .unwrap()
        .year()
}

// Values use column-major IEEE doubles. NaN means missing, +infinity copies
// the matching assembled value into the raw channel. Neither is a data value.
fn pack(df: &DataFrame, first: i32, year: i32, months: &mut [Counts; 12]) -> Result<String> {
    let n = df.height();
    let mut buf = Vec::with_capacity(125 * n);
    for raw in [false, true] {
        for name in FIELDS {
            let value = df.column(name)?.f64()?;
            let src = if raw {
                df.column(&format!("obs_{name}"))?.f64()?
            } else {
                value
            };
            for (i, x) in src.iter().enumerate() {
                ensure!(x.is_none_or(f64::is_finite), "nonfinite {name}");
                let code = if raw
                    && x.is_some()
                    && x.map(f64::to_bits) == value.get(i).map(f64::to_bits)
                {
                    f64::INFINITY
                } else {
                    x.unwrap_or(f64::NAN)
                };
                buf.extend_from_slice(&code.to_le_bytes());
            }
        }
    }
    let cols = META
        .map(|k| df.column(k)?.i32())
        .into_iter()
        .collect::<PolarsResult<Vec<_>>>()?;
    let month_starts: [i32; 12] = std::array::from_fn(|m| {
        local_hour(year)
            + 24 * NaiveDate::from_ymd_opt(year, m as u32 + 1, 1)
                .unwrap()
                .ordinal0() as i32
    });
    let mut m = 0;
    for i in 0..n {
        let mut a = [0; 13];
        for (v, col) in a.iter_mut().zip(&cols) {
            *v = u8::try_from(col.get(i).unwrap_or(0))?;
        }
        ensure!(
            a[0] & a[1] == 0 && a[0] | a[1] | a[2] < 64 && a[3..10].iter().all(|v| *v <= 3),
            "invalid mask or grade"
        );
        while m < 11 && first + i as i32 >= month_starts[m + 1] {
            m += 1;
        }
        count(&mut months[m], &a);
        buf.extend(a);
    }
    let mut gzip = GzEncoder::new(Vec::new(), Compression::fast());
    gzip.write_all(&buf)?;
    Ok(STANDARD.encode(gzip.finish()?))
}

fn station(s: &Site, pin: &Value) -> Result<Value> {
    ensure!(
        matches!(s.network.as_str(), "GHCN" | "SNOTEL")
            && s.station
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || c == b':')
    );
    let key = format!("{}-{}", s.network, s.station.replace(':', "-"));
    let path = format!("out/{key}");
    fs::create_dir(&path)?;
    let hi = s.lo + s.n;
    let df = load(
        "hours",
        s.site,
        "utc_hour",
        s.lo - s.offset_hours,
        s.n as usize,
    )?;
    let days = load(
        "days",
        s.site,
        "local_day",
        s.lo / 24,
        ((hi + 23) / 24 - s.lo / 24) as usize,
    )?;
    let rejected = days.column("pulse_rejected")?.bool()?;
    let reported = days.column("reported_precip_mm")?.f64()?;
    let grades = days.column("precip_grade")?.i32()?;
    let review = days.column("timing_review")?.bool()?;
    let action = days.column("porter_action")?.str()?;
    let lens = days.column("n_hours")?.i32()?;
    let mut years = vec![];
    for year in year_of(s.lo)..=year_of(hi - 1) {
        let start = local_hour(year);
        let first = s.lo.max(start);
        let end = hi.min(local_hour(year + 1));
        let n = (end - first) as usize;
        let hours = df.slice((first - s.lo).into(), n);
        let mut months = [Counts::default(); 12];
        let payload = pack(&hours, first, year, &mut months)?;
        let mut controls = vec![];
        for d in first / 24..(end + 23) / 24 {
            let i = (d - s.lo / 24) as usize;
            ensure!(
                lens.get(i) == Some(end.min(d * 24 + 24) - first.max(d * 24)),
                "daily length"
            );
            if reported.get(i).is_some()
                || rejected.get(i) == Some(true)
                || review.get(i).is_some()
                || action.get(i).is_some()
                || grades.get(i) != Some(0)
            {
                controls.push(json!([
                    d - start / 24,
                    reported.get(i),
                    grades.get(i),
                    review.get(i),
                    action.get(i),
                    rejected.get(i).unwrap_or(false)
                ]));
            }
        }
        let body = json!({"key":key,"year":year,"first":first-start,"hours":n,"controls":controls,"payload":payload});
        let data = serde_json::to_string(&body)?;
        fs::write(
            format!("{path}/{year}.js"),
            format!(
                "stationRecords.receive({});\n",
                serde_json::to_string(&data)?
            ),
        )?;
        let digest = parquet(&format!("{path}/{year}.parquet"), hours)?;
        years.push(json!({"year":year,"months":months,"hours":n,"parquet_sha256":digest,"data_sha256":sha(data.as_bytes())}));
    }
    let daily = parquet(&format!("{path}/daily.parquet"), days)?;
    let source = pin["sources"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["network"] == s.network)
        .context("network")?;
    let manifest = json!({"key":key,"network":s.network,"station":s.station,"release":pin["release"],"source":source,
        "offset_hours":s.offset_hours,"years":years,"daily_sha256":daily,
        "schema":serde_json::from_str::<Value>(include_str!("../schema.json"))?});
    let index = serde_json::to_string(&manifest)?;
    fs::write(format!("{path}/manifest.json"), &index)?;
    fs::write(
        format!("{path}/index.js"),
        format!(
            "stationRecords.receive({});\n",
            serde_json::to_string(&index)?
        ),
    )?;
    Ok(json!({"key":key,"hours":s.n,"years":years.len(),"sha256":sha(index.as_bytes())}))
}

fn main() -> Result<()> {
    let sites: Vec<Site> = serde_json::from_slice(&fs::read("sites.json")?)?;
    let pin: Value = serde_json::from_str(include_str!(
        "../../../../../docs/work-packages/20261231-station-explorer-refresh/artifacts/q0.json"
    ))?;
    ensure!(sites.len() == 1729 && sites.iter().map(|s| s.n).sum::<i32>() == 325427975);
    fs::create_dir("out")?;
    // Polars also dispatches workers. Limit the live station frames even
    // when a waiting Rayon worker steals unrelated queued work.
    let mut catalog = Vec::with_capacity(sites.len());
    for batch in sites.chunks(rayon::current_num_threads() * 2) {
        catalog.extend(
            batch
                .par_iter()
                .map(|s| station(s, &pin).with_context(|| s.station.clone()))
                .collect::<Result<Vec<_>>>()?,
        );
    }
    fs::write("out/catalog.json", serde_json::to_vec(&catalog)?)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn calendar() {
        assert_eq!(local_hour(2025) - local_hour(2024), 366 * 24);
        assert_eq!(year_of(local_hour(2025) - 1), 2024);
    }
    #[test]
    fn review_is_independent() {
        let mut m = Counts::default();
        count(&mut m, &[1, 2, 5, 1, 1, 1, 3, 0, 0, 0, 0, 0, 0]);
        assert_eq!(m[0], [0, 0, 1, 0, 1]);
        assert_eq!(m[1], [0, 0, 0, 1, 0]);
        assert_eq!(m[2], [0, 1, 0, 0, 1]);
        assert_eq!(m[3], [1, 0, 0, 0, 0]);
    }
}
