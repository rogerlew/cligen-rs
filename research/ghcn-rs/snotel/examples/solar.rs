//! SNOTEL solar reconstruction. S8 local hour starts and ERA5 UTC interval ends.
use anyhow::{Context, Result, ensure};
use chrono::NaiveDate;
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
    let hash = Sha256::digest(format!("sntl-solar-v1/{id}/{n}"));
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
                    || visible[i..end]
                        .chunks(24)
                        .any(|day| day.iter().filter(|x| **x).count() < 6)
                {
                    continue;
                }
                let a = i + if width < 24 {
                    (seed / 4096) % (25 - width)
                } else {
                    0
                };
                if !visible[a..a + width].contains(&true) {
                    continue;
                }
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
    let lo = integer(r, "r_first", sid)? as usize;
    let mut visible = vec![false; integer(r, "r_stop", sid)? as usize - lo];
    let ticks = src.column("t")?.i32()?;
    for t in ticks.into_no_null_iter() {
        visible[t as usize - lo] = true;
    }
    let gaps = blocks(string(r, "id", sid)?, lo, visible, 1996..2022);
    let mut hidden = vec![false; integer(r, "r_stop", sid)? as usize - lo];
    let (mut a, mut b) = (vec![], vec![]);
    for g in gaps {
        hidden[g.start - lo..g.end - lo].fill(true);
        a.push(g.start as i32);
        b.push(g.end as i32);
    }
    let take = BooleanChunked::from_iter_values(
        "held".into(),
        ticks.into_no_null_iter().map(|t| hidden[t as usize - lo]),
    );
    let mut key = src.filter(&take)?;
    key.with_column(Column::new("sid".into(), vec![sid as i32; key.height()]))?;
    save(format!("key/{sid}.parquet"), key)?;
    save(format!("masked/{sid}.parquet"), src.filter(&!take)?)?;
    save(
        format!("blocks/{sid}.parquet"),
        df!("sid"=>vec![sid as i32;a.len()],"a"=>a,"b"=>b)?,
    )
}
fn pack(key: &str) -> Result<()> {
    let mut data = vec![];
    for year in 1996..=2021 {
        let bytes = fs::read(format!("era/shortwave_radiation_year_{year}/{key}"))?;
        ensure!(bytes.len() == 4 * (jan(year + 1) - jan(year)));
        data.extend(bytes);
    }
    let tail = fs::read(format!("era/shortwave_radiation_chunk_904/{key}"))?;
    ensure!(tail.len() == 504 * 4);
    data.extend_from_slice(&tail[216 * 4..226 * 4]);
    let mut v = Vec::with_capacity(END - FIRST + 10);
    for bytes in data.chunks_exact(4) {
        let x = f32::from_le_bytes(bytes.try_into()?);
        ensure!((-0.1..=1600.).contains(&x), "invalid grid {key} {x}");
        v.push(x.max(0.));
    }
    ensure!(v.len() == END - FIRST + 10);
    let path = format!("grid/{key}.parquet");
    save(&path, df!("shortwave_radiation"=>v)?)?;
    let meta = json!({"source":"Copernicus ERA5 via Open-Meteo","cell":key,"units":"W/m2","clock":"UTC interval end","first_utc":"1996-01-01T00:00Z","hours":END-FIRST+10,"sha256":digest(&path)?});
    fs::write(format!("grid/{key}.json"), serde_json::to_vec(&meta)?)?;
    Ok(())
}
fn offset(lo: usize, west: usize) -> usize {
    lo + west + 1 - FIRST
}
struct Grid {
    sid: usize,
    lo: usize,
    west: usize,
    cell: String,
    lat: f64,
    lon: f64,
    era: Vec<f64>,
    light: Vec<f64>,
}
impl Grid {
    fn load(r: &DataFrame, sid: usize) -> Result<Self> {
        ensure!(integer(r, "sid", sid)? == sid as i32);
        let lo = integer(r, "first_t", sid)? as usize;
        let end = integer(r, "stop_t", sid)? as usize;
        let west = (-integer(r, "utc_offset", sid)?) as usize;
        ensure!(lo >= FIRST && end <= END && end > lo && matches!(west, 8 | 9));
        let cell = string(r, "cell", sid)?.to_owned();
        let coord = |k: &str| r.column(k)?.f64()?.get(sid).context("coordinate");
        let (lat, lon) = (coord("lat")?, coord("lon")?);
        ensure!(
            cell == format!(
                "{}_{}",
                ((lat + 90.) * 4.).round() as i32,
                ((lon + 180.) * 4.).round() as i32
            )
        );
        let path = format!("grid/{cell}.parquet");
        let m: Value = serde_json::from_slice(&fs::read(format!("grid/{cell}.json"))?)?;
        ensure!(
            m["cell"] == cell
                && m["sha256"] == digest(&path)?
                && m["units"] == "W/m2"
                && m["clock"] == "UTC interval end"
                && m["first_utc"] == "1996-01-01T00:00Z"
                && m["hours"] == END - FIRST + 10
        );
        let df = read(path)?;
        let data = df.column("shortwave_radiation")?.f32()?.cont_slice()?;
        ensure!(data.len() == END - FIRST + 10);
        let span = offset(lo, west)..offset(end, west);
        let era = data[span.clone()].iter().copied().map(f64::from).collect();
        let light = span
            .map(|i| {
                (-7..=7)
                    .filter_map(|k| data.get(i.checked_add_signed(k * 24)?))
                    .copied()
                    .fold(0., f32::max) as f64
            })
            .collect();
        Ok(Self {
            sid,
            lo,
            west,
            cell,
            lat,
            lon,
            era,
            light,
        })
    }
}

