//! Only this command can see private eligibility and hidden precipitation.
use super::*;
use std::io::{BufWriter, Write};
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
        let e = f.mm - y;
        self.count += 1;
        self.bias += e;
        self.absolute += e.abs();
        self.squares += e * e;
        self.truth += y;
        self.estimate += f.mm;
        let wet = y > 0.;
        let event = f.p >= 0.5;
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
fn score(truth: &[u8], est: &[u8], window: bool) -> Result<Vec<Stats>> {
    let k = if window { 6 } else { 4 };
    let width = 4 + k * 17;
    ensure!(
        truth.len() >= 8 && (truth.len() - 8).is_multiple_of(16) && est.len().is_multiple_of(width)
    );
    let mut result: Vec<Stats> = (0..k).map(|_| Stats::default()).collect();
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
        for (stats, bytes) in result.iter_mut().zip(p[4..].chunks_exact(17)) {
            let f = Forecast {
                mm: num(bytes),
                p: num(&bytes[8..]),
                n: bytes[16],
            };
            ensure!(f.mm.is_finite() && f.mm >= 0. && (0.0..=1.0).contains(&f.p) && f.n <= 8);
            if y.is_finite() {
                stats.add(y, f);
            }
        }
    }
    ensure!(pred.next().is_none(), "extra predictions");
    Ok(result)
}
pub(super) fn run(fx: &Path, pred: &Path, scope: &str) -> Result<()> {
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
    let mut scores = cohort
        .selected
        .par_iter()
        .map(|id| -> Result<_> {
            let truth = checked(&private.join(format!("{id}.precipitation")), &labels[id])?;
            let est = checked(&pred.join(id), &frozen[id])?;
            Ok((id, score(&truth, &est, matches!(scope, "fifty" | "prior"))?))
        })
        .collect::<Result<Vec<_>>>()?;
    let mut pooled: Vec<Stats> = (0..scores[0].1.len()).map(|_| Stats::default()).collect();
    let mut out = BufWriter::new(std::io::stdout().lock());
    writeln!(
        out,
        "station,method,n,bias,mae,rmse,truth_mm,predicted_mm,hits,misses,false_wet,precision,recall,brier,zero,one,truth_p99,predicted_p99"
    )?;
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
