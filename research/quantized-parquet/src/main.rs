//! Offline all-station comparison. This is not a public interchange reader.
mod metrics;
use anyhow::{Context, Result, ensure};
use arrow_array::*;
use bytes::Bytes;
use codec::*;
use input::*;
use parquet::{
    arrow::{ArrowWriter, arrow_reader::ParquetRecordBatchReaderBuilder as Reader},
    basic::{Compression, ZstdLevel},
    file::{metadata::KeyValue, properties::WriterProperties},
};
use qp_bench::{codec, input, precision};
use rayon::prelude::*;
use serde_json::Value;
use std::{fs, hint::black_box, path::Path, time::Instant};

fn write(source: &Source, base: &[Column], mode: &str) -> Result<(Bytes, [i64; 7])> {
    let mut fields = base.to_vec();
    fields.extend(
        NAMES
            .into_iter()
            .enumerate()
            .map(|(k, key)| (key, payload(&source.days, k, mode), false)),
    );
    let batch = RecordBatch::try_from_iter_with_nullable(fields)?;
    let props = WriterProperties::builder()
        .set_compression(Compression::ZSTD(ZstdLevel::try_new(3)?))
        .set_dictionary_enabled(true)
        .set_key_value_metadata(Some(vec![
            KeyValue::new("qp0.layout".into(), mode.to_owned()),
            KeyValue::new("qp0.input".into(), source.meta.to_string()),
        ]))
        .build();
    let mut data = vec![];
    let meta = {
        let mut writer = ArrowWriter::try_new(&mut data, batch.schema(), Some(props))?;
        let mut start = 0;
        for &end in &source.annual {
            writer.write(&batch.slice(start, end - start))?;
            writer.flush()?;
            start = end;
        }
        writer.close()?
    };
    ensure!(meta.num_row_groups() == source.annual.len());
    let mut bytes = [0; 7];
    for group in meta.row_groups() {
        for (k, b) in bytes.iter_mut().enumerate() {
            *b += group.column(base.len() + k).compressed_size();
        }
    }
    Ok((data.into(), bytes))
}

fn read(data: Bytes, mode: &str, check: Option<(&Source, &[Column])>) -> Result<usize> {
    let mut n = 0;
    for chunk in Reader::try_new(data)?.with_batch_size(1024).build()? {
        let b = chunk?;
        if let Some((_, base)) = check {
            for (j, (key, col, _)) in base.iter().enumerate() {
                ensure!(
                    b.column(j).as_ref() == col.slice(n, b.num_rows()).as_ref(),
                    "changed {key}"
                );
            }
        }
        for i in 0..b.num_rows() {
            let mut decoded = unpack(&b, i, mode)?;
            let valid = get::<UInt32Array>(&b, "valid_hours").value(i);
            let bearing = get::<UInt32Array>(&b, "direction_hours").value(i);
            if let Some((src, _)) = check {
                let day = &src.days[n + i];
                let expected = if mode == "exact" {
                    day.x
                } else {
                    expand(day.stats, day.totals, &day.codes)
                };
                ensure!(decoded == expected, "hourly payload mismatch");
            }
            for (k, col) in decoded.iter_mut().enumerate() {
                let mask = if k == 6 { bearing } else { valid };
                if mask != 0xffffff {
                    for (h, x) in col.iter_mut().enumerate() {
                        if mask >> h & 1 == 0 {
                            *x = f64::NAN;
                        }
                    }
                }
            }
            black_box(&decoded);
        }
        n += b.num_rows();
    }
    Ok(n)
}

