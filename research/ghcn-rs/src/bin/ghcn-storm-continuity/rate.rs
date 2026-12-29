//! Rate-only CDF regression. Time and class of the peak never enter the loss.
use super::*;
#[path = "rate/validation.rs"]
pub(super) mod validation;

const STEPS: usize = 200;
const BINS: usize = STEPS * 3;
const D: usize = 13;
const W: usize = 18;
const MODELS: [&str; 7] = ["I3", "C0", "C1", "R0", "R1", "R2", "R3"];

struct Rain {
    x: [f64; D],
    h: i32,
    pair: i32,
    bin: usize,
}
fn rain(q: &Storm, y: i32) -> Rain {
    let mut row = hourly(q);
    let h = row.h;
    assert!(h <= 2 * y && y <= row.pair);
    // y is the measured half-hour depth in hundredths of a millimeter.
    row.bin = ((2 * y - h) as usize * STEPS + h as usize / 2) / h as usize;
    row
}
fn hourly(q: &Storm) -> Rain {
    let h = q.max();
    let p = q.h.iter().position(|&v| v == h).unwrap();
    let left = q.h[p - 1] >= q.h[p + 1];
    let l = p - usize::from(left);
    let other = q.h[p - 1].max(q.h[p + 1]);
    let pair = q.h.windows(2).map(|v| v[0] + v[1]).max().unwrap();
    let total = q.h.iter().sum::<i32>();
    let ratio = f64::from(other) / f64::from(h);
    let log_h = (f64::from(h) / 100.).ln();
    let x = [
        log_h,
        ratio,
        ratio * ratio,
        f64::from(left),
        f64::from(q.h[l - 1]) / f64::from(h),
        f64::from(q.h[l + 2]) / f64::from(h),
        f64::from(h + other) / f64::from(total),
        (q.wet.len() as f64).ln(),
        ((q.h.len() - 12) as f64).ln(),
        (f64::from(total) / 100.).ln(),
        ratio * log_h,
        f64::from(pair) / f64::from(h),
        1.,
    ];
    Rain { x, h, pair, bin: 0 }
}

struct Example {
    views: Vec<Rain>,
    weather: Option<[f64; W]>,
    target: f64,
}
fn examples(cases: &[Case], events: &[Event]) -> Result<Vec<Example>> {
    let index: BTreeMap<_, _> = events.iter().map(|e| (e.storm.key, e)).collect();
    cases
        .par_iter()
        .map(|c| {
            let e = index[&c.key];
            let y = summary(&e.bins)[0];
            let mut views = vec![rain(&e.storm, y)];
            for k in 1..12 {
                let (q, bins) = burst::shift(&e.storm, &e.bins, k)?;
                ensure!(summary(&bins)[0] == y);
                views.push(rain(&q, y));
            }
            let x = views[0].x;
            for (v, w) in c.x[..11].iter().zip(x) {
                ensure!((v.context("C0")? - w).abs() < 1e-10);
            }
            let signals = &c.x[11..17];
            ensure!(signals.iter().all(Option::is_some) || signals.iter().all(Option::is_none));
            let weather = signals[0].map(|_| {
                std::array::from_fn(|j| signals[j % 6].unwrap() * [1., x[1], x[3]][j / 6])
            });
            Ok(Example {
                views,
                weather,
                target: f64::from(y) / 50.,
            })
        })
        .collect()
}

fn dot<const P: usize>(x: &[f64; P], y: &[f64; P]) -> f64 {
    x.iter().zip(y).map(|(a, b)| a * b).sum()
}
struct Scale<const P: usize> {
    mean: [f64; P],
    inv: [f64; P],
    intercept: bool,
}
impl<const P: usize> Scale<P> {
    fn fit(x: &[[f64; P]], intercept: bool) -> Self {
        let n = x.len() as f64;
        assert!(n > 0.);
        let mut mean = [0.; P];
        for row in x {
            for j in 0..P {
                mean[j] += row[j];
            }
        }
        mean = mean.map(|v| v / n);
        let mut var = [0.; P];
        for row in x {
            for j in 0..P {
                var[j] += (row[j] - mean[j]).powi(2);
            }
        }
        let inv = var.map(|v| {
            if v / n > 1e-20 {
                (v / n).sqrt().recip()
            } else {
                0.
            }
        });
        Self {
            mean,
            inv,
            intercept,
        }
    }
    fn apply(&self, x: [f64; P]) -> [f64; P] {
        let mut z = std::array::from_fn(|j| ((x[j] - self.mean[j]) * self.inv[j]).clamp(-4., 4.));
        if self.intercept {
            z[P - 1] = 1.;
        }
        z
    }
}

