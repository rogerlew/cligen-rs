//! SNOTEL hourly mean wind on the S8 standard-time axis.
use anyhow::{Context, Result, ensure};
use chrono::{Datelike, Days, NaiveDate};
use polars_core::prelude::*;
use polars_io::prelude::*;
use rayon::prelude::*;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    ops::Range,
    path::Path,
};

const FIRST: usize = 140256;
const END: usize = 368184;
const NAN: f64 = f64::NAN;
fn read(path: impl AsRef<Path>) -> Result<DataFrame> {
    Ok(ParquetReader::new(File::open(path)?)
        .read_parallel(ParallelStrategy::None)
        .finish()?)
}
fn save(path: impl AsRef<Path>, mut df: DataFrame) -> Result<()> {
    ParquetWriter::new(File::create_new(path)?)
        .set_parallel(false)
        .finish(&mut df)?;
    Ok(())
}
fn integer(r: &DataFrame, k: &str, i: usize) -> Result<i32> {
    r.column(k)?.i32()?.get(i).context("integer")
}
fn string<'a>(r: &'a DataFrame, k: &str, i: usize) -> Result<&'a str> {
    r.column(k)?.str()?.get(i).context("text")
}
fn jan(y: i32) -> usize {
    (NaiveDate::from_ymd_opt(y, 1, 1).unwrap() - NaiveDate::from_ymd_opt(1980, 1, 1).unwrap())
        .num_days() as usize
        * 24
}
fn digest(path: &str) -> Result<String> {
    Ok(format!("{:x}", Sha256::digest(fs::read(path)?)))
}
fn rank(id: &str, n: usize) -> usize {
    let hash = Sha256::digest(format!("sntl-wind-v1/{id}/{n}"));
    u64::from_be_bytes(hash[..8].try_into().unwrap()) as usize
}
fn blocks(id: &str, lo: usize, mut visible: Vec<bool>, years: Range<i32>) -> Vec<Range<usize>> {
    let mut gaps = vec![];
    for year in years {
        let mut days = (jan(year).max(lo.next_multiple_of(24))
            ..jan(year + 1).min(lo + visible.len()))
            .step_by(24)
            .map(|t| (rank(id, t), t - lo))
            .collect::<Vec<_>>();
        days.sort_unstable();
        for width in [
            [72, 168, 720][rank(id, year as usize) % 3],
            24,
            23,
            12,
            5,
            2,
            1,
        ] {
            for &(seed, i) in &days {
                let end = i + width.max(24);
                if i == 0
                    || end >= visible.len()
                    || lo + end > jan(year + 1)
                    || visible[i - 1..=end].contains(&false)
                {
                    continue;
                }
                let a = i + if width < 24 {
                    (seed / 4096) % (25 - width)
                } else {
                    0
                };
                gaps.push(lo + a..lo + a + width);
                visible[i..end].fill(false);
                break;
            }
        }
    }
    gaps.sort_by_key(|g| g.start);
    gaps
}

fn mask(r: &DataFrame, sid: usize) -> Result<()> {
    let src = read(format!("source/sid={sid}/data_0.parquet"))?;
    let lo = integer(r, "first_t", sid)? as usize;
    let mut visible = vec![false; integer(r, "stop_t", sid)? as usize - lo];
    let paired = r.column("s_first")?.i32()?.get(sid).is_some();
    let ticks = src.column("t")?.i32()?;
    let s = src.column("speed")?.f64()?;
    let d = src.column("bearing")?.f64()?;
    for (i, t) in ticks.into_no_null_iter().enumerate() {
        visible[t as usize - lo] = d.get(i).is_some() && (!paired || s.get(i).is_some());
    }
    let gaps = blocks(string(r, "id", sid)?, lo, visible, 1996..2022);
    let mut hidden = vec![false; integer(r, "stop_t", sid)? as usize - lo];
    let (mut a, mut b) = (vec![], vec![]);
    for g in gaps {
        hidden[g.start - lo..g.end - lo].fill(true);
        a.push(g.start as i32);
        b.push(g.end as i32);
    }
    let selected = BooleanChunked::from_iter_values(
        "held".into(),
        ticks.into_no_null_iter().map(|t| hidden[t as usize - lo]),
    );
    let mut key = src.filter(&selected)?;
    key.with_column(Column::new("sid".into(), vec![sid as i32; key.height()]))?;
    save(format!("key/{sid}.parquet"), key)?;
    save(format!("masked/{sid}.parquet"), src.filter(&!selected)?)?;
    save(
        format!("blocks/{sid}.parquet"),
        df!("sid"=>vec![sid as i32;a.len()],"a"=>a,"b"=>b)?,
    )
}