const BINS: usize = 96;
fn class(g: f64, l: f64) -> usize {
    ((l / 100.) as usize).min(11) * 8 + ((8. * g / l.max(1.)) as usize).min(7)
}
fn flag(v: &[f64], light: &[f64]) -> i32 {
    let energy: f64 = v.iter().filter(|x| x.is_finite()).sum();
    i32::from(energy > 12000.)
        + 2 * i32::from(v.iter().any(|&x| x > 1350.))
        + 4 * i32::from(v.iter().zip(light).any(|(&x, &l)| x > 100. && l == 0.))
        + 8 * i32::from(
            v.len() == 24 && v.iter().all(|&x| x == 0.) && light.iter().sum::<f64>() > 2500.,
        )
}
struct Site {
    g: Grid,
    raw: Vec<f64>,
    q: Vec<i32>,
    obs: Vec<f64>,
    flags: Vec<i32>,
    bias: [Option<f64>; BINS],
}
impl Site {
    fn load(r: &DataFrame, sid: usize, fill: bool) -> Result<Self> {
        let g = Grid::load(r, sid)?;
        let src = read(if fill {
            format!("source/sid={sid}/data_0.parquet")
        } else {
            format!("masked/{sid}.parquet")
        })?;
        let (mut raw, mut q) = (vec![NAN; g.era.len()], vec![0; g.era.len()]);
        let (values, grades) = (src.column("watts")?.f64()?, src.column("q")?.i32()?);
        for (row, t) in src.column("t")?.i32()?.into_no_null_iter().enumerate() {
            let i = t as usize - g.lo;
            ensure!(q[i] == 0);
            raw[i] = values.get(row).context("radiation")?;
            q[i] = grades.get(row).context("grade")?;
            ensure!((0.0..=1500.).contains(&raw[i]) && (1..=3).contains(&q[i]));
        }
        let mut obs = raw.clone();
        let mut flags = vec![0; raw.len()];
        let mut a = 0;
        while a < raw.len() {
            let b = (a + 24 - (g.lo + a) % 24).min(raw.len());
            let f = flag(&raw[a..b], &g.light[a..b]);
            if f != 0 {
                flags[a..b].fill(f);
                obs[a..b].fill(NAN);
            }
            a = b;
        }
        let mut bins = [(0., 0usize); BINS];
        for (i, &x) in obs.iter().enumerate() {
            let (l, e) = (g.light[i], g.era[i]);
            if x.is_finite() && l > 0. {
                let b = &mut bins[class(e, l)];
                b.0 += ((x - e) / l.max(80.)).clamp(-1., 1.);
                b.1 += 1;
            }
        }
        let bias = bins.map(|(sum, n)| (n >= 12).then_some(sum / (n + 48) as f64));
        Ok(Self {
            g,
            raw,
            q,
            obs,
            flags,
            bias,
        })
    }
    fn local(&self, i: usize, peer: f64) -> [f64; 3] {
        let g = self.g.era[i];
        let light = self.g.light[i];
        if light == 0. {
            return [0.; 3];
        }
        let mut sum = 0.;
        let mut mass = 4.;
        for y in -3..=3 {
            for d in -14..=14 {
                let Some(j) = i
                    .checked_add_signed(24 * (y * 365 + d))
                    .filter(|&j| j < self.obs.len() && j != i)
                else {
                    continue;
                };
                if !self.obs[j].is_finite() {
                    continue;
                }
                let w = 1. / (1. + ((self.g.era[j] - g) / (30. + 0.18 * light)).powi(2));
                sum += w * (self.obs[j] - self.g.era[j]);
                mass += w;
            }
        }
        let bias = sum / mass;
        let mut edge = bias;
        for sign in [-1, 1] {
            for (k, w) in [0.45, 0.2, 0.08].into_iter().enumerate() {
                let Some(j) = i
                    .checked_add_signed(sign * (k as isize + 1))
                    .filter(|&j| j < self.obs.len())
                else {
                    break;
                };
                if self.obs[j].is_finite() {
                    edge += w * (self.obs[j] - self.g.era[j] - bias);
                    break;
                }
            }
        }
        [g + bias, g + edge, g + edge + 0.5 * (peer - g)].map(bound)
    }
}
fn bound(x: f64) -> f64 {
    x.clamp(0., 1500.)
}
struct Region<'a> {
    peers: Vec<(&'a Site, f64)>,
    bias: [f64; BINS],
}
impl<'a> Region<'a> {
    fn new(g: &Grid, sites: &'a [Site]) -> Self {
        let mut peers = vec![];
        for s in sites {
            let p = &s.g;
            if g.sid == p.sid || g.cell == p.cell {
                continue;
            }
            let h = ((g.lat - p.lat).to_radians() / 2.).sin().powi(2)
                + g.lat.to_radians().cos()
                    * p.lat.to_radians().cos()
                    * ((g.lon - p.lon).to_radians() / 2.).sin().powi(2);
            let km = 12742. * h.clamp(0., 1.).sqrt().asin();
            if (25.0..=500.).contains(&km) {
                peers.push((s, 1. / (1. + (km / 120.).powi(2))));
            }
        }
        peers.sort_by(|a, b| b.1.total_cmp(&a.1));
        peers.truncate(8);
        let bias = std::array::from_fn(|b| {
            let mut delta = 0.;
            let mut n = 0.5;
            for (p, w) in &peers {
                if let Some(x) = p.bias[b] {
                    delta += x * w;
                    n += w;
                }
            }
            delta / n
        });
        Self { peers, bias }
    }
    fn estimate(&self, g: &Grid, i: usize) -> (f64, f64, i32) {
        let (e, l) = (g.era[i], g.light[i]);
        if l == 0. {
            return (0., 0., 0);
        }
        let mut sum = 0.;
        let mut weight = 0.;
        let mut n = 0;
        for &(s, w) in &self.peers {
            let p = &s.g;
            let Some(j) = (g.lo + i + g.west).checked_sub(p.lo + p.west) else {
                continue;
            };
            if j >= s.obs.len() || !s.obs[j].is_finite() || p.light[j] < 30. {
                continue;
            }
            sum += w * ((s.obs[j] - p.era[j]) / p.light[j].max(80.)).clamp(-1., 1.);
            weight += w;
            n += 1;
        }
        let live = 0.45 * sum / (weight + 0.6);
        let old = self.bias[class(e, l)];
        (
            bound(e + l * live),
            bound(e + l * (live + old * (1. - 0.45 * weight / (weight + 0.6)))),
            n,
        )
    }
}

