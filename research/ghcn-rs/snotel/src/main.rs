//! NRCS AWDB archive. Preserve edited, original and suspect readings separately.
mod baseline;
mod grid;
mod impute;
mod rain_grid;
mod screen;
use anyhow::{Context, Result, bail, ensure};
use chrono::{NaiveDate, NaiveDateTime};
use polars_core::prelude::*;
use polars_io::prelude::*;
use rayon::prelude::*;
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeSet,
    fs::{self, File},
    path::Path,
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Station {
    station_triplet: String,
    data: Vec<Series>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Series {
    station_element: Value,
    values: Vec<Reading>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Reading {
    date: Option<String>,
    year: Option<i32>,
    month: Option<i32>,
    month_part: Option<String>,
    collection_date: Option<String>,
    value: Option<f64>,
    qc_flag: Option<String>,
    qa_flag: Option<String>,
    orig_value: Option<f64>,
    orig_qc_flag: Option<String>,
}

impl Reading {
    // Local hour from the Unix epoch for hourly and daily data. Longer periods use
    // YYYYMMpp, with pp=1/2 for a semimonth and zeros for inapplicable components.
    fn key(&self, freq: &str, lo: i32, hi: i32) -> Result<i32> {
        if matches!(freq, "HOURLY" | "DAILY") {
            let d = self.date.as_deref().context("missing date")?;
            let dt = if freq == "HOURLY" {
                NaiveDateTime::parse_from_str(d, "%Y-%m-%d %H:%M")?
            } else {
                NaiveDate::parse_from_str(d, "%Y-%m-%d")?
                    .and_hms_opt(0, 0, 0)
                    .unwrap()
            };
            let sec = dt.and_utc().timestamp();
            ensure!(
                sec % 3600 == 0 && (lo..=hi).contains(&chrono::Datelike::year(&dt)),
                "unexpected {freq} label {dt}"
            );
            return Ok((sec / 3600) as i32);
        }
        let y = self.year.context("year")?;
        let m = self.month.unwrap_or(0);
        let p = self.month_part.as_deref().unwrap_or("0").parse::<i32>()?;
        ensure!(
            (lo..=hi).contains(&y)
                && match freq {
                    "SEMIMONTHLY" => (1..=12).contains(&m) && (1..=2).contains(&p),
                    "MONTHLY" => (1..=12).contains(&m) && p == 0,
                    "WATER_YEAR" | "CALENDAR_YEAR" => m == 0 && p == 0,
                    _ => false,
                },
            "bad label {freq} {y}-{m}-{p} for {lo}..{hi}"
        );
        Ok(y * 10000 + m * 100 + p)
    }
}
fn digest(p: &Path) -> Result<String> {
    let mut h = Sha256::new();
    std::io::copy(&mut File::open(p)?, &mut h)?;
    Ok(format!("{:x}", h.finalize()))
}
fn csv_key(s: &Value) -> Result<String> {
    let code = s["elementCode"].as_str().context("code")?;
    let n = s["ordinal"].as_i64().context("ordinal")?;
    let h = s["heightDepth"]
        .as_i64()
        .map(|x| x.to_string())
        .unwrap_or_default();
    Ok(format!("{code}:{h}:{n}"))
}
#[derive(Clone, Copy, PartialEq)]
enum Action {
    Pack,
    Verify,
    Prune,
}

// Bind the retirement record to the exact receipt, including both original hashes.
// A missing raw file alone is never evidence that it was deliberately retired.
fn check_files(
    line: &str,
    src: &Path,
    parquet: &Path,
    receipt: &Path,
    prune: bool,
) -> Result<bool> {
    let bytes = fs::read(receipt)?;
    let r: Value = serde_json::from_slice(&bytes)?;
    ensure!(
        r["schema"] == "awdb-1" && r["request"] == line,
        "receipt mismatch"
    );
    ensure!(
        r["parquet_sha256"] == digest(parquet)?,
        "Parquet digest mismatch"
    );
    let marker = receipt.with_extension("pruned");
    let fingerprint = format!("{:x}\n", Sha256::digest(&bytes));
    if !src.try_exists()? {
        ensure!(
            fs::read_to_string(&marker).context("missing source without retirement record")?
                == fingerprint,
            "retirement record mismatch"
        );
        return Ok(false);
    }
    ensure!(r["source_sha256"] == digest(src)?, "raw digest mismatch");
    if !prune {
        return Ok(false);
    }
    // If interrupted before unlinking, a retry verifies both files again.
    let tmp = marker.with_extension("pruned.tmp");
    fs::write(&tmp, fingerprint)?;
    fs::rename(tmp, marker)?;
    fs::remove_file(src)?;
    Ok(true)
}
fn pack(line: &str, action: Action) -> Result<bool> {
    let fields: Vec<_> = line.split_ascii_whitespace().collect();
    ensure!(fields.len() == 6);
    let [key, id, freq, lo, hi, codes] = fields[..] else {
        unreachable!()
    };
    ensure!(
        [key, freq]
            .iter()
            .all(|s| s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')),
        "invalid archive path"
    );
    let src = format!("raw-json/{key}.json.zst");
    let dest = format!("parquet/{freq}/{key}");
    let parquet = format!("{dest}.parquet");
    let sidecar = format!("{dest}.json");
    if Path::new(&sidecar).is_file() && Path::new(&parquet).is_file() {
        if action != Action::Pack {
            return check_files(
                line,
                Path::new(&src),
                Path::new(&parquet),
                Path::new(&sidecar),
                action == Action::Prune,
            );
        }
        return Ok(false);
    }
    if !Path::new(&src).is_file() {
        ensure!(action == Action::Pack, "pending {key}");
        return Ok(false);
    }
    ensure!(
        action == Action::Pack,
        "missing packed file or receipt {key}"
    );
    let (lo, hi) = (lo.parse()?, hi.parse()?);
    let bytes = zstd::decode_all(File::open(&src)?)?;
    // A timed-out request may have been split into independent element sets.
    // Each zstd frame retains an unmodified AWDB JSON array.
    let mut reply = vec![];
    let mut batches = 0;
    for part in serde_json::Deserializer::from_slice(&bytes).into_iter::<Vec<Station>>() {
        let chunk = part?;
        ensure!(chunk.len() <= 1);
        reply.extend(chunk);
        batches += 1;
    }
    ensure!(batches > 0);
    drop(bytes);

    let mut missing: BTreeSet<&str> = codes.split(',').collect();
    let mut details = vec![];
    let mut series = vec![];
    let (mut period, mut values, mut orig) = (vec![], vec![], vec![]);
    let (mut qc, mut qa, mut oq, mut collected) = (vec![], vec![], vec![], vec![]);
    for station in &reply {
        ensure!(station.station_triplet == id);
        for data in &station.data {
            let e = &data.station_element;
            let sensor = csv_key(e)?;
            ensure!(
                e["durationName"] == freq && missing.remove(sensor.as_str()),
                "unexpected element {sensor} {freq}"
            );
            let mut last = None;
            let mut non_increasing = 0u64;
            for obs in &data.values {
                let stamp = obs.key(freq, lo, hi)?;
                non_increasing += u64::from(last.is_some_and(|x| x >= stamp));
                last = Some(stamp);
                period.push(stamp);
                values.push(obs.value);
                orig.push(obs.orig_value);
                qc.push(obs.qc_flag.as_deref());
                qa.push(obs.qa_flag.as_deref());
                oq.push(obs.orig_qc_flag.as_deref());
                collected.push(obs.collection_date.as_deref());
            }
            series.extend(std::iter::repeat_n(sensor, data.values.len()));
            details.push(
                json!({"element":e,"rows":data.values.len(),"non_increasing":non_increasing}),
            );
        }
    }
    let n = period.len();
    let mut frame = df!(
        "station" => vec![id;n],
        "element" => series,
        "period" => period,
        "value" => values,
        "qc" => qc,
        "qa" => qa,
        "original" => orig,
        "original_qc" => oq,
        "collection_date" => collected
    )?;
    fs::create_dir_all(format!("parquet/{freq}"))?;
    let tmp = format!("{parquet}.tmp");
    ParquetWriter::new(File::create(&tmp)?)
        .set_parallel(false)
        .finish(&mut frame)?;
    let receipt = json!({
        "schema": "awdb-1",
        "request": line,
        "station": id,
        "duration": freq,
        "rows": n,
        "returned": details,
        "absent": missing,
        "source_sha256": digest(Path::new(&src))?,
        "parquet_sha256": digest(Path::new(&tmp))?
    });
    fs::write(format!("{sidecar}.tmp"), serde_json::to_vec(&receipt)?)?;
    fs::rename(tmp, parquet)?;
    fs::rename(format!("{sidecar}.tmp"), sidecar)?;
    Ok(true)
}

fn main() -> Result<()> {
    let mode = std::env::args()
        .nth(1)
        .context("missing archive operation")?;
    if mode == "baselines" {
        return baseline::run(baseline::Suite::Baselines);
    }
    if mode == "experiments" {
        return baseline::run(baseline::Suite::Experiments);
    }
    if mode == "p6" {
        return baseline::run(baseline::Suite::P6);
    }
    if mode == "p7" {
        return baseline::run(baseline::Suite::P7);
    }
    if mode == "prism" {
        return baseline::run(baseline::Suite::Prism);
    }
    if mode == "validate-rain" {
        return baseline::run(baseline::Suite::Validation);
    }
    if mode == "rain-grid" || mode == "validation-grid" {
        return rain_grid::run(mode == "validation-grid");
    }
    if matches!(mode.as_str(), "temperature-predict" | "temperature-fill") {
        return screen::temperature::model::run(mode == "temperature-fill", false);
    }
    if mode == "thermal-validation-grid" {
        return screen::temperature::validation_grid();
    }
    if mode == "thermal-validation-predict" {
        return screen::temperature::model::run(false, true);
    }
    if mode == "temperature-restore" {
        return screen::temperature::restore();
    }
    if mode == "temperature-grid" {
        return screen::temperature::grid();
    }
    if matches!(
        mode.as_str(),
        "temperature-mask" | "thermal-validation-mask"
    ) {
        return screen::temperature::mask(mode == "thermal-validation-mask");
    }
    if mode == "screen" {
        return screen::run();
    }
    if mode == "precip" {
        return screen::precip::run();
    }
    if mode == "pilot" {
        return impute::run();
    }
    if mode == "grid" {
        return grid::run();
    }
    if matches!(mode.as_str(), "one" | "prune-one") {
        let line = std::env::args().skip(2).collect::<Vec<_>>().join(" ");
        pack(
            &line,
            if mode == "one" {
                Action::Pack
            } else {
                Action::Prune
            },
        )?;
        return Ok(());
    }
    let action = match mode.as_str() {
        "pack" => Action::Pack,
        "verify" => Action::Verify,
        "prune" => Action::Prune,
        _ => bail!(
            "expected pack, verify, prune, one, prune-one, grid, screen, precip, baselines, rain-grid, experiments, p6, p7, prism, validation-grid, validate-rain, temperature-mask, thermal-validation-mask, thermal-validation-grid, thermal-validation-predict, temperature-grid, temperature-predict, temperature-restore, temperature-fill or pilot"
        ),
    };
    let jobs = fs::read_to_string("queue")?;
    let results: Vec<_> = jobs
        .par_lines()
        .map(|job| pack(job, action).with_context(|| job.to_owned()))
        .collect();
    let count = results.iter().filter(|x| matches!(x, Ok(true))).count();
    let errors: Vec<_> = results.iter().filter_map(|r| r.as_ref().err()).collect();
    println!(
        "{}={count} errors={} requested={}",
        if action == Action::Prune {
            "pruned"
        } else {
            "new"
        },
        errors.len(),
        results.len()
    );
    for e in errors.iter().take(12) {
        eprintln!("{e:#}");
    }
    if !errors.is_empty() {
        bail!("archive checks failed")
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retirement_checks_every_file() -> Result<()> {
        let dir = std::env::temp_dir().join(format!("snotel-retire-{}", std::process::id()));
        fs::create_dir(&dir)?;
        let src = dir.join("data.json.zst");
        let parquet = dir.join("data.parquet");
        let receipt = dir.join("data.json");
        let check = |prune| check_files("job", &src, &parquet, &receipt, prune);
        fs::write(&src, "original")?;
        fs::write(&parquet, "packed")?;
        let mut r = json!({"schema":"awdb-1","request":"job","source_sha256":digest(&src)?,"parquet_sha256":digest(&parquet)?});
        fs::write(&receipt, serde_json::to_vec(&r)?)?;
        fs::write(&parquet, "damaged")?;
        assert!(check(true).is_err() && src.exists());
        fs::write(&parquet, "packed")?;
        fs::write(&src, "damaged")?;
        assert!(check(true).is_err() && src.exists());
        fs::remove_file(&src)?;
        assert!(check(false).is_err());
        fs::write(&src, "original")?;
        assert!(!check(false)? && src.exists());
        assert!(check(true)? && !src.exists());
        assert!(!check(true)? && !check(false)?);
        fs::write(&parquet, "damaged")?;
        assert!(check(false).is_err());
        fs::write(&parquet, "packed")?;
        r["rows"] = json!(1);
        fs::write(&receipt, serde_json::to_vec(&r)?)?;
        assert!(check(false).is_err());
        fs::remove_dir_all(dir)?;
        Ok(())
    }

    #[test]
    fn station_periods() -> Result<()> {
        let hour = |date: &str| -> Result<i32> {
            serde_json::from_value::<Reading>(json!({"date":date}))?.key("HOURLY", 2019, 2021)
        };
        assert_eq!(hour("2019-01-01 00:00")?, 429528);
        assert_eq!(hour("2020-03-01 00:00")? - hour("2020-02-28 00:00")?, 48);
        assert_eq!(hour("2021-12-31 23:00")?, 429528 + 26303);
        assert!(hour("2022-01-01 00:00").is_err());
        assert!(hour("2020-02-29 00:15").is_err());
        let semi: Reading = serde_json::from_value(json!({"year":1999,"month":9,"monthPart":"2"}))?;
        assert_eq!(semi.key("SEMIMONTHLY", 1979, 2025)?, 19990902);
        assert!(semi.key("MONTHLY", 1979, 2025).is_err());
        assert_eq!(
            csv_key(&json!({"elementCode":"SMS","heightDepth":-8,"ordinal":2}))?,
            "SMS:-8:2"
        );
        Ok(())
    }
}
