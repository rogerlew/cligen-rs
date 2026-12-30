//! A4 cross-fitted dispersion. Depth in hundredths of mm, fractions dimensionless.
use super::*;
use curve::LOW;
#[path = "transfer.rs"]
pub(super) mod transfer;
const DEPTH: [i32; 5] = [2500, 4500, 6500, 10000, 15000];
const P: [f64; 9] = [0.01, 0.05, 0.1, 0.25, 0.5, 0.75, 0.9, 0.95, 0.99];
type Grid = [f64; 101];
struct Residual {
    d: i32,
    m: f64,
    a: f64,
}
#[derive(Clone, Copy)]
enum Side {
    Fraction,
    Rate,
    Odds,
    Lower,
}
impl Side {
    fn transform(self, r: &Residual) -> Option<f64> {
        let Residual { d, m, a } = *r;
        if matches!(self, Self::Lower) {
            return (a < m).then(|| (m - a) / (m - LOW));
        }
        if a <= m || a == 1. {
            return None;
        }
        Some((a - m) / (1. - a) * self.multiplier(d, m))
    }
    fn multiplier(self, d: i32, m: f64) -> f64 {
        match self {
            Self::Fraction => 1.,
            Self::Rate => d as f64 / 5000.,
            Self::Odds => (1. - LOW) / (m - LOW),
            Self::Lower => unreachable!(),
        }
    }
    fn distance(self, z: f64, d: i32, m: f64) -> f64 {
        match self {
            Self::Lower => z * (m - LOW),
            _ => (1. - m) * z / (self.multiplier(d, m) + z),
        }
    }
}
fn mix(a: f64, b: f64, t: f64) -> f64 {
    a + t * (b - a)
}
fn weight(d: i32, lo: i32, hi: i32) -> f64 {
    ((d as f64 / lo as f64).ln() / (hi as f64 / lo as f64).ln()).clamp(0., 1.)
}
fn empirical(data: &[Residual], side: Side, k: i32) -> Grid {
    let mut rows: Vec<_> = data
        .iter()
        .filter_map(|r| {
            let w = 1. - (r.d as f64 / k as f64).log2().abs();
            if w <= 0. {
                return None;
            }
            side.transform(r).map(|z| (z, w))
        })
        .collect();
    rows.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut sum = 0.;
    for (_, w) in &mut rows {
        sum += *w;
        *w = sum;
    }
    assert!(sum > 0.);
    // Zero displacement at the median. Stop at the largest training residual.
    let mut q = [0.; 101];
    for (i, v) in q.iter_mut().enumerate().skip(1) {
        let j = rows.partition_point(|&(_, s)| s < sum * (i as f64 / 100.));
        *v = rows[j].0;
    }
    q
}
struct Calibration {
    side: Side,
    values: [Grid; 5],
}
impl Calibration {
    fn new(rows: &[Residual], side: Side) -> Self {
        Self {
            side,
            values: DEPTH.map(|k| empirical(rows, side, k)),
        }
    }
    fn grid(&self, d: i32, m: f64) -> Grid {
        let j = DEPTH.partition_point(|&x| x < d).clamp(1, 4);
        let t = weight(d, DEPTH[j - 1], DEPTH[j]);
        std::array::from_fn(|i| {
            self.side
                .distance(mix(self.values[j - 1][i], self.values[j][i], t), d, m)
        })
    }
}
fn value(g: &Grid, u: f64) -> f64 {
    let x = 100. * u.clamp(0., 1.);
    let j = (x.floor() as usize).min(99);
    mix(g[j], g[j + 1], x - j as f64)
}
fn area(g: &Grid) -> f64 {
    g.windows(2).map(|pair| pair[0] + pair[1]).sum::<f64>() / 200.
}

