//! Development-only hourly wind experiments. External fields and inference only.
use anyhow::{Context, Result, bail, ensure};
use polars_core::prelude::*;
use polars_io::prelude::{ParallelStrategy, ParquetReader, ParquetWriter, SerReader};
use rayon::prelude::*;
use std::{fs, path::Path, time::Instant};
#[path = "ghcn-wind/model.rs"]
mod model;
#[path = "ghcn-wind/pack.rs"]
mod pack;
const START: i32 = 341888;
const N: usize = 26304;
fn read(p: &Path) -> Result<DataFrame> {
    Ok(ParquetReader::new(fs::File::open(p)?)
        .read_parallel(ParallelStrategy::None)
        .finish()?)
}
fn write(p: &Path, mut df: DataFrame) -> Result<()> {
    ParquetWriter::new(fs::File::create_new(p)?).finish(&mut df)?;
    Ok(())
}
fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .as_slice()
    {
        ["pack", root] => pack::run(Path::new(root)),
        ["predict", input, out, scope] => model::run(Path::new(input), Path::new(out), scope),
        _ => bail!("expected pack WORK or predict INPUTS DEST SCOPE"),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;
    #[test]
    fn calendar() {
        let h = |y, m, d| {
            (NaiveDate::from_ymd_opt(y, m, d).unwrap()
                - NaiveDate::from_ymd_opt(1980, 1, 1).unwrap())
            .num_days()
                * 24
        };
        assert_eq!(h(2019, 1, 1) + 8, START as i64);
        assert_eq!(h(2020, 2, 29), 352056);
        assert_eq!(h(2022, 1, 1) + 8, (START as usize + N) as i64);
    }
}
