//! Visible-only hourly interpolation, spatial departures and daily comparisons.
use super::*;
use ghcn_hourly::weather::{Product, Series};
use polars_core::prelude::DataFrame;
use polars_io::prelude::{ParallelStrategy, ParquetReader, SerReader};
use std::io::Cursor;
#[path = "chained.rs"]
mod chained;
#[path = "validate_predict.rs"]
pub(super) mod validate;

fn table(inputs: &Path, product: &str) -> Result<DataFrame> {
    let mut raw = None;
    for line in artifact!("temperature-cache.sha256").lines() {
        let (sha, name) = line.split_once("  ").context("cache manifest")?;
        if name.starts_with(&format!("{product}.")) {
            let b = checked(&inputs.join("temperature-v1").join(name), sha)?;
            if name.ends_with(".parquet") {
                raw = Some(b);
            }
        }
    }
    let df = ParquetReader::new(Cursor::new(raw.context("missing table")?))
        .read_parallel(ParallelStrategy::None)
        .finish()?;
    ensure!(df.columns().iter().all(|c| c.null_count() == 0));
    Ok(df)
}
fn read_grid(dir: &Path, prism: bool) -> Result<Map<Vec<[f64; 2]>>> {
    let df = table(dir, if prism { "prism" } else { "era" })?;
    unpack_grid(&df, prism, if prism { 41 } else { 312 })
}
fn unpack_grid(df: &DataFrame, prism: bool, count: usize) -> Result<Map<Vec<[f64; 2]>>> {
    let id = df.column("station")?.str()?;
    let idx = df.column("idx")?.i32()?;
    let x = df.column(if prism { "tmin" } else { "temp" })?.f64()?;
    let y = if prism { df.column("tmax")?.f64()? } else { x };
    let mut map = Map::new();
    let size = if prism { 1097 } else { N };
    let mut i = 0;
    while i < df.height() {
        let name = id.get(i).context("site")?;
        let mut rows = Vec::with_capacity(size);
        for j in 0..size {
            ensure!(id.get(i) == Some(name) && idx.get(i) == Some(j as i32));
            let lo = x.get(i).context("missing temperature")?;
            let hi = y.get(i).context("missing temperature")?;
            ensure!(lo.is_finite() && hi.is_finite() && lo <= hi);
            rows.push([lo, hi]);
            i += 1;
        }
        ensure!(map.insert(name.to_string(), rows).is_none());
    }
    ensure!(map.len() == count);
    Ok(map)
}
struct Axis {
    start: usize,
    bin: Vec<usize>,
    season: Vec<[f64; 4]>,
}
impl Axis {
    fn new() -> Self {
        Self::at(FIRST)
    }
    fn at(start: usize) -> Self {
        // Day offsets and PRISM labels share the same UTC phase in both windows.
        assert_eq!(start % 24, FIRST % 24);
        let mut bin = Vec::new();
        let mut season = Vec::new();
        let base = NaiveDate::from_ymd_opt(1980, 1, 1).unwrap();
        for i in 0..N {
            let t = start + i;
            let d = base + chrono::Duration::days((t / 24) as i64);
            bin.push(d.month0() as usize * 24 + t % 24);
            let tau = std::f64::consts::TAU;
            let (a, b) = (tau * d.ordinal0() as f64 / 365.25).sin_cos();
            let (c, e) = (tau * (t % 24) as f64 / 24.).sin_cos();
            season.push([a, b, c, e]);
        }
        Self { start, bin, season }
    }
}
#[derive(Default, Clone, Copy)]
struct Avg {
    sum: f64,
    n: usize,
}
impl Avg {
    fn add(&mut self, x: f64) {
        self.n += 1;
        self.sum += x;
    }
    fn mean(self, fallback: f64) -> f64 {
        if self.n > 0 {
            self.sum / self.n as f64
        } else {
            fallback
        }
    }
}
struct Fit {
    clim: [Avg; 288],
    bias: [Avg; 288],
    mean: Avg,
}
impl Fit {
    fn new(x: &[f64], grid: &[f64], axis: &Axis) -> Self {
        let mut s = Self {
            clim: [Avg::default(); 288],
            bias: [Avg::default(); 288],
            mean: Avg::default(),
        };
        for (i, &y) in x.iter().enumerate() {
            if y.is_finite() {
                let b = axis.bin[i];
                s.mean.add(y);
                s.clim[b].add(y);
                if !grid.is_empty() {
                    s.bias[b].add(y - grid[i]);
                }
            }
        }
        s
    }
    fn climatology(&self, b: usize) -> f64 {
        self.clim[b].mean(self.mean.mean(f64::NAN))
    }
}
#[derive(Clone, Copy)]
struct Land {
    east: f64,
    north: f64,
    pos: f64,
}
fn terrain(rows: &str) -> Result<Map<Land>> {
    let mut m = Map::new();
    for r in csv::Reader::from_reader(rows.as_bytes()).records() {
        let r = r?;
        ensure!(&r[1] == "1");
        m.insert(
            r[0].into(),
            Land {
                east: r[2].parse()?,
                north: r[3].parse()?,
                pos: r[4].parse()?,
            },
        );
    }
    Ok(m)
}
struct Edge {
    id: String,
    w: f64,
    wt: f64,
    z: f64,
}
fn graph(sites: &Map<Site>) -> Result<Map<Vec<Edge>>> {
    graph_from(
        sites,
        artifact!("temperature-terrain.csv"),
        artifact!("temperature-edges.csv"),
    )
}
fn graph_from(sites: &Map<Site>, land_rows: &str, links: &str) -> Result<Map<Vec<Edge>>> {
    let land = terrain(land_rows)?;
    let mut edges = Map::<Vec<Edge>>::new();
    for r in csv::Reader::from_reader(links.as_bytes()).records() {
        let r = r?;
        let a = &r[0];
        let d = &r[1];
        let dist = r[2].parse::<f64>()?;
        ensure!((1000.0..=300000.0).contains(&dist) && a != d);
        let dz = (r[5].parse::<f64>()? - sites[a].z) / 1000.;
        let w = 1. / dist.powi(2);
        let l = land[a];
        let h = land[d];
        // Grade components jointly represent slope and aspect. Attenuate
        // transfers across elevation, valley position and exposure differences.
        let wt = w
            * (-dz.abs() / 0.75
                - (l.pos - h.pos).abs() / 200.
                - (l.east - h.east).hypot(l.north - h.north) / 0.25)
                .exp();
        let list = edges.entry(a.into()).or_default();
        ensure!(list.len() < 8 && list.iter().all(|e| e.id != d));
        list.push(Edge {
            id: d.into(),
            w,
            wt,
            z: dz,
        });
    }
    ensure!(edges.keys().eq(sites.keys()));
    Ok(edges)
}
struct Donor {
    x: Vec<f64>,
    era: Vec<f64>,
    fit: Fit,
}
struct Network {
    edges: Map<Vec<Edge>>,
    data: Map<Donor>,
}
fn network(
    dir: &Path,
    sites: &Map<Site>,
    roster: &Map<String>,
    axis: &Axis,
    k: usize,
) -> Result<Network> {
    let edges = graph(sites)?;
    let grid = if k >= 4 {
        read_grid(dir, false)?
    } else {
        Map::new()
    };
    let ids: BTreeSet<_> = edges.values().flatten().map(|e| e.id.clone()).collect();
    let data = ids
        .into_par_iter()
        .map(|id| -> Result<_> {
            let x = observations(dir, roster, &id, false)?;
            let era: Vec<_> = if k >= 4 {
                grid[&id].iter().map(|a| a[0]).collect()
            } else {
                vec![]
            };
            let fit = Fit::new(&x, &era, axis);
            Ok((id, Donor { x, era, fit }))
        })
        .collect::<Result<_>>()?;
    Ok(Network { edges, data })
}
#[derive(Default)]
struct Local {
    n: usize,
    w: f64,
    z: f64,
    y: f64,
    zz: f64,
    zy: f64,
}
impl Local {
    fn add(&mut self, w: f64, z: f64, y: f64) {
        self.n += 1;
        self.w += w;
        self.z += w * z;
        self.y += w * y;
        self.zz += w * z * z;
        self.zy += w * z * y;
    }
    fn estimate(&self, adjust: bool) -> f64 {
        if self.n == 0 {
            return f64::NAN;
        }
        let y = self.y / self.w;
        if !adjust || self.n < 2 {
            return y;
        }
        // Residual °C/km after ERA5 bias correction. Shrink near-flat
        // configurations using 250 m of equivalent elevation spread.
        let z = self.z / self.w;
        let slope =
            (self.zy / self.w - z * y) / ((self.zz / self.w - z * z).max(0.) + 0.25f64.powi(2));
        y - z * slope
    }
}
fn spatial(net: &Network, id: &str, axis: &Axis, k: usize) -> Vec<f64> {
    let pairs: Vec<_> = net.edges[id]
        .iter()
        .map(|e| (e, &net.data[&e.id]))
        .collect();
    let adjust = matches!(k, 5 | 6 | 8 | 9);
    axis.bin
        .iter()
        .enumerate()
        .map(|(i, &b)| {
            let mut local = Local::default();
            for &(e, d) in &pairs {
                if !d.x[i].is_finite() {
                    continue;
                }
                let base = if k == 2 {
                    d.fit.climatology(b)
                } else {
                    d.era[i] + d.fit.bias[b].mean(0.)
                };
                local.add(if adjust { e.wt } else { e.w }, e.z, d.x[i] - base);
            }
            local.estimate(adjust)
        })
        .collect()
}
fn endpoints(x: &[f64], base: &mut [f64], linear: bool) {
    let mut start = 0;
    while start < x.len() {
        if x[start].is_finite() {
            start += 1;
            continue;
        }
        let mut end = start + 1;
        while end < x.len() && x[end].is_nan() {
            end += 1;
        }
        if start > 0 && end < x.len() {
            let l = start - 1;
            let taper = |d: usize| 6usize.saturating_sub(d) as f64 / 5.;
            for i in start..end {
                let a = (end - i) as f64 / (end - l) as f64;
                base[i] = if linear {
                    a * x[l] + (1. - a) * x[end]
                } else {
                    base[i]
                        + a * taper(i - l) * (x[l] - base[l])
                        + (1. - a) * taper(end - i) * (x[end] - base[end])
                };
            }
        }
        start = end;
    }
}
fn label(i: usize) -> usize {
    (FIRST + i + 12) / 24 - (FIRST + 12) / 24
}
fn grid_adjust(x: &[f64], pred: &mut [f64], grid: &[[f64; 2]]) {
    let mut low = Avg::default();
    let mut high = Avg::default();
    for d in days(12) {
        if x[d..d + 24].iter().all(|y| y.is_finite()) {
            let a = extremes(&x[d..d + 24]);
            let g = grid[label(d)];
            low.add(a[0] - g[0]);
            high.add(a[1] - g[1]);
        }
    }
    for d in days(12) {
        let a = extremes(&pred[d..d + 24]);
        let g = grid[label(d)];
        for i in d..d + 24 {
            if x[i].is_nan() {
                let f = if a[1] > a[0] {
                    (pred[i] - a[0]) / (a[1] - a[0])
                } else {
                    0.5
                };
                pred[i] += 0.5
                    * ((1. - f) * (g[0] + low.mean(0.) - a[0]) + f * (g[1] + high.mean(0.) - a[1]));
            }
        }
    }
}
// The same T7 and T9 seeds are used for every comparison. No mask widths
// or holdout labels are accessible to the predictor.
fn hourly_base(k: usize, covered: bool) -> usize {
    match k {
        13 => 7,
        12 if !covered => 7,
        10..=12 | 14 => 8,
        _ => k,
    }
}
fn bridge_singletons(x: &[f64], pred: &mut [f64]) {
    for (i, v) in pred.iter_mut().enumerate() {
        if isolated(x, i) {
            *v = 0.5 * (x[i - 1] + x[i + 1]);
        }
    }
}
fn constrain(
    x: &[f64],
    pred: &mut [f64],
    west: usize,
    daily: &BTreeMap<usize, [f64; 2]>,
    half: bool,
) -> Result<()> {
    for d in days(west) {
        if !x[d..d + 24].iter().all(|v| v.is_nan()) {
            continue;
        }
        let &[low, high] = daily.get(&d).context("missing daily constraint")?;
        ensure!(low.is_finite() && high.is_finite() && low <= high);
        let profile = &mut pred[d..d + 24];
        let [a, b] = extremes(profile);
        for y in profile {
            let target = if a == b {
                (low + high) * 0.5
            } else if *y == a {
                low
            } else if *y == b {
                high
            } else {
                (low + ((*y - a) / (b - a)) * (high - low)).clamp(low, high)
            };
            *y = if half { (*y + target) * 0.5 } else { target };
        }
    }
    Ok(())
}

