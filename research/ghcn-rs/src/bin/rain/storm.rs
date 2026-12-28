//! Weather-dependent two-state transitions in the masked 50-site window.
use super::*;

#[path = "draws.rs"]
mod draws;
pub(super) const MEMBERS: usize = 32;
pub(super) const METHODS: [&str; 5] = ["era5", "local", "context", "free", "bridge"];

fn dot<const N: usize>(a: &[f64; N], b: &[f64; N]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}
fn sigmoid(z: f64) -> f64 {
    1. / (1. + (-z).exp())
}

struct Row<const N: usize> {
    x: [f64; N],
    count: f64,
    wet: f64,
}

// Solve the symmetric positive definite Newton system, stored lower triangle only.
fn solve<const N: usize>(mut h: [[f64; N]; N], mut g: [f64; N]) -> Result<[f64; N]> {
    for i in 0..N {
        for j in 0..=i {
            let mut v = h[i][j];
            for (left, right) in h[i][..j].iter().zip(&h[j]) {
                v -= left * right;
            }
            if i == j {
                ensure!(v > 0. && v.is_finite(), "singular storm Hessian");
                h[i][i] = v.sqrt();
            } else {
                h[i][j] = v / h[j][j];
                g[i] -= h[i][j] * g[j];
            }
        }
        g[i] /= h[i][i];
    }
    for i in (0..N).rev() {
        for j in i + 1..N {
            g[i] -= h[j][i] * g[j];
        }
        g[i] /= h[i][i];
    }
    Ok(g)
}

fn fit<const N: usize>(
    target: &[f64],
    design: impl Fn(usize, f64) -> [f64; N],
) -> Result<[f64; N]> {
    let mut rows = Vec::<Row<N>>::new();
    let (mut total, mut wet) = (0., 0.);
    for (i, pair) in target.windows(2).enumerate() {
        if !pair[0].is_finite() || !pair[1].is_finite() {
            continue;
        }
        let x = design(i + 1, f64::from(pair[0] > 0.));
        // Repeated dry weather is common. Collapse only exactly identical designs.
        if rows.last().is_none_or(|r| r.x != x) {
            rows.push(Row {
                x,
                count: 0.,
                wet: 0.,
            });
        }
        let r = rows.last_mut().unwrap();
        let y = f64::from(pair[1] > 0.);
        r.count += 1.;
        r.wet += y;
        total += 1.;
        wet += y;
    }
    ensure!(
        wet > 0. && total > wet,
        "storm fit needs visible wet and dry pairs"
    );
    let mut beta = [0.; N];
    beta[0] = (wet / (total - wet)).ln();
    let loss = |b: &[f64; N]| {
        let mut value = 0.5 * b[1..].iter().map(|v| v * v).sum::<f64>();
        for r in &rows {
            let z = dot(&r.x, b);
            value += r.count * (z.max(0.) + (-z.abs()).exp().ln_1p()) - r.wet * z;
        }
        value
    };
    let mut objective = loss(&beta);
    for _ in 0..40 {
        let mut gradient = [0.; N];
        let mut h = [[0.; N]; N];
        for j in 1..N {
            gradient[j] = -beta[j];
            h[j][j] = 1.;
        }
        for r in &rows {
            let p = sigmoid(dot(&r.x, &beta));
            let residual = r.wet - r.count * p;
            let weight = r.count * p * (1. - p);
            for j in 0..N {
                let x = r.x[j];
                if x == 0. {
                    continue;
                }
                gradient[j] += x * residual;
                let w = x * weight;
                for (cell, &v) in h[j][..=j].iter_mut().zip(&r.x) {
                    *cell += w * v;
                }
            }
        }
        let delta = solve(h, gradient)?;
        let gain = dot(&delta, &gradient);
        if gain < 1e-9 {
            return Ok(beta);
        }
        let mut rate = 1.;
        loop {
            let b = std::array::from_fn(|i| beta[i] + rate * delta[i]);
            let next = loss(&b);
            if next <= objective - 0.0001 * rate * gain {
                objective = next;
                beta = b;
                break;
            }
            rate *= 0.5;
            ensure!(rate > 1e-10, "storm line search failed");
        }
    }
    bail!("storm fit did not converge")
}

