//! Only reads masked input, masked donors, accepted daily totals and ERA5.
use anyhow::{Context, Result, bail, ensure};
use chrono::{Datelike, NaiveDate};
use polars_core::prelude::*;
use polars_io::prelude::*;
use rayon::prelude::*;
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs::{self, File},
};
include!("../src/storm_kernel.rs");
include!("spike.rs");
include!("draw.rs");
fn frame(p: &str) -> Result<DataFrame> {
    Ok(ParquetReader::new(File::open(p)?)
        .read_parallel(ParallelStrategy::None)
        .finish()?)
}
fn write(p: &str, mut df: DataFrame) -> Result<()> {
    ParquetWriter::new(File::create(p)?)
        .set_parallel(false)
        .finish(&mut df)?;
    Ok(())
}
fn values(df: &DataFrame, i: usize, k: &str) -> Result<Vec<f64>> {
    let s = df
        .column(k)?
        .list()?
        .get_as_series(i)
        .context("missing series")?;
    Ok(s.f64()?.iter().map(|x| x.unwrap_or(f64::NAN)).collect())
}
fn station(df: &DataFrame, i: usize) -> Result<String> {
    Ok(df
        .column("station")?
        .str()?
        .get(i)
        .context("missing station")?
        .to_owned())
}
struct Pool {
    panels: BTreeMap<String, (usize, Vec<f64>)>,
    links: BTreeMap<String, Vec<(String, f64)>>,
    controls: BTreeMap<String, Vec<f64>>,
}
impl Pool {
    fn load() -> Result<Self> {
        let mut panels = BTreeMap::new();
        let mut links = BTreeMap::<_, Vec<_>>::new();
        let mut controls = BTreeMap::new();
        let d = frame("donors.parquet")?;
        for i in 0..d.height() {
            let a = usize::try_from(
                d.column("start_hr")?
                    .i64()?
                    .get(i)
                    .context("missing start")?,
            )?;
            ensure!(
                panels
                    .insert(station(&d, i)?, (a, values(&d, i, "vals")?))
                    .is_none()
            );
        }
        for row in csv::Reader::from_path("edges.csv")?.records() {
            let r = row?;
            let meters: f64 = r[2].parse()?;
            ensure!(r[0] != r[1] && (1000.0..=300000.).contains(&meters));
            links
                .entry(r[0].to_owned())
                .or_default()
                .push((r[1].to_owned(), meters));
        }
        let d = frame("control.parquet")?;
        for i in 0..d.height() {
            ensure!(
                controls
                    .insert(station(&d, i)?, values(&d, i, "totals")?)
                    .is_none()
            );
        }
        ensure!(controls.len() == 1077);
        Ok(Self {
            panels,
            links,
            controls,
        })
    }
    fn weather(&self, id: &str, lo: usize, grid: &[f64]) -> Vec<Weather> {
        let mut w = vec![Forecast::default(); grid.len()];
        let mut norm = vec![0.; grid.len()];
        for (other, dist) in self.links.get(id).into_iter().flatten() {
            let (a, x) = &self.panels[other];
            let weight = 1. / dist.powi(2);
            for h in lo.max(*a)..(lo + grid.len()).min(a + x.len()) {
                let v = x[h - a];
                if v.is_finite() && !spike(other, v) {
                    let z = &mut w[h - lo];
                    z.mm += v * weight;
                    z.p += weight * f64::from(v > 0.);
                    z.n += 1;
                    norm[h - lo] += weight;
                }
            }
        }
        w.into_iter()
            .enumerate()
            .map(|(i, mut gauge)| {
                if norm[i] > 0. {
                    gauge.mm /= norm[i];
                    gauge.p /= norm[i];
                }
                Weather {
                    era: grid[i],
                    gauge,
                }
            })
            .collect()
    }
}

fn chunk(h: usize) -> (String, usize, usize) {
    if h >= 368184 {
        return (
            format!("chunk_{}", (h + 87648) / 504),
            (h + 87648) % 504,
            504,
        );
    }
    let day =
        NaiveDate::from_ymd_opt(1980, 1, 1).unwrap() + chrono::Duration::days((h / 24) as i64);
    (
        format!("year_{}", day.year()),
        day.ordinal0() as usize * 24 + h % 24,
        if day.leap_year() { 8784 } else { 8760 },
    )
}
fn grid(id: &str, cell: &str, a: usize, b: usize) -> Result<Vec<f64>> {
    let mut vals = Vec::with_capacity(b - a);
    while vals.len() < b - a {
        let (key, skip, n) = chunk(a + vals.len() + 1);
        let path = format!("era/precipitation_{key}/{cell}");
        let data = fs::read(&path).with_context(|| path.clone())?;
        ensure!(data.len() == 4 * n);
        for bytes in data[skip * 4..].chunks_exact(4).take(b - a - vals.len()) {
            let x = f32::from_le_bytes(bytes.try_into()?) as f64;
            ensure!((-0.1..=500.).contains(&x));
            vals.push(x.max(0.));
        }
    }
    let path = format!("grid/{id}.parquet");
    write(
        &path,
        df!("hr"=>(a as i32..b as i32).collect::<Vec<_>>(),"precipitation"=>vals.clone())?,
    )?;
    let sha = format!("{:x}", Sha256::digest(fs::read(path)?));
    fs::write(
        format!("grid/{id}.json"),
        format!(
            r#"{{"source":"Copernicus ERA5 via Open-Meteo","cell":"{cell}","start_hour_since_1980":{a},"end_exclusive":{b},"accumulation_shift":1,"sha256":"{sha}"}}"#
        ),
    )?;
    Ok(vals)
}