fn pack(axis: &str, key: &str) -> Result<Vec<f32>> {
    let mut data = vec![];
    for y in 1996..=2021 {
        let x = fs::read(format!("era/wind_{axis}_component_10m_year_{y}/{key}"))?;
        ensure!(x.len() == 4 * (jan(y + 1) - jan(y)));
        data.extend(x);
    }
    let tail = fs::read(format!("era/wind_{axis}_component_10m_chunk_904/{key}"))?;
    ensure!(tail.len() == 504 * 4);
    data.extend_from_slice(&tail[216 * 4..226 * 4]);
    let v = data
        .chunks_exact(4)
        .map(|b| f32::from_le_bytes(b.try_into().unwrap()))
        .collect::<Vec<_>>();
    ensure!(v.len() == END - FIRST + 10 && v.iter().all(|x| x.abs() < 150.));
    Ok(v)
}
fn grid() -> Result<()> {
    let cells = fs::read_to_string("era/cells")?;
    ensure!(cells.lines().count() == 404);
    fs::create_dir("grid")?;
    cells.par_lines().try_for_each(|cell|->Result<()>{
        let key=cell.replace(' ',"_");
        let path=format!("grid/{key}.parquet");
        save(&path,df!("u"=>pack("u",&key)?,"v"=>pack("v",&key)?)?)?;
        let m=json!({"source":"Copernicus ERA5 via Open-Meteo","cell":key,"units":"m/s",
            "variables":["wind_u_component_10m","wind_v_component_10m"],"first_utc":"1996-01-01T00:00Z",
            "hours":END-FIRST+10,"sha256":digest(&path)?});
        fs::write(format!("grid/{key}.json"),serde_json::to_vec(&m)?)?;
        Ok(())
    })
}
fn active(r: &DataFrame) -> Result<Vec<usize>> {
    let ids = r
        .column("d_first")?
        .i32()?
        .iter()
        .enumerate()
        .filter_map(|(i, x)| x.map(|_| i))
        .collect::<Vec<_>>();
    ensure!(r.height() == 534 && ids.len() == 83);
    Ok(ids)
}
fn main() -> Result<()> {
    let mode = std::env::args().nth(1).context("wind stage")?;
    if mode == "grid" {
        return grid();
    }
    let r = read("stations.parquet")?;
    let ids = active(&r)?;
    match mode.as_str() {
        "mask" => {
            for d in ["masked", "key", "blocks"] {
                fs::create_dir(d)?;
            }
            ids.par_iter().try_for_each(|&sid| mask(&r, sid))
        }
        "predict" | "fill" => run(&r, &ids, mode == "fill"),
        _ => anyhow::bail!("unknown stage"),
    }
}

// Scalar mean speed need not equal the length of the mean vector.
#[derive(Clone, Copy, Default, Debug)]
struct Wind {
    s: f64,
    u: f64,
    v: f64,
}
impl Wind {
    fn polar(s: f64, d: f64) -> Self {
        let (sin, cos) = d.to_radians().sin_cos();
        Self {
            s,
            u: -s * sin,
            v: -s * cos,
        }
    }
    fn add(self, w: f64, x: Self) -> Self {
        Self {
            s: self.s + w * x.s,
            u: self.u + w * x.u,
            v: self.v + w * x.v,
        }
    }
    fn dir(self) -> f64 {
        (-self.u).atan2(-self.v).to_degrees().rem_euclid(360.) % 360.
    }
    fn output(self, grid: Self) -> (f64, f64) {
        let d = if self.u.hypot(self.v) < 1e-6 {
            grid.dir()
        } else {
            self.dir()
        };
        (self.s.clamp(0., 145. * 0.44704), d)
    }
    fn features(self) -> [f64; 4] {
        [1., self.s / 3., self.u / 3., self.v / 3.]
    }
}

