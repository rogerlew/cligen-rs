//! Read each key only after prediction. Reconcile every slot on the local axis.
use anyhow::{Context, Result, ensure};
use polars_core::prelude::*;
use polars_io::prelude::*;
use rayon::prelude::*;
use std::{collections::BTreeMap, fs::File};

fn read(dir: &str, id: &str, lo: i32, hi: i32) -> Result<DataFrame> {
    let f = File::open(format!("{dir}/{id}.parquet"))?;
    let d = ParquetReader::new(f)
        .read_parallel(ParallelStrategy::None)
        .finish()?;
    ensure!(
        d.column("hr")?.i32()?.iter().eq((lo..hi).map(Some)),
        "axis {id}"
    );
    Ok(d)
}
fn score(r: &csv::StringRecord, ok: bool) -> Result<[usize; 4]> {
    let id = &r[0];
    let a = r[3].parse::<i32>()?;
    let b = r[4].parse::<i32>()?;
    let start = a + r[2].parse::<i32>()?;
    ensure!(start % 24 == 0 && (b - a) % 24 == 0);
    let input = read("inputs", id, a, b)?;
    let key = read("keys", id, a, b)?;
    let answer = key.column("truth")?.f64()?;
    let obs = input.column("observed")?.f64()?;
    let mask = input.column("gap")?.i32()?;
    let mut counts = [input.height(), 0, 0, 0];
    for i in 0..input.height() {
        let gap = mask.get(i).context("mask")?;
        ensure!(if gap == 0 {
            answer.get(i).is_none()
        } else {
            obs.get(i).is_none()
        });
        counts[1] += usize::from(answer.get(i).is_some());
        counts[2] += usize::from(obs.get(i).is_some());
    }
    if !ok {
        return Ok(counts);
    }
    let out = read("out", id, a, b)?;
    counts[3] = out.height();
    let route = out.column("route")?.i32()?;
    let [era, storm, hybrid] =
        ["era", "storm", "hybrid"].map(|name| out.column(name).unwrap().f64().unwrap());
    let days = input.height() / 24;
    let mut modes = Vec::new();
    let mut routes = Vec::new();
    let mut support = Vec::new();
    let mut metrics: [Vec<f64>; 11] = Default::default();
    for day in 0..days {
        let k = day * 24;
        let g = mask.get(k).context("gap")?;
        let z = route.get(k).context("route")?;
        let mut n = 0;
        let mut m = [0.0_f64; 11];
        for i in k..k + 24 {
            ensure!(mask.get(i) == Some(g) && route.get(i) == Some(z));
            let observed = obs.get(i);
            let p = storm.get(i).context("storm")?;
            let h = hybrid.get(i).context("hybrid")?;
            let e = observed.or(era.get(i)).context("ERA")?;
            ensure!([p, h, e].iter().all(|v| v.is_finite() && *v >= 0.));
            ensure!(observed.is_none_or(|v| v == p && v == h) && (z > 0 || h == p));
            if let Some(y) = observed.or(answer.get(i)) {
                n += 1;
                for (j, v) in [y, e, p, h].into_iter().enumerate() {
                    m[j] += v;
                    m[4 + j] = m[4 + j].max(v);
                    if j > 0 {
                        m[7 + j] += (v - y).abs();
                    }
                }
            }
        }
        support.push(n);
        modes.push(g);
        routes.push(z);
        for (dst, x) in metrics.iter_mut().zip(m) {
            dst.push(x);
        }
    }
    let mut df = df!("station"=>vec![id;days],"day_index"=>(start/24..start/24+days as i32).collect::<Vec<_>>(),"gap"=>modes,"route"=>routes,"support"=>support)?;
    for (k, x) in [
        "truth",
        "era",
        "storm",
        "hybrid",
        "truth_peak",
        "era_peak",
        "storm_peak",
        "hybrid_peak",
        "era_ae",
        "storm_ae",
        "hybrid_ae",
    ]
    .into_iter()
    .zip(metrics)
    {
        df.with_column(Column::new(k.into(), x))?;
    }
    ParquetWriter::new(File::create(format!("scores/{id}.parquet"))?)
        .set_parallel(false)
        .finish(&mut df)?;
    Ok(counts)
}
fn main() -> Result<()> {
    let mut status = BTreeMap::new();
    for row in csv::Reader::from_path("status.csv")?.records() {
        let r = row?;
        ensure!(
            matches!(&r[1], "ok" | "no_pairs")
                && status.insert(r[0].to_string(), &r[1] == "ok").is_none()
        );
    }
    let rows = csv::Reader::from_path("sites.csv")?
        .records()
        .collect::<csv::Result<Vec<_>>>()?;
    ensure!(
        rows.len() == 1077
            && status.len() == 1077
            && status.values().filter(|&&x| x).count() == 1048
    );
    let checks: Vec<_> = rows
        .par_iter()
        .map(|r| score(r, status[&r[0]]))
        .collect::<Result<_>>()?;
    for (i, total) in [47190216, 14297016, 30985575, 45922200]
        .into_iter()
        .enumerate()
    {
        ensure!(checks.iter().map(|v| v[i]).sum::<usize>() == total);
    }
    Ok(())
}
