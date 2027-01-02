//! Development-only hourly boundary classification and frozen I3 replay.
#[path = "ghcn-storm-continuity/burst.rs"]
mod burst;
#[path = "ghcn-storm-continuity/fit.rs"]
mod fit;
#[allow(dead_code)]
#[path = "ghcn-storm-rain/model.rs"]
mod model;
#[path = "ghcn-storm-continuity/rate.rs"]
mod rate;
#[path = "ghcn-storm-continuity/score.rs"]
mod score;

use anyhow::{Context, Result, ensure};
use model::*;
use polars_core::prelude::*;
use polars_io::prelude::{ParquetReader, ParquetWriter, SerReader};
use rayon::prelude::*;
use std::{collections::BTreeMap, fs::File, path::Path, time::Instant};

type Triple = [f64; 3];
const NAMES: [&str; 7] = ["I3", "C0", "C1", "C2", "C3", "C4", "C5"];
const FEATURES: [&str; 29] = [
    "scale_h",
    "ratio",
    "ratio2",
    "side",
    "outer1",
    "outer2",
    "pair_share",
    "wet",
    "span",
    "amount",
    "interaction",
    "peak_t",
    "next_t",
    "peak_td",
    "next_td",
    "peak_vpd",
    "next_vpd",
    "peak_p",
    "next_p",
    "speed1",
    "speed2",
    "turn1",
    "turn2",
    "wet_fraction",
    "relative_rain",
    "lead_share",
    "lag_share",
    "shift_share",
    "spread",
];
const GROUPS: [std::ops::Range<usize>; 6] = [0..11, 11..17, 17..23, 23..29, 11..23, 11..29];

struct Site {
    id: String,
    state: String,
    lat: f64,
    lon: f64,
}
struct Case {
    key: u64,
    site: usize,
    start: i32,
    end: i32,
    x: [Option<f64>; 29],
    label: usize,
}
struct Forecast {
    actual: f64,
    members: Vec<(f64, usize)>,
    count: [usize; 3],
}
struct Event {
    storm: Storm,
    bins: Vec<i32>,
}

fn read(path: &Path) -> Result<DataFrame> {
    Ok(ParquetReader::new(File::open(path)?).finish()?)
}
fn list(df: &DataFrame, c: &str, i: usize) -> Result<Vec<i32>> {
    let s = df.column(c)?.list()?.get_as_series(i).context("list")?;
    ensure!(s.null_count() == 0);
    Ok(s.i32()?.into_no_null_iter().collect())
}
fn load(root: &Path) -> Result<(Vec<Site>, Vec<Event>)> {
    let df = read(&root.join("sites.parquet"))?;
    let mut sites = Vec::new();
    let mut events = Vec::new();
    for row in csv::Reader::from_path(root.join("stage/events.csv"))?.records() {
        let row = row?;
        let n = row[8].parse::<usize>()?;
        if n == 0 {
            continue;
        }
        let id = &row[0];
        let i = sites.len();
        ensure!(df.column("station")?.str()?.get(i) == Some(id));
        sites.push(Site {
            id: id.into(),
            state: df.column("state")?.str()?.get(i).context("state")?.into(),
            lat: df.column("lat")?.f64()?.get(i).context("latitude")?,
            lon: df.column("lon")?.f64()?.get(i).context("longitude")?,
        });
        let h = read(&root.join(format!("stage/hourly/{id}.parquet")))?;
        let b = read(&root.join(format!("stage/reference/{id}.parquet")))?;
        ensure!(h.height() == n && b.height() == n);
        for j in 0..n {
            let start = h.column("start_hour")?.i32()?.get(j).context("start")?;
            ensure!(b.column("start_hour")?.i32()?.get(j) == Some(start));
            let storm = Storm::new(i, id[2..].parse()?, start, list(&h, "depth", j)?);
            let bins = list(&b, "five", j)?;
            ensure!(
                bins.len() == 12 * storm.h.len()
                    && bins
                        .chunks_exact(12)
                        .zip(&storm.h)
                        .all(|(x, h)| x.iter().sum::<i32>() == *h)
            );
            events.push(Event { storm, bins });
        }
    }
    ensure!(sites.len() == 118 && events.len() == 31818);
    Ok((sites, events))
}