#[derive(Clone, Copy)]
struct Output<const N: usize = 9> {
    key: Key,
    q: [f64; N],
    mean: f64,
    one: f64,
    model: &'static str,
}
fn forecasts(
    key: Key,
    d: i32,
    cal: &[Calibration; 4],
    baseline: (Fit, [f64; 9], f64),
) -> [Output; 6] {
    at_probs(key, d, cal, baseline, P)
}
fn at_probs<const N: usize>(
    key: Key,
    d: i32,
    cal: &[Calibration; 4],
    baseline: (Fit, [f64; N], f64),
    probs: [f64; N],
) -> [Output<N>; 6] {
    let (fit, q, up) = baseline;
    let m = fit.q50;
    let atom = fit.one;
    let control = Output {
        key,
        q,
        mean: fit.mean,
        one: atom,
        model: "Blend",
    };
    let mut result = ["Blend", "Taper", "Fraction", "Rate", "Odds", "Both"]
        .map(|model| Output { model, ..control });
    if d <= DEPTH[0] {
        return result;
    }
    assert!(atom < 0.5 && m < 1. && m > LOW);
    let t = weight(d, DEPTH[0], DEPTH[2]);
    let scale = (6500. / d as f64).min(1.);
    let mass = 0.5 - atom;
    // E[alpha] = median + upper excess - lower deficit + atom excess.
    let down = m + up + atom * (1. - m) - fit.mean;
    assert!(up >= 0. && down >= -1e-12);
    result[1].mean = fit.mean + (scale - 1.) * up;
    let grids = cal.each_ref().map(|c| c.grid(d, m));
    let lower = area(&grids[3]) * 0.5;
    for (j, model) in result[2..].iter_mut().enumerate() {
        let upper = &grids[j.min(2)];
        model.mean =
            fit.mean + t * (mass * area(upper) - up + if j == 3 { down - lower } else { 0. });
        for (k, &p) in probs.iter().enumerate() {
            if p > 0.5 && p < 1. - atom {
                let target = m + value(upper, (p - 0.5) / mass);
                model.q[k] = mix(q[k], target, t);
            } else if j == 3 && p < 0.5 {
                let target = m - value(&grids[3], 1. - 2. * p);
                model.q[k] = mix(q[k], target, t);
            }
        }
    }
    for (j, &p) in probs.iter().enumerate() {
        if p > 0.5 && p < 1. - atom {
            result[1].q[j] = mix(m, q[j], scale);
        }
    }
    result
}

fn calibration(rows: &DataFrame, test: i32) -> [Calibration; 4] {
    let int = |s: &str| rows.column(s).unwrap().i32().unwrap();
    let centers = rows.column("p50").unwrap().f64().unwrap();
    let data: Vec<_> = (0..rows.height())
        .filter(|&i| int("fold").get(i) == Some(test))
        .map(|i| {
            assert_ne!(int("y").get(i), Some(test));
            let d = int("depth").get(i).unwrap();
            let a = int("peak").get(i).unwrap() as f64 / d as f64;
            let m = centers.get(i).unwrap();
            assert!((LOW..=1.).contains(&a) && m > LOW && m < 1.);
            Residual { d, m, a }
        })
        .collect();
    [Side::Fraction, Side::Rate, Side::Odds, Side::Lower].map(|side| Calibration::new(&data, side))
}