// Return both the unconditioned and observation-conditioned marginal probabilities.
// T[i][s] = P(wet at i | previous state s, weather at i).
fn smooth(transitions: &[[f64; 2]], target: &[f64], prior: f64) -> (Vec<[f64; 2]>, Vec<[f64; 2]>) {
    let mut p = Vec::with_capacity(target.len());
    let mut prev = [prior; 2];
    for (&[dry, wet], &obs) in transitions.iter().zip(target) {
        prev = prev.map(|v| (1. - v) * dry + v * wet);
        if obs.is_finite() {
            prev[1] = f64::from(obs > 0.);
        }
        p.push(prev);
    }
    let mut reverse = vec![[0.; 2]; p.len()];
    reverse[p.len() - 1] = [prev[1]; 2];
    for i in (1..p.len()).rev() {
        if target[i - 1].is_finite() {
            continue;
        }
        let a = p[i - 1][1];
        let [dry, wet] = transitions[i];
        let q = p[i][1];
        // Bayes' rule for each possible next state, averaged under its smoothed posterior.
        let yes = a * wet / (a * wet + (1. - a) * dry);
        let no = a * (1. - wet) / (a * (1. - wet) + (1. - a) * (1. - dry));
        reverse[i - 1] = [no, yes];
        p[i - 1][1] = q * yes + (1. - q) * no;
    }
    (p, reverse)
}

fn group(mm: f64) -> usize {
    if mm == 0. {
        0
    } else {
        1 + [0.5, 2., 5.].partition_point(|&v| v <= mm)
    }
}
struct Weather {
    era: f64,
    gauge: Forecast,
}
impl Weather {
    fn features(&self) -> [f64; 5] {
        [
            (10. * self.era).ln_1p(),
            f64::from(self.era > 0.),
            (10. * self.gauge.mm).ln_1p(),
            self.gauge.p,
            f64::from(self.gauge.n > 0),
        ]
    }
    fn bins(&self) -> (usize, usize) {
        (
            group(self.era),
            if self.gauge.n == 0 {
                5
            } else {
                group(self.gauge.mm)
            },
        )
    }
}
fn model(target: &[f64], weather: &[Weather], draw_id: Option<&str>) -> Result<Vec<u8>> {
    ensure!(weather.len() == target.len() && target.len() >= 2);
    let mut station = Training::default();
    let mut groups = [Training::default(); 5];
    let mut joint = [[Training::default(); 6]; 5];
    for (&y, w) in target.iter().zip(weather) {
        if y.is_finite() {
            station.add(y);
            if y > 0. {
                let (a, b) = w.bins();
                groups[a].add(y);
                joint[a][b].add(y);
            }
        }
    }
    let x: Vec<_> = weather.iter().map(Weather::features).collect();
    let local = |i: usize, _: f64| {
        let mut row = [1.; 6];
        row[1..].copy_from_slice(&x[i]);
        row
    };
    let context = |i: usize, _: f64| {
        let mut row = [1.; 16];
        row[..6].copy_from_slice(&local(i, 0.));
        row[6..11].copy_from_slice(&x[i.saturating_sub(1)]);
        row[11..].copy_from_slice(&x[(i + 1).min(x.len() - 1)]);
        row
    };
    let chain = |i: usize, prev: f64| {
        let mut row = [prev; 17];
        row[..16].copy_from_slice(&context(i, 0.));
        row
    };
    let now = fit(target, local)?;
    let adjacent = fit(target, context)?;
    let state = fit(target, chain)?;
    let transitions: Vec<_> = (0..x.len())
        .map(|i| {
            let z = dot(&chain(i, 0.), &state);
            [z, z + state[16]].map(|s| sigmoid(s).clamp(1e-12, 1. - 1e-12))
        })
        .collect();
    let (probabilities, reverse) = smooth(&transitions, target, station.wet / station.n);
    if let Some(id) = draw_id {
        return draws::simulate(id, target, weather, &reverse);
    }
    let mut bytes = Vec::new();
    for (i, w) in weather.iter().enumerate() {
        if target[i].is_finite() {
            continue;
        }
        let (a, b) = w.bins();
        let mean = |t: Training, prior: f64| (t.mm + 8. * prior) / (t.n + 8.);
        let amount = mean(joint[a][b], mean(groups[a], station.mm / station.wet));
        let [free, bridge] = probabilities[i];
        bytes.extend(((FIRST + i) as u32).to_le_bytes());
        Forecast::observed(w.era).write(&mut bytes);
        for p in [
            sigmoid(dot(&local(i, 0.), &now)),
            sigmoid(dot(&context(i, 0.), &adjacent)),
            free,
            bridge,
        ] {
            Forecast {
                mm: p * amount,
                p,
                n: w.gauge.n,
            }
            .write(&mut bytes);
        }
    }
    Ok(bytes)
}

