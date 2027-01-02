//! QP1 precision comparison. Keep each trial separate from production schemas.
mod model;
use crate::{Reader, codec::*, input::*};
use anyhow::{Context, Result, ensure};
use arrow_array::*;
use bytes::Bytes;
use model::*;
use parquet::{
    arrow::ArrowWriter,
    basic::{Compression, ZstdLevel},
    file::{metadata::KeyValue, properties::WriterProperties},
};
use rayon::prelude::*;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{fmt::Write, fs, path::Path, sync::Arc, time::Instant};

fn footer(
    source: &Source,
    name: &str,
    p: Profile,
    schema: &str,
    revision: &str,
) -> Result<Vec<KeyValue>> {
    let st = &source.meta["station"];
    let offset = st["offset_hours"].as_i64().unwrap();
    let first = &source.days[0];
    let last = source.days.last().unwrap();
    let mut station = json!({"first_utc_hour":i64::from(first.date)*24+i64::from(first.masks[0].trailing_zeros())-offset,
        "end_utc_hour":i64::from(last.date)*24+i64::from(32-last.masks[0].leading_zeros())-offset});
    for key in [
        "network",
        "station",
        "name",
        "latitude",
        "longitude",
        "elevation_m",
        "offset_hours",
    ] {
        station[key] = st[key].clone();
    }
    let mut methods = json!({});
    for key in ["air", "moisture", "rain", "solar", "wind"] {
        methods[key] = st[format!("{key}_model")].clone();
    }
    let provenance = json!({"schema_id":if st["network"]=="GHCN"{"station-climate-v4"}else{"snotel-climate-v3"},
        "release_id":source.meta["release"],"database_sha256":source.meta["source"],"encoder_revision":revision,
        "input_manifest_sha256":source.meta["manifest"],"methods":methods});
    let mass = if p.root { "root-mass8" } else { "mass8" };
    let enc = [
        "signed8",
        "percent8",
        if p.depression {
            "depression8"
        } else {
            "bounded8"
        },
        mass,
        "speed8",
        mass,
        "bearing8",
    ];
    let mut channels = json!({});
    for (k, key) in FIELDS.iter().enumerate() {
        let refs: &[&str] = match k {
            0 => &STATS[..2],
            2 if p.depression => &["temp_q8", "depression_max_c"],
            2 => &["temp_q8", "dewmin_c", "dewmax_c"],
            3 => &["precip_total_mm"],
            4 => &["wind_max_ms"],
            5 => &["solar_mj_m2"],
            _ => &[],
        };
        channels[key] = json!({"unit":(["degC","%","degC","mm","m/s","J/m2","degree"][k]),"encoding":enc[k],
          "mask":MASK[[0,0,0,1,0,2,3][k]],"quality_bit":if k==6{4}else{k},"references":refs});
    }
    Ok([
        ("schema", schema.to_owned()),
        ("profile", name.to_owned()),
        ("station", station.to_string()),
        ("clock", "fixed-offset-start-v1".to_owned()),
        ("source", provenance.to_string()),
        ("channels", channels.to_string()),
    ]
    .into_iter()
    .map(|(k, v)| KeyValue::new(format!("cligen.{k}"), v))
    .collect())
}

struct Packed {
    data: Bytes,
    exact_bytes: i64,
}
fn pack(
    s: &Source,
    common: &[Column],
    rows: &[Row],
    p: Profile,
    metadata: Vec<KeyValue>,
) -> Result<Packed> {
    let mut cols = common.to_vec();
    for (k, key) in FIELDS.into_iter().enumerate() {
        cols.push((
            key,
            Arc::new(FixedSizeBinaryArray::try_from_iter(
                rows.iter().map(|r| r.q[k]),
            )?),
            false,
        ));
    }
    if p.depression {
        cols.push((
            "depression_max_c",
            Arc::new(Float32Array::from_iter_values(rows.iter().map(|r| r.scale))),
            false,
        ));
    }
    cols.push((
        "exact_hours",
        Arc::new(BinaryArray::from_iter_values(rows.iter().map(|r| &r.exact))),
        false,
    ));
    let b = RecordBatch::try_from_iter_with_nullable(cols)?;
    let props = WriterProperties::builder()
        .set_compression(Compression::ZSTD(ZstdLevel::try_new(3)?))
        .set_dictionary_enabled(true)
        .set_key_value_metadata(Some(metadata))
        .build();
    let mut buf = vec![];
    let mut w = ArrowWriter::try_new(&mut buf, b.schema(), Some(props))?;
    let mut i = 0;
    for &j in &s.annual {
        w.write(&b.slice(i, j - i))?;
        w.flush()?;
        i = j;
    }
    let meta = w.close()?;
    ensure!(meta.num_row_groups() == s.annual.len());
    let exact_bytes = meta
        .row_groups()
        .iter()
        .map(|rg| rg.column(b.num_columns() - 1).compressed_size())
        .sum();
    Ok(Packed {
        data: buf.into(),
        exact_bytes,
    })
}