pub(super) fn evaluate(
    tasks: &[Task],
    events: &[Record],
    near: &[Vec<usize>],
    names: &[&str],
    requests: &DataFrame,
    index: &BTreeMap<String, usize>,
) -> Result<()> {
    let rows = read("calibration.parquet")?;
    ensure!(tasks.len() == 4 && rows.height() == 22680);
    let centers = requests.column("p50")?.f64()?;
    let medians: BTreeMap<_, _> = (0..requests.height())
        .map(|i| (key(requests, i, index), centers.get(i).unwrap()))
        .collect();
    ensure!(medians.len() == 34056);
    let output: Vec<_> = tasks
        .par_iter()
        .map(|task| {
            assert_eq!(task.fold.1, 0);
            let pool = samples(task, events);
            let cal = calibration(&rows, task.fold.0);
            let parts: Vec<_> = task
                .requests
                .chunk_by(|a, b| a.site_idx == b.site_idx && a.key.2 == b.key.2)
                .collect();
            parts
                .par_iter()
                .map(|part| {
                    let mut knots = [None; KNOTS.len()];
                    let mut out = Vec::with_capacity(6 * part.len());
                    for r in *part {
                        let (lo, hi, t) = curve::bracket(r.depth);
                        for k in [lo, hi] {
                            knots[k].get_or_insert_with(|| {
                                curve::knot(
                                    &pool[r.key.2 as usize - 1],
                                    KNOTS[k],
                                    &near[r.site_idx],
                                )[1]
                            });
                        }
                        let a = knots[lo].as_ref().unwrap();
                        let b = knots[hi].as_ref().unwrap();
                        let base = curve::summarize(a, b, a, b, t, medians[&r.key], P);
                        out.extend(forecasts(r.key, r.depth, &cal, base));
                    }
                    out
                })
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>()
        .into_iter()
        .flatten()
        .flatten()
        .collect();
    ensure!(output.len() == 34056 * 6);
    write_output(&output, names)
}
fn write_output(output: &[Output], names: &[&str]) -> Result<()> {
    let col = |f: fn(&Output) -> i32| output.iter().map(f).collect::<Vec<_>>();
    let mut df = df!("station"=>output.iter().map(|r|names[r.key.0]).collect::<Vec<_>>(),
        "y"=>col(|r|r.key.1),"m"=>col(|r|r.key.2),"dom"=>col(|r|r.key.3),
        "model"=>output.iter().map(|r|r.model).collect::<Vec<_>>(),
        "expected"=>output.iter().map(|r|r.mean).collect::<Vec<_>>(),
        "at_one"=>output.iter().map(|r|r.one).collect::<Vec<_>>())?;
    for (j, p) in P.iter().enumerate() {
        df.with_column(
            Series::new(
                format!("p{:02}", (p * 100.).round() as i32).into(),
                output.iter().map(|r| r.q[j]).collect::<Vec<_>>(),
            )
            .into(),
        )?;
    }
    ParquetWriter::new(File::create("dispersion.parquet")?)
        .set_parallel(false)
        .finish(&mut df)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn transformed_errors_round_trip() {
        for (m, a) in [(0.2, 0.8), (0.25, 0.75), (0.09, 0.1)] {
            let row = Residual { d: 15700, m, a };
            for side in [Side::Fraction, Side::Rate, Side::Odds] {
                let z = side.transform(&row).unwrap();
                assert!((side.distance(z, row.d, m) - (a - m)).abs() < 1e-12);
                assert!(side.transform(&Residual { a: 1., ..row }).is_none());
            }
            let low = Residual { m: a, a: m, ..row };
            assert!(
                (Side::Lower.distance(Side::Lower.transform(&low).unwrap(), low.d, a) - (a - m))
                    .abs()
                    < 1e-12
            );
        }
    }
    #[test]
    fn integral_and_interpolation() {
        let g = std::array::from_fn(|i| i as f64 / 100.);
        assert!((area(&g) - 0.5).abs() < 1e-12);
        assert!((value(&g, 0.444) - 0.444).abs() < 1e-12);
        assert_eq!(weight(2000, 2500, 6500), 0.);
        assert_eq!(weight(8000, 2500, 6500), 1.);
        assert!((weight(5000, 2500, 10000) - 0.5).abs() < 1e-12);
    }
    #[test]
    fn fixed_mass_and_two_sided_integral() {
        let key = (1, 2020, 6, 1);
        let cal = [Side::Fraction, Side::Rate, Side::Odds, Side::Lower].map(|side| Calibration {
            side,
            values: [[0.; 101]; 5],
        });
        let base = || {
            (
                Fit {
                    q10: 0.1,
                    q50: 0.2,
                    q90: 0.6,
                    q99: 1.,
                    one: 0.05,
                    mean: 0.30,
                },
                [0.05, 0.07, 0.1, 0.12, 0.2, 0.33, 0.6, 1., 1.],
                0.10,
            )
        };
        let unchanged = forecasts(key, 2500, &cal, base());
        for r in unchanged {
            assert_eq!(r.mean, 0.30);
        }
        let models = forecasts(key, 13000, &cal, base());
        assert!((models[1].mean - 0.25).abs() < 1e-12);
        assert!((models[5].mean - 0.24).abs() < 1e-12);
        for model in models {
            assert_eq!(model.q[4], 0.2);
            assert_eq!(model.q[8], 1.);
            assert_eq!(model.one, 0.05);
        }
    }
}

// A5. No measured peaks or fitted quantities in the target table.
pub(super) fn forward(
    events: &[Record],
    near: &[Vec<usize>],
    names: &[&str],
    requests: &DataFrame,
    index: &BTreeMap<String, usize>,
) -> Result<()> {
    let rows = read("calibration.parquet")?;
    ensure!(rows.height() == 7560 && rows.column("y")?.i32()?.max() == Some(2022));
    let cal = calibration(&rows, 0);
    let pool = samples(
        &Task {
            fold: (0, 0),
            requests: vec![],
        },
        events,
    );
    let mut groups = vec![vec![]; 12 * names.len()];
    let depths = requests.column("depth")?.i32()?;
    for i in 0..requests.height() {
        let k = key(requests, i, index);
        ensure!((k.1, k.2, k.3) >= (2023, 1, 3));
        groups[12 * k.0 + k.2 as usize - 1].push((k, depths.get(i).unwrap()));
    }
    let parts: Vec<_> = groups
        .par_iter()
        .enumerate()
        .map(|(j, group)| {
            let (i, m) = (j / 12, j % 12);
            let illustrate =
                matches!(names[i], "US03047" | "US03055" | "US63831" | "US04237") && m % 3 == 0;
            let mut out = Vec::new();
            let mut draws = String::new();
            if !group.is_empty() || illustrate {
                let region = KNOTS.map(|k| curve::knot(&pool[m], k, &near[i])[1]);
                let models = depth::Models::train(&region);
                let fit = |d| {
                    let (label, center) = models.predict(&region, d).into_iter().next().unwrap();
                    assert_eq!(label, "Blend");
                    let (lo, hi, t) = curve::bracket(d);
                    (&region[lo], &region[hi], t, center.q50)
                };
                for &(key, d) in group {
                    let (a, b, t, center) = fit(d);
                    let base = curve::summarize(a, b, a, b, t, center, P);
                    let [blend, taper, _, _, _, both] = forecasts(key, d, &cal, base);
                    out.extend([blend, taper, both]);
                }
                if illustrate {
                    for mm in [5, 10, 25, 50, 75, 100, 125, 150] {
                        let d = 100 * mm;
                        let (a, b, t, center) = fit(d);
                        let probs: [f64; 512] = std::array::from_fn(|k| (k as f64 + 0.5) / 512.);
                        let base = curve::summarize(a, b, a, b, t, center, probs);
                        let q = at_probs((i, 0, m as i32 + 1, 0), d, &cal, base, probs)[5].q;
                        // Flat quantile intervals can differ by a rounding unit.
                        assert!(
                            q.windows(2).all(|w| w[0] <= w[1] + f64::EPSILON)
                                && q[0] >= LOW
                                && q[511] <= 1.
                        );
                        let grid = q.map(|v| format!("{v:.7}")).join(",");
                        draws += &format!("{}|{}|{mm}|{grid}\n", names[i], m + 1);
                    }
                }
            }
            (out, draws)
        })
        .collect();
    let mut samples = String::new();
    let mut outputs = Vec::new();
    for (part, text) in parts {
        outputs.extend(part);
        samples += &text;
    }
    ensure!(outputs.len() == requests.height() * 3);
    std::fs::write("both.samples", samples)?;
    write_output(&outputs, names)
}
