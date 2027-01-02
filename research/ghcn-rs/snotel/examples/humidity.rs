//! SNOTEL moisture reconstruction. All hours use the S8 local standard clock.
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

#[path = "humidity/validation.rs"]
mod validation;
const FULL: usize = 403248;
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
fn grid() -> Result<()> {
    fs::create_dir("grid")?;
    let cells = fs::read_to_string("era/cells")?;
    ensure!(cells.lines().count() == 404);
    cells.par_lines().try_for_each(|cell|->Result<()>{
   let key=cell.replace(' ',"_");
   let mut bytes=Vec::new();
   for y in 1996..=2021 {
       let data=fs::read(format!("era/dew_point_2m_year_{y}/{key}"))?;
       ensure!(data.len()==4*(jan(y+1)-jan(y)));
       bytes.extend(data);
   }
   let tail=fs::read(format!("era/dew_point_2m_chunk_904/{key}"))?;
   ensure!(tail.len()==504*4);
   bytes.extend_from_slice(&tail[216*4..225*4]);
   let values=bytes.chunks_exact(4).map(|b|f32::from_le_bytes(b.try_into().unwrap())).collect::<Vec<_>>();
   ensure!(values.len()==END-FIRST+9&&values.iter().all(|v|(-120.0..65.).contains(v)));
   let path=format!("grid/{key}.parquet");
   save(&path,df!("dew"=>values)?)?;
   let receipt=json!({"source":"Copernicus ERA5 via Open-Meteo","cell":key,"variable":"dew_point_2m",
       "first_utc":"1996-01-01T00:00Z","hours":END-FIRST+9,"shift":0,"units":"degC",
       "raw_sha256":format!("{:x}",Sha256::digest(&bytes)),"sha256":digest(&path)?});
   fs::write(format!("grid/{key}.json"),serde_json::to_vec(&receipt)?)?;
   Ok(())
 })
}
fn rank(id: &str, n: usize) -> usize {
    let hash = Sha256::digest(format!("sntl-moisture-v1/{id}/{n}"));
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
fn mask(r: &DataFrame, sid: usize, validation: bool) -> Result<()> {
    let src = read(format!("source/sid={sid}/data_0.parquet"))?;
    let lo = integer(r, "first_t", sid)? as usize;
    let mut visible = vec![false; integer(r, "stop_t", sid)? as usize - lo];
    let t = src.column("t")?.i32()?;
    let rh = src.column("rh")?.f64()?;
    for (i, tick) in t.into_no_null_iter().enumerate() {
        visible[tick as usize - lo] = rh.get(i).is_some();
    }
    let years = if validation {
        validation::availability(r, sid, lo, &mut visible)?
    } else {
        1996..2022
    };
    let gaps = blocks(string(r, "id", sid)?, lo, visible, years);
    let mut hidden = vec![false; integer(r, "stop_t", sid)? as usize - lo];
    let mut a = vec![];
    let mut b = vec![];
    for g in gaps {
        hidden[g.start - lo..g.end - lo].fill(true);
        a.push(g.start as i32);
        b.push(g.end as i32);
    }
    let selected = BooleanChunked::from_iter_values(
        "held".into(),
        t.into_no_null_iter().map(|v| hidden[v as usize - lo]),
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
fn main() -> Result<()> {
    let mode = std::env::args().nth(1).context("mode")?;
    if mode.starts_with("validate-") {
        return validation::run(&mode);
    }
    if mode == "grid" {
        return grid();
    }
    let r = read("stations.parquet")?;
    ensure!(r.height() == 534);
    let starts = r.column("rh_first")?.i32()?;
    let active = (0..r.height())
        .filter(|&i| starts.get(i).is_some())
        .collect::<Vec<_>>();
    ensure!(active.len() == 47);
    match mode.as_str() {
        "mask" => {
            for d in ["blocks", "key", "masked"] {
                fs::create_dir(d)?;
            }
            active.par_iter().try_for_each(|&i| mask(&r, i, false))
        }
        "fill" => run(&r, &active, true),
        "predict" => run(&r, &active, false),
        _ => anyhow::bail!("unknown humidity stage"),
    }
}

#[path = "../../src/bin/humidity/physics.rs"]
mod physics;
use physics::{from_rh, humidity};
fn era(dir: &str, cell: &str, name: &str, column: &str, end: usize) -> Result<Vec<f64>> {
    let path = format!("{dir}/{cell}.parquet");
    let m: Value = serde_json::from_slice(&fs::read(format!("{dir}/{cell}.json"))?)?;
    ensure!(
        m["cell"] == cell
            && m["variable"] == name
            && m["first_utc"] == "1996-01-01T00:00Z"
            && m["shift"] == 0
            && m["units"] == "degC"
            && m["hours"] == end - FIRST + 9
            && m["sha256"] == digest(&path)?
    );
    let x = read(path)?
        .column(column)?
        .f32()?
        .into_no_null_iter()
        .map(f64::from)
        .collect::<Vec<_>>();
    ensure!(x.len() == end - FIRST + 9 && x.iter().all(|v| (-120.0..65.).contains(v)));
    Ok(x)
}
fn daily(r: &DataFrame) -> Result<Vec<Vec<f64>>> {
    let extended = r.height() == 693;
    let (count, sites) = if extended { (10958, 70) } else { (9498, 508) };
    let m: Value = serde_json::from_slice(&fs::read("prism/dew.json")?)?;
    ensure!(
        m["sha256"] == digest("prism/dew.parquet")?
            && m["units"] == "degC"
            && m["variable"] == "tdmean"
            && m["product"] == "AN91d"
            && m["end_utc"] == 12
            && m["days"] == count
            && m["stations"] == sites
    );
    let p = ParquetReader::new(File::open("prism/dew.parquet")?)
        .with_columns(Some(["id", "lat", "lon", "td"].map(String::from).to_vec()))
        .read_parallel(ParallelStrategy::None)
        .finish()?;
    let mut days = vec![vec![]; r.height()];
    let ids = p.column("id")?.str()?;
    let values = p.column("td")?.f64()?;
    let mut k = 0;
    let mut rows = (0..r.height())
        .map(|i| Ok((string(r, "id", i)?, i)))
        .collect::<Result<Vec<_>>>()?;
    rows.sort_unstable();
    for (_, sid) in rows {
        if extended && r.column("rh_first")?.i32()?.get(sid).is_none() {
            continue;
        }
        let v = &mut days[sid];
        if integer(r, "utc_offset", sid)? == -9 {
            continue;
        }
        let id = string(r, "id", sid)?;
        for name in ["lat", "lon"] {
            ensure!(p.column(name)?.f64()?.get(k) == r.column(name)?.f64()?.get(sid));
        }
        for _ in 0..count {
            ensure!(ids.get(k) == Some(id));
            v.push(values.get(k).context("tdmean")?);
            k += 1;
        }
    }
    ensure!(k == p.height());
    Ok(days)
}
fn moisture_index(utc: usize) -> (usize, usize) {
    // Noon UTC closes a PRISM day. The new interval carries tomorrow's label.
    let day = (utc + 12) / 24;
    (day - FIRST / 24, day * 24 - 12)
}
fn bounded(rh: f64) -> f64 {
    rh.clamp(0.5, 100.)
}
struct Weather {
    donor: bool,
    sid: usize,
    lo: usize,
    west: usize,
    lat: f64,
    lon: f64,
    z: f64,
    air: Vec<f64>,
    method: Vec<i32>,
    review: Vec<bool>,
    raw: Vec<f64>,
    direct: Vec<f64>,
    blend: Vec<f64>,
    rh: Vec<f64>,
    dew: Vec<f64>,
    qr: Vec<i32>,
    qd: Vec<i32>,
    source: Vec<i32>,
    local: Vec<f64>,
}
impl Weather {
    fn load(r: &DataFrame, sid: usize, days: &[f64], fill: bool) -> Result<Self> {
        ensure!(integer(r, "sid", sid)? == sid as i32);
        let lo = integer(r, "first_t", sid)? as usize;
        let stop = integer(r, "stop_t", sid)? as usize;
        let west = (-integer(r, "utc_offset", sid)?) as usize;
        let end = if r.height() == 693 { FULL } else { END };
        ensure!(
            lo >= FIRST
                && stop <= end
                && stop > lo
                && matches!(west, 8 | 9)
                && days.is_empty() == (west == 9)
        );
        let n = stop - lo;
        let cell = string(r, "cell", sid)?;
        let ta = era("airgrid", cell, "temperature_2m", "temp", end)?;
        let td = era("grid", cell, "dew_point_2m", "dew", end)?;
        let df = read(format!("temperature/sid={sid}/data_0.parquet"))?;
        ensure!(df.height() == n);
        let mut air = vec![NAN; n];
        let mut method = vec![0; n];
        let mut review = vec![false; n];
        for (k, t) in df.column("t")?.i32()?.into_no_null_iter().enumerate() {
            let i = t as usize - lo;
            ensure!(i < n && air[i].is_nan());
            air[i] = df.column("temp")?.f64()?.get(k).context("S8")?;
            method[i] = integer(&df, "method", k)?;
            review[i] = df.column("review")?.bool()?.get(k).context("S8 review")?;
        }
        let (mut raw, mut direct, mut blend) = (
            Vec::with_capacity(n),
            Vec::with_capacity(n),
            Vec::with_capacity(n),
        );
        let mut shift = 0.;
        for (i, &t) in air.iter().enumerate() {
            let utc = lo + i + west;
            let j = utc - FIRST;
            let r0 = humidity(ta[j], td[j]);
            if !days.is_empty() && (i == 0 || utc % 24 == 12) {
                let (k, start) = moisture_index(utc);
                shift = if start >= FIRST && start + 24 <= FIRST + td.len() {
                    let avg = td[start - FIRST..start - FIRST + 24].iter().sum::<f64>() / 24.;
                    (days[k] - avg).clamp(-8., 8.)
                } else {
                    0.
                };
            }
            raw.push(bounded(r0));
            direct.push(bounded(humidity(t, td[j])));
            blend.push(bounded(humidity(
                t,
                0.65 * (td[j] + shift) + 0.35 * from_rh(t, r0),
            )));
        }
        let coord = |k: &str| r.column(k)?.f64()?.get(sid).context("coordinate");
        let mut s = Self {
            donor: end == END || r.column("donor")?.bool()?.get(sid).context("donor")?,
            sid,
            lo,
            west,
            lat: coord("lat")?,
            lon: coord("lon")?,
            z: coord("elevation_m")?,
            air,
            method,
            review,
            raw,
            direct,
            blend,
            rh: vec![NAN; n],
            dew: vec![NAN; n],
            source: vec![0; n],
            qr: vec![0; n],
            qd: vec![0; n],
            local: vec![],
        };
        if r.column("rh_first")?.i32()?.get(sid).is_some() {
            let obs = read(if fill {
                format!("source/sid={sid}/data_0.parquet")
            } else {
                format!("masked/{sid}.parquet")
            })?;
            for (k, t) in obs.column("t")?.i32()?.into_no_null_iter().enumerate() {
                let i = t as usize - lo;
                ensure!(i < n && s.qr[i] == 0 && s.qd[i] == 0);
                s.rh[i] = obs.column("rh")?.f64()?.get(k).unwrap_or(NAN);
                s.dew[i] = obs.column("dew")?.f64()?.get(k).unwrap_or(NAN);
                s.qr[i] = integer(&obs, "qr", k)?;
                s.qd[i] = integer(&obs, "qd", k)?;
                s.source[i] = integer(&obs, "source", k)?;
                ensure!(
                    s.rh[i].is_finite() == (s.qr[i] > 0) && s.dew[i].is_finite() == (s.qd[i] > 0)
                );
            }
        }
        s.calibrate();
        Ok(s)
    }
    fn calibrate(&mut self) {
        let mut bins = [(0., 0.); 288];
        let (mut sum, mut n) = (0., 0.);
        let bin = |i| {
            let h = self.lo + i;
            (NaiveDate::from_ymd_opt(1980, 1, 1).unwrap() + Days::new((h / 24) as u64)).month0()
                as usize
                * 24
                + h % 24
        };
        for (i, &rh) in self
            .rh
            .iter()
            .take(END.saturating_sub(self.lo))
            .enumerate()
            .filter(|(_, v)| **v > 0.)
        {
            let e = (rh - self.blend[i]).clamp(-40., 40.);
            let b = &mut bins[bin(i)];
            b.0 += e;
            b.1 += 1.;
            sum += e;
            n += 1.;
        }
        let prior = sum / (n + 168.);
        self.local = self
            .blend
            .iter()
            .enumerate()
            .map(|(i, v)| {
                let (sum, n) = bins[bin(i)];
                bounded(*v + (sum + 16. * prior) / (n + 16.))
            })
            .collect();
    }
    fn neighbors<'a>(&self, sites: &'a [Self]) -> Vec<(&'a Self, f64)> {
        let mut out = vec![];
        for p in sites
            .iter()
            .filter(|p| p.donor && p.sid != self.sid && p.west == self.west)
        {
            let h = ((self.lat - p.lat).to_radians() / 2.).sin().powi(2)
                + self.lat.to_radians().cos()
                    * p.lat.to_radians().cos()
                    * ((self.lon - p.lon).to_radians() / 2.).sin().powi(2);
            let km = 12742. * h.sqrt().asin();
            if (1.0..=300.).contains(&km) {
                out.push((
                    p,
                    1. / (0.1 + (km / 100.).powi(2) + ((self.z - p.z) / 800.).powi(2)),
                ));
            }
        }
        out.sort_by(|a, b| b.1.total_cmp(&a.1));
        out.truncate(8);
        out
    }
}

fn peer(t: usize, peers: &[(&Weather, f64)]) -> f64 {
    let (mut sum, mut weight) = (0., 0.);
    for &(p, w) in peers {
        if let Some(i) = t.checked_sub(p.lo)
            && let Some(r) = p.rh.get(i)
            && *r > 0.
        {
            sum += w * (r - p.local[i]).clamp(-35., 35.);
            weight += w;
        }
    }
    0.65 * sum / (weight + 0.5)
}
// Inverse-distance residual bridge. Decay to the background after twelve hours.
fn bridge(rh: &[f64], i: usize, background: impl Fn(usize) -> f64) -> f64 {
    let (mut sum, mut weight) = (0., 0.);
    for sign in [-1isize, 1] {
        for d in 1..=12 {
            let Some(k) = i.checked_add_signed(sign * d).filter(|k| *k < rh.len()) else {
                break;
            };
            if rh[k] > 0. {
                let w = 1. / d as f64;
                sum += w * (13. - d as f64) / 12. * (rh[k] - background(k)).clamp(-45., 45.);
                weight += w;
                break;
            }
        }
    }
    bounded(background(i) + if weight > 0. { sum / weight } else { 0. })
}
impl Weather {
    fn candidates(&self, i: usize, peers: &[(&Self, f64)]) -> [f64; 7] {
        let nearby = |j| peer(self.lo + j, peers);
        [
            self.raw[i],
            self.direct[i],
            self.blend[i],
            self.local[i],
            bridge(&self.rh, i, |j| self.local[j]),
            bridge(&self.rh, i, |j| bounded(self.local[j] + nearby(j))),
            bounded(self.blend[i] + nearby(i)),
        ]
    }
    fn predict(&self, sites: &[Self]) -> Result<()> {
        let gaps = read(format!("blocks/{}.parquet", self.sid))?;
        let peers = self.neighbors(sites);
        let mut ticks = vec![];
        let mut width = vec![];
        let mut columns: [Vec<f64>; 7] = std::array::from_fn(|_| vec![]);
        let mut temps = vec![];
        let mut methods = vec![];
        for k in 0..gaps.height() {
            let a = integer(&gaps, "a", k)?;
            let b = integer(&gaps, "b", k)?;
            for t in a..b {
                let i = t as usize - self.lo;
                ensure!(self.rh[i].is_nan() && self.dew[i].is_nan());
                let pred = self.candidates(i, &peers);
                ensure!(pred.iter().all(|v| (0.5..=100.).contains(v)));
                ticks.push(t);
                width.push(b - a);
                temps.push(self.air[i]);
                methods.push(self.method[i]);
                for (col, v) in columns.iter_mut().zip(pred) {
                    col.push(v);
                }
            }
        }
        let [r0, r1, r2, r3, r4, r5, r6] = columns;
        save(
            format!("pred/{}.parquet", self.sid),
            df!("sid"=>vec![self.sid as i32;ticks.len()],"t"=>ticks,"width"=>width,"temp"=>temps,
      "method"=>methods,"r0"=>r0,"r1"=>r1,"r2"=>r2,"r3"=>r3,"r4"=>r4,"r5"=>r5,"r6"=>r6)?,
        )
    }
}
fn run(r: &DataFrame, active: &[usize], fill: bool) -> Result<()> {
    let prism = daily(r)?;
    let sites = active
        .par_iter()
        .map(|&sid| Weather::load(r, sid, &prism[sid], fill))
        .collect::<Result<Vec<_>>>()?;
    if !fill {
        fs::create_dir("pred")?;
        return sites.par_iter().try_for_each(|s| s.predict(&sites));
    }
    fs::create_dir("filled")?;
    (0..r.height()).into_par_iter().try_for_each(|sid| {
        if let Some(site) = sites.iter().find(|s| s.sid == sid) {
            site.fill(r, &sites, true)
        } else {
            Weather::load(r, sid, &prism[sid], true)?.fill(r, &sites, false)
        }
    })
}

impl Weather {
    fn fill(&self, r: &DataFrame, sites: &[Self], observed_site: bool) -> Result<()> {
        let peers = self.neighbors(sites);
        let span = if observed_site {
            integer(r, "rh_first", self.sid)? as usize - self.lo
                ..integer(r, "rh_stop", self.sid)? as usize - self.lo
        } else {
            0..self.air.len()
        };
        ensure!(span.start < span.end && span.end <= self.air.len());
        if let Some(a) = r.column("td_first")?.i32()?.get(self.sid) {
            ensure!(
                a as usize == self.lo + span.start
                    && integer(r, "td_stop", self.sid)? as usize == self.lo + span.end
            );
        }
        let dew_supported = r.column("td_first")?.i32()?.get(self.sid).is_some();
        let mut rh = Vec::with_capacity(span.len());
        let mut dew = Vec::with_capacity(span.len());
        let mut flags = Vec::with_capacity(span.len());
        let mut route = Vec::with_capacity(span.len());
        let mut vapor = Vec::with_capacity(span.len());
        let mut vpd = Vec::with_capacity(span.len());
        for i in span.clone() {
            let (t, x, d) = (self.air[i], self.rh[i], self.dew[i]);
            let anchor = physics::anchor(t, x, d);
            let estimate = if anchor.is_finite() || d.is_finite() {
                anchor
            } else if observed_site && !self.review[i] {
                from_rh(t, self.candidates(i, &peers)[5])
            } else {
                from_rh(t, bounded(self.blend[i] + peer(self.lo + i, &peers)))
            };
            // Air is fixed by S8, including its internally filled hours.
            let state = physics::resolve([t, x, d], t, estimate, dew_supported);
            ensure!(
                state.t == t
                    && (0.0..=100.).contains(&state.rh)
                    && state.td.is_finite()
                    && (d == state.td || (d.is_nan() && state.td <= t))
                    && (x.is_nan() || x == state.rh)
                    && state.e > 0.
                    && state.vpd >= 0.
            );
            rh.push(state.rh);
            dew.push(state.td);
            vapor.push(state.e);
            vpd.push(state.vpd);
            flags.push(state.flags as i32 + i32::from(self.method[i] != 0));
            route.push(if x.is_finite() {
                self.source[i]
            } else if d.is_finite() {
                3
            } else if observed_site && self.review[i] {
                7
            } else if observed_site {
                5
            } else {
                6
            });
        }
        let ticks = span
            .clone()
            .map(|i| (self.lo + i) as i32)
            .collect::<Vec<_>>();
        save(
            format!("filled/{}.parquet", self.sid),
            df!("sid"=>vec![self.sid as i32;ticks.len()],"t"=>ticks,"temp"=>self.air[span.clone()].to_vec(),
     "air_method"=>self.method[span.clone()].to_vec(),"review"=>self.review[span.clone()].to_vec(),
     "rh"=>rh,"dew"=>dew,"vapor"=>vapor,"vpd"=>vpd,"route"=>route,
     "qr"=>self.qr[span.clone()].to_vec(),"qd"=>self.qd[span].to_vec(),"flags"=>flags)?,
        )
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn noon_and_offset_rollover() {
        assert_eq!(moisture_index(FIRST + 11), (0, FIRST - 12));
        assert_eq!(moisture_index(FIRST + 12), (1, FIRST + 12));
        assert_eq!(moisture_index(END + 8).0, 9497);
    }
    #[test]
    fn bridge_skips_zeros_and_decays() {
        let mut x = [NAN; 20];
        x[0] = 90.;
        x[2] = 0.;
        assert_eq!(bridge(&x, 1, |_| 60.), 90.);
        assert_eq!(bridge(&x, 13, |_| 60.), 60.);
        x[2] = 40.;
        assert_eq!(bridge(&x, 1, |_| 60.), 65.);
    }
    #[test]
    fn holdouts_are_anchored_and_respect_natural_gaps() {
        let mut x = vec![true; jan(2021) - jan(2020)];
        x[1400..2500].fill(false);
        let gaps = blocks("a", jan(2020), x.clone(), 1996..2022);
        assert_eq!(gaps.len(), 7);
        assert!(gaps.windows(2).all(|p| p[0].end < p[1].start));
        for g in gaps {
            assert!(
                x[g.start - jan(2020) - 1..=g.end - jan(2020)]
                    .iter()
                    .all(|b| *b)
            );
        }
    }
}
