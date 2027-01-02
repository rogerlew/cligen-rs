//! SNOTEL development baselines. Inputs contain no answer keys.
use super::*;
use chrono::{Datelike, Days};
use std::ops::Range;
#[path = "experiment.rs"]
mod experiment;
use experiment::Experiment;

const END: usize = 368184; // First excluded local hour, 2022-01-01.
const DAY: usize = 24;

struct Site {
    lat: f64,
    lon: f64,
    offset: i32,
    span: Range<usize>,
    gauge: Vec<f64>,
    daily: Vec<f64>,
    normal: [f64; 12],
}
impl Site {
    fn gauge(&self, t: usize) -> Option<f64> {
        self.gauge
            .get(t.checked_sub(self.span.start)?)
            .copied()
            .filter(|v| v.is_finite())
    }
    fn daily(&self, t: usize) -> Option<f64> {
        self.daily
            .get((t / DAY).checked_sub(self.span.start.div_ceil(DAY))?)
            .copied()
            .filter(|v| v.is_finite())
    }
}

fn frame(path: &str) -> Result<DataFrame> {
    Ok(ParquetReader::new(File::open(path)?).finish()?)
}
fn index(df: &DataFrame, name: &str, i: usize) -> Result<usize> {
    Ok(df
        .column(name)?
        .i32()?
        .get(i)
        .context("missing index")?
        .try_into()?)
}
fn series(df: DataFrame, sites: &mut [Site], hourly: bool) -> Result<()> {
    let sid = df.column("sid")?.i32()?;
    let ts = df.column("t")?.i32()?;
    let (field, step) = if hourly {
        ("gauge_mm", 1)
    } else {
        ("daily_mm", DAY)
    };
    let values = df.column(field)?.f64()?;
    let mut rows = sid.iter().zip(ts.iter()).zip(values.iter());
    for (i, site) in sites.iter_mut().enumerate() {
        let out = if hourly {
            &mut site.gauge
        } else {
            &mut site.daily
        };
        for t in site.span.start.div_ceil(step)..site.span.end / step {
            let ((station, hour), x) = rows.next().context("truncated panel")?;
            ensure!(
                station == Some(i as i32) && hour == Some((t * step) as i32),
                "calendar {field} {i} {t}"
            );
            ensure!(x.is_none_or(|x| x.is_finite() && x >= 0.));
            out.push(x.unwrap_or(f64::NAN));
        }
    }
    ensure!(rows.next().is_none());
    Ok(())
}

fn sites(months: &[usize], validation: bool) -> Result<Vec<Site>> {
    let df = frame("sites.parquet")?;
    let mut sites = vec![];
    for i in 0..df.height() {
        let coord = |name: &str| df.column(name)?.f64()?.get(i).context("coordinate");
        let span = index(&df, "lo", i)?..index(&df, "stop", i)?;
        ensure!(index(&df, "sid", i)? == i && span.end <= months.len() * DAY && !span.is_empty());
        sites.push(Site {
            lat: coord("lat")?,
            lon: coord("lon")?,
            offset: df.column("utc_offset")?.i32()?.get(i).context("offset")?,
            span,
            gauge: vec![],
            daily: vec![],
            normal: [0.; 12],
        });
    }
    series(frame("days.parquet")?, &mut sites, false)?;
    series(frame("hours.parquet")?, &mut sites, true)?;
    if validation {
        return Ok(sites);
    }
    for site in &mut sites {
        let mut n = [0; 12];
        for (i, &x) in site.daily.iter().enumerate().filter(|(_, x)| x.is_finite()) {
            let m = months[site.span.start.div_ceil(DAY) + i];
            site.normal[m] += x;
            n[m] += 1;
        }
        for (v, k) in site.normal.iter_mut().zip(n) {
            ensure!(k >= 30, "insufficient monthly observations");
            *v /= k as f64;
        }
    }
    Ok(sites)
}

fn peers(sites: &[Site], i: usize, reserved: &[bool]) -> Vec<(usize, f64)> {
    let a = &sites[i];
    let mut near = Vec::new();
    for (j, b) in sites.iter().enumerate() {
        if reserved[j] || a.offset != b.offset || i == j {
            continue;
        }
        let h = ((a.lat - b.lat).to_radians() / 2.).sin().powi(2)
            + a.lat.to_radians().cos()
                * b.lat.to_radians().cos()
                * ((a.lon - b.lon).to_radians() / 2.).sin().powi(2);
        let km = 12742. * h.sqrt().asin();
        if (1.0..=200.).contains(&km) {
            near.push((j, 1. / km.powi(2)))
        }
    }
    near.sort_by(|a, b| b.1.total_cmp(&a.1));
    near.truncate(8);
    near
}

