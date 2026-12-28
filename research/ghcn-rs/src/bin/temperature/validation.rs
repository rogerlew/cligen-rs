//! Immutable station and period split. Neither station values nor forecast
//! files are shared with development. Only the model and metric code is shared.
use super::*;
use polars_core::prelude::DataFrame;
use polars_io::prelude::{ParallelStrategy, ParquetReader, SerReader};
use std::io::Cursor;

pub(super) const START: usize = 368216;
pub(super) const METHODS: [usize; 6] = [2, 6, 7, 8, 13, 14];
pub(super) fn method(s: &str) -> Result<usize> {
    let k = s
        .strip_prefix('V')
        .context("validation method")?
        .parse::<usize>()?;
    ensure!(METHODS.contains(&k) && format!("V{k}") == s);
    Ok(k)
}
pub(super) fn targets() -> Result<Map<Site>> {
    let sites = read_sites(
        validation_file!("offsets.csv"),
        validation_file!("sites.csv"),
    )?;
    ensure!(sites.len() == 64 && sites.values().filter(|s| s.covered).count() == 48);
    Ok(sites)
}
pub(super) fn table(dir: &Path, product: &str) -> Result<DataFrame> {
    let read = |ext: &str| -> Result<Vec<u8>> {
        let name = format!("{product}.{ext}");
        let digest = validation_file!("cache.sha256")
            .lines()
            .filter_map(|s| s.split_once("  "))
            .find(|(_, file)| *file == name)
            .context("unregistered input")?
            .0;
        checked(&dir.join(name), digest)
    };
    read("json")?;
    Ok(ParquetReader::new(Cursor::new(read("parquet")?))
        .read_parallel(ParallelStrategy::None)
        .finish()?)
}
pub(super) fn data(dir: &Path) -> Result<Map<Vec<f64>>> {
    let frame = table(dir, "stations")?;
    let ids = frame.column("station")?.str()?;
    let values = frame.column("x")?.list()?;
    let mut data = Map::new();
    for i in 0..frame.height() {
        let id = ids.get(i).context("empty station")?;
        let a = values.get_as_series(i).context("no hourly data")?;
        let x = a
            .f64()?
            .iter()
            .map(|v| v.unwrap_or(f64::NAN))
            .collect::<Vec<_>>();
        ensure!(
            x.len() == N
                && x.iter().all(|z| !z.is_infinite())
                && data.insert(id.to_string(), x).is_none()
        );
    }
    ensure!(data.len() == 445);
    for row in csv::Reader::from_reader(validation_file!("membership.csv").as_bytes()).records() {
        let row = row?;
        ensure!(data[&row[0]].iter().filter(|v| v.is_finite()).count() == row[3].parse::<usize>()?);
    }
    Ok(data)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn leap_day_phase_and_edges() {
        let epoch = NaiveDate::from_ymd_opt(1980, 1, 1).unwrap();
        let at = |i: usize| epoch + chrono::Duration::days(((START + i) / 24) as i64);
        assert_eq!(at(0).to_string(), "2022-01-02");
        assert_eq!(at(788 * 24).to_string(), "2024-02-29");
        assert_eq!(at(N).to_string(), "2025-01-02");
        assert_eq!(START % 24, FIRST % 24);
        for w in 5..=10 {
            assert!(days(w).all(|d| (START + d) % 24 == w && d + 24 <= N));
        }
    }
}
