//! I0 hourly peak adjustment. Development diagnostics only, outside CLIGEN.
use anyhow::{Context, Result, ensure};
use polars_io::prelude::{ParquetReader, SerReader};
use rayon::prelude::*;
use std::{collections::BTreeMap, fs, path::Path, time::Instant};
#[path = "ghcn-intensity/folds.rs"]
mod folds;
#[path = "ghcn-intensity/rain.rs"]
mod rain;
use folds::Row;

const CODES: [&str; 31] = [
    "water", "Af", "Am", "Aw", "BWh", "BWk", "BSh", "BSk", "Csa", "Csb", "Csc", "Cwa", "Cwb",
    "Cwc", "Cfa", "Cfb", "Cfc", "Dsa", "Dsb", "Dsc", "Dsd", "Dwa", "Dwb", "Dwc", "Dwd", "Dfa",
    "Dfb", "Dfc", "Dfd", "ET", "EF",
];
type Factor = (u32, f64);
fn factors() -> Result<BTreeMap<String, Factor>> {
    let mut result = BTreeMap::new();
    let data = include_bytes!("../../intensity/factors.csv");
    for row in csv::Reader::from_reader(&data[..]).records() {
        let r = row?;
        let n = r[1].parse()?;
        let y = r[2].parse::<f64>()?;
        ensure!(n > 0 && y.is_finite() && y > 0. && CODES[1..].contains(&&r[0]));
        ensure!(result.insert(r[0].to_owned(), (n, y)).is_none());
    }
    ensure!(result.len() == 17 && result.values().map(|v| v.0).sum::<u32>() == 143);
    Ok(result)
}
fn pixel(lat: f64, lon: f64) -> Result<usize> {
    ensure!(lat > -90. && lat <= 90. && (-180. ..180.).contains(&lon));
    // NOAA gives coordinates to four decimals. Resolve exact cell edges in integers.
    let x = (lon * 10000.).round() as i64 + 1800000;
    let y = 900000 - (lat * 10000.).round() as i64;
    Ok(((y * 12 / 10000) * 4320 + x * 12 / 10000) as usize)
}
struct Site {
    lat: f64,
    lon: f64,
    class: &'static str,
    factor: Option<Factor>,
}
fn lookup(dir: &Path) -> Result<BTreeMap<String, Site>> {
    let table = factors()?;
    let grid = fs::read(dir.join("kg.bin"))?;
    ensure!(grid.len() == 4320 * 2160);
    let mut sites = BTreeMap::new();
    let mut out = csv::Writer::from_path(dir.join("lookup.csv"))?;
    out.write_record(["station", "lat", "lon", "class", "gauges", "factor"])?;
    for row in csv::Reader::from_path(dir.join("stations.csv"))?.records() {
        let row = row?;
        let (lat, lon) = (row[1].parse()?, row[2].parse()?);
        let class = *CODES
            .get(grid[pixel(lat, lon)?] as usize)
            .context("unknown code")?;
        let factor = table.get(class).copied();
        out.serialize((
            &row[0],
            lat,
            lon,
            class,
            factor.map(|v| v.0),
            factor.map(|v| v.1),
        ))?;
        ensure!(
            sites
                .insert(
                    row[0].to_owned(),
                    Site {
                        lat,
                        lon,
                        class,
                        factor
                    }
                )
                .is_none()
        );
    }
    out.flush()?;
    ensure!(sites.len() == 5543);
    Ok(sites)
}
fn read_rain(dir: &Path) -> Result<Vec<(String, i32, rain::Rain)>> {
    let mut offsets = BTreeMap::new();
    for row in csv::Reader::from_path(dir.join("offsets.csv"))?.records() {
        let row = row?;
        let offset = row[1].parse::<i32>()?;
        ensure!(
            (-10..=-5).contains(&offset) && offsets.insert(row[0].to_owned(), offset).is_none()
        );
    }
    let df = ParquetReader::new(fs::File::open(dir.join("dev.parquet"))?).finish()?;
    let ids = df.column("station")?.str()?;
    let starts = df.column("hr")?.i32()?;
    let values = df.column("vals")?.list()?;
    ensure!(df.height() == 202 && offsets.len() == 202);
    let jobs = (0..df.height())
        .map(|i| -> Result<_> {
            let id = ids.get(i).context("station")?;
            let offset = offsets.remove(id).context("missing or duplicate ID")?;
            Ok((
                id.to_owned(),
                offset,
                starts.get(i).context("hour")?,
                values.get_as_series(i).context("values")?,
            ))
        })
        .collect::<Result<Vec<_>>>()?;
    jobs.into_par_iter()
        .map(|(id, offset, start, v)| Ok((id, offset, rain::summarize(start.into(), offset, &v)?)))
        .collect()
}
fn estimate(month: rain::Month, factor: Option<Factor>) -> (Option<f64>, Option<f64>, Option<f64>) {
    let x = (month.years > 0).then(|| month.sum_mm_h / f64::from(month.years));
    let y = x.zip(factor).map(|(x, (_, a))| x * a);
    (x, y, y.map(|v| v / 25.4))
}
fn main() -> Result<()> {
    let now = Instant::now();
    let root = std::env::args()
        .nth(1)
        .context("expected staging directory")?;
    let dir = Path::new(&root);
    let sites = lookup(dir)?;
    let input = read_rain(dir)?;
    let mut months = csv::Writer::from_path(dir.join("months.csv"))?;
    months.write_record([
        "station",
        "month",
        "offset_hours",
        "complete_months",
        "mx1_mm_h",
        "mx05_mm_h",
        "mx05_in_h",
    ])?;
    let mut features = csv::Writer::from_path(dir.join("features.csv"))?;
    features.write_record([
        "station",
        "complete_days",
        "wet_days",
        "ratio3",
        "ratio6",
        "ratio24",
    ])?;
    let mut rows = vec![];
    for (id, offset, r) in &input {
        let s = sites.get(id).context("unknown station")?;
        for (i, m) in r.monthly.iter().enumerate() {
            let (x, y, z) = estimate(*m, s.factor);
            months.serialize((id, i + 1, offset, m.years, x, y, z))?;
        }
        features.serialize((
            id,
            r.complete_days,
            r.wet,
            r.features.map(|x| (r.wet > 0).then_some(x)),
        ))?;
        if r.wet >= 100
            && let Some((_, y)) = s.factor
        {
            let tile = ((s.lat / 5.).floor() as i32, (s.lon / 5.).floor() as i32);
            rows.push(Row {
                id,
                class: s.class,
                tile,
                x: r.features,
                y,
            });
        }
    }
    months.flush()?;
    features.flush()?;
    let mut output = csv::Writer::from_path(dir.join("folds.csv"))?;
    output.write_record([
        "station",
        "split",
        "fold",
        "class",
        "ntrain",
        "classes",
        "published",
        "pooled",
        "train_mean",
        "ridge",
    ])?;
    for by_class in [true, false] {
        for row in &rows {
            let fit = folds::predict(&rows, row, by_class)?;
            let (split, fold) = if by_class {
                ("class", row.class.to_owned())
            } else {
                ("tile", format!("{}_{}", row.tile.0, row.tile.1))
            };
            output.serialize((
                row.id,
                split,
                fold,
                row.class,
                fit.train,
                fit.classes,
                row.y,
                1.796,
                fit.baseline,
                fit.prediction,
            ))?;
        }
    }
    output.flush()?;
    eprintln!(
        "{} stations scored in {:.3}s",
        rows.len(),
        now.elapsed().as_secs_f64()
    );
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn grid_edges() {
        assert_eq!(pixel(90., -180.).unwrap(), 0);
        assert_eq!(pixel(45., -120.).unwrap(), 540 * 4320 + 720);
        assert_eq!(pixel(-89.9999, 179.9999).unwrap(), 4320 * 2160 - 1);
        assert!(pixel(45., 180.).is_err());
    }
    #[test]
    fn conversion_and_unsupported() {
        let t = factors().unwrap();
        let m = rain::Month {
            years: 2,
            sum_mm_h: 50.8,
        };
        let a = t.get("BSk").copied();
        assert_eq!(estimate(m, a).2, Some(1.85));
        assert_eq!(estimate(m, t.get("Am").copied()), (Some(25.4), None, None));
        assert_eq!(estimate(Default::default(), a), (None, None, None));
    }
}
