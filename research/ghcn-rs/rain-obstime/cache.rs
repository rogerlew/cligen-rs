// Store just the NOAA station-file PRCP rows, preserving all three flags and OBS-TIME.
use anyhow::{Result, ensure};
use polars_core::prelude::*;
use polars_io::prelude::*;
use rayon::prelude::*;
use sha2::{Digest, Sha256};
use std::{fs, process::Command};

fn digest(path: &str) -> Result<String> {
    Ok(format!("{:x}", Sha256::digest(fs::read(path)?)))
}
fn cache(id: &str) -> Result<()> {
    ensure!(id.len() == 11 && id.bytes().all(|b| b.is_ascii_alphanumeric()));
    let p = format!("cache/{id}.parquet");
    let meta = format!("cache/{id}.json");
    let gz = format!("transport/{id}.csv.gz");
    if fs::exists(&p)? && fs::exists(&meta)? {
        let json = fs::read_to_string(&meta)?;
        ensure!(
            json.contains(&format!("\"parquet_sha256\":\"{}\"", digest(&p)?))
                && json.contains(&format!("/{id}.csv.gz"))
        );
        return Ok(());
    }
    let data = Command::new("gzip").args(["-dc", &gz]).output()?;
    ensure!(data.status.success());
    let mut input = csv::ReaderBuilder::new()
        .has_headers(false)
        .from_reader(data.stdout.as_slice());
    let (mut dates, mut amounts, mut flags) = (vec![], vec![], [const { Vec::new() }; 4]);
    let mut row = csv::StringRecord::new();
    while input.read_record(&mut row)? {
        ensure!(row.len() == 8 && &row[0] == id);
        if &row[2] != "PRCP" {
            continue;
        }
        let dt = row[1].parse::<i32>()?;
        if !(19960101..=20251231).contains(&dt) {
            continue;
        }
        dates.push(dt);
        amounts.push(row[3].parse::<i32>()?);
        for (j, column) in flags.iter_mut().enumerate() {
            column.push(row[j + 4].trim().to_owned())
        }
    }
    let n = dates.len();
    let [m, q, s, t] = flags;
    let mut df = df!("station"=>vec![id;n],"ymd"=>dates,"tenths"=>amounts,"mflag"=>m,"qflag"=>q,"source"=>s,"hhmm"=>t)?;
    let tmp = format!("{p}.tmp");
    ParquetWriter::new(fs::File::create(&tmp)?)
        .set_parallel(false)
        .finish(&mut df)?;
    let read = ParquetReader::new(fs::File::open(&tmp)?)
        .read_parallel(ParallelStrategy::None)
        .finish()?;
    ensure!(read.equals_missing(&df));
    fs::rename(tmp, &p)?;
    let json = format!(
        r#"{{"url":"https://www.ncei.noaa.gov/pub/data/ghcn/daily/by_station/{id}.csv.gz","element":"PRCP","years":[1996,2025],"rows":{n},"gzip_sha256":"{}","parquet_sha256":"{}"}}"#,
        digest(&gz)?,
        digest(&p)?
    );
    fs::write(format!("{meta}.tmp"), json)?;
    fs::rename(format!("{meta}.tmp"), meta)?;
    Ok(())
}
fn main() -> Result<()> {
    let ids = fs::read_to_string("ids")?;
    ensure!(ids.lines().count() == 1061);
    ids.par_lines().try_for_each(cache)
}