fn predict(site: &Site, sites: &[Site]) -> Result<()> {
    let g = &site.g;
    let region = Region::new(g, sites);
    let mut l4 = vec![];
    let mut l5 = vec![];
    let mut peers = vec![];
    for i in 0..g.era.len() {
        let (a, b, n) = region.estimate(g, i);
        l4.push(a);
        l5.push(b);
        peers.push(n);
    }
    let df = read(format!("blocks/{}.parquet", g.sid))?;
    let mut rows = vec![];
    let mut width = vec![];
    let mut l1 = vec![];
    let mut l2 = vec![];
    let mut l3 = vec![];
    for k in 0..df.height() {
        let a = integer(&df, "a", k)?;
        let b = integer(&df, "b", k)?;
        for t in a..b {
            let i = t as usize - g.lo;
            ensure!(site.q[i] == 0 && site.raw[i].is_nan());
            let [u, v, w] = site.local(i, l4[i]);
            rows.push(t);
            width.push(b - a);
            l1.push(u);
            l2.push(v);
            l3.push(w);
        }
    }
    save(
        format!("pred/{}.parquet", g.sid),
        df!("sid"=>vec![g.sid as i32;rows.len()],"t"=>rows,"width"=>width,"l1"=>l1,"l2"=>l2,"l3"=>l3)?,
    )?;
    save(
        format!("external/{}.parquet", g.sid),
        df!("sid"=>vec![g.sid as i32;l4.len()],"t"=>(g.lo as i32..(g.lo+l4.len()) as i32).collect::<Vec<_>>(),"l0"=>g.era.clone(),"light"=>g.light.clone(),"l4"=>l4,"l5"=>l5,"peers"=>peers)?,
    )
}
fn fill(g: &Grid, site: Option<&Site>, sites: &[Site], policy: &[usize]) -> Result<()> {
    let region = Region::new(g, sites);
    let span = if let Some(s) = site {
        s.q.iter().position(|&q| q > 0).context("start")?
            ..s.q.iter().rposition(|&q| q > 0).context("stop")? + 1
    } else {
        0..g.era.len()
    };
    let mut watts = vec![];
    let mut method = vec![];
    let mut grades = vec![];
    let mut flags = vec![];
    let mut light = vec![];
    for i in span.clone() {
        let (v, m, q, f) = if let Some(s) = site {
            if s.q[i] > 0 {
                (s.raw[i], 6, s.q[i], s.flags[i])
            } else {
                let m = policy[0];
                let x = if m == 0 {
                    g.era[i]
                } else {
                    s.local(i, region.estimate(g, i).0)[m - 1]
                };
                (x, m, 0, s.flags[i])
            }
        } else {
            let m = policy[1];
            let x = match m {
                0 => g.era[i],
                4 => region.estimate(g, i).0,
                5 => region.estimate(g, i).1,
                _ => unreachable!(),
            };
            (x, m, 0, 0)
        };
        ensure!((0.0..=1500.).contains(&v));
        watts.push(v);
        method.push(m as i32);
        grades.push(q);
        flags.push(f);
        light.push(g.light[i] > 0.);
    }
    save(
        format!("filled/{}.parquet", g.sid),
        df!("sid"=>vec![g.sid as i32;span.len()],"t"=>span.map(|i|(g.lo+i) as i32).collect::<Vec<_>>(),"watts"=>watts,"method"=>method,"q"=>grades,"flags"=>flags,"daylight"=>light)?,
    )
}
fn main() -> Result<()> {
    let mode = std::env::args().nth(1).context("stage")?;
    if mode == "grid" {
        let cells = fs::read_to_string("era/cells")?;
        ensure!(cells.lines().count() == 404);
        fs::create_dir("grid")?;
        return cells
            .par_lines()
            .try_for_each(|p| pack(&p.replace(' ', "_")));
    }
    let r = read("stations.parquet")?;
    let ids = r
        .column("r_first")?
        .i32()?
        .iter()
        .enumerate()
        .filter_map(|(i, x)| x.map(|_| i))
        .collect::<Vec<_>>();
    ensure!(r.height() == 534 && ids.len() == 36);
    if mode == "mask" {
        for x in ["key", "masked", "blocks"] {
            fs::create_dir(x)?;
        }
        return ids.par_iter().try_for_each(|&i| mask(&r, i));
    }
    let sites = ids
        .par_iter()
        .map(|&i| Site::load(&r, i, mode == "fill"))
        .collect::<Result<Vec<_>>>()?;
    match mode.as_str() {
        "predict" => {
            fs::create_dir("pred")?;
            fs::create_dir("external")?;
            sites.par_iter().try_for_each(|s| predict(s, &sites))
        }
        "fill" => {
            let p = fs::read_to_string("reports/policy.txt")?
                .split_whitespace()
                .map(str::parse)
                .collect::<std::result::Result<Vec<usize>, _>>()?;
            ensure!(matches!(p.as_slice(), [0..=3, 0 | 4 | 5]));
            fs::create_dir("filled")?;
            sites
                .par_iter()
                .try_for_each(|s| fill(&s.g, Some(s), &sites, &p))?;
            (0..r.height())
                .into_par_iter()
                .filter(|i| ids.binary_search(i).is_err())
                .try_for_each(|i| fill(&Grid::load(&r, i)?, None, &sites, &p))
        }
        _ => anyhow::bail!("stage"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn interval_ends() {
        assert_eq!(jan(1996), FIRST);
        assert_eq!(jan(2022), END);
        assert_eq!(offset(FIRST, 8), 9);
        assert_eq!(offset(END - 1, 9), END - FIRST + 9);
        assert_eq!(jan(2001) - jan(2000), 8784);
        let leap = jan(2000) + 59 * 24;
        assert_eq!(offset(leap, 9), offset(leap + 1, 8));
        assert_eq!(offset(leap, 8) - offset(leap - 1, 8), 1);
    }
    #[test]
    fn partial_days_are_eligible() {
        let lo = jan(2000);
        let obs = (0..8784)
            .map(|i| (8..17).contains(&(i % 24)))
            .collect::<Vec<_>>();
        let gaps = blocks("test", lo, obs.clone(), 2000..2001);
        assert_eq!(gaps.len(), 7);
        assert!(gaps.iter().all(|g| g.start > lo
            && g.end < jan(2001)
            && obs[g.start - lo..g.end - lo].contains(&true)));
        assert!(
            gaps.windows(2)
                .all(|x| (x[0].end - 1) / 24 < x[1].start / 24)
        );
    }
    #[test]
    fn visible_only_faults() {
        assert_eq!(flag(&[NAN; 24], &[300.; 24]), 0);
        assert_eq!(flag(&[0.; 24], &[300.; 24]), 8);
        assert_eq!(flag(&[0.; 24], &[0.; 24]), 0);
        assert_eq!(flag(&[200., 1400.], &[0., 600.]), 6);
        assert_eq!(flag(&[600.; 24], &[900.; 24]), 1);
    }
    fn grid(sid: usize, west: usize) -> Grid {
        Grid {
            sid,
            lo: FIRST,
            west,
            cell: sid.to_string(),
            lat: 45. + sid as f64,
            lon: -115.,
            era: vec![200.; 3],
            light: vec![300., 300., 0.],
        }
    }
    #[test]
    fn exclude_self_and_align_utc() {
        let donor = Site {
            g: grid(1, 9),
            raw: vec![],
            q: vec![],
            obs: vec![400., NAN, NAN],
            flags: vec![],
            bias: [None; BINS],
        };
        let sites = [donor];
        let g = grid(0, 8);
        let region = Region::new(&g, &sites);
        assert!(Region::new(&sites[0].g, &sites).peers.is_empty());
        assert_eq!(region.estimate(&g, 0), (200., 200., 0));
        let (a, b, n) = region.estimate(&g, 1);
        assert!(a > 200. && b == a && n == 1);
        assert_eq!(region.estimate(&g, 2), (0., 0., 0));
    }
}
