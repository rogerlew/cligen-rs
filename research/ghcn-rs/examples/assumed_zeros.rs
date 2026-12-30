//! Reconcile assumed-zero report counts by station-year without changing the hourly mask.
use anyhow::{Result, ensure};
use polars_core::prelude::*;
use polars_io::prelude::*;
use rayon::prelude::*;
use sha2::{Digest, Sha256};
use std::{fs, io::Cursor, path::Path};

fn scan(root: &Path, r: &csv::StringRecord) -> Result<usize> {
    let (yr, id) = (&r[0], &r[1]);
    let data = fs::read(root.join(format!("parquet/{yr}/GHCNh_{id}_{yr}.parquet")))?;
    ensure!(
        format!("{:x}", Sha256::digest(&data)) == r[3],
        "bad receipt {id} {yr}"
    );
    let cols = [
        "STATION",
        "precipitation_Source_Code",
        "precipitation_Measurement_Code",
        "precipitation",
    ];
    let df = ParquetReader::new(Cursor::new(data))
        .with_columns(Some(cols.map(String::from).to_vec()))
        .read_parallel(ParallelStrategy::None)
        .finish()?;
    ensure!(
        df.height() == r[4].parse::<usize>()?
            && df.column(cols[0])?.str()?.iter().all(|s| s == Some(id)),
        "identity or row count mismatch {id} {yr}"
    );
    let src = df.column(cols[1])?.str()?;
    let code = df.column(cols[2])?.str()?;
    let rain = df.column(cols[3])?.cast(&DataType::Float64)?;
    let mut count = 0;
    for ((s, c), x) in src.iter().zip(code.iter()).zip(rain.f64()?.iter()) {
        if s == Some("382") && c == Some("Z") && x.is_some() {
            ensure!(x == Some(0.), "nonzero Z {id} {yr}");
            count += 1;
        }
    }
    Ok(count)
}

fn main() -> Result<()> {
    let arg = std::env::args().nth(1).expect("hourly directory");
    let root = Path::new(&arg);
    let mut files = csv::Reader::from_path(root.join("receipts.csv"))?
        .records()
        .collect::<csv::Result<Vec<_>>>()?;
    ensure!(files.len() == 166575);
    files.sort_by(|a, b| (&a[0], &a[1]).cmp(&(&b[0], &b[1])));
    ensure!(
        files
            .windows(2)
            .all(|p| p[0][0] != p[1][0] || p[0][1] != p[1][1])
    );
    let counts: Vec<usize> = files
        .par_iter()
        .map(|r| scan(root, r))
        .collect::<Result<_>>()?;
    ensure!(counts.iter().sum::<usize>() == 358544634);
    println!("station,year,reports");
    for (r, n) in files.iter().zip(counts) {
        if n > 0 {
            println!("{},{},{}", &r[1], &r[0], n);
        }
    }
    Ok(())
}