// All thresholds share a design matrix. Prefix sums of per-bin feature
// totals form X'Y for the entire CDF without one label matrix per fold.
struct Regression<const P: usize> {
    scale: Scale<P>,
    beta: Vec<[f64; P]>,
}
fn regression<const P: usize>(
    rows: &[([f64; P], usize)],
    base: Option<&Regression<D>>,
    rain: &[[f64; D]],
) -> Regression<P> {
    let intercept = base.is_none();
    let scale = Scale::fit(&rows.iter().map(|r| r.0).collect::<Vec<_>>(), intercept);
    let mut gram = [[0.; P]; P];
    let mut cross = [[0.; D]; P];
    let mut bins = [[0.; P]; BINS + 1];
    if !intercept {
        assert_eq!(rain.len(), rows.len());
    }
    for (i, &(raw, b)) in rows.iter().enumerate() {
        let x = scale.apply(raw);
        for j in 0..P {
            bins[b][j] += x[j];
            for (s, v) in gram[j][..=j].iter_mut().zip(x) {
                *s += x[j] * v;
            }
            if !intercept {
                for (s, v) in cross[j].iter_mut().zip(rain[i]) {
                    *s += x[j] * v;
                }
            }
        }
    }
    // Cholesky of X'X + n lambda I, leaving the rain intercept free.
    for j in 0..P {
        for k in 0..=j {
            let v = gram[j][k] - (0..k).map(|m| gram[j][m] * gram[k][m]).sum::<f64>();
            gram[j][k] = if j == k {
                let lambda = if intercept && j == P - 1 { 0. } else { 0.02 };
                (v + lambda * rows.len() as f64).sqrt()
            } else {
                v / gram[k][k]
            };
        }
    }
    let mut sum = [0.; P];
    let mut beta = Vec::with_capacity(BINS);
    for (b, vals) in bins[..BINS].iter().enumerate() {
        for j in 0..P {
            sum[j] += vals[j];
        }
        // For the weather update subtract W'X beta_rain at each threshold.
        let rhs = match base {
            None => sum,
            Some(r) => std::array::from_fn(|j| sum[j] - dot(&cross[j], &r.beta[b])),
        };
        beta.push(fit::solve(&gram, rhs));
    }
    Regression { scale, beta }
}

struct Model {
    rain: Regression<D>,
    weather: Regression<W>,
}
impl Model {
    fn fit(data: &[Example], train: &[usize], views: usize) -> Self {
        let rows: Vec<_> = train
            .iter()
            .flat_map(|&i| data[i].views[..views].iter().map(|v| (v.x, v.bin)))
            .collect();
        let rain = regression(&rows, None, &[]);
        let mut weather = vec![];
        let mut original = vec![];
        for &i in train {
            if let Some(w) = data[i].weather {
                let v = &data[i].views[0];
                weather.push((w, v.bin));
                original.push(rain.scale.apply(v.x));
            }
        }
        let weather = regression(&weather, Some(&rain), &original);
        Self { rain, weather }
    }
    fn predict(&self, q: &Rain, w: Option<[f64; W]>) -> Vec<f64> {
        let x = self.rain.scale.apply(q.x);
        let z = w.map(|a| self.weather.scale.apply(a));
        let mut f: Vec<_> = self
            .rain
            .beta
            .iter()
            .zip(&self.weather.beta)
            .map(|(a, b)| dot(&x, a) + z.as_ref().map_or(0., |v| dot(v, b)))
            .collect();
        monotone(&mut f);
        f
    }
}

fn monotone(f: &mut [f64]) {
    let mut blocks: Vec<(f64, usize)> = Vec::new();
    for &x in f.iter() {
        assert!(x.is_finite());
        let (mut sum, mut n) = (x, 1);
        while let Some(&(prev, count)) = blocks.last() {
            if prev * n as f64 <= sum * count as f64 {
                break;
            }
            blocks.pop();
            sum += prev;
            n += count;
        }
        blocks.push((sum, n));
    }
    let mut k = 0;
    for (sum, n) in blocks {
        f[k..k + n].fill((sum / n as f64).clamp(0., 1.));
        k += n;
    }
}