#[derive(Default)]
struct Audit {
    n: [u64; 7],
    sum: [f64; 7],
    max: [f64; 7],
    raw: [u64; 7],
    near: u64,
    near_max: f64,
    tied: u64,
    wet: u64,
    source_conflicts: u64,
    zero: u64,
    closure: [f64; 2],
    days: u64,
    tags: [u64; 7],
    unique: u64,
    override_bytes: u64,
}
impl Audit {
    fn check(&mut self, d: &Day, row: &Row, x: &Weather) -> Result<()> {
        self.days += 1;
        let mask = row.mask();
        self.unique += u64::from(mask != 0);
        self.override_bytes += row.exact.len() as u64;
        for k in 0..7 {
            self.tags[k] += u64::from(mask >> k & 1);
        }
        let input = peak(&d.x[3]);
        ensure!(input == peak(&x[3]), "peak set");
        self.tied += u64::from(input.count_ones() > 1);
        for (h, &t) in x[0].iter().enumerate() {
            if d.masks[0] >> h & 1 == 0 {
                continue;
            }
            self.wet += u64::from(d.x[3][h] > 0.);
            self.zero += u64::from(d.x[0][h] == 0.);
            ensure!(sign(d.x[0][h]) == sign(t), "temperature sign");
            if d.x[2][h] > d.x[0][h] {
                self.source_conflicts += 1;
                ensure!(mask & 5 == 5, "unmarked source inconsistency");
            } else {
                ensure!(x[2][h] <= t, "dew above temperature");
            }
            if d.x[0][h].abs() <= 1. {
                self.near += 1;
                self.near_max = self.near_max.max((t - d.x[0][h]).abs());
            }
            for k in 0..7 {
                self.raw[k] += u64::from(d.flags[0][h] >> k & 1);
                if k == 6 && d.masks[3] >> h & 1 == 0 {
                    continue;
                }
                let v = d.x[k][h];
                if mask >> k & 1 != 0 {
                    ensure!(v.to_bits() == x[k][h].to_bits(), "inexact override");
                }
                if matches!(k, 3..=5) {
                    ensure!((x[k][h] > 0.) == (v > 0.), "positive support");
                }
                let e = error(x[k][h], v, k);
                ensure!((0.0..=BUDGET[k]).contains(&e), "channel {k} error {e}");
                self.n[k] += 1;
                self.sum[k] += e;
                self.max[k] = self.max[k].max(e);
            }
        }
        for (j, k) in [3, 5].into_iter().enumerate() {
            let total = x[k].iter().sum::<f64>() / if k == 5 { 1e6 } else { 1. };
            self.closure[j] = self.closure[j].max((total - d.totals[j]).abs());
        }
        Ok(())
    }
}
fn verify(data: Bytes, s: &Source, common: &[Column], p: Profile) -> Result<Audit> {
    let mut a = Audit::default();
    for chunk in Reader::try_new(data)?.with_batch_size(1024).build()? {
        let b = chunk?;
        let start = a.days as usize;
        for (i, (key, col, _)) in common.iter().enumerate() {
            ensure!(
                b.column(i).as_ref() == col.slice(start, b.num_rows()).as_ref(),
                "changed {key}"
            );
        }
        let payload = FIELDS.map(|k| get::<FixedSizeBinaryArray>(&b, k));
        let overrides = get::<BinaryArray>(&b, "exact_hours");
        let scale = p
            .depression
            .then(|| get::<Float32Array>(&b, "depression_max_c"));
        for i in 0..b.num_rows() {
            let d = &s.days[start + i];
            let row = Row {
                q: payload.map(|c| c.value(i).try_into().unwrap()),
                scale: scale.map_or(0., |v| v.value(i)),
                exact: overrides.value(i).to_vec(),
            };
            let x = row.decode(d.stats, d.totals, d.masks, p)?;
            a.check(d, &row, &x)?;
        }
    }
    ensure!(a.days as usize == s.days.len());
    Ok(a)
}

