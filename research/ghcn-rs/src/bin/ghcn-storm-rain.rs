//! I3–I6 research benchmark. The index step has no subhourly inputs.
#[path = "ghcn-storm-rain/atmosphere.rs"]
mod atmosphere;
#[path = "ghcn-storm-rain/model.rs"]
mod model;
#[path = "ghcn-storm-rain/score.rs"]
mod score;
#[path = "ghcn-storm-rain/surface.rs"]
mod surface;
#[cfg(test)]
#[path = "ghcn-storm-rain/tests.rs"]
mod tests;
#[path = "ghcn-storm-rain/transfer.rs"]
mod transfer;
use anyhow::{Context, Result, ensure};
use model::*;
use polars_core::prelude::*;
use polars_io::prelude::{ParquetReader, ParquetWriter, SerReader};
use rayon::prelude::*;
use std::{collections::BTreeMap, fs::File, path::Path, time::Instant};

#[derive(Debug)]
struct Site {
    name: String,
    state: String,
    lat: f64,
    lon: f64,
    n: usize,
}
fn distance(a: &Site, b: &Site) -> f64 {
    let hav = |d: f64| (0.5 * d.to_radians()).sin().powi(2);
    12742.
        * (hav(a.lat - b.lat)
            + a.lat.to_radians().cos() * b.lat.to_radians().cos() * hav(a.lon - b.lon))
        .sqrt()
        .asin()
}
fn eligibility(sites: &[Site]) -> Vec<Vec<bool>> {
    sites
        .iter()
        .map(|v| {
            sites
                .iter()
                .map(|t| {
                    sites
                        .iter()
                        .filter(|s| s.state == v.state)
                        .all(|s| distance(s, t) >= 150.)
                })
                .collect()
        })
        .collect()
}
fn read(file: &Path) -> Result<DataFrame> {
    let frame = ParquetReader::new(File::open(file)?).finish()?;
    ensure!(frame.columns().iter().all(|c| c.null_count() == 0));
    Ok(frame)
}
fn list(df: &DataFrame, col: &str, i: usize) -> Result<Vec<i32>> {
    let x = df
        .column(col)?
        .list()?
        .get_as_series(i)
        .context("missing list")?;
    ensure!(x.null_count() == 0);
    Ok(x.i32()?.into_no_null_iter().collect())
}
fn write(file: &Path, mut df: DataFrame) -> Result<()> {
    ParquetWriter::new(File::create_new(file)?)
        .set_parallel(false)
        .finish(&mut df)?;
    Ok(())
}
fn load(src: &Path) -> Result<(Vec<Site>, Vec<Storm>)> {
    let mut meta = BTreeMap::new();
    for row in csv::Reader::from_path(src.join("us.csv"))?.records() {
        let r = row?;
        if &r[1] == "USCRN" {
            meta.insert(r[0].to_string(), r);
        }
    }
    let mut sites = Vec::new();
    let mut storms = Vec::new();
    for row in csv::Reader::from_path(src.join("events.csv"))?.records() {
        let r = row?;
        let n = r[8].parse::<usize>()?;
        if n == 0 {
            continue;
        }
        let name = r[0].to_string();
        let m = &meta[&name];
        let df = read(&src.join(format!("hourly/{name}.parquet")))?;
        ensure!(df.height() == n && &r[1] == "by_year");
        let mut last = -1;
        for i in 0..n {
            let start = df.column("start_hour")?.i32()?.get(i).context("start")?;
            let h = list(&df, "depth", i)?;
            ensure!(
                start >= 0
                    && start > last
                    && start + h.len() as i32 <= 35016
                    && h.len() >= 13
                    && h[..6] == [0; 6]
                    && h[h.len() - 6..] == [0; 6]
                    && h[6] > 0
                    && h[h.len() - 7] > 0
                    && h.iter().all(|x| (0..=8960).contains(x))
            );
            storms.push(Storm::new(sites.len(), name[2..].parse()?, start, h));
            last = start;
        }
        sites.push(Site {
            name,
            state: m[2].into(),
            lat: m[3].parse()?,
            lon: m[4].parse()?,
            n,
        });
    }
    ensure!(
        sites.len() == 118
            && storms.len() == 31818
            && storms.iter().map(|q| q.h.len()).sum::<usize>() == 591043
            && storms.iter().map(|q| q.wet.len()).sum::<usize>() == 159075
    );
    Ok((sites, storms))
}
fn observations(src: &Path, sites: &[Site], all: &[Storm]) -> Result<Vec<Vec<i32>>> {
    let mut out = Vec::new();
    for s in sites {
        let df = read(&src.join(format!("reference/{}.parquet", s.name)))?;
        ensure!(df.height() == s.n);
        for i in 0..s.n {
            let q = &all[out.len()];
            let x = list(&df, "five", i)?;
            ensure!(
                df.column("start_hour")?.i32()?.get(i) == Some(q.span.start)
                    && x.len() == q.h.len() * 12
                    && x.iter().all(|&v| (0..=8960).contains(&v))
                    && x.chunks_exact(12)
                        .map(|a| a.iter().sum::<i32>())
                        .eq(q.h.iter().copied())
            );
            out.push(x);
        }
    }
    Ok(out)
}
fn index(out: &Path, sites: &[Site], all: &[Storm]) -> Result<()> {
    let eligible = eligibility(sites);
    let rows: Vec<_> = all
        .par_iter()
        .map(|q| Series::new("".into(), nearest(q, all, &eligible[q.site])))
        .collect();
    let keys: Vec<_> = all.iter().map(|q| q.key).collect();
    write(
        &out.join("neighbors.parquet"),
        df!("key"=>keys,"donors"=>rows)?,
    )
}
fn neighbors(out: &Path, sites: &[Site], all: &[Storm]) -> Result<Vec<Vec<i32>>> {
    let df = read(&out.join("neighbors.parquet"))?;
    let eligible = eligibility(sites);
    ensure!(df.height() == all.len());
    all.iter()
        .enumerate()
        .map(|(i, q)| {
            let ids = list(&df, "donors", i)?;
            ensure!(df.column("key")?.u64()?.get(i) == Some(q.key) && ids.len() == K);
            for (j, &id) in ids.iter().enumerate() {
                let d = all.get(id as usize).context("bad donor")?;
                ensure!(!ids[..j].contains(&id) && eligible[q.site][d.site] && q.compatible(d));
            }
            Ok(ids)
        })
        .collect()
}

