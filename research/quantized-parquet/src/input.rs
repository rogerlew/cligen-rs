use crate::codec::*;
use anyhow::{Result, ensure};
use arrow_array::*;
use bytes::Bytes;
use chrono::{Datelike, Days, NaiveDate};
use parquet::arrow::arrow_reader::ParquetRecordBatchReaderBuilder as Reader;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{fs, path::Path, sync::Arc};

pub fn checked(path: &Path, expected: &str) -> Result<Bytes> {
    let bytes = fs::read(path)?;
    ensure!(
        format!("{:x}", Sha256::digest(&bytes)) == expected,
        "bad digest {path:?}"
    );
    Ok(bytes.into())
}
pub struct Source {
    pub days: Vec<Day>,
    pub annual: Vec<usize>,
    pub controls: Vec<Column>,
    pub meta: Value,
}
pub type Column = (&'static str, ArrayRef, bool);
impl Source {
    pub fn open(dir: &Path, item: &Value, station: &Value) -> Result<Self> {
        let info: Value = serde_json::from_slice(&checked(
            &dir.join("manifest.json"),
            item["sha256"].as_str().unwrap(),
        )?)?;
        for key in ["network", "station", "offset_hours"] {
            ensure!(info[key] == station[key]);
        }
        let offset = info["offset_hours"].as_i64().unwrap() as i32;
        let mut days = Vec::<Day>::new();
        let mut annual = vec![];
        let mut total = 0;
        let mut next = None;
        let epoch = NaiveDate::from_ymd_opt(1970, 1, 1).unwrap();
        let sn = info["network"] == "SNOTEL";
        for year in info["years"].as_array().unwrap() {
            let y = year["year"].as_i64().unwrap();
            let file = checked(
                &dir.join(format!("{y}.parquet")),
                year["parquet_sha256"].as_str().unwrap(),
            )?;
            let mut n = 0;
            for batch in Reader::try_new(file)?.with_batch_size(9000).build()? {
                let b = batch?;
                let ts = get::<Int32Array>(&b, "utc_hour");
                let value = NAMES.map(|k| get::<Float64Array>(&b, k));
                let raw = NAMES.map(|k| get::<Float64Array>(&b, &format!("obs_{k}")));
                let grade = GRADES.map(|k| get::<Int32Array>(&b, k));
                let flags = FLAGS[1..]
                    .iter()
                    .map(|k| get::<Int32Array>(&b, k))
                    .collect::<Vec<_>>();
                ensure!(ts.null_count() == 0);
                for i in 0..b.num_rows() {
                    let hour = ts.value(i) + offset;
                    ensure!(next.is_none_or(|v| v == hour), "nonconsecutive hour");
                    next = Some(hour + 1);
                    let h = (hour % 24) as usize;
                    let date = hour / 24;
                    if h == 0 || days.is_empty() {
                        ensure!(
                            i64::from(
                                epoch
                                    .checked_add_days(Days::new(date as u64))
                                    .unwrap()
                                    .year()
                            ) == y
                        );
                        days.push(Day {
                            date,
                            ..Day::default()
                        });
                    }
                    let d = days.last_mut().unwrap();
                    ensure!(d.date == date);
                    d.masks[0] |= 1 << h;
                    for k in 0..7 {
                        if value[k].is_valid(i) {
                            let x = value[k].value(i);
                            ensure!(x.is_finite());
                            d.x[k][h] = x;
                            if k == 6 {
                                d.masks[3] |= 1 << h;
                            }
                        } else {
                            ensure!(k == 6);
                        }
                        d.flags[0][h] |= u8::from(raw[k].is_valid(i)) << k;
                        if grade[k].is_valid(i) {
                            let g = grade[k].value(i);
                            ensure!(sn && (0..=3).contains(&g));
                            d.grades[k / 4][h] |= (g as u8) << (2 * (k % 4));
                        }
                    }
                    for (j, col) in flags.iter().enumerate() {
                        if col.is_valid(i) {
                            d.flags[j + 1][h] = u8::try_from(col.value(i))?;
                        } else {
                            ensure!((j == 5 && !sn) || ((3..=4).contains(&j) && sn));
                        }
                    }
                    n += 1;
                }
            }
            ensure!(year["hours"] == n);
            total += n;
            annual.push(days.len());
        }
        ensure!(item["hours"] == total && station["span_hours"] == total);
        let file = checked(
            &dir.join("daily.parquet"),
            info["daily_sha256"].as_str().unwrap(),
        )?;
        let mut reader = Reader::try_new(file)?.with_batch_size(20000).build()?;
        let daily = reader.next().unwrap()?;
        ensure!(reader.next().is_none() && days.len() == daily.num_rows());
        for (i, d) in days.iter_mut().enumerate() {
            ensure!(get::<Int32Array>(&daily, "local_day").value(i) == d.date);
            ensure!(
                get::<Int32Array>(&daily, "n_hours").value(i) == d.masks[0].count_ones() as i32
            );
            d.encode();
            if d.masks[0] == 0xffffff {
                for (j, k) in ["precip_mm", "solar_mj_m2"].iter().enumerate() {
                    let a = get::<Float64Array>(&daily, k);
                    ensure!(
                        a.is_valid(i) && (a.value(i) - d.totals[j]).abs() < 1e-7,
                        "{k} {} {}",
                        a.value(i),
                        d.totals[j]
                    );
                }
            }
        }
        let mut controls: Vec<Column> = vec![];
        for key in [
            "reported_tmin_c",
            "reported_tmax_c",
            "tmin_grade",
            "tmax_grade",
            "pulse_rejected",
            "reported_precip_mm",
            "precip_grade",
            "timing_review",
            "porter_action",
        ] {
            controls.push((key, daily.column_by_name(key).unwrap().clone(), true));
        }
        let meta = serde_json::json!({"station":station,"release":info["release"],"source":info["source"]["file_sha256"],"manifest":item["sha256"]});
        Ok(Self {
            days,
            annual,
            controls,
            meta,
        })
    }
    pub fn columns(&self) -> Result<Vec<Column>> {
        let d = &self.days;
        let mut columns: Vec<Column> = vec![
            (
                "network",
                Arc::new(StringArray::from_iter_values(
                    d.iter()
                        .map(|_| self.meta["station"]["network"].as_str().unwrap()),
                )),
                false,
            ),
            (
                "station",
                Arc::new(StringArray::from_iter_values(
                    d.iter()
                        .map(|_| self.meta["station"]["station"].as_str().unwrap()),
                )),
                false,
            ),
            (
                "date",
                Arc::new(Date32Array::from_iter_values(d.iter().map(|v| v.date))),
                false,
            ),
        ];
        for (j, key) in MASK.into_iter().enumerate() {
            columns.push((
                key,
                Arc::new(UInt32Array::from_iter_values(d.iter().map(|v| v.masks[j]))),
                false,
            ));
        }
        for (j, key) in STATS.into_iter().enumerate() {
            columns.push((
                key,
                Arc::new(Float32Array::from_iter_values(d.iter().map(|v| v.stats[j]))),
                false,
            ));
        }
        for (j, key) in ["precip_total_mm", "solar_mj_m2"].into_iter().enumerate() {
            columns.push((
                key,
                Arc::new(Float64Array::from_iter_values(
                    d.iter().map(|v| v.totals[j]),
                )),
                false,
            ));
        }
        for (j, key) in FLAGS.into_iter().enumerate() {
            columns.push((
                key,
                Arc::new(FixedSizeBinaryArray::try_from_iter(
                    d.iter().map(|v| v.flags[j]),
                )?),
                false,
            ));
        }
        for (j, key) in ["grades_lo", "grades_hi"].into_iter().enumerate() {
            columns.push((
                key,
                Arc::new(FixedSizeBinaryArray::try_from_iter(
                    d.iter().map(|v| v.grades[j]),
                )?),
                false,
            ));
        }
        columns.extend(self.controls.iter().cloned());
        Ok(columns)
    }
}
