//! Only this command can see private eligibility and hidden precipitation.
use super::*;
use std::io::{BufWriter, Write};
#[path = "../ghcn-regions/events.rs"]
mod events;
#[path = "prism_score.rs"]
mod prism_score;

#[derive(Clone, Copy)]
struct Sample {
    hour: usize,
    width: usize,
    x: f64,
    y: f64,
    p: f64,
    n: u8,
}
const METHODS: [&str; 6] = [
    "full",
    "annual",
    "calibrated",
    "scaled",
    "era5",
    "annual_era5",
];
#[derive(Default)]
struct Stats {
    count: u64,
    bias: f64,
    absolute: f64,
    squares: f64,
    truth: f64,
    estimate: f64,
    hits: u64,
    misses: u64,
    false_wet: u64,
    brier: f64,
    none: u64,
    one: u64,
    observed: Vec<f64>,
    predicted: Vec<f64>,
}
impl Stats {
    fn add(&mut self, y: f64, f: Forecast) {
        self.add_at(y, f, 0.5);
    }
    fn add_at(&mut self, y: f64, f: Forecast, cutoff: f64) {
        let e = f.mm - y;
        self.count += 1;
        self.bias += e;
        self.absolute += e.abs();
        self.squares += e * e;
        self.truth += y;
        self.estimate += f.mm;
        let wet = y > 0.;
        let event = f.p >= cutoff;
        self.hits += u64::from(wet && event);
        self.misses += u64::from(wet && !event);
        self.false_wet += u64::from(!wet && event);
        self.brier += (f.p - f64::from(wet)).powi(2);
        self.none += u64::from(f.n == 0);
        self.one += u64::from(f.n == 1);
        self.observed.push(y);
        self.predicted.push(f.mm);
    }
    fn merge(&mut self, r: &Self) {
        self.count += r.count;
        self.bias += r.bias;
        self.absolute += r.absolute;
        self.squares += r.squares;
        self.truth += r.truth;
        self.estimate += r.estimate;
        self.hits += r.hits;
        self.misses += r.misses;
        self.false_wet += r.false_wet;
        self.brier += r.brier;
        self.none += r.none;
        self.one += r.one;
        self.observed.extend_from_slice(&r.observed);
        self.predicted.extend_from_slice(&r.predicted);
    }
    fn report(&mut self, out: &mut impl Write, id: &str, method: &str) -> Result<()> {
        ensure!(self.count > 0, "no scoreable cases for {id}");
        let n = self.count as f64;
        let ratio = |x: u64, y: u64| {
            if y > 0 {
                format!("{:.8}", x as f64 / y as f64)
            } else {
                String::new()
            }
        };
        writeln!(
            out,
            "{id},{method},{},{:.8},{:.8},{:.8},{:.5},{:.5},{},{},{},{},{},{:.8},{},{},{:.6},{:.6}",
            self.count,
            self.bias / n,
            self.absolute / n,
            (self.squares / n).sqrt(),
            self.truth,
            self.estimate,
            self.hits,
            self.misses,
            self.false_wet,
            ratio(self.hits, self.hits + self.false_wet),
            ratio(self.hits, self.hits + self.misses),
            self.brier / n,
            self.none,
            self.one,
            p99(&mut self.observed),
            p99(&mut self.predicted)
        )?;
        Ok(())
    }
}
fn p99(data: &mut [f64]) -> f64 {
    let i = (data.len() * 99).div_ceil(100) - 1;
    *data.select_nth_unstable_by(i, f64::total_cmp).1
}
fn visit(
    truth: &[u8],
    est: &[u8],
    window: bool,
    k: usize,
    mut add: impl FnMut(usize, usize, usize, f64, Forecast),
) -> Result<()> {
    let width = 4 + k * 17;
    ensure!(
        truth.len() >= 8 && (truth.len() - 8).is_multiple_of(16) && est.len().is_multiple_of(width)
    );

    let a = int(truth);
    let len = int(&truth[4..]);
    ensure!(len >= 2 && a + len <= HOURS);
    let mut last = a;
    let mut pred = est.chunks_exact(width);
    for row in truth[8..].chunks_exact(16) {
        let t = int(row);
        if window && !(FIRST..END).contains(&t) {
            continue;
        }
        let p = pred.next().context("missing forecast")?;
        ensure!(
            t > last && t < a + len - 1 && int(p) == t,
            "cell identity mismatch"
        );
        last = t;
        let y = num(&row[8..]);
        ensure!(
            y.is_nan()
                || (y.is_finite() && y >= 0. && matches!(int(&row[4..]), 1 | 6 | 24 | 168 | 720))
        );
        for (j, bytes) in p[4..].chunks_exact(17).enumerate() {
            let f = Forecast {
                mm: num(bytes),
                p: num(&bytes[8..]),
                n: bytes[16],
            };
            ensure!(f.mm.is_finite() && f.mm >= 0. && (0.0..=1.0).contains(&f.p) && f.n <= 8);
            if y.is_finite() {
                add(j, t, int(&row[4..]), y, f);
            }
        }
    }
    ensure!(pred.next().is_none(), "extra predictions");
    Ok(())
}
fn score(truth: &[u8], est: &[u8], window: bool) -> Result<Vec<Stats>> {
    let k = if window { 6 } else { 4 };
    let mut result: Vec<Stats> = (0..k).map(|_| Stats::default()).collect();
    visit(truth, est, window, k, |j, _, _, y, f| result[j].add(y, f))?;
    Ok(result)
}
pub(super) fn run(fx: &Path, pred: &Path, scope: &str, action: &str) -> Result<()> {
    let nested = mice::Scope::parse(scope).is_some();
    ensure!(
        action == "score"
            || (nested && matches!(action, "blocks" | "events"))
            || matches!(
                (scope, action),
                ("storm", "blocks" | "events" | "thresholds")
                    | ("prism", "blocks" | "events" | "daily" | "audit")
                    | ("draws", "events")
            ),
        "unsupported scope for this diagnostic"
    );
    let cohort = Cohort::load(&fx.join("inputs"), scope)?;
    ensure!(fs::read_to_string(pred.join("scope"))? == scope);
    let private = fx.join("private");
    let manifest = String::from_utf8(checked(&private.join("manifest.csv"), PRIVATE)?)?;
    let mut labels = Map::new();
    for row in manifest.lines() {
        let mut cells = row.split(',');
        let key = cells.next().context("missing key")?;
        let Some(id) = key.strip_suffix(".precipitation") else {
            continue;
        };
        ensure!(cells.next() == Some(cohort.targets[id].as_str()));
        labels.insert(id.into(), cells.next().context("missing hash")?.into());
    }
    let mut frozen = Map::new();
    for row in fs::read_to_string(pred.join("frozen.csv"))?.lines() {
        let (id, sha) = row.split_once(',').context("missing digest")?;
        ensure!(cohort.selected.contains(id) && frozen.insert(id.into(), sha.into()).is_none());
    }
    ensure!(frozen.len() == cohort.selected.len());
    let load = |id: &String| -> Result<_> {
        let truth = checked(&private.join(format!("{id}.precipitation")), &labels[id])?;
        let est = checked(&pred.join(id), &frozen[id])?;
        Ok((truth, est))
    };
    if nested || matches!(scope, "storm" | "draws" | "prism") {
        let samples = cohort
            .selected
            .par_iter()
            .map(|id| -> Result<_> {
                let (truth, est) = load(id)?;
                let k = if nested {
                    2
                } else if scope == "prism" {
                    prism::METHODS.len()
                } else if scope == "draws" {
                    storm::MEMBERS
                } else {
                    storm::METHODS.len()
                };
                let mut rows = vec![Vec::new(); k];
                visit(&truth, &est, true, rows.len(), |j, hour, width, y, f| {
                    rows[j].push(Sample {
                        hour,
                        width,
                        x: f.mm,
                        y,
                        p: f.p,
                        n: f.n,
                    });
                })?;
                if scope == "draws" {
                    let mut mean = rows[0].clone();
                    for (i, r) in mean.iter_mut().enumerate() {
                        r.x = 0.;
                        r.p = 0.;
                        for member in &rows {
                            let v = member[i];
                            ensure!(v.p == f64::from(v.x > 0.) && v.n == r.n);
                            r.x += v.x / k as f64;
                            r.p += v.p / k as f64;
                        }
                    }
                    rows.push(mean);
                }
                Ok((id.as_str(), rows))
            })
            .collect::<Result<Vec<_>>>()?;
        if nested {
            return mice_report(scope, action, &samples);
        }
        if scope == "prism" {
            return prism_score::report(&fx.join("inputs"), &cohort, action, &samples);
        }
        return diagnostics(action, &samples, scope == "draws");
    }
    let mut scores = cohort
        .selected
        .par_iter()
        .map(|id| -> Result<_> {
            let (truth, est) = load(id)?;
            Ok((id, score(&truth, &est, matches!(scope, "fifty" | "prior"))?))
        })
        .collect::<Result<Vec<_>>>()?;
    let mut pooled: Vec<Stats> = (0..scores[0].1.len()).map(|_| Stats::default()).collect();
    let mut out = BufWriter::new(std::io::stdout().lock());
    writeln!(out, "{HEADER}")?;
    for (id, site) in &mut scores {
        for (i, stats) in site.iter_mut().enumerate() {
            pooled[i].merge(stats);
            stats.report(&mut out, id, METHODS[i])?;
        }
    }
    for (i, stats) in pooled.iter_mut().enumerate() {
        match scope {
            "all" => ensure!(stats.count == 1731867),
            "fifty" | "prior" => ensure!(stats.count == 57553),
            _ => {}
        }
        stats.report(&mut out, "pooled", METHODS[i])?;
    }
    out.flush()?;
    Ok(())
}