#[derive(Clone, Copy)]
struct Summary {
    peak: f64,
    lo: f64,
    hi: f64,
    crps: f64,
    tail: f64,
}
fn evaluate(v: &Rain, f: &[f64], y: f64) -> Summary {
    let mut qs = [None; 3];
    let mut mass = 0.;
    let mut moment = 0.;
    let mut crps = 0.;
    let mut tail = 0.;
    for (b, next) in f.iter().copied().chain([1.]).enumerate() {
        let weight = next - mass;
        if weight == 0. {
            continue;
        }
        assert!(weight > 0.);
        // Clip only at the physical upper bound. Keep comparisons in integer
        // units so a value equal to 28 mm/h never counts as an exceedance.
        let ticks = (v.h as usize * (STEPS + b)).min(2 * v.pair as usize * STEPS);
        let x = ticks as f64 / (100 * STEPS) as f64;
        crps += weight * ((x - y).abs() - x * mass + moment);
        if ticks > 2800 * STEPS {
            tail += weight;
        }
        for (q, p) in qs.iter_mut().zip([0.05, 0.5, 0.95]) {
            if q.is_none() && next >= p {
                *q = Some(x);
            }
        }
        moment += weight * x;
        mass = next;
    }
    let [lo, peak, hi] = qs.map(Option::unwrap);
    Summary {
        peak,
        lo,
        hi,
        crps,
        tail,
    }
}
fn losses(y: f64, peak: f64, crps: f64, tail_brier: f64) -> Triple {
    [crps, (peak - y).abs(), tail_brier]
}
fn control(root: &Path, cases: &[Case], data: &[Example]) -> Result<Vec<score::Loss>> {
    let p = read(&root.join("parallel/predictions.parquet"))?;
    ensure!(p.height() == cases.len() * 7);
    let mut values = vec![[[0.; 3]; 7]; cases.len()];
    for (i, c) in cases.iter().enumerate() {
        for (j, name) in MODELS[..3].iter().enumerate() {
            let r = 7 * i + j;
            ensure!(
                p.column("key")?.u64()?.get(r) == Some(c.key)
                    && p.column("model")?.str()?.get(r) == Some(*name)
            );
            let get = |col: &str| p.column(col)?.f64()?.get(r).context("control");
            ensure!(get("actual")? == data[i].target);
            values[i][j] = losses(
                data[i].target,
                get("peak")?,
                get("crps")?,
                get("tail_brier")?,
            );
        }
    }
    Ok(values)
}
fn intervals(out: &Path, cases: &[Case], scores: &[score::Loss], n: usize) -> Result<()> {
    let mut groups = vec![vec![]; n];
    for (i, row) in cases.iter().enumerate() {
        groups[row.site].push(i);
    }
    groups.retain(|g| !g.is_empty());
    let point = score::aggregate(&groups, cases, scores, 168, None);
    let mut csv = csv::Writer::from_path(out.join("intervals.csv"))?;
    csv.write_record([
        "days", "model", "control", "metric", "gain_pct", "lower", "upper",
    ])?;
    for days in [7, 14] {
        let draws: Vec<_> = (0..2000)
            .into_par_iter()
            .map(|i| score::aggregate(&groups, cases, scores, 24 * days, Some(i)))
            .collect();
        for j in 3..7 {
            for k in 0..j {
                for (m, name) in ["crps", "mae", "tail_brier"].iter().enumerate() {
                    let gain = |a: &score::Loss| 100. * (1. - a[j][m] / a[k][m]);
                    let mut gains: Vec<_> = draws.iter().map(gain).collect();
                    gains.sort_unstable_by(f64::total_cmp);
                    csv.serialize((
                        days,
                        MODELS[j],
                        MODELS[k],
                        name,
                        gain(&point),
                        gains[49],
                        gains[1949],
                    ))?;
                }
            }
        }
    }
    csv.flush()?;
    Ok(())
}