// A complete, nondecreasing gauge day may inform timing. Scale to the
// donor's daily amount. Never sum positive rebounds or span a reset.
fn shape(site: &Site, t: usize, reset: bool) -> Option<[f64; DAY]> {
    if reset {
        return None;
    }
    let mut last = site.gauge(t)?;
    let mut delta = [0.; DAY];
    for (h, x) in delta.iter_mut().enumerate() {
        let next = site.gauge(t + h + 1)?;
        if next < last {
            return None;
        }
        *x = next - last;
        last = next;
    }
    let total = delta.iter().sum::<f64>();
    (total > 0.).then(|| delta.map(|v| v / total))
}

struct Profile {
    amount: f64,
    wet_share: f64,
    weights: [f64; DAY],
    donors: i32,
    timed: i32,
}
fn profile(sites: &[Site], near: &[(usize, f64)], t: usize, normal: f64, reset: bool) -> Profile {
    let mut p = Profile {
        amount: 0.,
        wet_share: 0.,
        weights: [0.; DAY],
        donors: 0,
        timed: 0,
    };
    let mut den = 0.;
    for &(i, w) in near {
        let Some(mm) = sites[i].daily(t) else {
            continue;
        };
        p.donors += 1;
        den += w;
        p.amount += mm * w;
        if mm >= 0.254 - 1e-8 {
            p.wet_share += w;
        }
        if mm > 0.
            && let Some(s) = shape(&sites[i], t, reset)
        {
            p.timed += 1;
            for (v, x) in p.weights.iter_mut().zip(s) {
                *v += w * mm * x;
            }
        }
    }
    p.amount = if den > 0. { p.amount / den } else { normal };
    if den > 0. {
        p.wet_share /= den;
    }
    normalize(&mut p.weights, 1.);
    p
}
fn normalize(xs: &mut [f64], total: f64) {
    let sum = xs.iter().sum::<f64>();
    if sum > 0. {
        for x in xs {
            *x *= total / sum
        }
    } else {
        xs.fill(total / xs.len() as f64)
    }
}

// The entire first guard day is hidden, including its opening state.
// Reconstruct that boundary with the preceding visible day, if available.
fn budget(left: Option<f64>, right: Option<f64>) -> Option<f64> {
    let delta = right? - left?;
    // Unit conversion and decimal subtraction can leave a dry budget
    // a few ulps on either side of zero.
    (delta >= -1e-7).then_some(if delta.abs() <= 1e-7 { 0. } else { delta })
}

#[derive(Default)]
struct Output {
    block: Vec<i32>,
    t: Vec<i32>,
    donors: Vec<i32>,
    timed: Vec<i32>,
    bounded: Vec<bool>,
    flat: Vec<bool>,
    fallback: Vec<bool>,
    gauge: [Vec<Option<f64>>; 3],
    rain: [Vec<f64>; 3],
}
fn bridge(first: f64, last: f64, weights: &[f64]) -> Vec<f64> {
    let mut increments = weights.to_vec();
    normalize(&mut increments, last - first);
    let mut value = first;
    increments
        .into_iter()
        .map(|v| {
            value += v;
            value.max(0.)
        })
        .collect()
}
fn gauge_path(
    site: &Site,
    a: usize,
    r: &Range<usize>,
    kind: &str,
    rain: &[f64],
    left: Option<f64>,
    right: Option<f64>,
) -> Result<Vec<f64>> {
    let mut states = vec![0.; rain.len()];
    if kind == "outage" {
        let mut level = match left {
            Some(v) => v,
            None => right.context("no gauge boundary")? - rain.iter().sum::<f64>(),
        };
        for (state, &mm) in states.iter_mut().zip(rain) {
            *state = level.max(0.);
            level += mm;
        }
    } else if kind == "october" {
        let mut level = site.gauge(a).context("September state")?;
        for h in 1..DAY {
            level += rain[h - 1];
            states[h] = level;
        }
        let last = site.gauge(a + 48).context("October state")?;
        states[25..].copy_from_slice(&bridge(0., last, &rain[24..])[..23]);
    } else {
        let (lo, hi) = (r.start - a, r.end - a);
        let g = bridge(
            site.gauge(r.start - 1).context("left")?,
            site.gauge(r.end).context("right")?,
            &rain[lo - 1..hi],
        );
        states[lo..hi].copy_from_slice(&g[..hi - lo]);
    }
    Ok(states)
}

