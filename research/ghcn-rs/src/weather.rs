//! Verified, station-local external weather. Only source values enter this cache.
use anyhow::{Context, Result, bail, ensure};
use chrono::NaiveDate;
use polars_core::prelude::*;
use polars_io::prelude::*;
use rayon::prelude::*;
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, fs, io::Cursor, path::Path};

const SITES: &str = include_str!(
    "../../../docs/work-packages/20261228-ghcnh-imputation/artifacts/regional-sites.csv"
);
const DONORS: &str = include_str!(
    "../../../docs/work-packages/20261228-ghcnh-imputation/artifacts/era5-requests.txt"
);
const PINS: &str = include_str!(
    "../../../docs/work-packages/20261228-ghcnh-imputation/artifacts/weather-v1.sha256"
);
const START: i32 = 341888;
const HOURLY: usize = 26304;
const DAILY: usize = 1097;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Product {
    Era5,
    Donors,
    Prism,
}

#[derive(Default)]
pub struct Series {
    pub temp: Vec<f64>,
    pub rain: Vec<f64>,
}

type Grid = BTreeMap<String, Series>;

fn sha(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn regular(p: &Path) -> Result<Vec<u8>> {
    ensure!(
        p.symlink_metadata()
            .with_context(|| p.display().to_string())?
            .is_file(),
        "invalid cache file {}",
        p.display()
    );
    Ok(fs::read(p)?)
}
fn labels() -> Vec<String> {
    NaiveDate::from_ymd_opt(2019, 1, 1)
        .unwrap()
        .iter_days()
        .take(DAILY)
        .map(|d| d.to_string())
        .collect()
}

impl Product {
    pub fn parse(s: &str) -> Result<Self> {
        match s {
            "era5" => Ok(Self::Era5),
            "era5-donors" => Ok(Self::Donors),
            "prism" => Ok(Self::Prism),
            _ => bail!("expected era5, era5-donors or prism"),
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Era5 => "era5",
            Self::Donors => "era5-donors",
            Self::Prism => "prism",
        }
    }
    fn source(self) -> &'static str {
        match self {
            Self::Era5 => "ef85a119ddc674d05dee0acb3783670a86cccdaf7780fd581313260e3adfe17a",
            Self::Donors => "a0c79d890b9bb89f027b60407b67d2ab546632310df369e739e94b366c62ee96",
            Self::Prism => "f3ada1e86eb7230a4247a113265d54fae90b912cc9aca05cee01ba405e324825",
        }
    }
    fn size(self) -> usize {
        if self == Self::Prism { DAILY } else { HOURLY }
    }
    pub fn sites(self) -> BTreeMap<&'static str, (&'static str, &'static str)> {
        if self == Self::Donors {
            return DONORS
                .lines()
                .filter_map(|line| {
                    let (id, url) = line.split_once(' ')?;
                    if id.len() != 11 {
                        return None;
                    }
                    let (_, s) = url.split_once("?latitude=")?;
                    let (lat, s) = s.split_once("&longitude=")?;
                    Some((id, (lat, s.split_once('&')?.0)))
                })
                .collect();
        }
        SITES
            .lines()
            .skip(1)
            .filter_map(|line| {
                let mut r = line.split(',');
                let (id, lat, lon) = (r.next()?, r.next()?, r.next()?);
                if self == Self::Prism && matches!(r.nth(1)?, "AK" | "HI") {
                    None
                } else {
                    Some((id, (lat, lon)))
                }
            })
            .collect()
    }
    fn parse_source(self, raw: &[u8]) -> Result<Grid> {
        ensure!(
            sha(raw) == self.source(),
            "changed {} source projection",
            self.name()
        );
        let dates = labels();
        let mut grid = Grid::new();
        for row in csv::Reader::from_reader(raw).records() {
            let r = row?;
            let site = grid.entry(r[0].to_owned()).or_default();
            let i = site.temp.len().max(site.rain.len());
            if self == Self::Prism {
                ensure!(dates.get(i).is_some_and(|date| date == &r[1]));
            } else {
                ensure!(r[1].parse::<i32>()? == START + i as i32);
                site.temp.push(r[2].parse()?);
            }
            if self != Self::Donors {
                site.rain.push(r[r.len() - 1].parse()?);
            }
        }
        ensure!(
            grid.keys().map(String::as_str).eq(self.sites().into_keys()),
            "station roster mismatch"
        );
        for v in grid.values() {
            self.validate(v)?;
        }
        Ok(grid)
    }
    fn validate(self, v: &Series) -> Result<()> {
        ensure!(v.temp.len() == if self == Self::Prism { 0 } else { HOURLY });
        ensure!(v.rain.len() == if self == Self::Donors { 0 } else { self.size() });
        ensure!(
            v.temp.iter().all(|x| x.is_finite())
                && v.rain.iter().all(|&x| x.is_finite() && x >= 0.)
        );
        Ok(())
    }
    fn identity(self, id: &str, v: &Series) -> String {
        let mut h = Sha256::new();
        h.update(self.name());
        h.update(id);
        for x in v.temp.iter().chain(&v.rain) {
            h.update(x.to_le_bytes());
        }
        format!("{:x}  {}/{id}", h.finalize(), self.name())
    }
    // Only an already authenticated normalization can generate reference pins.
    pub fn index(self, raw: &[u8]) -> Result<String> {
        let grid = self.parse_source(raw)?;
        Ok(grid
            .iter()
            .map(|(id, v)| self.identity(id, v) + "\n")
            .collect())
    }
    fn metadata(self, id: &str, bytes: &[u8], v: &Series) -> Result<String> {
        let (lat, lon) = self.sites()[id];
        let lat = lat.parse::<f64>()?;
        let lon = lon.parse::<f64>()?;
        let (source, start, end, clock) = if self == Self::Prism {
            (
                "Oregon State University PRISM Explorer AN91d 800 m, interpolation off",
                "2019-01-01",
                "2022-01-01",
                "prism_date is the date ending at 12:00 UTC, 24 h accumulation",
            )
        } else {
            (
                "ECMWF ERA5 via Open-Meteo, nearest cell, elevation adjustment off",
                "2019-01-01T08:00Z",
                "2022-01-01T07:00Z",
                "utc_hour counts hour starts since 1980-01-01T00:00Z. Temperature at start, precipitation ending one hour later",
            )
        };
        let units = match self {
            Self::Era5 => r#""temperature_2m_c":"degC","precipitation_mm":"mm""#,
            Self::Donors => r#""temperature_2m_c":"degC""#,
            Self::Prism => r#""precipitation_mm":"mm""#,
        };
        let name = self.name();
        let n = self.size();
        let input = self.source();
        let digest = sha(bytes);
        let logical = self.identity(id, v);
        ensure!(
            PINS.lines().any(|line| line == logical),
            "unrecognized values for {name}/{id}"
        );
        let values = &logical[..64];
        Ok(format!(
            r#"{{
  "schema": "weather-v1",
  "product": "{name}",
  "station": "{id}",
  "requested_latitude": {lat},
  "requested_longitude": {lon},
  "source": "{source}",
  "rows": {n},
  "first": "{start}",
  "last_inclusive": "{end}",
  "clock": "{clock}",
  "units": {{{units}}},
  "normalized_source_sha256": "{input}",
  "values_sha256": "{values}",
  "parquet_sha256": "{digest}"
}}
"#
        ))
    }
    fn encode(self, id: &str, v: &Series) -> Result<Vec<u8>> {
        let mut cols = vec![Column::new("station".into(), vec![id; self.size()])];
        if self == Self::Prism {
            cols.push(Column::new("prism_date".into(), labels()));
        } else {
            cols.push(Column::new(
                "utc_hour".into(),
                (START..START + HOURLY as i32).collect::<Vec<_>>(),
            ));
            cols.push(Column::new("temperature_2m_c".into(), &v.temp));
        }
        if self != Self::Donors {
            cols.push(Column::new("precipitation_mm".into(), &v.rain));
        }
        let mut df = DataFrame::new(self.size(), cols)?;
        let mut bytes = Vec::new();
        ParquetWriter::new(&mut bytes)
            .set_parallel(false)
            .finish(&mut df)?;
        Ok(bytes)
    }
    fn decode(self, id: &str, bytes: &[u8]) -> Result<Series> {
        let df = ParquetReader::new(Cursor::new(bytes))
            .read_parallel(ParallelStrategy::None)
            .finish()?;
        ensure!(df.height() == self.size() && df.width() == if self == Self::Era5 { 4 } else { 3 });
        ensure!(df.columns().iter().all(|c| c.null_count() == 0));
        ensure!(
            df.column("station")?
                .str()?
                .iter()
                .flatten()
                .all(|s| s == id)
        );
        let mut v = Series::default();
        if self == Self::Prism {
            ensure!(
                df.column("prism_date")?
                    .str()?
                    .iter()
                    .flatten()
                    .eq(labels())
            );
        } else {
            ensure!(
                df.column("utc_hour")?
                    .i32()?
                    .into_no_null_iter()
                    .eq(START..START + HOURLY as i32)
            );
            v.temp = df
                .column("temperature_2m_c")?
                .f64()?
                .into_no_null_iter()
                .collect();
        }
        if self != Self::Donors {
            v.rain = df
                .column("precipitation_mm")?
                .f64()?
                .into_no_null_iter()
                .collect();
        }
        self.validate(&v)?;
        Ok(v)
    }
    fn read(self, dir: &Path, id: &str) -> Result<Series> {
        let bytes = regular(&dir.join(format!("{id}.parquet")))?;
        let v = self.decode(id, &bytes)?;
        let meta = regular(&dir.join(format!("{id}.json")))?;
        ensure!(
            meta == self.metadata(id, &bytes, &v)?.as_bytes(),
            "invalid sidecar for {id}"
        );
        Ok(v)
    }
    fn verify_dir(self, dir: &Path) -> Result<Grid> {
        ensure!(dir.symlink_metadata()?.is_dir());
        let sites = self.sites();
        ensure!(
            fs::read_dir(dir)?.count() == sites.len() * 2,
            "unexpected cache inventory"
        );
        sites
            .into_keys()
            .collect::<Vec<_>>()
            .par_iter()
            .map(|&id| {
                Ok((
                    id.to_owned(),
                    self.read(dir, id)
                        .with_context(|| format!("reading {id}"))?,
                ))
            })
            .collect()
    }
    fn root(self, inputs: &Path) -> Result<std::path::PathBuf> {
        let root = inputs.join("weather-v1");
        ensure!(
            root.symlink_metadata()?.is_dir(),
            "expected weather cache directory"
        );
        Ok(root.join(self.name()))
    }
    pub fn load(self, inputs: &Path) -> Result<Grid> {
        self.verify_dir(&self.root(inputs)?)
    }
    pub fn station(self, inputs: &Path, id: &str) -> Result<Series> {
        ensure!(self.sites().contains_key(id));
        let dir = self.root(inputs)?;
        ensure!(dir.symlink_metadata()?.is_dir());
        self.read(&dir, id)
    }
    pub fn build(self, inputs: &Path, raw: &[u8]) -> Result<()> {
        let grid = self.parse_source(raw)?;
        ensure!(inputs.symlink_metadata()?.is_dir());
        fs::create_dir_all(inputs.join("weather-v1"))?;
        let dir = self.root(inputs)?;
        ensure!(
            !dir.try_exists()?,
            "already installed, verify or choose a new fixture"
        );
        let stage = dir.with_extension(format!("building-{}", std::process::id()));
        fs::create_dir(&stage)?;
        grid.par_iter().try_for_each(|(id, v)| -> Result<()> {
            let bytes = self.encode(id, v)?;
            let meta = self.metadata(id, &bytes, v)?;
            fs::write(stage.join(format!("{id}.parquet")), bytes)?;
            fs::write(stage.join(format!("{id}.json")), meta)?;
            Ok(())
        })?;
        self.verify_dir(&stage)?;
        fs::rename(stage, dir)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_products_round_trip_without_float_or_clock_changes() -> Result<()> {
        for product in [Product::Era5, Product::Donors, Product::Prism] {
            let mut v = Series::default();
            if product != Product::Prism {
                v.temp = (0..HOURLY).map(|i| i as f64 / 17. - 80.).collect();
            }
            if product != Product::Donors {
                v.rain = (0..product.size()).map(|i| i as f64 / 100.).collect();
            }
            let bytes = product.encode("USW00004136", &v)?;
            let decoded = product.decode("USW00004136", &bytes)?;
            assert_eq!(decoded.temp, v.temp);
            assert_eq!(decoded.rain, v.rain);
            assert!(product.decode("USW00004137", &bytes).is_err());
            assert!(
                product
                    .decode("USW00004136", &bytes[..bytes.len() - 5])
                    .is_err()
            );
            let id = product.sites().into_keys().next().unwrap();
            assert!(product.metadata(id, &bytes, &decoded).is_err());
        }
        Ok(())
    }

    #[test]
    fn roster_and_clock() {
        assert_eq!(Product::Era5.sites().len(), 50);
        assert_eq!(Product::Donors.sites().len(), 8);
        assert_eq!(Product::Prism.sites().len(), 41);
        let d = labels();
        assert_eq!(
            (&d[0][..], &d[424][..], &d[1096][..]),
            ("2019-01-01", "2020-02-29", "2022-01-01")
        );
        assert_eq!(PINS.lines().count(), 99);
        assert!(Product::Prism.parse_source(b"changed").is_err());
    }
}