fn station(
    i: usize,
    item: &Value,
    site: &Value,
    dir: &Path,
    out: &Path,
) -> Result<(String, String)> {
    let id = item["key"].as_str().unwrap();
    let s = Source::open(&dir.join(id), item, site)?;
    let common = s.columns()?;
    let network = site["network"].as_str().unwrap();
    let mut summary = String::new();
    let errors = metrics::score(&s.days, network, id)?;
    for j in 0..4 {
        let mode = MODES[(i + j) % 4];
        let now = Instant::now();
        let (file, fields) = write(&s, &common, mode)?;
        let encode_us = now.elapsed().as_micros();
        fs::write(out.join(mode).join(format!("{id}.parquet")), &file)?;
        let bytes = file.len();
        ensure!(read(file, mode, Some((&s, &common)))? == s.days.len());
        let sizes = fields.map(|x| x.to_string()).join(",");
        summary.push_str(&format!(
            "{network},{id},{mode},{},{},{},{bytes},{sizes},{encode_us}\n",
            s.days.len(),
            item["hours"],
            s.annual.len()
        ));
    }
    Ok((summary, errors))
}
fn panel(items: &[Value], out: &Path) -> Result<()> {
    let mut results = "network,layout,pass,days,bytes,us\n".to_owned();
    for net in ["GHCN", "SNOTEL"] {
        let keys = items
            .iter()
            .map(|x| x["key"].as_str().unwrap())
            .filter(|x| x.starts_with(net))
            .collect::<Vec<_>>();
        let mut buffers = vec![];
        for mode in MODES {
            let mut files = vec![];
            for j in 0..16 {
                let key = keys[(keys.len() - 1) * j / 15];
                files.push(Bytes::from(fs::read(
                    out.join(mode).join(format!("{key}.parquet")),
                )?));
            }
            buffers.push(files);
        }
        for pass in 0..4 {
            for j in 0..4 {
                let p = (j + pass) % 4;
                let mode = MODES[p];
                let start = Instant::now();
                let mut n = 0;
                let mut bytes = 0;
                for buf in &buffers[p] {
                    bytes += buf.len();
                    n += read(buf.clone(), mode, None)?;
                }
                let us = start.elapsed().as_micros();
                results.push_str(&format!("{net},{mode},{pass},{n},{bytes},{us}\n"));
            }
        }
    }
    fs::write(out.join("timing.csv"), results)?;
    Ok(())
}
fn main() -> Result<()> {
    let args = std::env::args().collect::<Vec<_>>();
    ensure!(
        args.len() == 5,
        "qp-bench RECORDS CATALOG OUT smoke|all|time"
    );
    let dir = Path::new(&args[1]);
    let out = Path::new(&args[3]);
    let pin = include_str!(
        "../../../docs/work-packages/20261231-station-explorer-e2/artifacts/catalog.sha256"
    )
    .trim();
    let cat: Vec<Value> = serde_json::from_slice(&checked(&dir.join("catalog.json"), pin)?)?;
    let sites: Vec<Value> = serde_json::from_slice(&checked(
        Path::new(&args[2]),
        "ef30940df8eb425bc5534496be730c2227df2ec06055bcc33de91d17b2f104c4",
    )?)?;
    ensure!(cat.len() == 1729 && sites.len() == cat.len());
    if args[4].starts_with("qp1-") {
        return precision::run(&cat, &sites, dir, out, &args[4]);
    }
    if args[4] == "time" {
        return panel(&cat, out);
    }
    ensure!(matches!(args[4].as_str(), "all" | "smoke"));
    let smoke = args[4] == "smoke";
    fs::create_dir(out)?;
    for m in MODES {
        fs::create_dir(out.join(m))?;
    }
    let start = Instant::now();
    let rows = (0..cat.len())
        .into_par_iter()
        .filter(|&i| !smoke || [0, 1, 1076, 1077, 1728].contains(&i))
        .map(|i| {
            station(i, &cat[i], &sites[i], dir, out).with_context(|| cat[i]["key"].to_string())
        })
        .collect::<Result<Vec<_>>>()?;
    let mut sizes="network,site,layout,days,hours,years,bytes,temp,rh,dew,rain,speed,solar,direction,encode_us\n".to_owned();
    let mut metrics = metrics::HEADER.to_owned();
    for (row, score) in rows {
        sizes += &row;
        metrics += &score;
    }
    fs::write(out.join("files.csv"), sizes)?;
    fs::write(out.join("distortion.csv"), metrics)?;
    println!(
        "{} workers, {:.3} seconds for input, packing, encoding, writing and verification",
        rayon::current_num_threads(),
        start.elapsed().as_secs_f64()
    );
    if !smoke {
        panel(&cat, out)?;
    }
    Ok(())
}
