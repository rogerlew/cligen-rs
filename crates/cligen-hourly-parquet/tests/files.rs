#![cfg(feature = "parquet")]
use arrow_array::*;
use arrow_schema::{Field as Col, Schema};
use chrono::NaiveDate;
use cligen_hourly_parquet::{Field as F, *};
use parquet::{
    arrow::ArrowWriter,
    file::{
        metadata::{KeyValue, ParquetMetaDataReader},
        properties::WriterProperties,
    },
};
use serde_json::{json, Value};
use std::{io::Cursor, sync::Arc};
const GOLD: &str =
    include_str!("../../../docs/work-packages/20261231-quantized-parquet-qp1/fixtures/golden.json");
fn hex(s: &Value) -> Vec<u8> {
    s.as_str()
        .unwrap()
        .as_bytes()
        .chunks_exact(2)
        .map(|p| u8::from_str_radix(std::str::from_utf8(p).unwrap(), 16).unwrap())
        .collect()
}
fn date(r: &Value) -> i32 {
    r["date"]
        .as_str()
        .unwrap()
        .parse::<NaiveDate>()
        .unwrap()
        .to_epoch_days()
}
fn row(r: &Value, day: i32, mutation: &str) -> RecordBatch {
    let mut fields = vec![];
    let mut cols = vec![];
    let mut add = |name: &str, a: ArrayRef, nullable| {
        fields.push(Col::new(name, a.data_type().clone(), nullable));
        cols.push(a)
    };
    let snow = r["network"] == "SNOTEL";
    add(
        "network",
        Arc::new(StringArray::from(vec![r["network"].as_str().unwrap()])),
        false,
    );
    add("station", Arc::new(StringArray::from(vec!["0001"])), false);
    add(
        "date",
        Arc::new(Date32Array::from(vec![day + i32::from(mutation == "date")])),
        false,
    );
    for (i, k) in ["valid_hours", "wet_hours", "lit_hours", "direction_hours"]
        .into_iter()
        .enumerate()
    {
        add(
            k,
            Arc::new(UInt32Array::from(vec![
                r["masks"][i].as_u64().unwrap() as u32
            ])),
            false,
        )
    }
    for (i, k) in [
        "tmin_c",
        "tmax_c",
        "rhmin_pct",
        "rhmax_pct",
        "dewmin_c",
        "dewmax_c",
        "wind_mean_ms",
        "wind_max_ms",
    ]
    .into_iter()
    .enumerate()
    {
        add(
            k,
            Arc::new(Float32Array::from(vec![
                r["stats"][i].as_f64().unwrap() as f32
            ])),
            false,
        )
    }
    for (i, k) in ["precip_total_mm", "solar_mj_m2"].into_iter().enumerate() {
        add(
            k,
            Arc::new(Float64Array::from(vec![r["totals"][i].as_f64().unwrap()])),
            false,
        )
    }
    for k in ["reported_tmin_c", "reported_tmax_c", "reported_precip_mm"] {
        add(
            k,
            Arc::new(Float64Array::from(vec![snow.then_some(1.)])),
            true,
        )
    }
    for k in ["tmin_grade", "tmax_grade", "precip_grade"] {
        let g = if mutation == "grade" {
            Some(4)
        } else {
            snow.then_some(3)
        };
        add(k, Arc::new(Int32Array::from(vec![g])), true)
    }
    for k in ["pulse_rejected", "timing_review"] {
        add(
            k,
            Arc::new(BooleanArray::from(vec![
                (snow == (k == "pulse_rejected")).then_some(false)
            ])),
            true,
        )
    }
    add(
        "porter_action",
        Arc::new(StringArray::from(vec![None::<&str>])),
        true,
    );
    let mut fixed = |k: &str, v: Vec<u8>| {
        add(
            k,
            Arc::new(FixedSizeBinaryArray::try_from_iter([v].into_iter()).unwrap()),
            false,
        )
    };
    for k in [
        "raw_mask",
        "fill_mask",
        "outside_mask",
        "review_mask",
        "grades_lo",
        "grades_hi",
        "rain_ingest",
        "rain_control",
        "rain_method",
    ] {
        let mut v = vec![0; 24];
        v[23] = match k {
            "raw_mask" if mutation == "reserved" => 128,
            "raw_mask" => 1,
            "rain_method" if mutation == "method" => 6,
            "rain_method" if snow => 8,
            "grades_lo" if snow => 0xe4,
            "rain_ingest" if !snow => 7,
            _ => 0,
        };
        fixed(k, v)
    }
    for f in F::ALL {
        let mut v = hex(&r["q8"][f as usize]);
        if mutation == "width" && f == F::Air {
            v.pop();
        }
        fixed(f.column(), v);
    }
    let blob = hex(&r["exact_hours"]);
    add(
        "exact_hours",
        Arc::new(BinaryArray::from(vec![blob.as_slice()])),
        false,
    );
    RecordBatch::try_new(Arc::new(Schema::new(fields)), cols).unwrap()
}
fn file(r: &Value, m: &str) -> Vec<u8> {
    let day = date(r);
    let offset = r["offset"].as_i64().unwrap();
    let midnight = i64::from(day) * 24 - offset;
    let first = midnight + i64::from(r["masks"][0].as_u64().unwrap().trailing_zeros());
    let end = midnight + if m == "second" { 48 } else { 24 };
    let st = json!({"network":r["network"],"station":"0001","name":"fixture","latitude":45.0,"longitude":-110.0,"elevation_m":1524.0,"first_utc_hour":first,"end_utc_hour":end,"offset_hours":offset});
    let source = json!({"schema_id":"example","release_id":"fixture","database_sha256":"0".repeat(64),"encoder_revision":"test","methods":{"air":"a","rain":"p","moisture":"m","solar":"s","wind":"w"}});
    let kv = |name: &str, v: String| KeyValue::new(format!("cligen.{name}"), v);
    let mut keys = vec![
        kv("schema", SCHEMA.into()),
        kv("clock", "fixed-offset-start-v1".into()),
        kv(
            "profile",
            if m == "profile" { "unknown" } else { PROFILE }.into(),
        ),
        kv("station", st.to_string()),
        kv("source", source.to_string()),
        kv(
            "channels",
            include_str!("channels.json").replace("degC", if m == "unit" { "K" } else { "degC" }),
        ),
    ];
    if m == "duplicate" {
        keys.push(keys[0].clone())
    }
    if m == "missing" {
        keys.pop();
    }
    let b = row(r, day, m);
    let props = WriterProperties::builder()
        .set_writer_version(if m == "v2" {
            parquet::file::properties::WriterVersion::PARQUET_2_0
        } else {
            parquet::file::properties::WriterVersion::PARQUET_1_0
        })
        .set_key_value_metadata(Some(keys))
        .build();
    let mut w = ArrowWriter::try_new(Vec::new(), b.schema(), Some(props)).unwrap();
    w.write(&b).unwrap();
    if m == "second" {
        w.flush().unwrap();
        let mut next = r.clone();
        next["masks"][0] = json!(0xffffff);
        w.write(&row(&next, day + 1, "")).unwrap();
    }
    w.into_inner().unwrap()
}
fn open(b: Vec<u8>) -> Result<StationReader> {
    StationReader::open(Cursor::new(b), Limits::default())
}
fn golden() -> Vec<Value> {
    serde_json::from_str(GOLD).unwrap()
}
#[test]
fn v1_files() {
    for r in golden() {
        let bytes = file(&r, "");
        if let Some(dir) = std::env::var_os("QP2_GOLDEN_DIR") {
            std::fs::write(
                std::path::Path::new(&dir).join(format!("{}.parquet", r["id"].as_str().unwrap())),
                &bytes,
            )
            .unwrap();
        }
        let reader = open(bytes).unwrap();
        assert_eq!(
            open(file(&r, "v2")).unwrap().verify().unwrap(),
            reader.verify().unwrap()
        );
        let st = &reader.metadata().station;
        assert_eq!(
            reader.verify().unwrap() as i64,
            st.end_utc_hour - st.first_utc_hour
        );
        let range = i64::MIN..i64::MAX;
        let all = reader
            .hours(range, Channels::ALL, Quality::Include)
            .collect::<Result<Vec<_>>>()
            .unwrap();
        for h in &all {
            let j = h.local_hour as usize;
            for (i, v) in [
                h.temp_c,
                h.rh_pct,
                h.dew_c,
                h.precip_mm,
                h.wind_ms,
                h.solar_j_m2,
                h.wind_deg,
            ]
            .into_iter()
            .enumerate()
            {
                let gold = r["decoded"][i][j].as_f64();
                assert_eq!(gold.is_none(), v.is_none());
                if let Some(expected) = gold {
                    assert!((v.unwrap() - expected).abs() < 1e-9)
                }
            }
            assert_eq!(h.date, date(&r));
            let t = h.utc_hour;
            let single = reader
                .hours(t..t + 1, Channels::ALL, Quality::Include)
                .next()
                .unwrap()
                .unwrap();
            assert_eq!(*h, single);
        }
        let last = all.last().unwrap();
        assert_eq!(last.flags.unwrap().raw_mask, 1);
        if st.network == "SNOTEL" {
            assert_eq!(last.flags.unwrap().grade(F::Precip), 3);
            assert_eq!(last.controls.as_ref().unwrap().tmin_grade, Some(3));
        }
        let d = date(&r)..date(&r) + 1;
        let b = reader
            .year_batches(d.clone(), Channels::PRECIP, Quality::Skip, false)
            .next()
            .unwrap()
            .unwrap();
        assert_eq!(b.num_columns(), 6);
        assert!(b.column_by_name("precip_q8").is_none());
        assert_eq!(
            reader
                .daily(d, Channels::ALL, Quality::Include)
                .next()
                .unwrap()
                .unwrap()
                .controls
                .as_ref(),
            last.controls.as_deref()
        );
    }
}
#[test]
fn year_boundary() {
    let b = file(&golden()[1], "second");
    let r = open(b).unwrap();
    let s = &r.metadata().station;
    let t = s.first_utc_hour;
    assert_eq!(r.verify().unwrap(), 26);
    assert_eq!(
        t,
        chrono::DateTime::parse_from_rfc3339("2020-01-01T06:00:00Z")
            .unwrap()
            .timestamp()
            / 3600
    );
    assert_eq!(r.hours(t..t, Channels::AIR, Quality::Skip).count(), 0);
    assert_eq!(
        r.hours(i64::MAX - 1..i64::MAX, Channels::ALL, Quality::Skip)
            .count(),
        0
    );
    let read = |range| {
        r.hours(range, Channels::ALL, Quality::Include)
            .collect::<Result<Vec<_>>>()
            .unwrap()
    };
    let all = read(t - 1..t + 27);
    assert_eq!(all[1].local_hour, 23);
    assert_eq!(all[2].local_hour, 0);
    std::thread::scope(|scope| {
        let a = scope.spawn(|| read(t..t + 2));
        let b = scope.spawn(|| read(t + 2..t + 26));
        assert_eq!([a.join().unwrap(), b.join().unwrap()].concat(), all);
    });
}
#[test]
fn reject() {
    let r = &golden()[0];
    for m in ["profile", "missing", "duplicate", "width", "unit"] {
        assert!(open(file(r, m)).is_err(), "{m}")
    }
    let snow = &golden()[3];
    for r in [r, snow] {
        for m in ["date", "method", "grade", "reserved"] {
            let e = open(file(r, m)).unwrap().verify().unwrap_err();
            assert_eq!(e.date, Some(date(r)));
            assert_eq!(e.station.as_deref(), Some("0001"));
        }
    }
    let b = file(r, "");
    assert!(StationReader::open_qp1(Cursor::new(b.clone()), Limits::default()).is_err());
    assert!(open(b[..b.len() - 1].to_vec()).is_err());
    for limits in [
        Limits {
            footer_bytes: 2,
            ..Default::default()
        },
        Limits {
            year_bytes: 1,
            ..Default::default()
        },
        Limits {
            page_bytes: 1,
            ..Default::default()
        },
    ] {
        assert!(StationReader::open(Cursor::new(b.clone()), limits)
            .and_then(|reader| reader.verify())
            .is_err());
    }
    let n = b.len() - 8;
    let size = u32::from_le_bytes(b[n..n + 4].try_into().unwrap()) as usize;
    let meta = ParquetMetaDataReader::decode_metadata(&b[n - size..n]).unwrap();
    let c = meta
        .row_group(0)
        .columns()
        .iter()
        .find(|c| c.column_descr().name() == "temp_q8")
        .unwrap();
    let mut bad = b.clone();
    bad[c.byte_range().0 as usize] = 0;
    let reader = open(bad).unwrap();
    assert!(reader.verify().is_err());
    assert!(reader
        .days(i32::MIN..i32::MAX, Channels::PRECIP)
        .next()
        .unwrap()
        .is_ok());
}
