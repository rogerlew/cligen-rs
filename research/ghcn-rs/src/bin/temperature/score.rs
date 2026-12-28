//! Join the held-out development truth only after prediction files are frozen.
use super::*;
#[path = "validate_score.rs"]
pub(super) mod validate;
struct Cases {
    visible: Vec<f64>,
    reference: Vec<f64>,
    width: Vec<usize>,
}
fn load(fx: &Path) -> Result<Map<Cases>> {
    let dir = fx.join("inputs");
    let labels = fx.join("private");
    let roster = roster(&dir)?;
    let manifest = String::from_utf8(checked(&labels.join("manifest.csv"), PRIVATE)?)?;
    let mut hashes = Map::new();
    for line in manifest.lines() {
        let c: Vec<_> = line.split(',').collect();
        if let Some(id) = c[0].strip_suffix(".temperature") {
            ensure!(c[1] == roster[id]);
            hashes.insert(id.to_string(), c[2]);
        }
    }
    sites()?
        .into_keys()
        .collect::<Vec<_>>()
        .into_par_iter()
        .map(|id| -> Result<_> {
            let visible = observations(&dir, &roster, &id, true)?;
            let mut reference = visible.clone();
            let mut width = vec![0; N];
            let b = checked(&labels.join(format!("{id}.temperature")), hashes[&id])?;
            ensure!(b.len() >= 8 && (b.len() - 8).is_multiple_of(16));
            let mut prev = int(&b);
            let end = prev + int(&b[4..]);
            ensure!(prev <= FIRST && end >= FIRST + N);
            let mut gaps = visible.iter().enumerate().filter(|(_, x)| x.is_nan());
            for r in b[8..].chunks_exact(16) {
                let t = int(r);
                ensure!(prev < t && t + 1 < end);
                prev = t;
                if !(FIRST..FIRST + N).contains(&t) {
                    continue;
                }
                let i = t - FIRST;
                ensure!(gaps.next().context("extra target")?.0 == i);
                let y = num(&r[8..]);
                if y.is_finite() {
                    width[i] = int(&r[4..]);
                    ensure!(matches!(width[i], 1 | 6 | 24 | 168 | 720));
                    reference[i] = y;
                } else {
                    ensure!(y.is_nan());
                }
            }
            ensure!(gaps.next().is_none());
            Ok((
                id,
                Cases {
                    visible,
                    reference,
                    width,
                },
            ))
        })
        .collect()
}
fn eligible(case: &Cases, d: usize) -> bool {
    case.reference[d..d + 24].iter().all(|v| v.is_finite())
        && case.width[d..d + 24].iter().any(|w| *w > 0)
}
fn hidden(visible: &[f64], y: [f64; 2]) -> [bool; 2] {
    let seen = extremes(visible);
    [seen[0] > y[0], seen[1] < y[1]]
}
fn audit(cases: &Map<Cases>) -> Result<String> {
    let roster = sites()?;
    let mut out = String::from(
        "station,covered,west,visible,hidden,natural,full_calendar_days,scored_days,fully_hidden,hidden_min,hidden_max,hour_keys,day_keys\n",
    );
    let mut n = [0; 3];
    for (id, c) in cases {
        let site = &roster[id];
        let mut hours = Vec::new();
        let mut keys = Vec::new();
        let mut counts = [0; 3];
        for i in 0..N {
            if c.width[i] > 0 {
                writeln!(hours, "{}", i + FIRST)?;
                counts[1] += 1;
            } else if c.visible[i].is_finite() {
                counts[0] += 1;
            } else {
                counts[2] += 1;
            }
        }
        for j in 0..3 {
            n[j] += counts[j];
        }
        let mut m = [0; 4];
        for d in days(site.west).filter(|&d| eligible(c, d)) {
            let v = &c.visible[d..d + 24];
            let [lo, hi] = hidden(v, extremes(&c.reference[d..d + 24]));
            writeln!(keys, "{}", d + FIRST)?;
            m[0] += 1;
            m[1] += usize::from(v.iter().all(|x| x.is_nan()));
            m[2] += usize::from(lo);
            m[3] += usize::from(hi);
        }
        ensure!(m[0] > 0);
        out.push_str(&format!(
            "{id},{},{},{},{},{},{},{},{},{},{},{},{}\n",
            site.covered,
            site.west,
            counts[0],
            counts[1],
            counts[2],
            days(site.west).count(),
            m[0],
            m[1],
            m[2],
            m[3],
            hash(&hours),
            hash(&keys)
        ));
    }
    ensure!(n == [1249589, 57719, 7892]);
    Ok(out)
}
pub(super) fn preflight(fx: &Path) -> Result<()> {
    print!("{}", audit(&load(fx)?)?);
    Ok(())
}
#[derive(Default)]
struct Stats {
    n: usize,
    sum: f64,
    abs: f64,
    sq: f64,
}
#[derive(Default)]
struct Metrics(BTreeMap<String, BTreeMap<&'static str, Stats>>);
impl Metrics {
    fn add(&mut self, group: &str, metric: &'static str, error: f64) {
        if !self.0.contains_key(group) {
            self.0.insert(group.into(), BTreeMap::new());
        }
        let s = self.0.get_mut(group).unwrap().entry(metric).or_default();
        s.n += 1;
        s.sum += error;
        s.abs += error.abs();
        s.sq += error * error;
    }
    fn write(self, k: usize) {
        println!("method,group_id,metric,n,bias,mae,rmse");
        self.report(&format!("T{k}"));
    }
    fn report(self, name: &str) {
        for (g, m) in self.0 {
            for (label, s) in m {
                let n = s.n as f64;
                println!(
                    "{name},{g},{label},{},{:.10},{:.10},{:.10}",
                    s.n,
                    s.sum / n,
                    s.abs / n,
                    (s.sq / n).sqrt()
                );
            }
        }
    }
}
struct Forecast {
    hourly: Option<Vec<f64>>,
    daily: BTreeMap<usize, [f64; 2]>,
}
fn parse(bytes: &[u8], visible: &[f64], west: usize, direct: bool) -> Result<Forecast> {
    parse_at(bytes, visible, west, direct, FIRST)
}
fn parse_at(
    bytes: &[u8],
    visible: &[f64],
    west: usize,
    direct: bool,
    start: usize,
) -> Result<Forecast> {
    let step = if direct { 20 } else { 12 };
    ensure!(bytes.len().is_multiple_of(step));
    let mut rows = bytes.chunks_exact(step);
    let mut hourly = (!direct).then(|| visible.to_vec());
    let mut daily = BTreeMap::new();
    if let Some(p) = hourly.as_mut() {
        for (i, v) in p.iter_mut().enumerate().filter(|(_, v)| v.is_nan()) {
            let row = rows.next().context("missing forecast")?;
            ensure!(int(row) == start + i);
            *v = num(&row[4..]);
            ensure!(v.is_finite());
        }
    }
    for d in days(west) {
        let x = &visible[d..d + 24];
        if !x.iter().any(|v| v.is_nan()) {
            continue;
        }
        let pair = if let Some(p) = &hourly {
            extremes(&p[d..d + 24])
        } else {
            let row = rows.next().context("missing day")?;
            ensure!(int(row) == start + d);
            [num(&row[4..]), num(&row[12..])]
        };
        let bound = extremes(x);
        ensure!(
            pair.iter().all(|v| v.is_finite())
                && pair[0] <= pair[1]
                && pair[0] <= bound[0]
                && pair[1] >= bound[1]
        );
        daily.insert(d, pair);
    }
    ensure!(rows.next().is_none());
    Ok(Forecast { hourly, daily })
}
fn event(p: bool, y: bool) -> f64 {
    f64::from(u8::from(p)) - f64::from(u8::from(y))
}
fn first(x: &[f64], v: f64) -> f64 {
    x.iter().position(|&a| a == v).unwrap() as f64
}
fn crosses(x: &[f64], i: usize) -> bool {
    (x[i - 1] < 0.) != (x[i] < 0.)
}
fn measure(stats: &mut Metrics, group: &str, c: &Cases, p: &Forecast, west: usize, split: bool) {
    if let Some(x) = &p.hourly {
        for (i, &w) in c.width.iter().enumerate() {
            if w > 0 {
                let error = x[i] - c.reference[i];
                stats.add(group, "hourly", error);
                if split {
                    stats.add(&format!("{group}-{w}h"), "hourly", error);
                }
            }
            if i > 0
                && (w > 0 || c.width[i - 1] > 0)
                && c.reference[i - 1].is_finite()
                && c.reference[i].is_finite()
            {
                stats.add(
                    group,
                    "crossing",
                    event(crosses(x, i), crosses(&c.reference, i)),
                );
            }
        }
    }
    for d in days(west).filter(|&d| eligible(c, d)) {
        let y = &c.reference[d..d + 24];
        let v = &c.visible[d..d + 24];
        let [lo, hi] = extremes(y);
        let [a, b] = p.daily[&d];
        let [l, h] = hidden(v, [lo, hi]);
        if l {
            stats.add(group, "hidden_min", a - lo);
        }
        if h {
            stats.add(group, "hidden_max", b - hi);
        }
        if lo <= -10. {
            stats.add(group, "cold_min", a - lo);
        }
        if hi >= 30. {
            stats.add(group, "hot_max", b - hi);
        }
        stats.add(group, "freeze", event(a < 0., lo < 0.));
        stats.add(
            group,
            "freeze_thaw",
            event(a < 0. && b >= 0., lo < 0. && hi >= 0.),
        );
        if let Some(x) = &p.hourly {
            stats.add(group, "min_hour", first(&x[d..d + 24], a) - first(y, lo));
            stats.add(group, "max_hour", first(&x[d..d + 24], b) - first(y, hi));
        }
        let mut summary = |g: &str| {
            stats.add(g, "tmin", a - lo);
            stats.add(g, "tmax", b - hi);
            stats.add(g, "dtr", (b - a) - (hi - lo));
        };
        summary(group);
        if split {
            let part = if v.iter().all(|z| z.is_nan()) {
                "full"
            } else {
                "partial"
            };
            summary(&format!("{group}-{part}"));
            let width = c.width[d..d + 24].iter().max().unwrap();
            summary(&format!("{group}-{width}h"));
        }
    }
}
fn diagnostics(stats: &mut Metrics, group: &str, c: &Cases, p: &Forecast, west: usize) {
    let Some(x) = &p.hourly else {
        return;
    };
    for (i, &w) in c.width.iter().enumerate() {
        if w > 0 && isolated(&c.visible, i) {
            stats.add(group, "isolated", x[i] - c.reference[i]);
        }
        if i > 0
            && (FIRST + i) % 24 == west
            && (w > 0 || c.width[i - 1] > 0)
            && c.reference[i - 1].is_finite()
            && c.reference[i].is_finite()
        {
            stats.add(
                group,
                "midnight_change",
                (x[i] - x[i - 1]) - (c.reference[i] - c.reference[i - 1]),
            );
        }
    }
    for d in days(west).filter(|&d| eligible(c, d)) {
        let metric = if c.visible[d..d + 24].iter().all(|z| z.is_nan()) {
            "full_hourly"
        } else {
            "partial_hourly"
        };
        for (j, &v) in x[d..d + 24].iter().enumerate() {
            if c.width[d + j] > 0 {
                stats.add(group, metric, v - c.reference[d + j]);
            }
        }
    }
}
pub(super) fn run(fx: &Path, out: &Path, k: usize, diagnose: bool) -> Result<()> {
    ensure!(fs::read_to_string(out.join("scope"))? == format!("T{k}"));
    let mut sites = sites()?;
    if covered_only(k) {
        sites.retain(|_, s| s.covered);
    }
    let manifest = fs::read_to_string(out.join("frozen.csv"))?;
    let mut rows = manifest.lines();
    let mut forecasts = Map::new();
    let dir = fx.join("inputs");
    let roster = roster(&dir)?;
    for (id, s) in &sites {
        let (name, digest) = rows
            .next()
            .context("missing station")?
            .split_once(',')
            .context("invalid digest")?;
        ensure!(name == id);
        let x = observations(&dir, &roster, id, true)?;
        forecasts.insert(
            id.clone(),
            parse(&checked(&out.join(id), digest)?, &x, s.west, k == 9)?,
        );
    }
    ensure!(rows.next().is_none() && fs::read_dir(out)?.count() == sites.len() + 2);
    let cases = load(fx)?;
    ensure!(audit(&cases)? == artifact!("temperature-preflight.csv"));
    let mut stats = Metrics::default();
    for (id, s) in &sites {
        let mut apply = |g: &str, split| {
            measure(&mut stats, g, &cases[id], &forecasts[id], s.west, split);
            if diagnose {
                diagnostics(&mut stats, g, &cases[id], &forecasts[id], s.west);
            }
        };
        apply(id, false);
        if !covered_only(k) {
            apply("all", true);
        }
        if s.covered {
            apply("covered", true);
        } else if diagnose {
            apply("outside", true);
        }
    }
    stats.write(k);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tied_extreme_and_natural_gap() {
        let mut c = Cases {
            visible: vec![1.; 24],
            reference: vec![1.; 24],
            width: vec![0; 24],
        };
        c.visible[0] = f64::NAN;
        c.width[0] = 1;
        c.visible[1] = f64::NAN;
        c.width[1] = 1;
        c.reference[1] = 2.;
        assert!(eligible(&c, 0));
        assert_eq!(hidden(&c.visible, extremes(&c.reference)), [false, true]);
        c.reference[2] = f64::NAN;
        assert!(!eligible(&c, 0));
    }
    #[test]
    fn scorer_requires_exact_keys_observation_bounds_and_no_extra_predictions() -> Result<()> {
        let mut x = vec![3.; N];
        x[12] = f64::NAN;
        let mut b = Vec::new();
        put(&mut b, 12, &[-1.])?;
        let p = parse(&b, &x, 8, false)?;
        assert_eq!(p.daily[&0], [-1., 3.]);
        let y = p.hourly.unwrap();
        assert!(crosses(&y, 12) && crosses(&y, 13));
        assert!(parse(&[b.clone(), b.clone()].concat(), &x, 8, false).is_err());
        b[0] ^= 1;
        assert!(parse(&b, &x, 8, false).is_err());
        for (pair, ok) in [([0., 2.], false), ([3., 0.], false), ([0., 4.], true)] {
            let mut b = Vec::new();
            put(&mut b, 0, &pair)?;
            assert_eq!(parse(&b, &x, 8, true).is_ok(), ok);
        }
        Ok(())
    }
}

#[cfg(test)]
mod diagnostic_tests {
    use super::*;
    #[test]
    fn midnight_transition_excludes_missing_truth_and_wraps_across_dates() {
        let mut c = Cases {
            visible: vec![2.; N],
            reference: vec![2.; N],
            width: vec![0; N],
        };
        let mut x = c.visible.clone();
        for i in [23, 48] {
            c.width[i] = 1;
            c.visible[i] = f64::NAN;
            x[i] = 4.;
        }
        c.reference[47] = f64::NAN;
        c.visible[47] = f64::NAN;
        let p = Forecast {
            hourly: Some(x),
            daily: BTreeMap::new(),
        };
        let mut m = Metrics::default();
        diagnostics(&mut m, "g", &c, &p, 8);
        let g = &m.0["g"];
        assert_eq!(g["midnight_change"].n, 1);
        assert_eq!(g["midnight_change"].sum, -2.);
        assert_eq!(g["isolated"].n, 1);
        assert_eq!(g["partial_hourly"].n, 2);
    }
}