// Regress deviations from ERA5. Positive diagonal penalty makes the
// normal equations definite even for empty or constant wind bins.
#[derive(Default, Clone, Copy)]
struct Fit {
    xx: [[f64; 4]; 4],
    xy: [Wind; 4],
}
impl Fit {
    fn push(&mut self, g: Wind, y: Wind) {
        let x = g.features();
        for (i, a) in x.iter().enumerate() {
            for (j, b) in x.iter().enumerate() {
                self.xx[i][j] += a * b;
            }
            self.xy[i] = self.xy[i].add(*a, y.add(-1., g));
        }
    }
    fn solve(mut self, prior: [Wind; 4], ridge: f64) -> [Wind; 4] {
        for (i, p) in prior.iter().enumerate() {
            self.xx[i][i] += ridge;
            self.xy[i] = self.xy[i].add(ridge, *p);
        }
        for k in 0..4 {
            let scale = 1. / self.xx[k][k];
            self.xy[k] = Wind::default().add(scale, self.xy[k]);
            for x in &mut self.xx[k] {
                *x *= scale;
            }
            for i in 0..4 {
                if i != k {
                    let a = self.xx[i][k];
                    for j in 0..4 {
                        self.xx[i][j] -= a * self.xx[k][j];
                    }
                    self.xy[i] = self.xy[i].add(-a, self.xy[k]);
                }
            }
        }
        self.xy
    }
}
#[derive(Clone, Copy)]
struct Obs {
    s: f64,
    d: f64,
    qs: i32,
    qd: i32,
}
impl Obs {
    fn wind(self) -> Option<Wind> {
        if self.s == 0. {
            Some(Wind::default())
        } else if self.s > 0. && self.qd > 0 {
            Some(Wind::polar(self.s, self.d))
        } else {
            None
        }
    }
}
struct Site {
    sid: usize,
    lo: usize,
    west: usize,
    lat: f64,
    lon: f64,
    z: f64,
    speed: Option<Range<usize>>,
    direction: Option<Range<usize>>,
    grid: Vec<Wind>,
    local: Vec<Wind>,
    obs: Vec<Obs>,
}
fn weather(cell: &str, offset: usize, n: usize) -> Result<Vec<Wind>> {
    let path = format!("grid/{cell}.parquet");
    let m: Value = serde_json::from_slice(&fs::read(format!("grid/{cell}.json"))?)?;
    ensure!(
        m["sha256"] == digest(&path)?
            && m["cell"] == cell
            && m["hours"] == END - FIRST + 10
            && m["units"] == "m/s"
            && m["first_utc"] == "1996-01-01T00:00Z"
    );
    let df = read(path)?;
    ensure!(df.height() == END - FIRST + 10 && offset + n < df.height());
    let component = |name: &str| -> Result<&[f32]> { Ok(df.column(name)?.f32()?.cont_slice()?) };
    let (u, v) = (component("u")?, component("v")?);
    let mut out = Vec::with_capacity(n);
    for j in offset..offset + n {
        let avg = |x: &[f32]| (f64::from(x[j]) + f64::from(x[j + 1])) * 0.5;
        let (a, b) = (avg(u), avg(v));
        let s = a.hypot(b);
        ensure!(s.is_finite() && s < 145. * 0.44704);
        out.push(Wind { s, u: a, v: b });
    }
    Ok(out)
}
impl Site {
    fn load(r: &DataFrame, sid: usize, fill: bool) -> Result<Self> {
        ensure!(integer(r, "sid", sid)? == sid as i32);
        let range = |a: &str, b: &str| -> Result<Option<Range<usize>>> {
            Ok(r.column(a)?
                .i32()?
                .get(sid)
                .zip(r.column(b)?.i32()?.get(sid))
                .map(|(x, y)| x as usize..y as usize))
        };
        let speed = range("s_first", "s_stop")?;
        let direction = range("d_first", "d_stop")?;
        let air = range("first_t", "stop_t")?.context("air support")?;
        let lo = [&speed, &direction]
            .into_iter()
            .flatten()
            .map(|r| r.start)
            .min()
            .unwrap_or(air.start);
        let end = [&speed, &direction]
            .into_iter()
            .flatten()
            .map(|r| r.end)
            .max()
            .unwrap_or(air.end);
        let west = (-integer(r, "utc_offset", sid)?) as usize;
        ensure!(
            air.start <= lo
                && end <= air.end
                && end > lo
                && lo >= FIRST
                && end <= END
                && matches!(west, 8 | 9)
        );
        let grid = weather(string(r, "cell", sid)?, lo + west - FIRST, end - lo)?;
        let mut obs = vec![
            Obs {
                s: NAN,
                d: NAN,
                qs: 0,
                qd: 0
            };
            end - lo
        ];
        if direction.is_some() {
            let df = read(if fill {
                format!("source/sid={sid}/data_0.parquet")
            } else {
                format!("masked/{sid}.parquet")
            })?;
            let (s, d) = (df.column("speed")?.f64()?, df.column("bearing")?.f64()?);
            let (qs, qd) = (df.column("qs")?.i32()?, df.column("qd")?.i32()?);
            for (i, t) in df.column("t")?.i32()?.into_no_null_iter().enumerate() {
                let entry = &mut obs[t as usize - lo];
                ensure!(entry.qs + entry.qd == 0);
                *entry = Obs {
                    s: s.get(i).unwrap_or(NAN),
                    d: d.get(i).unwrap_or(NAN),
                    qs: qs.get(i).context("qs")?,
                    qd: qd.get(i).context("qd")?,
                };
                ensure!(
                    (entry.qs > 0) == entry.s.is_finite() && (entry.qd > 0) == entry.d.is_finite()
                );
            }
        }
        let coord = |k: &str| r.column(k)?.f64()?.get(sid).context("coordinate");
        let mut site = Self {
            sid,
            lo,
            west,
            lat: coord("lat")?,
            lon: coord("lon")?,
            z: coord("elevation_m")?,
            grid,
            local: vec![],
            obs,
            speed,
            direction,
        };
        if site.speed.is_some() {
            site.calibrate();
        }
        Ok(site)
    }
    fn calibrate(&mut self) {
        let first = NaiveDate::from_ymd_opt(1980, 1, 1).unwrap();
        let months = (self.lo / 24..=(self.lo + self.grid.len() - 1) / 24)
            .map(|d| (first + Days::new(d as u64)).month0() as usize)
            .collect::<Vec<_>>();
        let bin = |i: usize| {
            let t = self.lo + i;
            months[t / 24 - self.lo / 24] * 4 + (t % 24) / 6
        };
        let mut all = Fit::default();
        let mut bins = [Fit::default(); 48];
        for (i, x) in self.obs.iter().enumerate() {
            if let Some(y) = x.wind() {
                all.push(self.grid[i], y);
                bins[bin(i)].push(self.grid[i], y);
            }
        }
        let prior = all.solve([Wind::default(); 4], 72.);
        let coef = bins.map(|b| b.solve(prior, 168.));
        self.local = self
            .grid
            .iter()
            .enumerate()
            .map(|(i, &g)| {
                g.features()
                    .into_iter()
                    .zip(coef[bin(i)])
                    .fold(g, |p, (a, b)| p.add(a, b))
            })
            .collect();
    }
    fn neighbors<'a>(&self, sites: &'a [Site]) -> Vec<(&'a Site, f64)> {
        let mut peers = vec![];
        for p in sites
            .iter()
            .filter(|p| p.sid != self.sid && p.speed.is_some() && p.west == self.west)
        {
            let a = ((self.lat - p.lat).to_radians() / 2.).sin().powi(2)
                + self.lat.to_radians().cos()
                    * p.lat.to_radians().cos()
                    * ((self.lon - p.lon).to_radians() / 2.).sin().powi(2);
            let km = 12742. * a.sqrt().asin();
            if (1.0..=250.).contains(&km) {
                peers.push((
                    p,
                    1. / (0.2 + (km / 80.).powi(2) + ((self.z - p.z) / 600.).powi(2)),
                ));
            }
        }
        peers.sort_by(|a, b| b.1.total_cmp(&a.1));
        peers.truncate(8);
        peers
    }
}