#[test]
fn no_natural_gaps_or_extra_keys() {
    let mut truth = vec![];
    for n in [0u32, 4, 1, 1] {
        truth.extend(n.to_le_bytes());
    }
    truth.extend(2f64.to_le_bytes());
    for n in [2u32, 0] {
        truth.extend(n.to_le_bytes());
    }
    truth.extend(f64::NAN.to_le_bytes());
    let mut pred = vec![];
    for i in [1u32, 2] {
        pred.extend(i.to_le_bytes());
        for _ in 0..4 {
            Forecast::observed(3.).write(&mut pred);
        }
    }
    let result = score(&truth, &pred, false).unwrap();
    assert_eq!(result[0].count, 1);
    assert_eq!(result[0].bias, 1.);
    assert!(score(&truth, &pred[..72], false).is_err());
    pred[72] = 1;
    assert!(score(&truth, &pred, false).is_err());
}

const HEADER: &str = "station,method,n,bias,mae,rmse,truth_mm,predicted_mm,hits,misses,false_wet,precision,recall,brier,zero,one,truth_p99,predicted_p99";

fn diagnostics(action: &str, sites: &[(&str, Vec<Vec<Sample>>)], draws: bool) -> Result<()> {
    ensure!(
        sites.len() == 50
            && sites.iter().map(|(_, m)| m[0].len()).sum::<usize>() == 57553
            && sites
                .iter()
                .flat_map(|(_, m)| &m[0])
                .filter(|r| r.y > 0.)
                .count()
                == 3745
    );
    let mut out = BufWriter::new(std::io::stdout().lock());
    if draws {
        if action == "events" {
            out.write_all(events::HEADER.as_bytes())?;
        } else {
            writeln!(out, "{HEADER}")?;
        }
        for j in 0..=storm::MEMBERS {
            let name = if j == storm::MEMBERS {
                String::from("mean")
            } else {
                format!("draw{j:02}")
            };
            if action == "events" {
                let mut total = events::Stats::default();
                for (_, m) in sites {
                    total.merge(events::Stats::from_station(&m[j]));
                }
                out.write_all(total.line("all", &name).as_bytes())?;
            } else {
                let mut total = Stats::default();
                for (_, m) in sites {
                    for r in &m[j] {
                        total.add(
                            r.y,
                            Forecast {
                                mm: r.x,
                                p: r.p,
                                n: r.n,
                            },
                        );
                    }
                }
                total.report(&mut out, "pooled", &name)?;
            }
        }
        out.flush()?;
        return Ok(());
    }
    match action {
        "thresholds" => {
            let mut report = String::from(events::THRESHOLD_HEADER);
            let series: Vec<_> = sites.iter().map(|(id, m)| (*id, m[4].as_slice())).collect();
            events::thresholds(&mut report, &series);
            out.write_all(report.as_bytes())?;
        }
        "events" => {
            out.write_all(events::HEADER.as_bytes())?;
            for (j, name) in storm::METHODS
                .into_iter()
                .chain(["bridge_third"])
                .enumerate()
            {
                let mut total = events::Stats::default();
                for (id, m) in sites {
                    let stats = if j == storm::METHODS.len() {
                        // Change the event decision only. Never threshold expected mm.
                        let mut rows = m[4].clone();
                        for r in &mut rows {
                            r.p = f64::from(r.p >= 1. / 3.);
                        }
                        events::Stats::from_station(&rows)
                    } else {
                        events::Stats::from_station(&m[j])
                    };
                    out.write_all(stats.line(id, name).as_bytes())?;
                    total.merge(stats);
                }
                out.write_all(total.line("all", name).as_bytes())?;
            }
        }
        "score" | "blocks" => {
            writeln!(
                out,
                "{}",
                if action == "blocks" {
                    HEADER.replacen("station", "hours", 1)
                } else {
                    HEADER.into()
                }
            )?;
            for (j, name) in storm::METHODS
                .into_iter()
                .chain(["bridge_third"])
                .enumerate()
            {
                let mut total = Stats::default();
                let mut blocks = BTreeMap::<usize, Stats>::new();
                let cutoff = if j == storm::METHODS.len() {
                    1. / 3.
                } else {
                    0.5
                };
                for (id, m) in sites {
                    let mut site = Stats::default();
                    for &r in &m[j.min(4)] {
                        let f = Forecast {
                            mm: r.x,
                            p: r.p,
                            n: r.n,
                        };
                        if action == "blocks" {
                            blocks.entry(r.width).or_default().add_at(r.y, f, cutoff);
                        } else {
                            site.add_at(r.y, f, cutoff);
                        }
                    }
                    if action == "score" {
                        total.merge(&site);
                        site.report(&mut out, id, name)?;
                    }
                }
                if action == "blocks" {
                    ensure!(blocks.len() == 5);
                    for (duration, mut stats) in blocks {
                        stats.report(&mut out, &duration.to_string(), name)?;
                    }
                } else {
                    total.report(&mut out, "pooled", name)?;
                }
            }
        }
        _ => bail!("invalid diagnostic action"),
    }
    out.flush()?;
    Ok(())
}

