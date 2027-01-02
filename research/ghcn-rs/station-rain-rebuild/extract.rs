// Read original GHCNh, preserving candidate amounts as integer tenths of mm.
// Each slot starts at UTC h. An exact :00 report belongs to h-1 here only
// as a candidate. Resolve reporting regimes after all years have been read.
use anyhow::{Context, Result, ensure};
use chrono::NaiveDate;
use polars_core::prelude::*;
use polars_io::prelude::*;
use rayon::prelude::*;
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, fs::File};

fn amount(s: &str, prefix: u8) -> Option<i32> {
    let b = s.as_bytes();
    if b.len() != 5 || b[0] != prefix || !b[1..].iter().all(u8::is_ascii_digit) {
        return None;
    }
    Some((s[1..].parse::<i32>().ok()? * 254 + 50) / 100)
}
fn put(x: &mut i32, v: i32) {
    if *x == -1 {
        *x = v
    } else if *x != v {
        *x = -2
    }
}
fn run(id: &str, lo: i32, hi: i32, files: &[(String, String)]) -> Result<()> {
    let n = (hi - lo) as usize;
    let mut exact = vec![-1i32; n];
    let mut flags = vec![0i32; n];
    let mut p = vec![-1i32; n];
    let mut accum = vec![-1i32; n];
    let mut q = vec![-1i32; n];
    let mut end_kind = vec![0i32; n];
    let epoch = NaiveDate::from_ymd_opt(1980, 1, 1).unwrap();
    let mut last = "".to_owned();
    let mut start = 0;
    for (path, sha) in files {
        let bytes = std::fs::read(format!("weather/{path}"))?;
        ensure!(
            format!("{:x}", Sha256::digest(&bytes)) == *sha,
            "digest {path}"
        );
        let df = ParquetReader::new(std::io::Cursor::new(bytes))
            .read_parallel(ParallelStrategy::None)
            .with_columns(Some(
                [
                    "STATION",
                    "DATE",
                    "REM",
                    "precipitation",
                    "precipitation_Report_Type",
                    "precipitation_Source_Code",
                    "precipitation_Quality_Code",
                    "precipitation_Measurement_Code",
                ]
                .map(String::from)
                .to_vec(),
            ))
            .finish()?;
        let string = |k: &str| df.column(k)?.str();
        let station = string("STATION")?;
        let ts = string("DATE")?;
        let rem = string("REM")?;
        let rain = df.column("precipitation")?.cast(&DataType::Float64)?;
        let amt = rain.f64()?;
        let kind = string("precipitation_Report_Type")?;
        let source = string("precipitation_Source_Code")?;
        let qc = string("precipitation_Quality_Code")?;
        let code = string("precipitation_Measurement_Code")?;
        for i in 0..df.height() {
            let t = ts.get(i).context("date")?;
            ensure!(station.get(i) == Some(id) && t.len() == 19);
            if last != t[..10] {
                last = t[..10].to_owned();
                start =
                    (NaiveDate::parse_from_str(&last, "%Y-%m-%d")? - epoch).num_days() as i32 * 24;
            }
            let h = start + t[11..13].parse::<i32>()?;
            let min = t[14..16].parse::<i32>()?;
            let on_hour = &t[14..] == "00:00";
            if !on_hour && min < 45 {
                continue;
            }
            let k = h - i32::from(on_hour);
            if k < lo || k >= hi {
                continue;
            }
            let j = (k - lo) as usize;
            let r = kind.get(i).unwrap_or("");
            let s = source.get(i).unwrap_or("");
            let a = amt.get(i).map(|v| (v * 10.).round() as i32);
            let good = matches!(qc.get(i).unwrap_or(""), "0" | "1" | "4" | "5" | "9" | "")
                && matches!(code.get(i).unwrap_or(""), "" | "T" | "2");
            let met = rem.get(i).unwrap_or("");
            let routine = matches!(r, "FM15" | "SYMT")
                || met.contains(" METAR ")
                || (met.starts_with("MET")
                    && met.contains(" RMK ")
                    && !met.contains("SPECI")
                    && !met.contains(" COR ")
                    && (50..=55).contains(&min));
            if on_hour
                && s == "335"
                && matches!(r, "FM15" | "SYMT")
                && good
                && let Some(v) = a
                && v >= 0
            {
                put(&mut exact[j], v);
                end_kind[j] |= if r == "FM15" { 1 } else { 2 };
            }
            if !routine || !met.starts_with("MET") {
                continue;
            }
            let mut rain = None;
            let mut block = None;
            let mut status = 0;
            let body = met.split_once(" RMK ").map_or(met, |(_, b)| b);
            for token in body.split_ascii_whitespace() {
                let x = token.trim_end_matches([';', ',']);
                match x {
                    "PNO" => status |= 1,
                    "PWINO" => status |= 2,
                    "6////" => status |= 4,
                    _ => {
                        if let Some(v) = amount(x, b'P') {
                            rain = Some(v)
                        }
                        if let Some(v) = amount(x, b'6') {
                            block = Some(v)
                        }
                    }
                }
            }
            if met.contains("RVRNO RMK") && !met.contains("RMK AO2") {
                status |= 8
            }
            if met.contains("RAB") && met.contains('$') {
                status |= 64;
            }
            if met.contains("SLPNO") || (met.contains("    KT ") && met.contains("$")) {
                status |= 16
            }
            if qc.get(i) == Some("P")
                && let Some(v) = a
                && v >= 0
            {
                put(&mut q[j], v);
                status |= 32;
            }
            if let Some(v) = rain {
                put(&mut p[j], v);
            }
            if let Some(v) = block
                && (k + 1) % 3 == 0
            {
                put(&mut accum[j], v);
            }
            flags[j] |= status;
        }
    }
    let mut df = df!("hr"=>(lo..hi).collect::<Vec<_>>(),"ending"=>exact,"kind"=>end_kind,"flags"=>flags,"raw_p"=>p,"edited"=>q,"block"=>accum)?;
    let f = format!("extract/{id}.parquet");
    ParquetWriter::new(File::create(format!("{f}.tmp"))?)
        .set_parallel(false)
        .finish(&mut df)?;
    std::fs::rename(format!("{f}.tmp"), f)?;
    println!("{id} {}", files.len());
    Ok(())
}
fn main() -> Result<()> {
    let mut files = BTreeMap::<String, Vec<(String, String)>>::new();
    for row in csv::Reader::from_path("files.csv")?.records() {
        let r = row?;
        files
            .entry(r[0].into())
            .or_default()
            .push((r[2].into(), r[3].into()));
    }
    ensure!(files.len() == 1077 && files.values().map(Vec::len).sum::<usize>() == 24952);
    let sites = csv::Reader::from_path("sites.csv")?
        .records()
        .collect::<csv::Result<Vec<_>>>()?;
    sites.par_iter().try_for_each(|s| {
        let id = &s[0];
        run(id, s[1].parse()?, s[2].parse()?, &files[id]).with_context(|| id.to_owned())
    })
}
#[test]
fn codes() {
    assert_eq!(amount("P0568", b'P'), Some(1443));
    assert_eq!(amount("60150", b'6'), Some(381));
    assert_eq!(amount("P0000", b'P'), Some(0));
    assert_eq!(amount("PWINO", b'P'), None);
}
