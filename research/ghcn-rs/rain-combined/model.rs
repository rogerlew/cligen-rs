include!("base.rs");
use anyhow::bail;
use chrono::{Datelike, NaiveDate};
use sha2::{Digest, Sha256};
use std::fs;
include!("controls.rs");

fn controls() -> Result<BTreeMap<String, Vec<f64>>> {
    let mut map = BTreeMap::new();
    let data = frame("control.parquet")?;
    for i in 0..data.height() {
        ensure!(
            map.insert(station(&data, i)?, values(&data, i, "totals")?)
                .is_none()
        );
    }
    ensure!(map.len() == 1496);
    Ok(map)
}
fn fill(obs: &[f64], era: &[f64], f4: &[f64]) -> (Vec<f64>, Vec<i32>, usize) {
    let mut out = f4.to_vec();
    let mut width = vec![0; obs.len()];
    let mut scales = [None; 12];
    let mut unsupported = 0;
    let mut i = 0;
    while i < obs.len() {
        if obs[i].is_finite() {
            i += 1;
            continue;
        }
        let start = i;
        while i < obs.len() && !obs[i].is_finite() {
            i += 1;
        }
        let n = i - start;
        width[start..i].fill(n as i32);
        if n > 12 {
            continue;
        }
        let f = scales[n - 1].get_or_insert_with(|| fit(obs, era, n));
        if !f.supported(n) {
            unsupported += n
        }
        let edge = edges(obs, era, start, n);
        for h in 0..n {
            let j = start + h;
            out[j] = estimates(era[j], terms(edge, h, n), 1.)[1] * f.scale[1];
        }
    }
    (out, width, unsupported)
}
fn run(s: &csv::StringRecord, pool: &Pool, totals: &[f64]) -> Result<String> {
    let id = &s[0];
    let a = s[3].parse::<usize>()?;
    let b = s[4].parse::<usize>()?;
    let inputs = ParquetReader::new(File::open(format!("inputs/{id}.parquet"))?)
        .read_parallel(ParallelStrategy::None)
        .with_columns(Some(vec!["hr".into(), "observed".into()]))
        .finish()?;
    ensure!(
        inputs
            .column("hr")?
            .i32()?
            .iter()
            .eq((a as i32..b as i32).map(Some))
            && totals.len() * 24 == b - a
    );
    let obs: Vec<_> = inputs
        .column("observed")?
        .f64()?
        .iter()
        .map(|v| v.unwrap_or(f64::NAN))
        .collect();
    let era = grid(id, &format!("{}_{}", &s[7], &s[8]), a, b)?;
    let weather = pool.weather(id, a, &era);
    let blend: Vec<_> = weather
        .iter()
        .map(|w| {
            if w.gauge.n > 0 {
                0.5 * (w.era + w.gauge.mm)
            } else {
                w.era
            }
        })
        .collect();
    let mut d4 = shape(&obs, &blend, calibrate(&obs, &blend), None);
    let (u5, width, unsupported) = fill(&obs, &era, &d4);
    let mut d5 = u5.clone();
    let f0: Vec<_> = obs
        .iter()
        .zip(&era)
        .map(|(&v, &e)| if v.is_finite() { v } else { e })
        .collect();
    let mut d0 = f0.clone();
    let mut route = vec![0; b - a];
    for (d, &total) in totals.iter().enumerate() {
        let r = d * 24..d * 24 + 24;
        let apply = |x: &mut [f64]| {
            constrain(
                &obs[r.clone()],
                &mut x[r.clone()],
                &weather[r.clone()],
                total,
            )
        };
        let status = apply(&mut d5)?;
        ensure!(
            status.signum() == apply(&mut d0)?.signum()
                && status.signum() == apply(&mut d4)?.signum()
        );
        route[r].fill(status);
    }
    for series in [&f0, &u5, &d0, &d4, &d5] {
        ensure!(
            series
                .iter()
                .zip(&obs)
                .all(|(&p, &v)| p.is_finite() && p >= 0. && (!v.is_finite() || p == v))
        );
    }
    let gaps = width.iter().filter(|&&w| w > 0).count();
    let short = width.iter().filter(|&&w| (1..=12).contains(&w)).count();
    write(
        &format!("out/{id}.parquet"),
        df!("hr"=>inputs.column("hr")?.i32()?.clone(),"F0"=>f0,"U5"=>u5,"D0"=>d0,"D4"=>d4,"D5"=>d5,"width"=>width,"route"=>route)?,
    )?;
    Ok(format!("{id},{gaps},{short},{unsupported}"))
}
fn main() -> Result<()> {
    let pool = Pool::load()?;
    let control = controls()?;
    let rows = csv::Reader::from_path("sites.csv")?
        .records()
        .collect::<csv::Result<Vec<_>>>()?;
    ensure!(rows.len() == 1496);
    let lines: Vec<_> = rows
        .par_iter()
        .map(|s| run(s, &pool, &control[&s[0]]))
        .collect::<Result<_>>()?;
    println!("station,missing,short,unsupported");
    for line in lines {
        println!("{line}");
    }
    Ok(())
}
#[test]
fn mixed() {
    let mut x = [0.; 40];
    x[1..3].fill(f64::NAN);
    x[4..17].fill(f64::NAN);
    x[0] = 2.;
    let (p, w, u) = fill(&x, &[0.; 40], &[5.; 40]);
    assert_eq!((p[1], p[2], p[4], w[1], w[16], u), (1., 0.5, 5., 2, 13, 2));
}
#[test]
fn conserve() {
    let mut obs = [1.; 24];
    obs[2] = f64::NAN;
    obs[20] = f64::NAN;
    let mut x = [1.; 24];
    x[20] = 3.;
    let w: Vec<_> = (0..24)
        .map(|_| Weather {
            era: 0.,
            gauge: Forecast::default(),
        })
        .collect();
    assert_eq!(constrain(&obs, &mut x, &w, 21.).unwrap(), -1);
    assert_eq!(x[20], 3.);
    assert_eq!(constrain(&obs, &mut x, &w, 30.).unwrap(), 1);
    assert_eq!((x[2], x[20], sum(&x)), (2., 6., 30.));
}
