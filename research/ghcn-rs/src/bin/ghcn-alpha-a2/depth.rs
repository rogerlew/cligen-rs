//! A3 median models. Express concentration above the uniform-day floor in log space.
use super::curve::{self, Curve, Fit, KNOTS, LOW};
const N: usize = KNOTS.len();
const LAST: usize = N - 1;
const TAIL: usize = 15;
fn log_depth(d: i32) -> f64 {
    (d as f64 / 100.).ln()
}
fn log_excess(a: f64) -> f64 {
    assert!(a > LOW && a <= 1.);
    ((a - LOW) / (1. - LOW)).ln()
}
fn alpha(y: f64) -> f64 {
    LOW + (1. - LOW) * y.exp()
}

#[derive(Clone, Copy, Debug)]
enum Family {
    Power,
    Hill,
    Saturation,
}
#[derive(Clone, Copy)]
struct Law {
    family: Family,
    log_pc: f64,
    beta: f64,
}
impl Law {
    fn value(self, x: f64) -> f64 {
        let z = self.beta * (x - self.log_pc);
        match self.family {
            Family::Power => -z.max(0.),
            Family::Hill => -z.exp().ln_1p(),
            Family::Saturation => -z.exp().ln_1p() / self.beta,
        }
    }
    fn loss(self, x: &[f64], y: &[f64]) -> f64 {
        x.iter()
            .zip(y)
            .map(|(&a, &b)| (self.value(a) - b).powi(2))
            .sum()
    }
    fn fit(family: Family, x: &[f64], y: &[f64]) -> Self {
        if matches!(family, Family::Power) {
            return Self::power(x, y);
        }
        let bounds = if matches!(family, Family::Hill) {
            (0.01, 1.)
        } else {
            (0.1, 4.)
        };
        // Profile out log Pc before narrowing the beta search. This follows
        // the long, curved valleys in the two-parameter loss surface.
        let mut best = Self::profile(family, x, y, bounds.0);
        let mut loss = best.loss(x, y);
        let mut range = bounds;
        for steps in [24, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6] {
            let step = (range.1 - range.0) / steps as f64;
            for i in 0..=steps {
                let candidate = Self::profile(family, x, y, range.0 + i as f64 * step);
                let error = candidate.loss(x, y);
                if error < loss {
                    loss = error;
                    best = candidate;
                }
            }
            range = (
                (best.beta - step).max(bounds.0),
                (best.beta + step).min(bounds.1),
            );
        }
        best
    }
    fn profile(family: Family, x: &[f64], y: &[f64], beta: f64) -> Self {
        let mut lo = 0.001_f64.ln();
        let mut hi = 1000_f64.ln();
        let scale = if matches!(family, Family::Hill) {
            1.
        } else {
            1. / beta
        };
        // The loss derivative in log Pc has this sign. Drop the constant
        // positive 2*scale*beta. An optimum at either bound is allowed.
        for _ in 0..34 {
            let c = (lo + hi) * 0.5;
            let mut g = 0.;
            for (&a, &b) in x.iter().zip(y) {
                let e = (beta * (a - c)).exp();
                g += (-e.ln_1p() * scale - b) * (e / (1. + e));
            }
            if g < 0. { lo = c } else { hi = c }
        }
        Self {
            family,
            log_pc: (lo + hi) * 0.5,
            beta,
        }
    }
    fn power(x: &[f64], y: &[f64]) -> Self {
        // y = intercept - beta*x with beta in [0.01,1] and
        // beta*lo <= intercept <= beta*hi. Test the interior and four edges.
        let lo = 0.001_f64.ln();
        let hi = x[0] - 1e-6;
        let mean = |z: &[f64]| z.iter().sum::<f64>() / z.len() as f64;
        let (xm, ym) = (mean(x), mean(y));
        let fixed_beta = |beta: f64| Self {
            family: Family::Power,
            beta,
            log_pc: (xm + ym / beta).clamp(lo, hi),
        };
        let fixed_pc = |c: f64| {
            let xy = x.iter().zip(y).map(|(&a, &b)| (c - a) * b).sum::<f64>();
            let xx = x.iter().map(|a| (c - a).powi(2)).sum::<f64>();
            Self {
                family: Family::Power,
                beta: (xy / xx).clamp(0.01, 1.),
                log_pc: c,
            }
        };
        [
            fixed_beta((-slope(x, y)).max(0.01)),
            fixed_beta(0.01),
            fixed_beta(1.),
            fixed_pc(lo),
            fixed_pc(hi),
        ]
        .into_iter()
        .min_by(|a, b| a.loss(x, y).total_cmp(&b.loss(x, y)))
        .unwrap()
    }
}