pub(super) fn predict(
    x: &Gauge,
    edges: &[(usize, String)],
    data: &BTreeMap<String, Gauge>,
    axis: &Axis,
    grid: &[f64],
    draw_id: Option<&str>,
) -> Result<Vec<u8>> {
    ensure!(x.start <= FIRST && x.start + x.x.len() >= END && grid.len() == END - FIRST);
    let mut weather = Vec::with_capacity(grid.len());
    let mut pool = Vec::new();
    let mut year = 0;
    for (i, &era) in grid.iter().enumerate() {
        let t = FIRST + i;
        if year != axis.year[t / 24] {
            year = axis.year[t / 24];
            pool = super::pool(edges, data, Some(year));
        }
        weather.push(Weather {
            era,
            gauge: estimate(&pool, t, Forecast::default()),
        });
    }
    model(&x.x[FIRST - x.start..END - x.start], &weather, draw_id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn posterior_matches_complete_enumeration() {
        let t = [[0.1, 0.45], [0.2, 0.8], [0.1, 0.75], [0.4, 0.85]];
        let prior = 0.25;
        let nan = f64::NAN;
        let masked = [nan; 4];
        let unanchored = smooth(&t, &masked, prior).0;
        for obs in [
            masked,
            [1., nan, nan, 0.],
            [nan, 1., 0., nan],
            [nan, nan, nan, 1.],
            [0., nan, 1., nan],
        ] {
            let mut posterior = [0.; 4];
            let mut total = 0.;
            for bits in 0usize..32 {
                let mut prev = bits & 1;
                let mut pr = if prev == 1 { prior } else { 1. - prior };
                for i in 0..4 {
                    let state = (bits >> (i + 1)) & 1;
                    if obs[i].is_finite() && obs[i] != state as f64 {
                        pr = 0.;
                        break;
                    }
                    let wet = t[i][prev];
                    pr *= if state == 1 { wet } else { 1. - wet };
                    prev = state;
                }
                total += pr;
                for (i, y) in posterior.iter_mut().enumerate() {
                    if bits & (2 << i) != 0 {
                        *y += pr;
                    }
                }
            }
            for (i, p) in smooth(&t, &obs, prior).0.iter().enumerate() {
                assert_eq!(p[0], unanchored[i][0]);
                assert!((p[1] - posterior[i] / total).abs() < 1e-12);
            }
        }
    }
    #[test]
    fn train_only_on_visible_consecutive_pairs() {
        let nan = f64::NAN;
        let y = [0., 1., 0., nan, 1., 1., 0., 0., 0., nan];
        let b = fit(&y, |i, _| {
            assert!([1, 2, 5, 6, 7, 8].contains(&i));
            [1.]
        })
        .unwrap();
        assert!((sigmoid(b[0]) - 1. / 3.).abs() < 1e-10);
        assert!(fit(&[nan, 1., nan, 0.], |_, _| [1.]).is_err());
        assert!(fit(&[1., 1., 1.], |_, _| [1.]).is_err());
    }
    #[test]
    fn coefficients_satisfy_penalized_score() {
        let y = [0., 0., 0., 1., 1., 1., 1., 0., 0., 1., 0., 0., 0.];
        let b = fit(&y, |_, prev| [1., prev]).unwrap();
        let mut gradient = [0., -b[1]];
        for pair in y.windows(2) {
            let e = pair[1] - sigmoid(b[0] + b[1] * pair[0]);
            gradient[0] += e;
            gradient[1] += e * pair[0];
        }
        assert!(gradient.iter().all(|v| v.abs() < 1e-5));
        assert!(solve([[0.]], [1.]).is_err());
    }
    #[test]
    fn missing_gauges_differ_from_zero_rain() {
        let mut weather = Weather {
            era: 0.,
            gauge: Forecast::default(),
        };
        assert_eq!(weather.bins(), (0, 5));
        assert_eq!(weather.features()[4], 0.);
        weather.gauge.n = 1;
        assert_eq!(weather.bins(), (0, 0));
        assert_eq!(weather.features()[4], 1.);
        assert_eq!([0., 0.1, 0.5, 2., 5.].map(group), [0, 1, 2, 3, 4]);
    }
}