// b is the index of the first five-minute bin on the right.
fn label(x: &[i32], b: usize, h: i32) -> usize {
    let left = x[b - 12..b].iter().rev().position(|&v| v > 0).unwrap();
    let right = x[b..b + 12].iter().position(|&v| v > 0).unwrap();
    if left + right >= 3 {
        1
    } else if x[b - 5..b + 5]
        .windows(6)
        .any(|w| w.iter().sum::<i32>() > h)
    {
        0
    } else {
        2
    }
}
fn replay(root: &Path, events: &[Event]) -> Result<(Vec<Case>, Vec<Forecast>)> {
    let inputs = read(&root.join("inputs.parquet"))?;
    let neighbors = read(&root.join("neighbors.parquet"))?;
    let draws = read(&root.join("draws.parquet"))?;
    let mut index = BTreeMap::new();
    for (i, e) in events.iter().enumerate() {
        let q = &e.storm;
        for df in [&neighbors, &draws] {
            ensure!(df.column("key")?.u64()?.get(i) == Some(q.key));
        }
        if q.max() <= 1000 {
            continue;
        }
        let p = q.h.iter().position(|&v| v == q.max()).unwrap();
        let l = p - usize::from(q.h[p - 1] >= q.h[p + 1]);
        if q.h[l].min(q.h[l + 1]) > 0 {
            ensure!(index.insert(q.key, (i, l)).is_none());
        }
    }
    ensure!(index.len() == 2761 && inputs.height() == index.len());
    ensure!(
        inputs
            .column("key")?
            .u64()?
            .into_no_null_iter()
            .eq(index.keys().copied())
    );
    (0..inputs.height())
        .into_par_iter()
        .map(|r| -> Result<_> {
            let key = inputs.column("key")?.u64()?.get(r).context("key")?;
            let (i, l) = index[&key];
            let q = &events[i].storm;
            let b = 12 * (l + 1);
            ensure!(
                inputs.column("h")?.i32()?.get(r) == Some(q.max())
                    && inputs.column("left_hour")?.i32()?.get(r) == Some(q.span.start + l as i32)
            );
            let mut x = [None; 29];
            for (v, c) in x.iter_mut().zip(FEATURES) {
                *v = inputs.column(c)?.f64()?.get(r);
            }
            ensure!(
                x[..11].iter().all(Option::is_some) && x.iter().flatten().all(|v| v.is_finite())
            );
            let obs = &events[i].bins;
            let case = Case {
                key,
                site: q.site,
                start: q.span.start,
                end: q.span.end,
                x,
                label: label(obs, b, q.max()),
            };
            let donors = list(&neighbors, "donors", i)?;
            let frozen = list(&draws, "summaries", i)?;
            ensure!(donors.len() == K && frozen.len() == N * 8);
            let mut bins = vec![0; obs.len()];
            let mut members = Vec::with_capacity(N);
            let mut count = [0; 3];
            for j in 0..N {
                let d = events
                    .get(donors[draw(key, j)] as usize)
                    .context("donor index")?;
                ensure!(q.site != d.storm.site && q.compatible(&d.storm));
                multi_only(q, &d.storm, &d.bins, &mut bins);
                let s = summary(&bins);
                ensure!(valid(q, &bins) && s == frozen[8 * j + 4..8 * j + 8]);
                let c = label(&bins, b, q.max() * SCALE);
                count[c] += 1;
                members.push((f64::from(s[0]) / (50. * f64::from(SCALE)), c));
            }
            members.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
            Ok((
                case,
                Forecast {
                    actual: f64::from(summary(obs)[0]) / 50.,
                    members,
                    count,
                },
            ))
        })
        .collect::<Result<Vec<_>>>()
        .map(|v| v.into_iter().unzip())
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args_os().collect();
    if args.len() == 5 {
        return rate::validation::run(&args[1..]);
    }
    let diagnostic = args.len() == 4 && args[3] == "--burst";
    let rate_only = args.len() == 4 && args[3] == "--rate";
    ensure!(
        args.len() == 3 || diagnostic || rate_only,
        "expected input and new output directory [--burst|--rate]"
    );
    let root = Path::new(&args[1]);
    let out = Path::new(&args[2]);
    std::fs::create_dir(out)?;
    let t = Instant::now();
    let (sites, events) = load(root)?;
    if rate_only {
        rate::run(root, out, &sites, &events)?;
        eprintln!(
            "{} threads, event rate {:?}",
            rayon::current_num_threads(),
            t.elapsed()
        );
        return Ok(());
    }
    if diagnostic {
        burst::run(root, out, &sites, events)?;
        eprintln!(
            "{} threads, burst diagnostic {:?}",
            rayon::current_num_threads(),
            t.elapsed()
        );
        return Ok(());
    }
    let (cases, forecasts) = replay(root, &events)?;
    eprintln!(
        "{} pairs, {} members replayed in {:?}",
        cases.len(),
        N * cases.len(),
        t.elapsed()
    );
    let probs = fit::predict(&sites, &cases, out)?;
    eprintln!("through fitting {:?}", t.elapsed());
    score::run(out, &sites, &cases, &forecasts, &probs)?;
    eprintln!(
        "{} threads, total {:?}",
        rayon::current_num_threads(),
        t.elapsed()
    );
    Ok(())
}

#[test]
fn boundary_cases() {
    let mut x = [0; 24];
    x[10] = 9;
    x[13] = 7;
    assert_eq!(label(&x, 12, 9), 0);
    assert_eq!(label(&x, 12, 16), 2);
    x.swap(13, 14);
    assert_eq!(label(&x, 12, 9), 1);
    x[11] = 1;
    assert_eq!(label(&x, 12, 10), 0);
}