// Route 0 leaves the storm draw alone, -1 rejects a conflicting total.
// Positive routes identify timing from the storm, ERA5, donors or uniform.
fn constrain(obs: &[f64], path: &mut [f64], weather: &[Weather], total: f64) -> Result<i32> {
    if !total.is_finite() || obs.iter().all(|v| v.is_finite()) {
        return Ok(0);
    }
    ensure!(total >= 0.);
    let left = total - obs.iter().filter(|x| x.is_finite()).sum::<f64>();
    if left < -1e-9 {
        return Ok(-1);
    }
    for route in 1..=4 {
        let mut weights = [0.; 24];
        for i in 0..24 {
            if !obs[i].is_finite() {
                weights[i] = match route {
                    1 => path[i],
                    2 => weather[i].era,
                    3 => weather[i].gauge.mm,
                    _ => 1.,
                };
            }
        }
        let mass = weights.iter().sum::<f64>();
        if mass > 0. || left <= 0. {
            for i in 0..24 {
                if !obs[i].is_finite() {
                    path[i] = if left <= 0. {
                        0.
                    } else {
                        left * weights[i] / mass
                    };
                }
            }
            ensure!((path.iter().sum::<f64>() - total).abs() < 1e-7);
            return Ok(route);
        }
    }
    bail!("no timing")
}
fn run(s: &csv::StringRecord, pool: &Pool) -> Result<String> {
    let id = &s[0];
    let a = s[3].parse::<usize>()?;
    let b = s[4].parse::<usize>()?;
    let input = frame(&format!("inputs/{id}.parquet"))?;
    let obs: Vec<_> = input
        .column("observed")?
        .f64()?
        .iter()
        .map(|x| x.unwrap_or(f64::NAN))
        .collect();
    ensure!(
        input
            .column("hr")?
            .i32()?
            .iter()
            .eq((a as i32..b as i32).map(Some))
    );
    let controls = &pool.controls[id];
    ensure!(controls.len() * 24 == obs.len());
    let era = grid(id, &format!("{}_{}", &s[7], &s[8]), a, b)?;
    let weather = pool.weather(id, a, &era);
    let enough = |wet: bool| {
        obs.windows(2)
            .any(|p| p[0].is_finite() && p[1].is_finite() && (p[1] > 0.) == wet)
    };
    if !(enough(true) && enough(false)) {
        return Ok(format!("{id},no_pairs"));
    }
    let storm = draw(id, a, obs.clone(), &weather).with_context(|| id.to_owned())?;
    let mut result = storm.clone();
    let mut routes = Vec::new();
    for (d, &total) in controls.iter().enumerate() {
        let r = d * 24..d * 24 + 24;
        let route = constrain(&obs[r.clone()], &mut result[r.clone()], &weather[r], total)?;
        routes.extend([route; 24]);
    }
    for i in 0..obs.len() {
        ensure!(storm[i].is_finite() && result[i].is_finite() && storm[i] >= 0. && result[i] >= 0.);
        ensure!(!obs[i].is_finite() || (storm[i] == obs[i] && result[i] == obs[i]));
    }
    write(
        &format!("out/{id}.parquet"),
        df!("hr"=>(a as i32..b as i32).collect::<Vec<_>>(),
        "era"=>era,"storm"=>storm,"hybrid"=>result,"route"=>routes)?,
    )?;
    Ok(format!("{id},ok"))
}
fn main() -> Result<()> {
    let pool = Pool::load()?;
    let sites = csv::Reader::from_path("sites.csv")?
        .records()
        .collect::<csv::Result<Vec<_>>>()?;
    let rows: Vec<_> = sites
        .par_iter()
        .map(|s| run(s, &pool))
        .collect::<Result<_>>()?;
    println!("station,status");
    for line in rows {
        println!("{line}");
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn timing() {
        assert_eq!(chunk(368184), ("chunk_904".into(), 216, 504));
        assert_eq!(chunk(368183), ("year_2021".into(), 8759, 8760));
        assert_eq!(chunk(403248), ("chunk_974".into(), 0, 504));
    }
    #[test]
    fn balance() {
        let mut obs = [f64::NAN; 24];
        obs[3] = 2.;
        let mut path = [0.; 24];
        path[3] = 2.;
        let mut w: Vec<_> = (0..24)
            .map(|_| Weather {
                era: 0.,
                gauge: Forecast::default(),
            })
            .collect();
        w[7].era = 2.;
        assert_eq!(constrain(&obs, &mut path, &w, 1.).unwrap(), -1);
        assert_eq!(constrain(&obs, &mut path, &w, 6.).unwrap(), 2);
        assert_eq!(path[3], 2.);
        assert_eq!(path[7], 4.);
        assert_eq!(constrain(&obs, &mut path, &w, 2.).unwrap(), 1);
        assert_eq!(path.iter().sum::<f64>(), 2.);
    }
}