pub(super) fn run(root: &Path, out: &Path, sites: &[Site], events: &[Event]) -> Result<()> {
    let (cases, _) = replay(root, events)?;
    let data = examples(&cases, events)?;
    let jobs = fit::folds(sites, &cases);
    ensure!(jobs.len() == 266 && data.iter().filter(|e| e.weather.is_some()).count() == 2701);
    let mut results: Vec<_> = jobs
        .par_iter()
        .flat_map_iter(|fold| {
            let original = Model::fit(&data, &fold.train, 1);
            let shifted = Model::fit(&data, &fold.train, 12);
            fold.test
                .iter()
                .map(|&i| {
                    let e = &data[i];
                    let q = &e.views[0];
                    let row: [Summary; 4] = std::array::from_fn(|j| {
                        let model = if j % 2 == 0 { &original } else { &shifted };
                        let w = if j >= 2 { e.weather } else { None };
                        evaluate(q, &model.predict(q, w), e.target)
                    });
                    (i, row)
                })
                .collect::<Vec<_>>()
        })
        .collect();
    results.sort_by_key(|r| r.0);
    ensure!(results.len() == cases.len());
    let mut base = control(root, &cases, &data)?;
    let mut rows = Vec::new();
    for (index, (i, set)) in results.into_iter().enumerate() {
        ensure!(i == index);
        let y = data[i].target;
        for (j, s) in set.into_iter().enumerate() {
            let brier = (s.tail - f64::from(y > 28.)).powi(2);
            base[i][j + 3] = losses(y, s.peak, s.crps, brier);
            rows.push((i, MODELS[j + 3], s));
        }
    }
    macro_rules! col {
        ($expr:expr) => {
            rows.iter().copied().map($expr).collect::<Vec<_>>()
        };
    }
    let mut frame = df!(
           "key" => col!(|(i,_,_)| cases[i].key),
           "model" => col!(|(_,m,_)| m),
           "weather" => col!(|(i,_,_)| data[i].weather.is_some()),
           "lower_bound" => col!(|(i,_,_)| f64::from(data[i].views[0].h)/100.),
           "upper_bound" => col!(|(i,_,_)| f64::from(data[i].views[0].pair)/50.),
           "peak" => col!(|(_,_,s)| s.peak),
           "low" => col!(|(_,_,s)| s.lo),
           "high" => col!(|(_,_,s)| s.hi),
           "tail" => col!(|(_,_,s)| s.tail),
           "crps" => col!(|(_,_,s)| s.crps)
    )?;
    ParquetWriter::new(File::create_new(out.join("rate.parquet"))?)
        .set_parallel(false)
        .finish(&mut frame)?;
    intervals(out, &cases, &base, sites.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn valid_distribution_and_strict_tail() {
        let mut f = [-0.1, 0.8, 0.2, 1.1];
        monotone(&mut f);
        assert_eq!(f, [0., 0.5, 0.5, 1.]);
        let v = Rain {
            x: [0.; D],
            h: 1400,
            pair: 1400,
            bin: 0,
        };
        let s = evaluate(&v, &[0.5; BINS], 28.);
        assert_eq!(
            (s.lo, s.peak, s.hi, s.tail, s.crps),
            (14., 14., 28., 0., 3.5)
        );
    }
    #[test]
    fn unpenalized_intercept_reproduces_empirical_cdf() {
        let r = regression(
            &[([1.], 0), ([1.], 10), ([1.], 20), ([1.], BINS)],
            None,
            &[],
        );
        for (b, p) in [(0, 0.25), (10, 0.5), (BINS - 1, 0.75)] {
            assert!((r.beta[b][0] - p).abs() < 1e-10);
        }
    }
    #[test]
    fn only_original_view_for_prediction() {
        let make = |h, bin| Rain {
            x: [1.; D],
            h,
            pair: h,
            bin,
        };
        let mut rows: Vec<Example> = (0..6)
            .map(|i| Example {
                views: (0..12).map(|_| make(1500, 20 * i)).collect(),
                weather: Some([i as f64; W]),
                target: 20.,
            })
            .collect();
        let predict = |data: &[Example]| {
            let m = Model::fit(data, &[0, 1, 2, 3, 4], 12);
            m.predict(&data[5].views[0], data[5].weather)
        };
        let p = predict(&rows);
        rows[5].views.truncate(1);
        rows[5].views[0].bin = 500;
        rows[5].target = 99.;
        assert_eq!(predict(&rows), p);
    }
}
