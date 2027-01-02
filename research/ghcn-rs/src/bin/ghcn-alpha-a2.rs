//! A2–A8 daily rainfall concentration studies.
use anyhow::{Result, ensure};
use polars_core::prelude::*;
use polars_io::prelude::{ParquetReader, ParquetWriter, SerReader};
use rayon::prelude::*;
use std::{collections::BTreeMap, fs::File};
#[path = "ghcn-intensity/climate.rs"]
mod climate;
#[path = "ghcn-alpha-a2/curve.rs"]
mod curve;
#[path = "ghcn-alpha-a2/depth.rs"]
mod depth;
#[path = "ghcn-alpha-a2/dispersion.rs"]
mod dispersion;
use curve::{Fit, Gauge, KNOTS, Sample};

type Fold = (i32, i32);
type Key = (usize, i32, i32, i32);
struct Request {
    key: Key,
    depth: i32,
    site_idx: usize,
}
struct Record {
    year: i32,
    month: i32,
    s: Sample,
}
struct Task {
    fold: Fold,
    requests: Vec<Request>,
}
struct Prediction {
    key: Key,
    omit: i32,
    label: &'static str,
    depth: i32,
    fit: Fit,
}
fn read(file: &str) -> Result<DataFrame> {
    Ok(ParquetReader::new(File::open(file)?).finish()?)
}
fn key(df: &DataFrame, i: usize, index: &BTreeMap<String, usize>) -> Key {
    let n = |k| df.column(k).unwrap().i32().unwrap().get(i).unwrap();
    (
        index[df.column("station").unwrap().str().unwrap().get(i).unwrap()],
        n("y"),
        n("m"),
        n("dom"),
    )
}
fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().collect();
    if args.len() == 2 {
        match args[1].as_str() {
            "--factors" => return dispersion::transfer::validation::factors(),
            "--transfer" | "--validate-transfer" | "--profile-transfer" => {
                return dispersion::transfer::run_transfer(
                    args[1] != "--transfer",
                    args[1] == "--profile-transfer",
                );
            }
            _ => {}
        }
    }
    ensure!(
        args.len() == 2
            || (args.len() == 3
                && matches!(
                    args[2].as_str(),
                    "--depth-models" | "--dispersion" | "--forward"
                ))
    );
    let a3 = args.len() == 3;
    let path = &args[1];
    let forward = args.get(2).is_some_and(|s| s == "--forward");
    let d = read(if forward {
        "train.parquet"
    } else {
        "days.parquet"
    })?;
    let requests = read(if forward {
        "targets.parquet"
    } else {
        "requests.parquet"
    })?;
    let mut meta = BTreeMap::new();
    for r in csv::Reader::from_path(path)?.records() {
        let r = r?;
        meta.insert(r[0].to_string(), Gauge::new(r[3].parse()?, r[4].parse()?));
    }
    let station = d.column("station")?.str()?;
    let mut names: Vec<_> = (0..d.height()).map(|i| station.get(i).unwrap()).collect();
    names.sort_unstable();
    names.dedup();
    if forward {
        ensure!(names.len() == 143)
    } else {
        ensure!(names.len() == 118 && d.height() == 172044);
    }
    let index = names
        .iter()
        .enumerate()
        .map(|(i, s)| (s.to_string(), i))
        .collect();
    let sites: Vec<_> = names.iter().map(|s| meta[*s]).collect();
    let near: Vec<_> = (0..sites.len())
        .map(|i| Gauge::neighbors(i, &sites))
        .collect();
    let mut events = Vec::new();
    let mut depths = BTreeMap::new();
    for i in 0..d.height() {
        if d.column("phase")?.i32()?.get(i) != Some(1) {
            continue;
        }
        let k = key(&d, i, &index);
        let depth = d.column("depth")?.i32()?.get(i).unwrap();
        let peak = d.column("peak")?.i32()?.get(i).unwrap();
        ensure!(depths.insert(k, depth).is_none());
        events.push(Record {
            year: k.1,
            month: k.2,
            s: Sample::new(k.0, depth, peak),
        });
    }
    if forward {
        ensure!(
            depths
                .keys()
                .all(|&(_, y, m, d)| (y, m, d) <= (2022, 12, 28))
        );
        return dispersion::forward(&events, &near, &names, &requests, &index);
    }
    ensure!(events.len() == 34296);
    let mut tasks: BTreeMap<Fold, Vec<Request>> = BTreeMap::new();
    for i in 0..requests.height() {
        let k = key(&requests, i, &index);
        let omit = requests.column("omitted")?.i32()?.get(i).unwrap();
        ensure!(omit != k.1);
        tasks.entry((k.1, omit)).or_default().push(Request {
            key: k,
            depth: depths[&k],
            site_idx: k.0,
        });
    }
    let tasks: Vec<_> = tasks
        .into_iter()
        .map(|(fold, requests)| Task { fold, requests })
        .collect();
    if args.get(2).is_some_and(|s| s == "--dispersion") {
        return dispersion::evaluate(&tasks, &events, &near, &names, &requests, &index);
    }
    let groups: Vec<_> = tasks
        .par_iter()
        .map(|task| run(task, &events, &near, a3))
        .collect();
    let rows: Vec<_> = groups.into_iter().flatten().collect();
    ensure!(rows.len() == requests.height() * if a3 { 7 } else { 4 });
    let real = |f: fn(&Fit) -> f64| rows.iter().map(|r| f(&r.fit)).collect::<Vec<_>>();
    let int = |f: fn(&Prediction) -> i32| rows.iter().map(f).collect::<Vec<_>>();
    let mut df = df!("station"=>rows.iter().map(|r|names[r.key.0]).collect::<Vec<_>>(),
        "y"=>int(|r|r.key.1),"m"=>int(|r|r.key.2),"dom"=>int(|r|r.key.3),
        "omitted"=>int(|r|r.omit),"model"=>rows.iter().map(|r|r.label).collect::<Vec<_>>(),
        "input_depth"=>int(|r|r.depth),"p10"=>real(|f|f.q10),"p50"=>real(|f|f.q50),
        "p90"=>real(|f|f.q90),"p99"=>real(|f|f.q99),"expected"=>real(|f|f.mean),
        "at_one"=>real(|f|f.one))?;
    ParquetWriter::new(File::create(if a3 {
        "functions.parquet"
    } else {
        "curves.parquet"
    })?)
    .set_parallel(false)
    .finish(&mut df)?;
    Ok(())
}
fn samples(task: &Task, events: &[Record]) -> [Vec<Sample>; 12] {
    let (test, omit) = task.fold;
    let mut samples: [Vec<Sample>; 12] = Default::default();
    for e in events.iter().filter(|e| e.year != test && e.year != omit) {
        for j in [e.month - 2, e.month - 1, e.month] {
            samples[j.rem_euclid(12) as usize].push(e.s);
        }
    }
    for v in &mut samples {
        v.sort_by(|a, b| a.alpha.total_cmp(&b.alpha));
    }
    samples
}
fn run(task: &Task, events: &[Record], near: &[Vec<usize>], a3: bool) -> Vec<Prediction> {
    let omit = task.fold.1;
    let samples = samples(task, events);
    let parts: Vec<_> = task
        .requests
        .chunk_by(|a, b| a.site_idx == b.site_idx && a.key.2 == b.key.2)
        .collect();
    let results: Vec<_> = parts
        .par_iter()
        .map(|part| {
            let i = part[0].site_idx;
            let mon = &samples[part[0].key.2 as usize - 1];
            if a3 {
                let region = KNOTS.map(|k| curve::knot(mon, k, &near[i])[1]);
                let models = depth::Models::train(&region);
                let mut out = Vec::with_capacity(7 * part.len());
                for r in *part {
                    for (label, fit) in models.predict(&region, r.depth) {
                        out.push(Prediction {
                            key: r.key,
                            depth: r.depth,
                            omit,
                            label,
                            fit,
                        });
                    }
                }
                return out;
            }
            let mut knots = [None; KNOTS.len()];
            let mut out = Vec::new();
            for r in *part {
                let (lo, hi, t) = curve::bracket(r.depth);
                for k in [lo, hi] {
                    knots[k].get_or_insert_with(|| curve::knot(mon, KNOTS[k], &near[i]));
                }
                let a = knots[lo].as_ref().unwrap();
                let b = knots[hi].as_ref().unwrap();
                let models = ["Smooth", "Region", "Tail", "Wide"];
                for (j, label) in models.into_iter().enumerate() {
                    let center = j.min(1);
                    let fit = curve::interpolate(&a[center], &b[center], &a[j], &b[j], t);
                    out.push(Prediction {
                        key: r.key,
                        depth: r.depth,
                        omit,
                        label,
                        fit,
                    });
                }
            }
            out
        })
        .collect();
    results.into_iter().flatten().collect()
}
