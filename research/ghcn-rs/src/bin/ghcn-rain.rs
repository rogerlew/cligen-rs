//! Retrospective annual gauge experiment. No access to answers during inference.
use anyhow::{Context, Result, bail, ensure};
use chrono::{Datelike, NaiveDate};
use rayon::prelude::*;
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
    time::Instant,
};
#[path = "rain/prism.rs"]
mod prism;
#[path = "rain/score.rs"]
mod score;
#[path = "rain/storm.rs"]
mod storm;

const ROSTER: &str = "d5f389353f1ec0e79333bf18f952d22ea458cf44ec4d6c77bb28692d0e33397b";
const PRIVATE: &str = "c7c76b36ba50dcd089f6daf22650aa7654843fd33c12c23d153698280c0fd09d";
const GRAPH: &str = "054f6bb477b4d80c7775653c60a28a64b8fcce82c8d0b5ac8a618c329ff5c70d";
const ANNUAL: &str = "ae85cf1221baa5271110ed8d52f1c9a6424381e625b394288f8374c71ce7cd3c";
const EDGES: &str = "6f2451fba848f22ffac4cf622b50ce30cf5e5f3ab16ea23a0975cfa165eb3007";
const GRID: &str = "cc8b20120fe1938a271fd18316a8f27e00ed97c16db73a071be74e75c81db0df";
const HOURS: usize = 403248;
const CUTOFF: usize = 341880;
const FIRST: usize = 341888;
const END: usize = 368192;
fn hash(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn checked(p: &Path, sha: &str) -> Result<Vec<u8>> {
    ensure!(p.symlink_metadata()?.is_file(), "expected regular file");
    let b = fs::read(p)?;
    ensure!(hash(&b) == sha, "digest mismatch for {}", p.display());
    Ok(b)
}
fn int(b: &[u8]) -> usize {
    u32::from_le_bytes(b[..4].try_into().unwrap()) as usize
}
fn num(b: &[u8]) -> f64 {
    f64::from_le_bytes(b[..8].try_into().unwrap())
}
fn hours(year: usize) -> usize {
    let jan = |y| NaiveDate::from_ymd_opt(y, 1, 1).unwrap();
    (jan(year as i32) - jan(1980)).num_hours() as usize
}
struct Axis {
    year: Vec<usize>,
    month: Vec<usize>,
}
impl Axis {
    fn new() -> Self {
        let mut year = vec![];
        let mut month = vec![];
        for day in NaiveDate::from_ymd_opt(1980, 1, 1)
            .unwrap()
            .iter_days()
            .take(HOURS / 24)
        {
            year.push(day.year() as usize);
            month.push(day.month0() as usize);
        }
        Self { year, month }
    }
    fn bin(&self, t: usize) -> usize {
        self.month[t / 24] * 24 + t % 24
    }
}
struct Gauge {
    start: usize,
    x: Vec<f64>,
    active: BTreeSet<usize>,
}
impl Gauge {
    fn value(&self, t: usize) -> Option<f64> {
        self.x
            .get(t.wrapping_sub(self.start))
            .copied()
            .filter(|v| v.is_finite())
    }
    fn load(bytes: &[u8], extra: bool) -> Result<Self> {
        if !extra {
            ensure!(bytes.len() >= 20 && (bytes.len() - 4).is_multiple_of(8));
            let start = int(bytes);
            let x: Vec<_> = bytes[4..].chunks_exact(8).map(num).collect();
            ensure!(start + x.len() <= HOURS && x[0].is_finite() && x[x.len() - 1].is_finite());
            return Ok(Self {
                start,
                x,
                active: BTreeSet::new(),
            });
        }
        let mut active = BTreeSet::new();
        let mut x = Vec::new();
        let mut src = bytes;
        let mut start = 0;
        while !src.is_empty() {
            ensure!(src.len() >= 4);
            let y = int(src);
            ensure!((1980..=2025).contains(&y) && active.insert(y));
            let a = hours(y);
            let b = hours(y + 1);
            if x.is_empty() {
                start = a;
            }
            ensure!(start + x.len() <= a);
            x.resize(a - start, f64::NAN);
            let size = (b - a) * 8;
            ensure!(src.len() >= 4 + size);
            x.extend(src[4..4 + size].chunks_exact(8).map(num));
            src = &src[4 + size..];
        }
        ensure!(!active.is_empty());
        Ok(Self { start, x, active })
    }
}
type Map = BTreeMap<String, String>;
type Edges = BTreeMap<String, Vec<(usize, String)>>;
struct Cohort {
    targets: Map,
    selected: BTreeSet<String>,
}
impl Cohort {
    fn load(inputs: &Path, scope: &str) -> Result<Self> {
        let mut targets = Map::new();
        let mut selected = BTreeSet::new();
        let raw = checked(&inputs.join("roster.csv"), ROSTER)?;
        for r in csv::Reader::from_reader(raw.as_slice()).records() {
            let r = r?;
            if &r[1] != "precipitation" {
                continue;
            }
            targets.insert(r[0].to_owned(), r[3].to_owned());
            if scope == "all"
                || (matches!(scope, "draws" | "storm" | "fifty" | "prior" | "prism")
                    && &r[2] == "1")
                || scope == &r[0]
            {
                selected.insert(r[0].to_owned());
            }
        }
        ensure!(
            targets.len() == 202
                && selected.len()
                    == match scope {
                        "all" => 202,
                        "fifty" | "prior" | "storm" | "draws" | "prism" => 50,
                        _ => 1,
                    },
            "wrong cohort"
        );
        Ok(Self { targets, selected })
    }
}
fn network(root: &Path, cohort: &Cohort) -> Result<(Edges, BTreeMap<String, Gauge>)> {
    let extra = root.join("annual");
    let mut hashes = cohort.targets.clone();
    let mut edges = Edges::new();
    let manifest = String::from_utf8(checked(&extra.join("manifest.csv"), ANNUAL)?)?;
    for row in manifest.lines() {
        let (id, sha) = row.split_once(',').context("bad annual donor")?;
        ensure!(hashes.insert(id.into(), sha.into()).is_none());
    }
    for (p, h, annual) in [
        (root.join("graph.csv"), GRAPH, false),
        (extra.join("edges.csv"), EDGES, true),
    ] {
        let raw = checked(&p, h)?;
        for line in csv::ReaderBuilder::new()
            .has_headers(annual)
            .from_reader(raw.as_slice())
            .records()
        {
            let line = line?;
            if !annual && !line[0].ends_with(".precipitation") {
                continue;
            }
            let a = &line[0][..11];
            let b = &line[1][..11];
            let dist = line[2].parse::<usize>()?;
            if !cohort.selected.contains(a) || dist > 150000 {
                continue;
            }
            ensure!(
                a != b
                    && dist >= 1000
                    && hashes.contains_key(b)
                    && cohort.targets.contains_key(b) != annual
            );
            edges.entry(a.into()).or_default().push((dist, b.into()));
        }
    }
    let mut needed = cohort.selected.clone();
    for list in edges.values_mut() {
        list.sort();
        for (_, id) in list {
            needed.insert(id.clone());
        }
    }
    let data = needed
        .par_iter()
        .map(|id| -> Result<_> {
            let annual = !cohort.targets.contains_key(id);
            let path = if annual {
                extra.join(id)
            } else {
                root.join(format!("{id}.precipitation"))
            };
            let data = checked(&path, &hashes[id])?;
            Ok((id.clone(), Gauge::load(&data, annual)?))
        })
        .collect::<Result<_>>()?;
    Ok((edges, data))
}
fn era(inputs: &Path, cohort: &Cohort) -> Result<BTreeMap<String, Vec<f64>>> {
    let mut grid = BTreeMap::<String, Vec<f64>>::new();
    let raw = checked(&inputs.join("annual/era.csv"), GRID)?;
    for r in csv::Reader::from_reader(raw.as_slice()).records() {
        let r = r?;
        ensure!(cohort.selected.contains(&r[0]));
        let x = grid.entry(r[0].to_owned()).or_default();
        let t = r[1].parse::<usize>()?;
        let rain = r[2].parse::<f64>()?;
        ensure!(t == FIRST + x.len() && t < END && rain.is_finite() && rain >= 0.);
        x.push(rain);
    }
    ensure!(grid.len() == 50 && grid.values().all(|x| x.len() == END - FIRST));
    Ok(grid)
}
#[derive(Default, Clone, Copy)]
struct Forecast {
    mm: f64,
    p: f64,
    n: u8,
}
impl Forecast {
    fn observed(mm: f64) -> Self {
        Self {
            mm,
            p: f64::from(mm > 0.),
            n: 0,
        }
    }
    fn group(self) -> usize {
        let wet = if self.p == 0. {
            0
        } else {
            1 + [0.25, 0.5, 0.75].partition_point(|&x| x <= self.p)
        };
        wet * 6 + [0.1, 0.5, 2., 5., 10.].partition_point(|&x| x <= self.mm)
    }
    fn write(self, buf: &mut Vec<u8>) {
        buf.extend(self.mm.to_le_bytes());
        buf.extend(self.p.to_le_bytes());
        buf.push(self.n);
    }
}
#[derive(Default, Clone, Copy)]
struct Training {
    mm: f64,
    wet: f64,
    n: f64,
}
impl Training {
    fn add(&mut self, v: f64) {
        self.mm += v;
        self.wet += f64::from(v > 0.);
        self.n += 1.;
    }
    fn fit(&self, raw: Forecast, strength: f64) -> Forecast {
        if self.n == 0. {
            return raw;
        }
        Forecast {
            mm: (self.mm + strength * raw.mm) / (self.n + strength),
            p: (self.wet + strength * raw.p) / (self.n + strength),
            n: raw.n,
        }
    }
}
type Pool<'a> = Vec<(&'a Gauge, f64)>;
fn estimate(pool: &Pool, t: usize, fallback: Forecast) -> Forecast {
    let mut sum = 0.;
    let mut z = Forecast::default();
    for &(g, w) in pool {
        if let Some(mm) = g.value(t) {
            sum += w;
            z.mm += w * mm;
            z.p += w * f64::from(mm > 0.);
            z.n += 1;
        }
    }
    if sum == 0. {
        return fallback;
    }
    z.mm /= sum;
    z.p /= sum;
    z
}
fn pool<'a>(
    edges: &[(usize, String)],
    data: &'a BTreeMap<String, Gauge>,
    year: Option<usize>,
) -> Pool<'a> {
    edges
        .iter()
        .filter_map(|(dist, id)| {
            let g = &data[id];
            (g.active.is_empty() || year.is_some_and(|y| g.active.contains(&y)))
                .then(|| (g, 1. / (*dist as f64).powi(2)))
        })
        .take(8)
        .collect()
}
fn predict(
    x: &Gauge,
    edges: &[(usize, String)],
    data: &BTreeMap<String, Gauge>,
    axis: &Axis,
    grid: Option<&[f64]>,
    prior_only: bool,
) -> Result<Vec<u8>> {
    let train_end = if prior_only { CUTOFF } else { HOURS };
    let mut by_hour = [Training::default(); 288];
    let mut all = Training::default();
    for (i, &v) in x.x.iter().enumerate() {
        if x.start + i >= train_end {
            break;
        }
        if v.is_finite() {
            by_hour[axis.bin(x.start + i)].add(v);
            all.add(v);
        }
    }
    ensure!(all.n > 0., "no visible training history");
    let default = all.fit(Forecast::default(), 0.);
    let old = pool(edges, data, None);
    let mut fit = [Training::default(); 30];
    let prior = 8766. * default.mm;
    let (mut measured, mut estimated) = (prior, prior);
    let mut pending = Vec::new();
    let mut selected = Vec::new();
    let mut prev = 0;
    let bounds = if grid.is_some() {
        ensure!(x.start <= FIRST && x.start + x.x.len() >= END);
        (if prior_only { x.start } else { FIRST })..END
    } else {
        x.start..x.start + x.x.len()
    };
    for t in bounds {
        let year = axis.year[t / 24];
        if year != prev {
            selected = pool(edges, data, Some(year));
            prev = year;
        }
        let f = estimate(&selected, t, Forecast::default());
        if let Some(v) = x.value(t) {
            if t < train_end && f.n > 0 {
                fit[f.group()].add(v);
                measured += v;
                estimated += f.mm;
            }
        } else {
            if grid.is_some() && t < FIRST {
                continue;
            }
            let fallback = by_hour[axis.bin(t)].fit(default, 0.);
            let base = estimate(&old, t, fallback);
            pending.push((t, base, if f.n == 0 { fallback } else { f }));
        }
    }
    let mut bytes = Vec::new();
    for (t, base, f) in pending {
        bytes.extend((t as u32).to_le_bytes());
        base.write(&mut bytes);
        f.write(&mut bytes);
        let adjusted = if f.n == 0 {
            f
        } else {
            fit[f.group()].fit(f, 48.)
        };
        adjusted.write(&mut bytes);
        let scaled = if f.n > 0 && estimated > 0. {
            Forecast {
                mm: f.mm * (measured / estimated),
                ..f
            }
        } else {
            f
        };
        scaled.write(&mut bytes);
        if let Some(era) = grid {
            let raw = Forecast::observed(era[t - FIRST]);
            raw.write(&mut bytes);
            if f.n == 0 { raw } else { f }.write(&mut bytes);
        }
    }
    Ok(bytes)
}
fn infer(inputs: &Path, out: &Path, scope: &str) -> Result<()> {
    let probe = inputs
        .parent()
        .context("inputs")?
        .join("private/manifest.csv");
    ensure!(
        matches!(fs::File::open(probe),Err(e) if e.kind()==std::io::ErrorKind::PermissionDenied),
        "use isolated launcher"
    );
    let cohort = Cohort::load(inputs, scope)?;
    if scope == "prism" {
        let source = prism::Source::load(inputs, &cohort)?;
        return publish(&cohort, out, scope, |id| {
            source.predict(inputs, &cohort, id)
        });
    }
    let axis = Axis::new();
    let (edges, data) = network(inputs, &cohort)?;
    let grid = if matches!(scope, "fifty" | "prior" | "storm" | "draws") {
        era(inputs, &cohort)?
    } else {
        BTreeMap::new()
    };
    publish(&cohort, out, scope, |id| {
        let links = edges.get(id).map_or(&[][..], Vec::as_slice);
        if matches!(scope, "storm" | "draws") {
            storm::predict(
                &data[id],
                links,
                &data,
                &axis,
                &grid[id],
                (scope == "draws").then_some(id.as_str()),
            )
        } else {
            predict(
                &data[id],
                links,
                &data,
                &axis,
                grid.get(id).map(Vec::as_slice),
                scope == "prior",
            )
        }
    })
}