// Dykstra projections onto adjacent slope constraints. For each pair the
// correction is antisymmetric, so one stored scalar per pair suffices.
fn project(x: &[f64], y: &mut [f64]) {
    let mut residual = [0.; N];
    for _ in 0..4096 {
        let mut movement = 0_f64;
        for i in 1..x.len() {
            let d = y[i] - y[i - 1] + 2. * residual[i];
            let correction = (d - d.clamp(x[i - 1] - x[i], 0.)) * 0.5;
            let shift = correction - residual[i];
            residual[i] = correction;
            y[i - 1] += shift;
            y[i] -= shift;
            movement = movement.max(shift.abs());
        }
        if movement < 1e-12 {
            return;
        }
    }
    panic!("slope projection did not converge");
}
fn slope(x: &[f64], y: &[f64]) -> f64 {
    let xc = x.iter().sum::<f64>() / x.len() as f64;
    let numerator = x.iter().zip(y).map(|(a, b)| (a - xc) * b).sum::<f64>();
    let denominator = x.iter().map(|a| (a - xc).powi(2)).sum::<f64>();
    (numerator / denominator).clamp(-1., 0.)
}
pub(super) struct Models {
    laws: [Law; 3],
    spline: [f64; N],
    tail: f64,
}
impl Models {
    pub(super) fn train(knots: &[Curve; N]) -> Self {
        let x = KNOTS.map(log_depth);
        let mut y = knots.map(|c| log_excess(c.median()));
        let start = y.iter().position(|v| *v < 0.).unwrap();
        assert!(start < TAIL && y[TAIL..].iter().all(|&v| v < 0.));
        let laws = [Family::Power, Family::Hill, Family::Saturation]
            .map(|f| Self::fit_interior(f, &x, &y, knots));
        // Unconditional medians with endpoint mass >= 0.5 are fixed at 1.
        // Enforce shape on the interior segment only.
        let mut j = start;
        while j < N {
            if y[j] == 0. {
                j += 1;
                continue;
            }
            let end = (j..N).find(|&i| y[i] == 0.).unwrap_or(N);
            project(&x[j..end], &mut y[j..end]);
            j = end;
        }
        let tail = slope(&x[TAIL..], &y[TAIL..]);
        Self {
            laws,
            spline: y,
            tail,
        }
    }
    fn fit_interior(f: Family, x: &[f64; N], y: &[f64; N], knots: &[Curve; N]) -> Law {
        let mut xs = Vec::new();
        let mut ys = Vec::new();
        for j in 0..N {
            if knots[j].one < 0.5 {
                xs.push(x[j]);
                ys.push(y[j]);
            }
        }
        Law::fit(f, &xs, &ys)
    }
    pub(super) fn predict(&self, knots: &[Curve; N], d: i32) -> [(&'static str, Fit); 7] {
        let (i, j, t) = curve::bracket(d);
        let a = &knots[i];
        let b = &knots[j];
        let reg = curve::interpolate(a, b, a, b, t);
        let x = log_depth(d);
        let adjust = |y: f64| {
            let p = reg.one;
            let v = alpha(y);
            let median = if p >= 0.5 {
                1.
            } else if a.one >= 0.5 || b.one >= 0.5 {
                // Interpolate from the non-endpoint knot to the 50% mass crossing.
                let q = a.one.min(b.one);
                v + (1. - v) * (p - q) / (0.5 - q)
            } else {
                v
            };
            curve::recenter(a, b, a, b, t, median)
        };
        let eval_x = if reg.one < 0.5 && a.one >= 0.5 {
            log_depth(KNOTS[j])
        } else if reg.one < 0.5 && b.one >= 0.5 {
            log_depth(KNOTS[i])
        } else {
            x
        };
        let trend = (x - log_depth(KNOTS[LAST])).max(0.) * self.tail;
        let spline = if a.one >= 0.5 {
            self.spline[j]
        } else if b.one >= 0.5 {
            self.spline[i]
        } else {
            self.spline[i] + t * (self.spline[j] - self.spline[i]) + trend
        };
        let extension = if d > KNOTS[LAST] {
            adjust(log_excess(reg.q50) + trend)
        } else {
            curve::interpolate(a, b, a, b, t)
        };
        let [power, hill, saturation] = self.laws.map(|law| adjust(law.value(eval_x)));
        // Exploratory follow-up. Keep both endpoints exactly reproducible.
        let blend = if d <= 4500 {
            reg.q50
        } else if d >= 10000 {
            saturation.q50
        } else {
            let weight = (x - log_depth(4500)) / (log_depth(10000) - log_depth(4500));
            reg.q50 + weight * (saturation.q50 - reg.q50)
        };
        [
            ("Blend", curve::recenter(a, b, a, b, t, blend)),
            ("Power", power),
            ("Hill", hill),
            ("Saturation", saturation),
            ("Spline", adjust(spline)),
            ("Extension", extension),
            ("Region", reg),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn projected_slope_bounds_and_center() {
        let x = [0., 1., 2., 3., 4.];
        let mut y = [-1., -0.5, -4., -2., -5.];
        let old: f64 = y.iter().sum();
        project(&x, &mut y);
        for w in y.windows(2) {
            assert!((-1.00000001..=1e-8).contains(&(w[1] - w[0])))
        }
        assert!((y.iter().sum::<f64>() - old).abs() < 1e-10);
        let mut z = [-1., -4.];
        project(&[1., 2.], &mut z);
        assert_eq!(z, [-2., -3.]);
        assert!((slope(&x, &[0., -0.5, -1., -1.5, -2.]) + 0.5).abs() < 1e-12);
    }
    #[test]
    fn functional_bounds() {
        for family in [Family::Power, Family::Hill, Family::Saturation] {
            let law = Law {
                family,
                log_pc: 2_f64.ln(),
                beta: 0.75,
            };
            let mut prev = 1.;
            let mut rate = 0.;
            for d in [1, 10, 50, 200, 1000, 10_000, 20_000, 1_000_000] {
                let a = alpha(law.value(log_depth(d)));
                assert!((LOW..=prev).contains(&a));
                assert!(d as f64 * a >= rate);
                prev = a;
                rate = d as f64 * a;
            }
        }
        let sat = Law {
            family: Family::Saturation,
            log_pc: 2_f64.ln(),
            beta: 1.,
        };
        let excess = 2e6 * (alpha(sat.value(1e6_f64.ln())) - LOW);
        assert!((excess - 4. * (1. - LOW)).abs() < 1e-5);
    }
    #[test]
    fn fits_known_curves() {
        let x = KNOTS.map(log_depth);
        for family in [Family::Power, Family::Hill, Family::Saturation] {
            let reference = Law {
                family,
                log_pc: 0.2_f64.ln(),
                beta: 0.65,
            };
            let y = x.map(|v| reference.value(v));
            let law = Law::fit(family, &x[4..], &y[4..]);
            for i in 4..N {
                assert!(
                    (law.value(x[i]) - y[i]).abs() < 1e-5,
                    "{family:?} {} {}",
                    law.log_pc,
                    law.beta
                );
            }
        }
    }
}
