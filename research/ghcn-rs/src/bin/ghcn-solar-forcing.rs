//! Retrospective solar forcing with no target-station radiation observations.
use anyhow::{Context, Result, bail, ensure};
use polars_core::prelude::*;
use polars_io::prelude::{ParallelStrategy, ParquetReader, ParquetWriter, SerReader};
use rayon::prelude::*;
use sha2::{Digest, Sha256};
use std::{collections::BTreeSet, fs, path::Path, time::Instant};

const N: usize = 26304;
const FIRST: i32 = 341888;
const BINS: usize = 200;
#[derive(Clone)]
struct Site {
    id: String,
    lat: f64,
    lon: f64,
    era: Vec<f64>,
    light: Vec<f64>,
}

fn light(era: &[f64], i: usize) -> f64 {
    (-7..=7)
        .filter_map(|k| era.get((i as isize + 24 * k) as usize))
        .copied()
        .fold(0., f64::max)
}
fn bin(grid: f64, light: f64) -> usize {
    ((light / 80.) as usize).min(19) * 10 + ((10. * grid / light.max(1.)).floor() as usize).min(9)
}
fn distance(a: &Site, b: &Site) -> f64 {
    let h = (((a.lat - b.lat).to_radians() / 2.).sin()).powi(2)
        + a.lat.to_radians().cos()
            * b.lat.to_radians().cos()
            * (((a.lon - b.lon).to_radians() / 2.).sin()).powi(2);
    12742. * h.clamp(0., 1.).sqrt().asin()
}
fn cell(site: &Site) -> (i32, i32) {
    (
        ((site.lat + 90.) * 4.).round() as i32,
        ((site.lon + 180.) * 4.).round() as i32,
    )
}
fn eligible(a: &Site, b: &Site) -> bool {
    a.id != b.id && cell(a) != cell(b) && distance(a, b) >= 25.
}
fn read(dir: &Path, file: &str) -> Result<DataFrame> {
    Ok(ParquetReader::new(fs::File::open(dir.join(file))?)
        .read_parallel(ParallelStrategy::None)
        .finish()?)
}
fn list(df: &DataFrame, col: &str, i: usize) -> Result<Vec<f64>> {
    let s = df
        .column(col)?
        .list()?
        .get_as_series(i)
        .context("empty series")?;
    let x: Vec<_> = s.f64()?.iter().map(|v| v.unwrap_or(f64::NAN)).collect();
    ensure!(x.len() == N);
    Ok(x)
}
impl Site {
    fn load(df: &DataFrame, i: usize) -> Result<Self> {
        let id = df
            .column("station")?
            .str()?
            .get(i)
            .context("station")?
            .to_owned();
        let lat = df.column("lat")?.f64()?.get(i).context("lat")?;
        let lon = df.column("lon")?.f64()?.get(i).context("lon")?;
        ensure!(
            id.len() == 11 && id.starts_with("US") && id.bytes().all(|c| c.is_ascii_alphanumeric())
        );
        ensure!(lat.abs() <= 90. && lon.abs() <= 180.);
        let era = list(df, "era", i)?;
        ensure!(era.iter().all(|x| (0.0..=1600.0).contains(x)));
        let light = (0..N).map(|i| light(&era, i)).collect();
        Ok(Self {
            id,
            lat,
            lon,
            era,
            light,
        })
    }
}
struct Donor {
    site: Site,
    year: i32,
    effect: [f64; BINS],
    support: [usize; BINS],
    anomaly: Vec<f64>,
}
fn fit(site: Site, year: i32, obs: &[f64]) -> Donor {
    let mut effect = [0.; BINS];
    let mut support = [0; BINS];
    let mut anomaly = vec![f64::NAN; obs.len()];
    for (i, &value) in obs.iter().enumerate() {
        let l = site.light[i];
        if l == 0. || !value.is_finite() {
            continue;
        }
        let grid = site.era[i];
        let b = bin(grid, l);
        anomaly[i] = ((value - grid) / l.max(80.)).clamp(-1., 1.);
        effect[b] += anomaly[i];
        support[b] += 1;
    }
    for (e, n) in effect.iter_mut().zip(support) {
        *e /= n as f64 + 8.;
    }
    for (i, x) in anomaly.iter_mut().enumerate() {
        *x -= effect[bin(site.era[i], site.light[i])];
    }
    Donor {
        site,
        year,
        effect,
        support,
        anomaly,
    }
}
struct Calibration {
    pooled: [f64; BINS],
    local: [f64; BINS],
    count: [i32; BINS],
}
fn calibration(stations: &[(&Donor, f64)], year: i32) -> Calibration {
    let mut pooled = [0.; BINS];
    let mut local = [0.; BINS];
    let mut count = [0; BINS];
    let mut weight = [0.; BINS];
    for &(d, km) in stations {
        if d.year != year {
            continue;
        }
        let w = (1. + (km / 250.).powi(2)).powf(-1.5);
        for b in 0..BINS {
            if d.support[b] > 0 {
                count[b] += 1;
                pooled[b] += d.effect[b];
                local[b] += w * d.effect[b];
                weight[b] += w;
            }
        }
    }
    for b in 0..BINS {
        pooled[b] /= count[b].max(1) as f64;
        local[b] = (local[b] + pooled[b]) / (1. + weight[b]);
    }
    Calibration {
        pooled,
        local,
        count,
    }
}
fn current(neighbors: &[(&Donor, f64)], i: usize) -> (f64, i32) {
    let (mut sum, mut weight, mut n) = (0., 1., 0);
    for &(d, km) in neighbors {
        if d.site.light[i] <= 20. || !d.anomaly[i].is_finite() {
            continue;
        }
        let w = (1. - km / 350.).powi(2);
        sum += w * d.anomaly[i];
        weight += w;
        n += 1;
    }
    (sum / weight, n)
}
fn predict(site: &Site, donors: &[Donor]) -> Result<DataFrame> {
    let available: Vec<_> = donors
        .iter()
        .filter(|d| eligible(site, &d.site))
        .map(|d| (d, distance(site, &d.site)))
        .collect();
    let near: Vec<_> = available
        .iter()
        .copied()
        .filter(|(d, km)| d.year == 2019 && *km < 350.)
        .collect();
    let now = calibration(&available, 2019);
    let old = calibration(&available, 2015);
    let mut cols: [Vec<f64>; 5] = std::array::from_fn(|_| Vec::with_capacity(N));
    let mut counts: [Vec<i32>; 3] = std::array::from_fn(|_| Vec::with_capacity(N));
    for i in 0..N {
        let g = site.era[i];
        let l = site.light[i];
        let b = bin(g, l);
        let (adj, n) = if l > 20. { current(&near, i) } else { (0., 0) };
        let scale = if l == 0. { 0. } else { l.max(80.) };
        let effects = [
            0.,
            now.pooled[b],
            now.local[b],
            now.local[b] + adj,
            old.local[b],
        ];
        for (c, e) in cols.iter_mut().zip(effects) {
            let v = (g + scale * e).max(0.);
            ensure!(v.is_finite());
            c.push(v);
        }
        let support = if l == 0. {
            [0; 3]
        } else {
            [now.count[b], n, old.count[b]]
        };
        for (c, x) in counts.iter_mut().zip(support) {
            c.push(x);
        }
    }
    let mut out = df!("hour"=>(FIRST..FIRST+N as i32).collect::<Vec<_>>(),"light"=>&site.light)?;
    for (k, v) in cols.into_iter().enumerate() {
        out.with_column(Series::new(format!("F{k}").into(), v).into())?;
    }
    for (key, v) in ["calibration_sites", "nearby_reports", "historical_sites"]
        .into_iter()
        .zip(counts)
    {
        out.with_column(Series::new(key.into(), v).into())?;
    }
    Ok(out)
}
fn run(dir: &Path, out: &Path) -> Result<()> {
    let start = Instant::now();
    let data = read(dir, "targets.parquet")?;
    ensure!(
        data.get_column_names()
            .iter()
            .map(|s| s.as_str())
            .collect::<Vec<_>>()
            == ["station", "lat", "lon", "era"]
    );
    let targets = (0..data.height())
        .into_par_iter()
        .map(|i| Site::load(&data, i))
        .collect::<Result<Vec<_>>>()?;
    let ids: BTreeSet<_> = targets.iter().map(|s| s.id.as_str()).collect();
    ensure!(!ids.is_empty() && ids.len() == targets.len());
    let train = read(dir, "donors.parquet")?;
    let donors = (0..train.height())
        .into_par_iter()
        .map(|i| -> Result<_> {
            let site = Site::load(&train, i)?;
            ensure!(!ids.contains(site.id.as_str()), "target in donor history");
            let year = train.column("year")?.i32()?.get(i).context("year")?;
            ensure!(matches!(year, 2015 | 2019));
            let obs = list(&train, "obs", i)?;
            ensure!(
                obs.iter()
                    .all(|v| v.is_nan() || (v.is_finite() && *v >= 0.))
            );
            Ok(fit(site, year, &obs))
        })
        .collect::<Result<Vec<_>>>()?;
    let keys: BTreeSet<_> = donors.iter().map(|d| (&d.site.id, d.year)).collect();
    ensure!(keys.len() == donors.len());
    fs::create_dir(out)?;
    targets.par_iter().try_for_each(|site|->Result<()>{
        let mut df=predict(site,&donors)?;
        let path=out.join(format!("{}.parquet",site.id));
        ParquetWriter::new(fs::File::create_new(&path)?).with_row_group_size(Some(N)).finish(&mut df)?;
        let hash=Sha256::digest(fs::read(path)?);
        fs::write(out.join(format!("{}.json",site.id)),format!("{{\"station\":\"{}\",\"units\":\"W/m2\",\"origin\":\"forcing\",\"axis\":\"UTC interval start since 1980-01-01\",\"sha256\":\"{hash:x}\"}}\n",site.id))?;
        Ok(())
    })?;
    eprintln!(
        "{} stations {} workers {:.6} s",
        targets.len(),
        rayon::current_num_threads(),
        start.elapsed().as_secs_f64()
    );
    Ok(())
}
fn main() -> Result<()> {
    let a: Vec<_> = std::env::args().collect();
    match a.get(1).map(String::as_str) {
        Some("predict") if a.len() == 5 && a[4] == "forcing" => {
            run(Path::new(&a[2]), Path::new(&a[3]))
        }
        _ => bail!("expected predict INPUTS OUT forcing"),
    }
}