struct Inputs {
    axis: Axis,
    network: Option<Network>,
    era: Map<Series>,
    grid: Map<Vec<[f64; 2]>>,
}
impl Inputs {
    fn predict(&self, id: &str, site: &Site, x: &[f64], method: usize) -> Result<Vec<u8>> {
        let k = hourly_base(method, site.covered);
        let era = self.era.get(id).map_or(&[][..], |s| s.temp.as_slice());
        let fit = Fit::new(x, era, &self.axis);
        ensure!(fit.mean.n > 0);
        let mut pred: Vec<_> = self
            .axis
            .bin
            .iter()
            .enumerate()
            .map(|(i, &b)| {
                if k < 3 {
                    fit.climatology(b)
                } else {
                    era[i] + fit.bias[b].mean(0.)
                }
            })
            .collect();
        if let Some(net) = &self.network {
            let departures = spatial(net, id, &self.axis, k);
            if k == 7 {
                pred = chained::hourly(id, x, departures, &pred, era, &self.axis)?;
            } else {
                for (p, d) in pred.iter_mut().zip(departures) {
                    if d.is_finite() {
                        *p += d;
                    }
                }
            }
        }
        // Fit the outage proxy on T5 before restoring observations for T8.
        let daily = if k == 9 || (k == 8 && matches!(method, 11 | 12 | 14)) {
            let pairs = chained::daily(id, x, site.west, &pred, era, &self.grid[id], &self.axis)?;
            if k == 9 {
                let mut bytes = Vec::new();
                for (d, pair) in pairs {
                    put_at(&mut bytes, self.axis.start, d, &pair)?;
                }
                return Ok(bytes);
            }
            Some(pairs)
        } else {
            None
        };
        if matches!(k, 0 | 6 | 8) {
            endpoints(x, &mut pred, k == 0);
        }
        for (i, &v) in x.iter().enumerate() {
            if v.is_finite() {
                pred[i] = v;
            }
        }
        if k == 8 {
            grid_adjust(x, &mut pred, &self.grid[id]);
        }
        if let Some(pairs) = daily {
            constrain(x, &mut pred, site.west, &pairs, method == 14)?;
        }
        if matches!(method, 10 | 12..=14) {
            bridge_singletons(x, &mut pred);
        }
        let mut out = Vec::new();
        for (i, v) in pred.into_iter().enumerate() {
            if x[i].is_nan() {
                put_at(&mut out, self.axis.start, i, &[v])?;
            }
        }
        Ok(out)
    }
}
pub(super) fn run(dir: &Path, out: &Path, k: usize) -> Result<()> {
    let mut sites = sites()?;
    if covered_only(k) {
        sites.retain(|_, s| s.covered);
    }
    let axis = Axis::new();
    let roster = roster(dir)?;
    let network = if k == 2 || k >= 4 {
        Some(network(dir, &super::sites()?, &roster, &axis, k)?)
    } else {
        None
    };
    let era = if k >= 3 {
        Product::Era5.load(dir)?
    } else {
        Map::new()
    };
    let grid = if k >= 8 && k != 13 {
        read_grid(dir, true)?
    } else {
        Map::new()
    };
    let f = Inputs {
        axis,
        network,
        era,
        grid,
    };
    let stage = out.with_extension("building");
    ensure!(!out.exists());
    fs::create_dir(&stage)?;
    let rows = sites
        .iter()
        .collect::<Vec<_>>()
        .par_iter()
        .map(|&(id, s)| -> Result<_> {
            let x = observations(dir, &roster, id, true)?;
            let bytes = f.predict(id, s, &x, k).with_context(|| id.clone())?;
            fs::write(stage.join(id), &bytes)?;
            Ok(format!("{id},{}\n", hash(&bytes)))
        })
        .collect::<Result<Vec<_>>>()?;
    fs::write(stage.join("frozen.csv"), rows.concat())?;
    fs::write(stage.join("scope"), format!("T{k}"))?;
    fs::rename(stage, out)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn calendars_use_fixed_local_midnight_and_utc_noon() {
        assert_eq!(days(8).count(), 1096);
        assert_eq!(days(5).next(), Some(21));
        assert_eq!(days(10).next(), Some(2));
        assert_eq!(days(12).next(), Some(4));
        assert_eq!(
            [label(0), label(3), label(4), label(N - 1)],
            [0, 0, 1, 1096]
        );
        let axis = Axis::new();
        assert_eq!(axis.bin[(365 + 59) * 24], 32); // leap day at 08 UTC
        assert_eq!(axis.bin[(365 + 60) * 24], 56);
        assert_eq!(axis.bin[N - 1], 7);
    }
    #[test]
    fn linear_bridges_only_internal_gaps_and_taper_expires() {
        let mut x = [f64::NAN; 15];
        x[1] = 10.;
        x[13] = 22.;
        let mut base = [2.; 15];
        endpoints(&x, &mut base, true);
        assert_eq!(base[7], 16.);
        assert_eq!([base[0], base[14]], [2., 2.]);
        base.fill(2.);
        endpoints(&x, &mut base, false);
        assert_eq!(base[7], 2.);
        assert!((base[2] - (2. + 8. * 11. / 12.)).abs() < 1e-12);
        assert!((base[12] - (2. + 20. * 11. / 12.)).abs() < 1e-12);
    }
    #[test]
    fn residual_gradient_accepts_inversions_and_shrinks() {
        let mut l = Local::default();
        assert!(l.estimate(true).is_nan());
        l.add(1., 0., 1.);
        assert_eq!(l.estimate(true), 1.);
        l.add(1., 1., 5.);
        assert_eq!(l.estimate(false), 3.);
        assert!((l.estimate(true) - 1.4).abs() < 1e-12);
    }
    #[test]
    fn noon_correction_changes_only_missing_hours_in_complete_grid_days() {
        let mut x = vec![0.; N];
        let mut p = x.clone();
        let mut grid = vec![[0., 0.]; 1097];
        grid[1] = [-4., 10.];
        x[0] = f64::NAN;
        x[4] = f64::NAN;
        x[27] = f64::NAN;
        x[N - 1] = f64::NAN;
        p[4] = -2.;
        p[27] = 6.;
        grid_adjust(&x, &mut p, &grid);
        assert_eq!([p[0], p[4], p[27], p[N - 1]], [0., -3., 8., 0.]);
        assert!(x.iter().zip(p).all(|(v, y)| v.is_nan() || *v == y));
    }
}

