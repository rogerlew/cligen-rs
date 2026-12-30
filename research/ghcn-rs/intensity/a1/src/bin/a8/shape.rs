//! An equivalent daily storm, with zero rainfall outside [0,duration].
//! Time in hours, amount in mm, rates in mm/h and energy in MJ/ha.
const CAP: f64 = cligen::storm::TYMAX[1] as f64;
const FLOOR: f64 = 1.01;
fn mass(k: f64) -> f64 {
    -(-k).exp_m1()
}
fn ratio(k: f64) -> f64 {
    if k == 0. { 1. } else { k / mass(k) }
}
fn fraction(k: f64, d: f64) -> f64 {
    let w = (0.5 / d).min(1.);
    if k == 0. { w } else { mass(k * w) / mass(k) }
}
fn solve(mut hi: f64, test: impl Fn(f64) -> bool) -> f64 {
    let mut lo = 0.;
    for _ in 0..48 {
        let mid = (lo + hi) / 2.;
        if test(mid) { hi = mid } else { lo = mid }
    }
    (lo + hi) / 2.
}
fn slope(r: f64) -> f64 {
    assert!(r >= 1. && r.is_finite());
    if r > 35. {
        return r;
    }
    solve(r, |k| ratio(k) >= r)
}
#[derive(Clone, Copy)]
pub(super) struct Shape {
    pub d: f64,
    pub t: f64,
    pub r: f64,
    pub k: f64,
    pub limit: bool,
    pub long: bool,
    pub floor: bool,
}
impl Shape {
    pub fn legacy(d: f64, t: f64, r: f64) -> Self {
        Self {
            d,
            t,
            r,
            k: slope(r),
            limit: false,
            long: d == 24.,
            floor: r < 1.010001,
        }
    }
    pub fn direct(p: f64, t: f64, a: f64) -> Self {
        assert!((1. / 48. ..=1.).contains(&a));
        const R: f64 = 3.99;
        static K: std::sync::LazyLock<f64> = std::sync::LazyLock::new(|| slope(R));
        let mut k = *K;
        let mut d = if a == 1. {
            0.5
        } else {
            -0.5 * k / (-a * mass(k)).ln_1p()
        };
        let long = d > 24.;
        if long {
            d = 24.;
            k = solve(k, |x| fraction(x, d) >= a);
        }
        let floor = ratio(k) < FLOOR;
        let mut r = ratio(k).max(FLOOR);
        let limit = p * r / d > CAP;
        if limit {
            d = d.max(p * FLOOR / CAP);
            r = (CAP * d / p).max(FLOOR);
        }
        if floor || limit {
            k = slope(r)
        }
        assert!(p * r / d <= CAP + 1e-8);
        let delta = (a - fraction(k, d)).abs();
        assert!(limit || floor || delta < 1e-10, "{a} {d} {k} {delta}");
        Self {
            d,
            t,
            r,
            k,
            limit,
            long,
            floor,
        }
    }
    fn cdf(self, x: f64) -> f64 {
        if x <= 0. {
            return 0.;
        }
        if x >= 1. {
            return 1.;
        }
        if self.k == 0. {
            return x;
        }
        let t = self.t;
        if x < t {
            t * (-self.k * (1. - x / t)).exp() * mass(self.k * x / t) / mass(self.k)
        } else {
            t + (1. - t) * mass(self.k * (x - t) / (1. - t)) / mass(self.k)
        }
    }
    pub fn measure(self, p: f64) -> Stats {
        let Self { d, t, r, k, .. } = self;
        assert!(p > 0. && d > 0. && d <= 24. && (0. ..=1.).contains(&t));
        let n = (d * 12.).ceil() as usize;
        let mut buf = [0.; 6];
        let (mut prev, mut sum, mut moving, mut best, mut energy) = (0., 0., 0., 0f64, 0.);
        for j in 0..n {
            let c = if j + 1 == n {
                1.
            } else {
                self.cdf((j + 1) as f64 / (12. * d))
            };
            let rain = p * (c - prev);
            assert!(rain >= -1e-10);
            let rain = rain.max(0.);
            prev = c;
            sum += rain;
            moving += rain - buf[j % 6];
            buf[j % 6] = rain;
            best = best.max(moving);
            energy += rain * 0.29 * (1. - 0.72 * (-0.6 * rain).exp());
        }
        let continuous = 2. * p * fraction(k, d);
        let peak = p * r / d;
        let residual = (sum - p).abs();
        assert!(
            residual < 1e-8
                && best * 2. <= continuous + 1e-8
                && continuous <= peak + 1e-8
                && best >= p / 48. - 1e-8
                && energy.is_finite()
        );
        Stats {
            i: 2. * best,
            e: energy,
            cont: continuous,
            peak,
            residual,
        }
    }
}
#[derive(Clone, Copy, Default)]
pub(super) struct Stats {
    pub i: f64,
    pub e: f64,
    pub cont: f64,
    pub peak: f64,
    pub residual: f64,
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn analytic_and_discrete() {
        for d in [0.125, 0.5, 1., 6., 24.] {
            for r in [1.01, 1.5, 3.99, 55., 500.] {
                for t in [0., 0.001, 0.37, 0.5, 0.99, 1.] {
                    let s = Shape::legacy(d, t, r);
                    let q = s.measure(13.);
                    let start = t * (d - 0.5).max(0.) / d;
                    let actual = s.cdf(start + 0.5 / d) - s.cdf(start);
                    assert!((actual * 26. - q.cont).abs() < 1e-10);
                    if d <= 0.5 {
                        assert!((q.i - 26.).abs() < 1e-10);
                    }
                    assert!((ratio(s.k) - r).abs() < 1e-10);
                }
            }
        }
    }
    #[test]
    fn short_long_and_cap() {
        for a in [1. / 48., 0.024, 0.1, 0.5, 0.99999, 1.] {
            for p in [0.001, 1., 10., 100., 600.] {
                let s = Shape::direct(p, 0.64, a);
                let r = s.measure(p);
                assert!(r.peak <= CAP + 1e-8);
                if !s.limit && !s.floor {
                    assert!((r.cont - 2. * p * a).abs() < 1e-8)
                }
            }
        }
        assert!(Shape::direct(20., 0.2, 1.).limit);
        assert!(Shape::direct(1., 0.2, 0.04).long);
        assert_eq!(Shape::direct(0.01, 0.2, 1.).d, 0.5);
    }
}