fn station(
    site: &Value,
    item: &Value,
    source: &Path,
    out: &Path,
    arms: &[&str],
) -> Result<(String, String)> {
    let id = item["key"].as_str().unwrap();
    let net = site["network"].as_str().unwrap();
    let s = Source::open(&source.join(id), item, site)?;
    let common = s.columns()?;
    let mut files = String::new();
    let mut scores = String::new();
    for &name in arms {
        let p = Profile::parse(name)?;
        let mut pre = Before::default();
        let rows = s
            .days
            .iter()
            .map(|d| Row::encode(d, p, &mut pre))
            .collect::<Vec<_>>();
        let f = pack(
            &s,
            &common,
            &rows,
            p,
            footer(&s, name, p, "qp1-research", "qp1-research-1")?,
        )?;
        let bytes = f.data.len();
        fs::write(out.join(name).join(format!("{id}.parquet")), &f.data)?;
        let a = verify(f.data, &s, &common, p)?;
        writeln!(
            files,
            "{net},{id},{name},{bytes},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
            f.exact_bytes,
            a.override_bytes,
            a.days,
            a.unique,
            a.tags[0],
            a.tags[3],
            a.tags[4],
            a.tags[5],
            a.near,
            a.near_max,
            a.zero,
            a.wet,
            a.tied,
            pre.lost_ties,
            pre.new_ties,
            pre.changed_peak,
            pre.inconsistent_days,
            a.source_conflicts,
            pre.rain_max,
            pre.solar_max,
            a.closure[0],
            a.closure[1],
            s.annual.len()
        )?;
        for (k, key) in NAMES.iter().enumerate() {
            writeln!(
                scores,
                "{net},{id},{name},{key},{},{},{},{},{},{}",
                a.n[k], a.raw[k], a.sum[k], a.max[k], pre.over[k], a.tags[k]
            )?;
        }
    }
    Ok((files, scores))
}
pub fn run(cat: &[Value], sites: &[Value], dir: &Path, out: &Path, mode: &str) -> Result<()> {
    let smoke = mode == "qp1-smoke";
    let dev = mode == "qp1-dev" || smoke;
    let chosen = mode.strip_prefix("qp1-confirm-").unwrap_or("");
    let arms: &[&str] = if dev {
        &ARMS
    } else {
        Profile::parse(chosen)?;
        &[chosen]
    };
    fs::create_dir(out)?;
    for a in arms {
        fs::create_dir(out.join(a))?;
    }
    let idx = (0..cat.len())
        .filter(|&i| {
            let confirmed = Sha256::digest(cat[i]["key"].as_str().unwrap().as_bytes())[0] % 5 == 0;
            confirmed != dev && (!smoke || i < 5 || (1077..1082).contains(&i))
        })
        .collect::<Vec<_>>();
    let start = Instant::now();
    let results = idx
        .par_iter()
        .map(|&i| {
            station(&sites[i], &cat[i], dir, out, arms).with_context(|| cat[i]["key"].to_string())
        })
        .collect::<Result<Vec<_>>>()?;
    let mut files="network,site,arm,bytes,compressed_overrides,raw_overrides,days,any_exact,thermo_days,rain_days,speed_days,solar_days,near_n,near_max,zero_n,wet_n,tied,lost_ties,new_ties,changed_peak,conflict_days,conflict_hours,rain_before,solar_before,rain_closure,solar_closure,years\n".to_string();
    let mut scores =
        "network,site,arm,channel,n,raw_n,abs_sum,max_abs,over_budget,overrides\n".to_string();
    for (f, s) in results {
        files += &f;
        scores += &s;
    }
    fs::write(out.join("files.csv"), files)?;
    fs::write(out.join("scores.csv"), scores)?;
    println!(
        "{mode} {} sites, {} arms, {} workers, {:.3} seconds",
        idx.len(),
        arms.len(),
        rayon::current_num_threads(),
        start.elapsed().as_secs_f64()
    );
    Ok(())
}

#[cfg(test)]
mod fixtures;

/// Reuse the selected QP1 encoder with distribution metadata only.
pub fn encode_v1(s: &Source, schema: &str, profile: &str, revision: &str) -> Result<Bytes> {
    let p = Profile::parse("bounded-linear")?;
    let mut pre = Before::default();
    let rows = s
        .days
        .iter()
        .map(|d| Row::encode(d, p, &mut pre))
        .collect::<Vec<_>>();
    let meta = footer(s, profile, p, schema, revision)?;
    Ok(pack(s, &s.columns()?, &rows, p, meta)?.data)
}

/// Check every daily scalar and provenance column, and decode against E2.
pub fn audit_v1(s: &Source, data: Bytes) -> Result<u64> {
    let a = verify(data, s, &s.columns()?, Profile::parse("bounded-linear")?)?;
    ensure!(a.closure.iter().all(|&x| x <= 1e-9), "daily closure");
    Ok(a.unique)
}