fn publish(
    cohort: &Cohort,
    out: &Path,
    scope: &str,
    predict: impl Fn(&String) -> Result<Vec<u8>> + Sync,
) -> Result<()> {
    let temp = out.with_extension("building");
    ensure!(!out.exists());
    fs::create_dir(&temp)?;
    let hashes = cohort
        .selected
        .par_iter()
        .map(|id| -> Result<_> {
            let bytes = predict(id)?;
            fs::write(temp.join(id), &bytes)?;
            Ok(format!("{id},{}\n", hash(&bytes)))
        })
        .collect::<Result<Vec<_>>>()?;
    fs::write(temp.join("frozen.csv"), hashes.concat())?;
    fs::write(temp.join("scope"), scope)?;
    fs::rename(temp, out)?;
    Ok(())
}
fn main() -> Result<()> {
    let t = Instant::now();
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [action, input, out, scope] = args.as_slice() else {
        bail!("predict INPUTS OUTPUT SCOPE | score FIXTURE OUTPUT SCOPE")
    };
    match action.as_str() {
        "predict" => infer(Path::new(input), Path::new(out), scope)?,
        "score" | "blocks" | "events" | "thresholds" | "audit" | "daily" => {
            score::run(Path::new(input), Path::new(out), scope, action)?
        }
        _ => bail!("invalid action"),
    }
    eprintln!(
        "{} workers {:.4}s",
        rayon::current_num_threads(),
        t.elapsed().as_secs_f64()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn whole_years_and_edges() {
        assert_eq!((hours(1980), hours(2026)), (0, HOURS));
        assert_eq!(hours(2021) - hours(2020), 8784);
        let days = Axis::new();
        assert_eq!(days.year[(hours(2020) - 1) / 24], 2019);
        assert_eq!(days.year[hours(2020) / 24], 2020);
        let mut raw = 2020i32.to_le_bytes().to_vec();
        raw.extend(vec![0; 8784 * 8]);
        let gauge = Gauge::load(&raw, true).unwrap();
        assert_eq!(gauge.value(hours(2020) - 1), None);
        assert_eq!(gauge.value(hours(2020)), Some(0.));
        assert_eq!(gauge.value(hours(2021)), None);
        assert!(Gauge::load(&raw[0..raw.len() - 1], true).is_err());
    }
    #[test]
    fn mask_and_qualification_are_both_required() {
        let a = hours(2020) - 2;
        let make = |data| Gauge {
            start: a,
            x: data,
            active: BTreeSet::new(),
        };
        let mut new = make(vec![99., 99., 4., f64::NAN, 4.]);
        new.active.insert(2020);
        let gauges = BTreeMap::from([
            ("near".to_owned(), new),
            ("old".to_owned(), make(vec![1.; 5])),
        ]);
        let target = make(vec![2., f64::NAN, f64::NAN, f64::NAN, 2.]);
        let raw = predict(
            &target,
            &[(10000, "near".into()), (20000, "old".into())],
            &gauges,
            &Axis::new(),
            None,
            false,
        )
        .unwrap();
        let rows: Vec<_> = raw.chunks_exact(72).collect();
        assert_eq!(rows.len(), 3);
        assert_eq!(int(rows[0]), a + 1);
        assert_eq!(num(&rows[0][21..]), 1.);
        assert!((num(&rows[1][21..]) - 3.4).abs() < 1e-12);
        assert_eq!(num(&rows[2][21..]), 1.);
        for r in rows {
            assert_eq!(num(&r[29..]), num(&r[63..]));
        }
    }
}

#[test]
fn later_target_values_cannot_affect_prior_fit() {
    let axis = Axis::new();
    assert_eq!(hours(2019), CUTOFF);
    let a = CUTOFF - 8760;
    let mut x = Gauge {
        start: a,
        x: vec![1.; END - a],
        active: BTreeSet::new(),
    };
    let grid = vec![2.; END - FIRST];
    x.x[FIRST - a + 10] = f64::NAN;
    let donor = Gauge {
        start: a,
        x: vec![2.; END - a],
        active: BTreeSet::new(),
    };
    let data = BTreeMap::from([("donor".to_string(), donor)]);
    let run = |x: &Gauge, prior| {
        predict(
            x,
            &[(25000, "donor".to_string())],
            &data,
            &axis,
            Some(&grid),
            prior,
        )
        .unwrap()
    };
    let before = run(&x, true);
    let ordinary = run(&x, false);
    assert_eq!(before.len(), 106);
    for v in &mut x.x[CUTOFF - a..] {
        if v.is_finite() {
            *v = 100.;
        }
    }
    assert_eq!(before, run(&x, true));
    assert_ne!(ordinary, run(&x, false));
}
