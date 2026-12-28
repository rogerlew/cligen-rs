//! Join the frozen forecasts to masked development values only in this process.
use super::*;
#[derive(Clone, Copy)]
struct Label {
    w: i32,
    t: f64,
    rh: f64,
    td: f64,
    rain: f64,
}
type Cases = BTreeMap<usize, Label>;
fn labels(fx: &Path, obs: &Map<Obs>) -> Result<Map<Cases>> {
    let df = frame(
        &fx.join("private"),
        &pins(record!("truth.sha256"))?,
        "truth",
    )?;
    let mut all = Map::<Cases>::new();
    for i in 0..df.height() {
        let id = row_id(&df, i)?;
        let idx = df.column("idx")?.i32()?.get(i).context("idx")? as usize;
        let w = df.column("w")?.i32()?.get(i).context("w")?;
        let val = |s: &str| -> Result<f64> { Ok(df.column(s)?.f64()?.get(i).unwrap_or(f64::NAN)) };
        let l = Label {
            w,
            t: val("t")?,
            rh: val("rh")?,
            td: val("td")?,
            rain: val("rain")?,
        };
        let o = &obs[&id];
        ensure!(
            idx < N
                && o.t[idx].is_nan()
                && o.rh[idx].is_nan()
                && at(&o.td, idx).is_nan()
                && matches!(w, 1 | 6 | 24 | 168 | 720)
        );
        ensure!(all.entry(id).or_default().insert(idx, l).is_none());
    }
    for row in csv::Reader::from_reader(record!("cases.csv").as_bytes()).records() {
        let r = row?;
        let c = &all[&r[0]];
        let counts = [
            c.len(),
            c.values().filter(|l| l.t.is_finite()).count(),
            c.values().filter(|l| l.rh.is_finite()).count(),
            c.values().filter(|l| l.td.is_finite()).count(),
        ];
        for (i, count) in counts.into_iter().enumerate() {
            ensure!(count == r[i + 1].parse::<usize>()?);
        }
    }
    ensure!(all.len() == 47);
    Ok(all)
}
#[derive(Default)]
struct Errors {
    n: usize,
    bias: f64,
    abs: f64,
    sq: f64,
}
#[derive(Default)]
struct Report(BTreeMap<(String, &'static str), Errors>);
impl Report {
    fn add(&mut self, g: &str, m: &'static str, e: f64) {
        assert!(e.is_finite());
        let s = self.0.entry((g.into(), m)).or_default();
        s.n += 1;
        s.bias += e;
        s.abs += e.abs();
        s.sq += e * e;
    }
    fn emit(self, mask: &str, k: &str) {
        for ((g, m), s) in self.0 {
            let n = s.n as f64;
            println!(
                "{mask},{k},{g},{m},{},{:.9},{:.9},{:.9}",
                s.n,
                s.bias / n,
                s.abs / n,
                (s.sq / n).sqrt()
            );
        }
    }
}
fn conversion(cases: &Map<Cases>) {
    let mut a = Report::default();
    let mut b = Report::default();
    for (id, c) in cases {
        for l in c
            .values()
            .filter(|v| v.t.is_finite() && v.td.is_finite() && v.rh > 0.)
        {
            for g in ["all", id.as_str()] {
                a.add(g, "rh", humidity(l.t, l.td) - l.rh);
                b.add(g, "td", from_rh(l.t, l.rh) - l.td);
            }
        }
    }
    a.emit("A", "convert");
    b.emit("B", "convert");
}
fn signed(a: bool, b: bool) -> f64 {
    f64::from(u8::from(a)) - f64::from(u8::from(b))
}
fn metrics(rep: &mut Report, g: &str, p: &State, l: Label, mode: &str) {
    if l.t.is_finite() && mode == "D" {
        rep.add(g, "t", p.t - l.t);
    }
    if l.rh.is_finite() {
        rep.add(g, "rh", p.rh - l.rh);
        rep.add(g, "saturation", signed(p.rh >= 99., l.rh >= 99.));
        if l.rain > 0. {
            rep.add(g, "wet_rh", p.rh - l.rh);
        }
        if l.t.is_finite() {
            rep.add(g, "paired_rh", p.rh - l.rh);
            if l.t < 0. {
                rep.add(g, "freezing_rh", p.rh - l.rh);
            }
        }
    }
    if l.td.is_finite() {
        rep.add(g, "td", p.td - l.td);
        if l.t.is_finite() {
            rep.add(g, "vpd", p.vpd - (sat(l.t) - sat(l.td)).max(0.));
        }
        if l.rain > 0. {
            rep.add(g, "wet_td", p.td - l.td);
        }
    }
}
fn daily(x: &[f64], p: &[f64], start: usize) -> Option<[f64; 4]> {
    if x.is_empty() {
        return None;
    }
    let mut sum = 0.;
    let mut lo = f64::INFINITY;
    let mut hi = f64::NEG_INFINITY;
    for &v in &x[start..start + 24] {
        if !v.is_finite() {
            return None;
        }
        sum += v;
        lo = lo.min(v);
        hi = hi.max(v);
    }
    let mut a = 0.;
    let mut b = f64::INFINITY;
    let mut c = f64::NEG_INFINITY;
    for &v in &p[start..start + 24] {
        assert!(v.is_finite());
        a += v;
        b = b.min(v);
        c = c.max(v);
    }
    Some([(a - sum) / 24., b - lo, c - hi, c - b - (hi - lo)])
}
struct Forecasts {
    data: DataFrame,
}
impl Forecasts {
    fn state(&self, i: usize, idx: usize, k: usize) -> Result<State> {
        let df = &self.data;
        ensure!(
            df.column("method")?.i32()?.get(i) == Some(k as i32)
                && df.column("hour")?.i32()?.get(i) == Some((idx + FIRST) as i32)
        );
        let val = |key: &str| -> Result<f64> {
            df.column(key)?.f64()?.get(i).context("incomplete state")
        };
        let p = State {
            t: val("t")?,
            td: val("td")?,
            rh: val("rh")?,
            e: val("e")?,
            vpd: val("vpd")?,
            flags: df.column("flags")?.u32()?.get(i).context("origin")?,
        };
        ensure!(
            [p.t, p.td, p.rh, p.e, p.vpd].iter().all(|x| x.is_finite())
                && (0.0..=100.).contains(&p.rh)
                && p.e > 0.
                && p.vpd >= 0.
        );
        ensure!((p.e - sat(p.td)).abs() < 1e-9 && (p.vpd - (sat(p.t) - p.e).max(0.)).abs() < 1e-9);
        if p.flags & 96 == 0 {
            ensure!(
                p.td <= p.t
                    && (p.rh - humidity(p.t, p.td)).abs()
                        <= if p.flags & 6 == 0 { 1. } else { 1e-8 }
            );
        }
        Ok(p)
    }
}
fn evaluate(
    id: &str,
    site: &Site,
    o: &Obs,
    c: &Cases,
    forecast: &Forecasts,
    mask: &str,
    reports: &mut [Report],
) -> Result<()> {
    let mut truth_rh = o.rh.clone();
    let mut truth_td = o.td.clone();
    let mut truth_t = o.t.clone();
    for (&i, l) in c {
        truth_rh[i] = l.rh;
        truth_t[i] = l.t;
        if !truth_td.is_empty() {
            truth_td[i] = l.td;
        }
    }
    let region = if site.covered { "covered" } else { "outside" };
    let groups = ["all", region, id];
    let keys: Vec<_> = (0..N).filter(|&i| o.missing(i)).collect();
    ensure!(forecast.data.height() == 10 * keys.len());
    for (k, rep) in reports.iter_mut().enumerate() {
        let mut rh = o.rh.clone();
        let mut td = o.td.clone();
        let mut t = o.t.clone();
        for (row, &i) in keys.iter().enumerate() {
            let p = forecast.state(row * 10 + k, i, k)?;
            let known = if mask == "C" { truth_t[i] } else { o.t[i] };
            let fixed = at(&o.td, i);
            ensure!(
                (known.is_nan() || p.t == known)
                    && (fixed.is_nan() || p.td == fixed)
                    && (o.rh[i].is_nan() || p.rh == o.rh[i])
            );
            ensure!(
                (p.flags & 1 != 0) == known.is_nan()
                    && (p.flags & 2 != 0) == o.rh[i].is_nan()
                    && (p.flags & 4 != 0) == fixed.is_nan()
                    && (p.flags & 8 != 0) == o.td.is_empty()
            );
            t[i] = p.t;
            rh[i] = p.rh;
            if !td.is_empty() {
                td[i] = p.td;
            }
            if let Some(&l) = c.get(&i) {
                for g in groups {
                    metrics(rep, g, &p, l, mask);
                }
                metrics(rep, &format!("{}h", l.w), &p, l, mask);
            }
        }
        for d in days(site.west) {
            let masked = c.range(d..d + 24);
            if masked.clone().next().is_none() {
                continue;
            }
            if masked.clone().any(|(_, l)| l.rh.is_finite())
                && let Some([m, _, _, r]) = daily(&truth_rh, &rh, d)
            {
                for g in groups {
                    rep.add(g, "daily_rh", m);
                    rep.add(g, "rh_range", r);
                }
            }
            if masked.clone().any(|(_, l)| l.td.is_finite())
                && let Some([m, _, _, _]) = daily(&truth_td, &td, d)
            {
                for g in groups {
                    rep.add(g, "daily_td", m);
                }
            }
            if mask == "D"
                && masked.clone().any(|(_, l)| l.t.is_finite())
                && let Some([_, a, b, _]) = daily(&truth_t, &t, d)
            {
                for g in groups {
                    rep.add(g, "tmin", a);
                    rep.add(g, "tmax", b);
                }
            }
        }
    }
    Ok(())
}
pub(super) fn run(fx: &Path, c: &Path, d: &Path) -> Result<()> {
    let sites = sites()?;
    let obs = channels(&fx.join("inputs"))?;
    let manifests = pins(record!("forecasts.sha256"))?;
    let mut frozen = Vec::new();
    for (mask, path) in [("C", c), ("D", d)] {
        ensure!(fs::read_to_string(path.join("scope"))? == mask);
        let manifest = checked(
            &path.join("forecast.sha256"),
            &manifests[&format!("{mask}/forecast.sha256")],
        )?;
        let digest = pins(std::str::from_utf8(&manifest)?)?;
        ensure!(digest.len() == 47);
        let data = sites
            .keys()
            .map(|id| -> Result<_> {
                let file = format!("{id}.parquet");
                Ok((
                    id,
                    Forecasts {
                        data: parquet(checked(&path.join(&file), &digest[&file])?)?,
                    },
                ))
            })
            .collect::<Result<BTreeMap<_, _>>>()?;
        frozen.push((mask, data));
    }
    let reference = labels(fx, &obs)?;
    println!("mask,method,group_id,metric,n,bias,mae,rmse");
    conversion(&reference);
    for (mask, data) in frozen {
        let mut reports = (0..10).map(|_| Report::default()).collect::<Vec<_>>();
        for (id, s) in &sites {
            evaluate(
                id,
                s,
                &obs[id],
                &reference[id],
                &data[id],
                mask,
                &mut reports,
            )
            .with_context(|| id.clone())?;
        }
        for (k, rep) in reports.into_iter().enumerate() {
            rep.emit(mask, &format!("H{k}"));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn daily_metrics_exclude_natural_gaps() {
        let mut x = [1.; 24];
        let mut y = x;
        y[12] = 4.;
        assert_eq!(daily(&x, &y, 0), Some([0.125, 0., 3., 3.]));
        x[3] = f64::NAN;
        assert!(daily(&x, &y, 0).is_none());
        assert!(daily(&[], &[], 0).is_none());
    }
}