type Peers<'a> = &'a [(&'a Site, f64)];
// Both branches have access to contemporaneous *other* stations only.
// N4 uses no target parameters, even in the sensor-equipped simulation.
fn regional(g: Wind, t: usize, peers: Peers<'_>, calibrated: bool) -> (Wind, i32) {
    let (mut weight, mut delta, mut donors) = (0., Wind::default(), 0);
    for &(p, w) in peers {
        let Some(i) = t.checked_sub(p.lo) else {
            continue;
        };
        if let Some(y) = p.obs.get(i).and_then(|x| x.wind()) {
            let bg = if calibrated { p.local[i] } else { p.grid[i] };
            let clip = |x: f64| x.clamp(-8., 8.);
            let d = y.add(-1., bg);
            delta = delta.add(
                w,
                Wind {
                    s: clip(d.s),
                    u: clip(d.u),
                    v: clip(d.v),
                },
            );
            weight += w;
            donors += 1;
        }
    }
    (g.add(0.45 / (weight + 1.), delta), donors)
}
fn bridge(i: usize, n: usize, base: Wind, residual: impl Fn(usize) -> Option<Wind>) -> Wind {
    let (mut delta, mut weight) = (Wind::default(), 0.);
    for sign in [-1, 1] {
        for d in 1..=12 {
            let Some(k) = i.checked_add_signed(sign * d).filter(|k| *k < n) else {
                break;
            };
            if let Some(e) = residual(k) {
                let w = 1. / (d as f64);
                delta = delta.add(w * (13. - d as f64) / 12., e);
                weight += w;
                break;
            }
        }
    }
    if weight > 0. {
        base.add(1. / weight, delta)
    } else {
        base
    }
}
impl Site {
    fn reference(&self, i: usize) -> Wind {
        if self.grid[i].s > 0. {
            return self.grid[i];
        }
        for d in 1..self.grid.len() {
            for j in [i.checked_sub(d), Some(i + d)].into_iter().flatten() {
                if let Some(&w) = self.grid.get(j).filter(|w| w.s > 0.) {
                    return w;
                }
            }
        }
        Wind::default()
    }
    fn angle(&self, i: usize) -> f64 {
        let base = |j| Wind::polar(1., self.reference(j).dir());
        bridge(i, self.grid.len(), base(i), |j| {
            let x = self.obs[j];
            (x.qd > 0).then(|| Wind::polar(1., x.d).add(-1., base(j)))
        })
        .output(self.reference(i))
        .1
    }
    fn local_prediction(&self, i: usize, peers: Peers<'_>, model: usize) -> Wind {
        let base = |j: usize| {
            if model == 3 {
                regional(self.local[j], self.lo + j, peers, true).0
            } else {
                self.local[j]
            }
        };
        if model == 1 {
            return base(i);
        }
        bridge(i, self.grid.len(), base(i), |j| {
            self.obs[j].wind().map(|x| x.add(-1., base(j)))
        })
    }
    fn estimate(&self, i: usize, peers: Peers<'_>, model: usize) -> (f64, f64) {
        let g = self.grid[i];
        let w = match model {
            0 => g,
            1..=3 => self.local_prediction(i, peers, model),
            4 => regional(g, self.lo + i, peers, false).0,
            _ => unreachable!(),
        };
        w.output(self.reference(i))
    }
    fn predict(&self, sites: &[Site]) -> Result<()> {
        let gaps = read(format!("blocks/{}.parquet", self.sid))?;
        let peers = self.neighbors(sites);
        let (mut ticks, mut widths, mut donors) = (vec![], vec![], vec![]);
        let mut values: [Vec<f64>; 10] = std::array::from_fn(|_| vec![]);
        for k in 0..gaps.height() {
            let a = integer(&gaps, "a", k)?;
            let b = integer(&gaps, "b", k)?;
            for t in a..b {
                let i = t as usize - self.lo;
                ensure!(self.obs[i].qs + self.obs[i].qd == 0);
                ticks.push(t);
                widths.push(b - a);
                donors.push(regional(self.grid[i], t as usize, &peers, false).1);
                for m in 0..5 {
                    let (s, d) = if self.speed.is_some() {
                        self.estimate(i, &peers, m)
                    } else {
                        (
                            0.,
                            if m == 2 {
                                self.angle(i)
                            } else {
                                self.reference(i).dir()
                            },
                        )
                    };
                    ensure!((0.0..=65.0).contains(&s) && (0.0..360.0).contains(&d));
                    values[2 * m].push(s);
                    values[2 * m + 1].push(d);
                }
            }
        }
        let mut df = df!("sid"=>vec![self.sid as i32;ticks.len()],"t"=>ticks,"width"=>widths,"donors"=>donors)?;
        for (j, x) in values.into_iter().enumerate() {
            let name = format!("{}{}", if j % 2 == 0 { "s" } else { "d" }, j / 2);
            df.with_column(Column::new(name.into(), x))?;
        }
        save(format!("pred/{}.parquet", self.sid), df)
    }
}

#[derive(Clone, Copy)]
struct Policy {
    local: usize,
    external: usize,
    angle: usize,
}
impl Policy {
    fn read() -> Result<Self> {
        let data = fs::read_to_string("reports/policy.txt")?;
        let ids = data
            .split_whitespace()
            .map(str::parse::<usize>)
            .collect::<std::result::Result<Vec<_>, _>>()?;
        ensure!(matches!(ids.as_slice(), [0..=3, 0 | 4, 0 | 2]));
        Ok(Self {
            local: ids[0],
            external: ids[1],
            angle: ids[2],
        })
    }
}
impl Site {
    fn fill(&self, sites: &[Site], p: Policy) -> Result<()> {
        let peers = self.neighbors(sites);
        let (mut speed, mut bearing, mut qs, mut qd) = (vec![], vec![], vec![], vec![]);
        let model = if self.speed.is_none() {
            p.external
        } else {
            p.local
        };
        for (i, &x) in self.obs.iter().enumerate() {
            let t = self.lo + i;
            let available =
                |r: &Option<Range<usize>>| r.as_ref().is_none_or(|span| span.contains(&t));
            let mut forecast = None;
            let mut predict = || *forecast.get_or_insert_with(|| self.estimate(i, &peers, model));
            let s = available(&self.speed).then(|| if x.qs > 0 { x.s } else { predict().0 });
            let d = if x.qd > 0 {
                Some(x.d)
            } else if !available(&self.direction) || s == Some(0.) {
                None
            } else if self.speed.is_none() && self.direction.is_some() {
                Some(if p.angle == 2 {
                    self.angle(i)
                } else {
                    self.reference(i).dir()
                })
            } else {
                Some(predict().1)
            };
            speed.push(s);
            bearing.push(d);
            qs.push(x.qs);
            qd.push(x.qd);
        }
        save(
            format!("filled/{}.parquet", self.sid),
            df!(
            "sid"=>vec![self.sid as i32;self.obs.len()],
            "t"=>(self.lo as i32..(self.lo+self.obs.len()) as i32).collect::<Vec<_>>(),
            "speed"=>speed,"bearing"=>bearing,"qs"=>qs,"qd"=>qd)?,
        )
    }
}
fn run(r: &DataFrame, ids: &[usize], fill: bool) -> Result<()> {
    let sites = ids
        .par_iter()
        .map(|&i| Site::load(r, i, fill))
        .collect::<Result<Vec<_>>>()?;
    ensure!(sites.iter().filter(|s| s.speed.is_some()).count() == 77);
    if !fill {
        fs::create_dir("pred")?;
        return sites.par_iter().try_for_each(|s| s.predict(&sites));
    }
    fs::create_dir("filled")?;
    let p = Policy::read()?;
    sites.par_iter().try_for_each(|s| s.fill(&sites, p))?;
    (0..r.height())
        .into_par_iter()
        .filter(|i| ids.binary_search(i).is_err())
        .try_for_each(|i| Site::load(r, i, true)?.fill(&sites, p))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn interval_calendar() {
        assert_eq!(jan(1996), FIRST);
        assert_eq!(jan(2022), END);
        assert_eq!(jan(2001) - jan(2000), 8784);
        assert_eq!(jan(2002) - jan(2001), 8760);
        assert_eq!(END - 1 + 9 - FIRST + 1, END - FIRST + 10 - 1);
    }
    #[test]
    fn north_and_east() {
        let east = Wind::polar(3., 90.);
        assert!((east.u + 3.).abs() < 1e-12 && east.v.abs() < 1e-12);
        let a = Wind::polar(1., 359.).add(1., Wind::polar(1., 1.)).dir();
        assert!(a < 1e-8 || (360. - a).abs() < 1e-8);
        assert_eq!(Wind::default().output(east), (0., 90.));
    }
    #[test]
    fn shrinkage() {
        let g = Wind::polar(2., 90.);
        let mut f = Fit::default();
        for _ in 0..200 {
            f.push(g, g);
        }
        let prior = f.solve([Wind::default(); 4], 72.);
        assert!(prior.iter().all(|p| p.s == 0. && p.u == 0. && p.v == 0.));
        let empty = Fit::default().solve([g; 4], 168.);
        assert!((empty[0].s - 2.).abs() < 1e-12);
    }
    #[test]
    fn gaps_stay_inside_calendar() {
        let mut v = vec![true; 8784];
        v[72] = false;
        let g = blocks("test", jan(2000), v, 2000..2001);
        assert_eq!(g.len(), 7);
        assert!(
            g.iter().all(|r| r.start > jan(2000)
                && r.end < jan(2001)
                && !r.contains(&(jan(2000) + 72)))
        );
        assert!(g.windows(2).all(|r| r[0].end < r[1].start));
    }
    #[test]
    fn bridge_tapers() {
        let x = Wind::polar(4., 10.);
        assert_eq!(
            bridge(13, 31, Wind::default(), |j| (j == 0).then_some(x)).s,
            0.
        );
        assert_eq!(bridge(1, 3, Wind::default(), |_| Some(x)).s, 4.);
        assert_eq!(regional(x, 0, &[], false).0.s, x.s);
    }
}