struct Panel {
    sites: Vec<Site>,
    peers: Vec<Vec<(usize, f64)>>,
    months: Vec<usize>,
    resets: Vec<bool>,
}
impl Panel {
    fn predict(
        &self,
        cases: &DataFrame,
        i: usize,
        out: &mut Output,
        extra: Option<&Experiment>,
    ) -> Result<()> {
        let get = |key| index(cases, key, i);
        let sid = get("sid")?;
        let site = &self.sites[sid];
        let kind = cases.column("kind")?.str()?.get(i).context("kind")?;
        let core = get("core_start")?..get("core_end")?;
        let gauge = get("gauge_start")?..get("gauge_end")?;
        let a = get("mask_start")?;
        let b = get("mask_end")?;
        let outage = kind == "outage";
        ensure!(
            a >= site.span.start
                && b < site.span.end
                && a <= core.start
                && core.end <= b
                && a % 24 == 0
                && b % 24 == 0
        );
        ensure!(gauge.clone().all(|t| site.gauge(t).is_none()));
        let mut profiles = vec![];
        let mut peer = vec![];
        for t in (a..b).step_by(DAY) {
            let p = profile(
                &self.sites,
                &self.peers[sid],
                t,
                site.normal[self.months[t / DAY]],
                self.resets[t / DAY],
            );
            let daily = site.daily(t);
            ensure!(daily.is_none() == outage);
            peer.push(daily.unwrap_or(p.amount));
            profiles.push(p);
        }
        let (left, right) = if outage {
            ensure!(
                !self.resets[a / DAY - 1..b / DAY].contains(&true),
                "reset inside outage"
            );
            (
                site.gauge(a - DAY)
                    .zip(site.daily(a - DAY))
                    .map(|(x, y)| x + y),
                site.gauge(b),
            )
        } else {
            (None, None)
        };
        let total = budget(left, right);
        let flat = total.is_some_and(|x| x > 0.) && peer.iter().sum::<f64>() == 0.;
        let (paths, fallback) = if let Some(exp) = extra {
            exp.predict(self, sid, a, &profiles, total)
        } else {
            let mut uniform = peer.clone();
            let mut constrained = peer.clone();
            if let Some(mm) = total {
                uniform.fill(mm / profiles.len() as f64);
                normalize(&mut constrained, mm);
            } else if outage {
                for (k, x) in uniform.iter_mut().enumerate() {
                    *x = site.normal[self.months[a / DAY + k]]
                }
            }
            let mut paths = Vec::with_capacity(3);
            for (model, days) in [uniform, peer, constrained].into_iter().enumerate() {
                let mut rain = Vec::with_capacity(b - a);
                for (p, amount) in profiles.iter().zip(days) {
                    rain.extend(if model == 0 {
                        [amount / 24.; 24]
                    } else {
                        p.weights.map(|x| x * amount)
                    });
                }
                paths.push(rain);
            }
            (paths, false)
        };
        for (model, rain) in paths.into_iter().enumerate() {
            if (extra.is_some() || model != 1)
                && let Some(mm) = total
            {
                ensure!((rain.iter().sum::<f64>() - mm).abs() < 1e-7, "budget");
            }
            let states = gauge_path(site, a, &gauge, kind, &rain, left, right)?;
            for t in core.clone() {
                out.gauge[model].push(gauge.contains(&t).then_some(states[t - a]));
                out.rain[model].push(rain[t - a]);
            }
        }
        let block = get("block")? as i32;
        for t in core {
            let p = &profiles[(t - a) / DAY];
            out.block.push(block);
            out.t.push(t as i32);
            out.donors.push(p.donors);
            out.timed.push(p.timed);
            out.bounded.push(total.is_some());
            out.flat.push(flat);
            out.fallback.push(fallback);
        }
        Ok(())
    }
}
fn calendar(end: usize) -> (Vec<usize>, Vec<bool>) {
    let start = NaiveDate::from_ymd_opt(1980, 1, 1).unwrap();
    (0..end / DAY)
        .map(|d| {
            let date = start + Days::new(d as u64);
            (
                date.month0() as usize,
                (date.month(), date.day()) == (9, 30),
            )
        })
        .unzip()
}
#[derive(Clone, Copy, PartialEq)]
pub enum Suite {
    Baselines,
    Experiments,
    P6,
    P7,
    Prism,
    Validation,
}
pub fn run(suite: Suite) -> Result<()> {
    let validation = suite == Suite::Validation;
    let (months, resets) = calendar(if validation {
        rain_grid::VALIDATION_END
    } else {
        END
    });
    let sites = sites(&months, validation)?;
    let mut reserved = vec![false; sites.len()];
    if validation {
        let df = frame("sites.parquet")?;
        let flags = df.column("reserved_site")?.bool()?;
        ensure!(flags.null_count() == 0 && flags.len() == 652);
        reserved = flags.iter().flatten().collect();
        ensure!(reserved.iter().filter(|&&r| r).count() == 118);
    }
    let peers = (0..sites.len())
        .map(|i| peers(&sites, i, &reserved))
        .collect();
    let panel = Panel {
        sites,
        peers,
        months,
        resets,
    };
    let cases = frame("cases.parquet")?;
    let extra = (suite != Suite::Baselines)
        .then(|| Experiment::new(&panel, suite))
        .transpose()?;
    fs::create_dir("pred")?;
    (0..cases.height())
        .into_par_iter()
        .chunks(2048)
        .enumerate()
        .try_for_each(|(part, idx)| -> Result<()> {
            let mut o = Output::default();
            for i in idx {
                panel
                    .predict(&cases, i, &mut o, extra.as_ref())
                    .with_context(|| format!("case {i}"))?;
            }
            let [g0, g1, g2] = o.gauge;
            let [p0, p1, p2] = o.rain;
            let mut df = if validation {
        df!("block"=>o.block,"t"=>o.t,"donors"=>o.donors,"timed"=>o.timed,"bounded"=>o.bounded,"fallback"=>o.fallback,"g7"=>g0,"g8"=>g1,"p7"=>p0,"p8"=>p1)?
        }else if suite == Suite::Prism {
                df!("block"=>o.block,"t"=>o.t,"g8"=>g0,"g9"=>g1,"g10"=>g2,
                    "p8"=>p0,"p9"=>p1,"p10"=>p2)?
            } else if suite == Suite::P7 {
                df!("block"=>o.block,"t"=>o.t,"g7"=>g0,"p7"=>p0)?
            } else if suite == Suite::P6 {
                df!("block"=>o.block,"t"=>o.t,"g6"=>g0,"p6"=>p0)?
            } else if suite == Suite::Experiments {
                df!("block"=>o.block,"t"=>o.t,"g3"=>g0,"g4"=>g1,"g5"=>g2,
                    "p3"=>p0,"p4"=>p1,"p5"=>p2)?
            } else {
                df!("block"=>o.block,"t"=>o.t,"donors"=>o.donors,"timed"=>o.timed,
            "bounded"=>o.bounded,"flat"=>o.flat,
            "g0"=>g0,"g1"=>g1,"g2"=>g2,"p0"=>p0,"p1"=>p1,"p2"=>p2)?
            };
            ParquetWriter::new(File::create(format!("pred/{part:03}.parquet"))?)
                .set_parallel(false)
                .finish(&mut df)?;
            Ok(())
        })?;
    println!(
        "predicted {} blocks on {} workers",
        cases.height(),
        rayon::current_num_threads()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bracket_conserves() {
        assert_eq!(budget(Some(10.), Some(9.)), None);
        assert_eq!(budget(Some(10.), Some(10. + 1e-12)), Some(0.));
        assert_eq!(budget(Some(10.), Some(10. - 1e-12)), Some(0.));
        assert_eq!(budget(None, Some(1.)), None);
        assert_eq!(budget(Some(8.), Some(11.)), Some(3.));
        let mut a = [0., 0., 0.];
        normalize(&mut a, 3.);
        assert_eq!(a, [1., 1., 1.]);
        assert_eq!(bridge(4., 10., &[0., 1., 2.]), [4., 6., 10.]);
        assert_eq!(bridge(6., 4., &[0., 0.]), [5., 4.]);
    }
    #[test]
    fn dates_and_reset() {
        let (m, r) = calendar(END);
        assert_eq!(m.len() * DAY, END);
        assert_eq!(m[14610 + 59], 1);
        assert_eq!(m[14610 + 60], 2);
        assert_eq!(r.iter().filter(|&&x| x).count(), 42);
        assert_eq!(m.last(), Some(&11));
        let mut s = Site {
            lat: 0.,
            lon: 0.,
            offset: -8,
            span: 0..49,
            gauge: vec![12.; 49],
            daily: vec![1., 2.],
            normal: [0.; 12],
        };
        s.gauge[48] = 2.;
        let states = gauge_path(&s, 0, &(1..48), "october", &[1.; 48], None, None).unwrap();
        assert_eq!(states[23], 35.);
        assert_eq!(states[24], 0.);
        assert!((states[36] - 1.).abs() < 1e-10);
        assert!(s.gauge(49).is_none());
        assert!(s.daily(48).is_none());
        s.gauge[24] = 14.;
        assert!(shape(&s, 0, true).is_none());
        assert_eq!(shape(&s, 0, false).unwrap()[23], 1.);
        s.gauge[3] = 11.;
        assert!(shape(&s, 0, false).is_none());
    }
}