// All scopes must reproduce the exact covered station-hour manifest, including
// accepted dry measurements and the partial PRISM days at both boundaries.
fn mice_report(scope: &str, action: &str, sites: &[(&str, Vec<Vec<Sample>>)]) -> Result<()> {
    let mut keys = Vec::new();
    let mut wet = 0;
    for (id, m) in sites {
        for r in &m[0] {
            writeln!(keys, "{id},{}", r.hour)?;
            wet += usize::from(r.y > 0.);
        }
        ensure!(m[1].iter().all(|r| r.p == f64::from(r.x > 0.)));
    }
    ensure!(
        sites.len() == 41
            && wet == 2549
            && hash(&keys) == "e480db94523e14bdbcda8b11711c2e90674a58cce80d17f6378b7379a88e0b2c",
        "changed hidden hours"
    );
    let mut out = BufWriter::new(std::io::stdout().lock());
    match action {
        "events" => out.write_all(events::HEADER.as_bytes())?,
        "blocks" => writeln!(out, "{}", HEADER.replacen("station", "hours", 1))?,
        "score" => writeln!(out, "{HEADER}")?,
        _ => bail!("unsupported diagnostic"),
    }
    for (j, method) in [scope, &format!("{scope}-first")].into_iter().enumerate() {
        let mut all = Stats::default();
        let mut blocks = BTreeMap::<usize, Stats>::new();
        let mut spells = events::Stats::default();
        for (id, methods) in sites {
            let mut station = Stats::default();
            if action == "events" {
                spells.merge(events::Stats::from_station(&methods[j]));
                continue;
            }
            for r in &methods[j] {
                let f = Forecast {
                    mm: r.x,
                    p: r.p,
                    n: r.n,
                };
                if action == "blocks" {
                    blocks.entry(r.width).or_default().add(r.y, f);
                } else {
                    station.add(r.y, f);
                }
            }
            if action == "score" {
                all.merge(&station);
                station.report(&mut out, id, method)?;
            }
        }
        match action {
            "events" => out.write_all(spells.line("covered", method).as_bytes())?,
            "blocks" => {
                ensure!(blocks.len() == 5);
                for (h, mut stats) in blocks {
                    stats.report(&mut out, &h.to_string(), method)?;
                }
            }
            _ => all.report(&mut out, "covered", method)?,
        }
    }
    out.flush()?;
    Ok(())
}
