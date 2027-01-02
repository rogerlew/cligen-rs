use super::*;
use epistat_impute::prelude::{
    Column as Feature, ImputeOptions, ImputeSpec, Incomplete, Seed, impute,
};
struct Axis {
    bin: Vec<usize>,
    waves: Vec<[f64; 4]>,
}
impl Axis {
    fn new() -> Self {
        let mut bin = vec![];
        let mut waves = vec![];
        for i in FIRST..FIRST + N {
            let date = NaiveDate::from_ymd_opt(1980, 1, 1).unwrap()
                + chrono::Duration::days((i / 24) as i64);
            bin.push(date.month0() as usize * 24 + i % 24);
            let tau = std::f64::consts::TAU;
            let (a, b) = (tau * date.ordinal0() as f64 / 365.25).sin_cos();
            let (c, d) = (tau * (i % 24) as f64 / 24.).sin_cos();
            waves.push([a, b, c, d]);
        }
        Self { bin, waves }
    }
}
#[derive(Default, Clone, Copy)]
struct Mean {
    sum: f64,
    count: usize,
}
impl Mean {
    fn add(&mut self, v: f64) {
        if v.is_finite() {
            self.sum += v;
            self.count += 1;
        }
    }
    fn get(&self, fallback: f64) -> f64 {
        if self.count == 0 {
            fallback
        } else {
            self.sum / self.count as f64
        }
    }
}
struct Local {
    corrected: Vec<[f64; 3]>,
    bias: Vec<[f64; 3]>,
    dew: Vec<f64>,
    clim: Vec<f64>,
    rain: Vec<f64>,
    era: Vec<f64>,
}
fn features(t: f64, d: f64) -> [f64; 3] {
    [d, sat(d), t - d]
}
fn fit(o: &Obs, t: Vec<f64>, d: Vec<f64>, rain: Vec<f64>, axis: &Axis) -> Local {
    let mut sums = [[Mean::default(); 4]; 288];
    let mut global = Mean::default();
    let dew: Vec<_> = (0..N).map(|i| o.visible(i)).collect();
    let mut corrected = Vec::with_capacity(N);
    let mut bias = Vec::with_capacity(N);
    for i in 0..N {
        let b = axis.bin[i];
        let grid = features(t[i], d[i]);
        let v = features(o.t[i], dew[i]);
        for j in 0..3 {
            sums[b][j].add(v[j] - grid[j]);
        }
        let r = at(&o.rh, i);
        sums[b][3].add(r);
        global.add(r);
    }
    let mut clim = Vec::with_capacity(N);
    for i in 0..N {
        let s = sums[axis.bin[i]];
        let g = features(t[i], d[i]);
        let v = features(o.t[i], dew[i]);
        let q = std::array::from_fn(|j| g[j] + s[j].get(0.));
        corrected.push(q);
        bias.push(std::array::from_fn(|j| v[j] - q[j]));
        clim.push(s[3].get(global.get(50.)));
    }
    Local {
        corrected,
        bias,
        dew,
        clim,
        rain,
        era: d,
    }
}
struct ContextData {
    axis: Axis,
    obs: Map<Obs>,
    local: Map<Local>,
    edges: Map<Vec<(String, f64)>>,
    prism: Map<Vec<f64>>,
    air: Map<Vec<f64>>,
    provided: Map<Vec<f64>>,
}
fn air_values(bytes: &[u8], o: &Obs) -> Result<Vec<f64>> {
    let mut x = o.t.clone();
    let mut rows = bytes.chunks_exact(12);
    ensure!(rows.remainder().is_empty());
    for (i, v) in x.iter_mut().enumerate().filter(|(_, v)| v.is_nan()) {
        let b = rows.next().context("air prediction")?;
        ensure!(u32::from_le_bytes(b[..4].try_into()?) as usize == FIRST + i);
        *v = f64::from_le_bytes(b[4..].try_into()?);
        ensure!(v.is_finite());
    }
    ensure!(rows.next().is_none());
    Ok(x)
}
fn load(dir: &Path, kind: &str, sites: &Map<Site>) -> Result<ContextData> {
    let axis = Axis::new();
    let obs = channels(dir)?;
    let pins = pins(record!("input.sha256"))?;
    let grids = frame(dir, &pins, "era")?;
    let local = (0..grids.height())
        .into_par_iter()
        .map(|i| -> Result<_> {
            let id = row_id(&grids, i)?;
            let temp = list(&grids, i, "temp", N)?;
            let dew = list(&grids, i, "dew", N)?;
            let rain = list(&grids, i, "precip", N)?;
            ensure!(
                temp.len() == N && dew.len() == N && (!sites.contains_key(&id) || rain.len() == N)
            );
            let m = fit(&obs[&id], temp, dew, rain, &axis);
            Ok((id, m))
        })
        .collect::<Result<Map<_>>>()?;
    let mut prism = Map::new();
    let grid = frame(dir, &pins, "prism")?;
    for i in 0..grid.height() {
        prism.insert(row_id(&grid, i)?, list(&grid, i, "td", 1097)?);
    }
    ensure!(local.len() == 319 && prism.len() == 38);
    let mut edges = Map::<Vec<(String, f64)>>::new();
    for row in csv::Reader::from_reader(record!("edges.csv").as_bytes()).records() {
        let r = row?;
        let a = &r[0];
        let b = &r[1];
        let dist = r[2].parse::<f64>()?;
        ensure!(a != b && (1000.0..=300000.0).contains(&dist));
        let dz = (sites[a].z - r[5].parse::<f64>()?).abs();
        edges
            .entry(a.to_string())
            .or_default()
            .push((b.to_string(), (-dz / 750.).exp() / dist.powi(2)));
    }
    let mut air = Map::new();
    let mut provided = Map::new();
    for (id, site) in sites {
        ensure!(edges[id].len() <= 8 && site.covered == prism.contains_key(id));
        let file = format!("air/{id}");
        air.insert(
            id.clone(),
            air_values(&checked(&dir.join(&file), &pins[&file])?, &obs[id])?,
        );
        provided.insert(id.clone(), obs[id].t.clone());
    }
    if kind == "C" {
        let df = frame(dir, &pins, "temperature")?;
        ensure!(df.height() == 53597);
        for i in 0..df.height() {
            let id = row_id(&df, i)?;
            let j = df.column("idx")?.i32()?.get(i).context("idx")? as usize;
            let t = df.column("t")?.f64()?.get(i).context("t")?;
            ensure!(j < N && t.is_finite() && provided[&id][j].is_nan());
            provided.get_mut(&id).unwrap()[j] = t;
            air.get_mut(&id).unwrap()[j] = t;
        }
    } else {
        ensure!(!dir.join("temperature.parquet").exists());
    }
    Ok(ContextData {
        axis,
        obs,
        local,
        edges,
        prism,
        air,
        provided,
    })
}
fn departures(c: &ContextData, id: &str) -> Vec<[f64; 3]> {
    let links = c.edges[id]
        .iter()
        .map(|(key, w)| (&c.local[key].bias, *w))
        .collect::<Vec<_>>();
    (0..N)
        .map(|i| {
            let mut num = [0.; 3];
            let mut total = [0.; 3];
            for (data, w) in &links {
                for j in 0..3 {
                    if data[i][j].is_finite() {
                        num[j] += data[i][j] * w;
                        total[j] += w;
                    }
                }
            }
            std::array::from_fn(|j| {
                if total[j] > 0. {
                    num[j] / total[j]
                } else {
                    f64::NAN
                }
            })
        })
        .collect()
}
fn bridge(x: &[f64], p: &mut [f64], linear: bool) {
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
            for i in start..end {
                let f = (i - l) as f64 / (end - l) as f64;
                let taper = |n: usize| 6usize.saturating_sub(n) as f64 / 5.;
                if linear {
                    p[i] = (1. - f) * x[l] + f * x[end];
                } else {
                    p[i] += (1. - f) * taper(i - l) * (x[l] - p[l])
                        + f * taper(end - i) * (x[end] - p[end]);
                }
            }
        }
        start = end;
    }
}
fn chained(c: &ContextData, id: &str, delta: &[[f64; 3]]) -> Result<Vec<f64>> {
    let s = &c.local[id];
    let mut cols = vec![
        s.dew.clone(),
        c.air[id].clone(),
        s.era.clone(),
        s.corrected.iter().map(|x| x[0]).collect(),
        s.rain
            .iter()
            .map(|x| f64::from(u8::from(*x > 0.)))
            .collect(),
    ];
    if delta.iter().filter(|x| x[0].is_finite()).count() > 32 {
        cols.push(delta.iter().map(|x| x[0]).collect());
    }
    for j in 0..4 {
        cols.push(c.axis.waves.iter().map(|w| w[j]).collect());
    }
    let missing = cols
        .iter()
        .map(|col| col.iter().map(|x| x.is_nan()).collect())
        .collect::<Vec<Vec<bool>>>();
    let data = Incomplete::new(
        cols.into_iter().map(Feature::Continuous).collect(),
        &missing,
    )?;
    let spec = ImputeSpec::default_for(&data)?;
    let opts = ImputeOptions {
        m: 16,
        max_iterations: 3,
        ..Default::default()
    };
    let seed = u64::from_str_radix(&hash(format!("humidity-v1/{id}").as_bytes())[..16], 16)?;
    let result = impute(&data, &spec, &opts, Seed(seed))?;
    let mut p = s.dew.clone();
    for (j, &i) in result.missing_rows[0].iter().enumerate() {
        p[i] = result.values[0].iter().map(|v| v[j]).sum::<f64>() / 16.;
    }
    ensure!(p.iter().all(|v| v.is_finite()));
    Ok(p)
}
// Equal precision estimates of T, Td and their difference. Project to
// the saturation boundary if the unconstrained fit crosses it.
fn joint(t: f64, d: f64, q: f64, fixed: bool) -> (f64, f64) {
    if fixed {
        return (t, ((d + t - q) / 2.).min(t));
    }
    let r = (t - d - q) / 3.;
    if d + r > t - r {
        let v = (t + d) * 0.5;
        (v, v)
    } else {
        (t - r, d + r)
    }
}
fn daily(x: &[f64], p: &mut [f64], grid: &[f64]) {
    let mut bias = Mean::default();
    let label = |i: usize| (i + 20) / 24;
    for i in days(12) {
        let a = &x[i..i + 24];
        if a.iter().all(|v| v.is_finite()) {
            bias.add(a.iter().sum::<f64>() / 24. - grid[label(i)]);
        }
    }
    for i in days(12) {
        let mean = (i..i + 24)
            .map(|j| if x[j].is_finite() { x[j] } else { p[j] })
            .sum::<f64>()
            / 24.;
        let step = 0.5 * (grid[label(i)] + bias.get(0.) - mean);
        for j in i..i + 24 {
            if x[j].is_nan() {
                p[j] += step;
            }
        }
    }
}
fn one(c: &ContextData, id: &str, out: &Path) -> Result<(String, u128)> {
    let o = &c.obs[id];
    let local = &c.local[id];
    let air = &c.air[id];
    let delta = departures(c, id);
    let mut linear = local
        .clim
        .iter()
        .zip(air)
        .map(|(&r, &t)| from_rh(t, r.max(0.1)))
        .collect::<Vec<_>>();
    bridge(&local.dew, &mut linear, true);
    let spatial = |i: usize, j: usize| {
        local.corrected[i][j]
            + if delta[i][j].is_finite() {
                delta[i][j]
            } else {
                0.
            }
    };
    let mut d = (0..N).map(|i| spatial(i, 0)).collect::<Vec<_>>();
    let mut q = (0..N).map(|i| spatial(i, 2)).collect::<Vec<_>>();
    let gap = (0..N).map(|i| o.t[i] - local.dew[i]).collect::<Vec<_>>();
    bridge(&local.dew, &mut d, false);
    bridge(&gap, &mut q, false);
    let pair = (0..N)
        .map(|i| joint(air[i], d[i], q[i], c.provided[id][i].is_finite()))
        .collect::<Vec<_>>();
    let mut adjusted: Vec<_> = pair.iter().map(|v| v.1).collect();
    let mut fixed: Vec<_> = (0..N).map(|i| joint(air[i], d[i], q[i], true).1).collect();
    if let Some(grid) = c.prism.get(id) {
        daily(&local.dew, &mut adjusted, grid);
        daily(&local.dew, &mut fixed, grid);
    }
    let clock = Instant::now();
    let pmm = chained(c, id, &delta)?;
    let micros = clock.elapsed().as_micros();
    let (mut method, mut hour, mut t, mut rh, mut td, mut e, mut vpd, mut flags) = (
        vec![],
        vec![],
        vec![],
        vec![],
        vec![],
        vec![],
        vec![],
        vec![],
    );
    for i in (0..N).filter(|&i| o.missing(i)) {
        let a = air[i];
        let raw = [c.provided[id][i], o.rh[i], at(&o.td, i)];
        let models = [
            (a, from_rh(a, local.clim[i].max(0.1))),
            (a, linear[i]),
            (a, local.corrected[i][0]),
            (a, spatial(i, 0)),
            (a, inverse(spatial(i, 1).max(0.00001))),
            (a, a - spatial(i, 2)),
            (a, pmm[i]),
            pair[i],
            (pair[i].0, adjusted[i]),
            (a, fixed[i]),
        ];
        for (k, (temp, dew)) in models.into_iter().enumerate() {
            ensure!(temp.is_finite() && dew.is_finite());
            let state = resolve(raw, temp, dew, !o.td.is_empty());
            method.push(k as i32);
            hour.push((i + FIRST) as i32);
            t.push(state.t);
            rh.push(state.rh);
            td.push(state.td);
            e.push(state.e);
            vpd.push(state.vpd);
            flags.push(state.flags);
        }
    }
    let mut df = df!("method"=>method,"hour"=>hour,"t"=>t,"rh"=>rh,"td"=>td,"e"=>e,"vpd"=>vpd,"flags"=>flags)?;
    let mut buf = Vec::new();
    ParquetWriter::new(&mut buf).finish(&mut df)?;
    let name = format!("{id}.parquet");
    fs::write(out.join(&name), &buf)?;
    let digest = hash(&buf);
    fs::write(
        out.join(format!("{id}.json")),
        format!(
            "{{\"schema\":\"humidity-v1\",\"station\":\"{id}\",\"sha256\":\"{digest}\",\"temperature\":\"C\",\"pressure\":\"kPa\",\"rh\":\"%\"}}\n"
        ),
    )?;
    Ok((format!("{digest}  {name}\n"), micros))
}
pub(super) fn run(dir: &Path, out: &Path, kind: &str) -> Result<()> {
    let sites = sites()?;
    let c = load(dir, kind, &sites)?;
    let stage = out.with_extension("building");
    ensure!(!out.exists());
    fs::create_dir(&stage)?;
    let results = sites
        .keys()
        .collect::<Vec<_>>()
        .par_iter()
        .map(|&id| one(&c, id, &stage).with_context(|| id.clone()))
        .collect::<Result<Vec<_>>>()?;
    eprintln!(
        "H6 sum of station elapsed microseconds {}",
        results.iter().map(|x| x.1).sum::<u128>()
    );
    let manifest = results.into_iter().map(|x| x.0).collect::<String>();
    fs::write(stage.join("forecast.sha256"), manifest)?;
    fs::write(stage.join("scope"), kind)?;
    fs::rename(stage, out)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn calendar_and_noon_days() {
        let axis = Axis::new();
        assert_eq!(
            [
                axis.bin[0],
                axis.bin[424 * 24],
                axis.bin[425 * 24],
                axis.bin[N - 1]
            ],
            [8, 32, 56, 7]
        );
        assert_eq!(days(8).count(), 1096);
        assert_eq!(days(5).next(), Some(21));
        assert_eq!(days(12).next(), Some(4));
        let mut x = vec![0.; N];
        let mut y = x.clone();
        let mut grid = vec![0.; 1097];
        grid[1] = 4.;
        x[0] = f64::NAN;
        x[4] = f64::NAN;
        x[27] = f64::NAN;
        x[N - 1] = f64::NAN;
        daily(&x, &mut y, &grid);
        assert_eq!([y[0], y[4], y[5], y[27], y[N - 1]], [0., 2., 0., 2., 0.]);
    }
    #[test]
    fn coupled_fit_and_bounds() {
        assert_eq!(joint(10., 4., 3., false), (9., 5.));
        assert_eq!(joint(10., 4., 3., true), (10., 5.5));
        assert_eq!(joint(0., 4., -2., false), (2., 2.));
        assert_eq!(joint(0., 4., -2., true), (0., 0.));
    }
    #[test]
    fn interpolation_requires_brackets() {
        let x = [f64::NAN, 3., f64::NAN, 7., f64::NAN];
        let mut p = [0.; 5];
        bridge(&x, &mut p, true);
        assert_eq!(p, [0., 0., 5., 0., 0.]);
    }
}
