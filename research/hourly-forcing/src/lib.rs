mod catalog;
mod forcing;

use anyhow::{Context, Result, ensure};
use catalog::{Catalog, Entry};
use cligen_hourly_parquet::Channels;
use rayon::prelude::*;
use serde_json::{Value, json};
use std::{
    ops::Range,
    path::{Path, PathBuf},
};

fn summary(c: &Catalog, root: &Path, e: &Entry) -> Result<Value> {
    let reader = c.reader(root, e)?;
    let mut dates = 0u64;
    let mut hours = 0u64;
    let mut partial = 0u64;
    let mut rain = 0.;
    let mut energy = 0.;
    for d in reader.days(i32::MIN..i32::MAX, Channels::PRECIP | Channels::SOLAR) {
        let d = d?;
        dates += 1;
        let n = d.valid_hours.count_ones();
        hours += u64::from(n);
        partial += u64::from(n != 24);
        rain += d.precip_total_mm.context("daily depth")?;
        energy += d.solar_mj_m2.context("daily energy")?;
    }
    ensure!((dates, hours) == (e.dates, e.hours), "daily counts");
    Ok(
        json!({"network":e.network,"station":e.station,"dates":dates,"hours":hours,"partial":partial,
        "precip_mm":rain,"solar_mj_m2":energy}),
    )
}
pub use forcing::Forcing;

/// A local v1 catalog bound to its trusted SHA-256. Files are checked on access.
pub struct Release {
    root: PathBuf,
    digest: String,
    catalog: Catalog,
}
impl Release {
    pub fn open(root: &Path, digest: &str) -> Result<Self> {
        let root = root.canonicalize()?;
        let catalog = Catalog::open(&root, digest)?;
        Ok(Self {
            root,
            digest: digest.into(),
            catalog,
        })
    }
    /// Audit only daily depth, energy and support. Summaries follow catalog order.
    pub fn daily(&self) -> Result<Vec<Value>> {
        self.catalog
            .stations
            .par_iter()
            .map(|e| summary(&self.catalog, &self.root, e))
            .collect()
    }
    /// Advance one hour at a time across the intersection of the site spans
    /// and the requested UTC hour range. Site order matches the request.
    /// Empty intersections, absent sites and duplicates are errors.
    pub fn steps(
        &self,
        keys: &[String],
        request: Range<i64>,
        advance: impl FnMut(i64, &[Forcing<'_>]) -> Result<()>,
    ) -> Result<()> {
        let sites = self.catalog.select(&self.root, keys)?;
        forcing::steps(&self.digest, &sites, request, advance)
    }
}