#[cfg(test)]
mod hybrid_tests {
    use super::*;
    #[test]
    fn singleton_requires_two_real_neighbors_even_at_day_boundary() {
        let mut x = vec![f64::NAN; 29];
        x[1] = 12.;
        x[4] = 9.;
        x[23] = 1.;
        x[25] = 3.;
        x[27] = 5.;
        let mut p = vec![10.; 29];
        bridge_singletons(&x, &mut p);
        assert_eq!(
            [p[0], p[2], p[3], p[24], p[26], p[28]],
            [10., 10., 10., 2., 4., 10.]
        );
    }
    #[test]
    fn rescale_only_complete_empty_local_days() -> Result<()> {
        let west = 5;
        let d = days(west).next().unwrap();
        assert_eq!(d, 21);
        let mut x = vec![5.; N];
        x[..d + 47].fill(f64::NAN);
        x[N - 2..].fill(f64::NAN);
        let mut base = vec![5.; N];
        base[d] = 0.;
        base[d + 23] = 10.;
        let ranges = BTreeMap::from([(d, [-3., 17.]), (d + 24, [0., 9.])]);
        let mut p = base.clone();
        constrain(&x, &mut p, west, &ranges, false)?;
        assert_eq!([p[d], p[d + 12], p[d + 23]], [-3., 7., 17.]);
        assert_eq!(&p[..d], &base[..d]);
        assert_eq!(&p[d + 24..], &base[d + 24..]);
        constrain(&x, &mut base, west, &ranges, true)?;
        assert_eq!([base[d], base[d + 12], base[d + 23]], [-1.5, 6., 13.5]);
        base.fill(5.);
        constrain(&x, &mut base, west, &ranges, false)?;
        assert_eq!(extremes(&base[d..d + 24]), [7., 7.]);
        assert!(constrain(&x, &mut base, west, &BTreeMap::new(), false).is_err());
        Ok(())
    }
    #[test]
    fn hybrid_routes_by_coverage() {
        assert_eq!(hourly_base(12, true), 8);
        assert_eq!(hourly_base(12, false), 7);
        assert_eq!(hourly_base(13, true), 7);
        assert_eq!(hourly_base(13, false), 7);
        assert!(covered_only(11) && covered_only(14) && !covered_only(12));
        assert!(arm("T01").is_err() && arm("T15").is_err());
    }
}