fn members(
    q: &Storm,
    ids: &[i32],
    all: &[Storm],
    obs: &[Vec<i32>],
    widths: &[usize],
) -> (Series, Series) {
    let mut single = vec![0; q.h.len() * 12];
    let mut multi = single.clone();
    let mut values = Vec::with_capacity(N * 8);
    let mut first = Vec::new();
    for j in 0..N {
        let k = ids[draw(q.key, j)] as usize;
        reconstruct(q, &all[k], &obs[k], widths[k], &mut single, &mut multi);
        for x in [&single, &multi] {
            assert!(valid(q, x));
            values.extend(summary(x));
            if j == 0 {
                first.extend_from_slice(x);
            }
        }
    }
    (
        Series::new("".into(), values),
        Series::new("".into(), first),
    )
}
fn forecast(out: &Path, all: &[Storm], obs: &[Vec<i32>], ids: &[Vec<i32>]) -> Result<()> {
    let widths: Vec<_> = all.iter().zip(obs).map(|(q, x)| width(q, x)).collect();
    let rows: Vec<_> = all
        .par_iter()
        .enumerate()
        .map(|(i, q)| members(q, &ids[i], all, obs, &widths))
        .collect();
    let (samples, first): (Vec<_>, Vec<_>) = rows.into_iter().unzip();
    let keys: Vec<_> = all.iter().map(|q| q.key).collect();
    write(
        &out.join("draws.parquet"),
        df!("key"=>keys,"summaries"=>samples,"first"=>first)?,
    )
}
fn main() -> Result<()> {
    let now = Instant::now();
    let args: Vec<_> = std::env::args().collect();
    ensure!(
        args.len() == 4,
        "index|predict|score|surface|response|condition|retrospect|compare|contrasts|era5|i5-predict-GROUP|i5-score-GROUP|i6-predict|i6-score STAGE RUN"
    );
    let (src, out) = (Path::new(&args[2]), Path::new(&args[3]));
    let (sites, all) = load(src)?;
    if args[1] == "i6-predict" {
        transfer::predict(src, out, &sites, &all)?;
    } else if args[1] == "i6-score" {
        transfer::verify(src, out)?;
    } else if args[1] == "era5" {
        atmosphere::stage(&sites, &all, out)?;
    } else if matches!(args[1].as_str(), "surface" | "response") {
        surface::stage(src, out, &sites, &all, args[1] == "response")?;
    } else if args[1] == "contrasts" {
        score::contrasts(out, sites.len(), &all)?;
    } else if args[1] == "index" {
        index(out, &sites, &all)?;
    } else {
        let ids = neighbors(out, &sites, &all)?;
        let obs = observations(src, &sites, &all)?;
        match args[1].as_str() {
            "predict" => forecast(out, &all, &obs, &ids)?,
            "score" => score::run(out, &sites, &all, &obs, None, None)?,
            "condition" | "retrospect" => {
                surface::predict(out, &all, &obs, &ids, args[1] == "retrospect")?
            }
            "compare" => score::run(
                out,
                &sites,
                &all,
                &obs,
                Some(read(&out.join("rain.parquet"))?),
                None,
            )?,
            op if op.starts_with("i5-predict-") => {
                atmosphere::predict(out, &all, &obs, &ids, &op["i5-predict-".len()..])?
            }
            op if op.starts_with("i5-score-") => score::run(
                out,
                &sites,
                &all,
                &obs,
                Some(read(&out.join("rain.parquet"))?),
                Some(atmosphere::names(&op["i5-score-".len()..])?),
            )?,
            _ => anyhow::bail!("unexpected mode"),
        }
    }
    println!(
        "{} {} workers {:.3}s",
        args[1],
        rayon::current_num_threads(),
        now.elapsed().as_secs_f64()
    );
    Ok(())
}
