// Native retrospective station build. Only development IDs from the frozen pilot.
use anyhow::{Context, Result, bail, ensure};
use chrono::{Datelike, NaiveDate, NaiveDateTime};
use polars_core::prelude::*;
use polars_io::prelude::*;
use rayon::prelude::*;
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs::{self, File},
    io::Write,
    path::{Path, PathBuf},
};

include!("national_input.rs");
#[allow(dead_code)]
mod screen {
    pub(super) fn channels(mut s: Station) -> [Vec<f64>; 6] {
        for (i, x) in s.ending.values.into_iter().enumerate() {
            if x.is_finite() {
                s.vars[1].observe(i, 7200, x);
            }
        }
        s.vars.map(|c| c.values)
    }
    include!("screen.rs");
}
mod air;
mod grid;
mod inputs;
mod moist;
mod rain;
mod wind;
const FIRST: usize = 140256;
const LEN: usize = HOURS - FIRST;
fn hash(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn frame(path: impl AsRef<Path>) -> Result<DataFrame> {
    let p = path.as_ref();
    Ok(
        ParquetReader::new(File::open(p).with_context(|| p.display().to_string())?)
            .read_parallel(ParallelStrategy::None)
            .finish()?,
    )
}
fn floats(s: &Float64Chunked) -> Vec<f64> {
    s.iter().map(|x| x.unwrap_or(f64::NAN)).collect()
}
fn col(df: &DataFrame, k: &str) -> Result<Vec<f64>> {
    Ok(floats(df.column(k)?.f64()?))
}
fn list(df: &DataFrame, k: &str, i: usize) -> Result<Vec<f64>> {
    Ok(floats(
        df.column(k)?
            .list()?
            .get_as_series(i)
            .context("list")?
            .f64()?,
    ))
}
fn field(df: &DataFrame, k: &str, i: usize) -> Result<String> {
    Ok(df.column(k)?.str()?.get(i).context("key")?.to_string())
}
fn hour(s: &str, offset: i32) -> Result<usize> {
    let t = NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M:%S")?;
    let epoch = NaiveDate::from_ymd_opt(1980, 1, 1)
        .unwrap()
        .and_hms_opt(0, 0, 0)
        .unwrap();
    Ok(((t - epoch).num_hours() - i64::from(offset)).try_into()?)
}
#[derive(Clone, Debug)]
struct Target {
    id: String,
    lat: f64,
    lon: f64,
    z: f64,
    west: usize,
    lo: usize,
    hi: usize,
    prism: bool,
}
impl Target {
    fn len(&self) -> usize {
        self.hi - self.lo
    }
    fn range(&self) -> std::ops::Range<usize> {
        self.lo - FIRST..self.hi - FIRST
    }
}
fn targets() -> Result<Vec<Target>> {
    ensure!(
        hash(&fs::read("pilot.csv")?)
            == "49904c6440fea960e5c74cef21e59e288d7d63877500a803b6fc94c993a6a798"
    );
    let mut v = vec![];
    let mut allowed = BTreeMap::new();
    for row in csv::Reader::from_path("pilot.csv")?.records() {
        let r = row?;
        allowed.insert(r[1].to_owned(), r);
    }
    for row in csv::Reader::from_path("sites.csv")?.records() {
        let r = row?;
        let off: i32 = r[3].parse()?;
        let id = r[0].to_owned();
        let a = allowed.remove(&id).context("unexpected target")?;
        ensure!(r[5] == a[8] && r[6] == a[9] && r[3] == a[4]);
        let lo = hour(&r[5], off)?;
        let hi = hour(&r[6], off)? + 1;
        ensure!(lo >= FIRST && hi <= HOURS && lo < hi);
        v.push(Target {
            id,
            lat: r[1].parse()?,
            lon: r[2].parse()?,
            west: (-off).try_into()?,
            lo,
            hi,
            z: r[7].parse()?,
            prism: !matches!(&r[4], "AK" | "HI"),
        });
    }
    ensure!(allowed.is_empty() && v.iter().map(Target::len).sum::<usize>() == 11512696);
    Ok(v)
}
fn stage(sites: &[Target]) -> Result<()> {
    let ids: Vec<_> = sites.iter().map(|s| s.id.clone()).collect();
    let data = inventory(Path::new("hourly"), &ids)?;
    for d in ["obs", "pairs"] {
        fs::create_dir_all(d)?;
    }
    let mut files = csv::Writer::from_path("reports.csv")?;
    files.write_record(["station", "year", "path", "sha256"])?;
    for (id, inputs) in &data {
        for f in inputs.iter().filter(|f| f.year >= 1996) {
            files.serialize((id, f.year, &f.path, &f.sha))?;
        }
    }
    files.flush()?;
    sites.par_iter().try_for_each(|s|->Result<()>{
 let id=&s.id;
 let mut station=screen::Station::new();
 for f in data[id].iter().filter(|f|f.year>=1996){station.ingest(f,id)?;}
 let x=screen::channels(station);
 let hours:Vec<usize>=(s.lo..s.hi).filter(|&i|x[4][i].is_finite()&&(x[4][i]==0.||x[5][i].is_finite())).collect();
 write(&PathBuf::from(format!("pairs/{id}.parquet")),df!("station"=>vec![id.as_str();hours.len()],"hr"=>hours.iter().map(|&i|i as i32).collect::<Vec<_>>(),
 "speed"=>hours.iter().map(|&i|x[4][i]).collect::<Vec<_>>(),"bearing"=>hours.iter().map(|&i|if x[4][i]==0.{0.}else{x[5][i]}).collect::<Vec<_>>())?)?;
 let mut df=df!("station"=>vec![id.as_str();s.len()],"hr"=>(s.lo as i32..s.hi as i32).collect::<Vec<_>>())?;
 for (k,v) in FIELDS.iter().zip(x){df.with_column(Column::new((*k).into(),v[s.lo..s.hi].iter().map(|&v|v.is_finite().then_some(v)).collect::<Vec<_>>()))?;}
 write(&PathBuf::from(format!("obs/{id}.parquet")),df)
 })
}
fn main() -> Result<()> {
    let sites = targets()?;
    match std::env::args().nth(1).as_deref() {
        Some("rain") => {
            fs::create_dir_all("rain")?;
            sites.par_iter().try_for_each(rain::run)
        }
        Some("thermal") => {
            fs::create_dir_all("thermal")?;
            sites.par_iter().try_for_each(moist::run)
        }
        Some("wind") => wind::run(&sites),
        Some("stage") => stage(&sites),
        Some("grid") => grid::pack(&sites, false),
        Some("donors") => grid::pack(&sites, true),
        _ => bail!("expected stage, grid or donors"),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounds() -> Result<()> {
        assert_eq!(hour("1996-01-01 00:00:00", 0)?, FIRST);
        assert_eq!(hour("2025-12-31 18:00:00", -5)?, HOURS - 1);
        assert_eq!(
            hour("2000-03-01 00:00:00", -9)? - hour("2000-02-28 00:00:00", -9)?,
            48
        );
        Ok(())
    }
}
