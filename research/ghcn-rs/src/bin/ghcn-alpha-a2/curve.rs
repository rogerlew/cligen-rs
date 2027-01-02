// Depths are integer hundredths of mm. A single tick must fit in 30 minutes.
pub const KNOTS: [i32; 19] = [
    10, 20, 30, 40, 50, 70, 100, 150, 200, 300, 500, 750, 1000, 1500, 2000, 3000, 4500, 6500, 10000,
];
pub(super) const LOW: f64 = 1. / 48.;
pub fn bracket(d: i32) -> (usize, usize, f64) {
    assert!(d > 0);
    let k = KNOTS.partition_point(|&x| x < d);
    if k == KNOTS.len() {
        return (k - 1, k - 1, 0.);
    }
    if k == 0 || KNOTS[k] == d {
        return (k, k, 0.);
    }
    let log = |d: i32| (d as f64 / KNOTS[k - 1] as f64).ln();
    (k - 1, k, log(d) / log(KNOTS[k]))
}
#[derive(Clone, Copy)]
pub struct Gauge([f64; 3]);
impl Gauge {
    pub fn new(lat: f64, lon: f64) -> Self {
        let (s, c) = lat.to_radians().sin_cos();
        let (y, x) = lon.to_radians().sin_cos();
        Self([x * c, y * c, s])
    }
    pub fn neighbors(i: usize, sites: &[Self]) -> Vec<usize> {
        // Squared chord distance has the same ordering as great-circle distance.
        let squared = |j: usize| {
            sites[i]
                .0
                .iter()
                .zip(sites[j].0)
                .map(|(x, y)| (x - y).powi(2))
                .sum::<f64>()
        };
        let mut other: Vec<_> = (0..sites.len()).filter(|&j| j != i).collect();
        other.sort_by(|&a, &b| squared(a).total_cmp(&squared(b)));
        let mut groups = vec![2; sites.len()];
        groups[i] = 0;
        for j in other.into_iter().take(16) {
            groups[j] = 1
        }
        groups
    }
}
#[derive(Clone, Copy)]
pub struct Sample {
    site: usize,
    depth: i32,
    pub alpha: f64,
}
impl Sample {
    pub fn new(site: usize, depth: i32, peak: i32) -> Self {
        assert!(depth > 0 && peak <= depth && depth <= 48 * peak);
        Self {
            site,
            depth,
            alpha: peak as f64 / depth as f64,
        }
    }
}
#[derive(Clone, Copy)]
pub struct Curve {
    pub(super) one: f64,
    body: [f64; 101],
}
pub struct Fit {
    pub q10: f64,
    pub q50: f64,
    pub q90: f64,
    pub q99: f64,
    pub mean: f64,
    pub one: f64,
}
fn mix(a: f64, b: f64, t: f64) -> f64 {
    a + t * (b - a)
}
fn quantile(q: &[f64; 101], p: f64) -> f64 {
    let x = (100. * p).clamp(0., 100.);
    let j = (x.floor() as usize).min(99);
    mix(q[j], q[j + 1], x - j as f64)
}
impl Curve {
    pub(super) fn median(&self) -> f64 {
        if self.one >= 0.5 {
            1.
        } else {
            quantile(&self.body, 0.5 / (1. - self.one))
        }
    }
}
// Values are pre-sorted by fraction. Separate the endpoint before computing
// the conditional quantile function of the remaining observations.
pub(super) fn empirical(rows: &[(f64, usize, f64)], multipliers: [f64; 3]) -> Curve {
    let mut weights = Vec::with_capacity(rows.len());
    let (mut sum, mut full) = (0., 0.);
    for &(a, j, w) in rows {
        let mass = w * multipliers[j];
        if mass <= 0. {
            continue;
        }
        if a == 1. {
            full += mass
        } else {
            sum += mass;
            weights.push((a, sum))
        }
    }
    assert!(sum + full > 0.);
    let mut body = [1.; 101];
    if sum > 0. {
        let mut j = 0;
        for (i, q) in body[..100].iter_mut().enumerate() {
            while weights[j].1 < sum * (i as f64 / 100.) {
                j += 1
            }
            *q = weights[j].0;
        }
    }
    Curve {
        one: full / (sum + full),
        body,
    }
}
pub fn knot(samples: &[Sample], k: i32, group: &[usize]) -> [Curve; 4] {
    // The fixture records multiples of 0.1 mm. One tick has no split.
    if k == 10 {
        return [Curve {
            one: 1.,
            body: [1.; 101],
        }; 4];
    }
    let mut rows = Vec::new();
    let mut totals = [0.; 3];
    for s in samples {
        if 2 * s.depth <= k || s.depth >= 2 * k {
            continue;
        }
        let w = 1. - (s.depth as f64 / k as f64).log2().abs();
        let j = group[s.site];
        totals[j] += w;
        rows.push((s.alpha, j, w));
    }
    let [local, near, far] = totals;
    assert!(local + near + far > 0.);
    if near + far == 0. {
        return [empirical(&rows, [1., 0., 0.]); 4];
    }
    let national = 1. / (near + far);
    let regional = |strength: f64| {
        if far == 0. {
            return [1., strength / near, 0.];
        }
        let n = strength / (near + 40.);
        [1., n, n * 40. / far]
    };
    [
        empirical(&rows, [1., 20. * national, 20. * national]),
        empirical(&rows, regional(20.)),
        empirical(&rows, regional(100.)),
        empirical(&rows, [0., national, national]),
    ]
}
fn median(a: &Curve, b: &Curve, t: f64) -> f64 {
    // Insert a depth knot at the transition to a median of exactly one.
    let p = mix(a.one, b.one, t);
    if p >= 0.5 {
        return 1.;
    }
    if a.one >= 0.5 {
        return mix(b.median(), 1., (p - b.one) / (0.5 - b.one));
    }
    if b.one >= 0.5 {
        return mix(a.median(), 1., (p - a.one) / (0.5 - a.one));
    }
    mix(a.median(), b.median(), t)
}
pub fn interpolate(a: &Curve, b: &Curve, left: &Curve, right: &Curve, t: f64) -> Fit {
    recenter(a, b, left, right, t, median(a, b, t))
}
pub(super) fn recenter(a: &Curve, b: &Curve, left: &Curve, right: &Curve, t: f64, q50: f64) -> Fit {
    summarize(a, b, left, right, t, q50, []).0
}
pub(super) fn summarize<const N: usize>(
    a: &Curve,
    b: &Curve,
    left: &Curve,
    right: &Curve,
    t: f64,
    q50: f64,
    probs: [f64; N],
) -> (Fit, [f64; N], f64) {
    let one = mix(a.one, b.one, t);
    if one == 1. {
        return (
            Fit {
                q10: 1.,
                q50: 1.,
                q90: 1.,
                q99: 1.,
                mean: 1.,
                one,
            },
            [1.; N],
            0.,
        );
    }
    // If dispersion donors all give one, use the local shape when available.
    let left = if left.one == 1. { a } else { left };
    let right = if right.one == 1. { b } else { right };
    // A pure endpoint has no interior shape. Extend its neighbor's body.
    let v = if left.one == 1. {
        1.
    } else if right.one == 1. {
        0.
    } else {
        t
    };
    let q = std::array::from_fn(|j| mix(left.body[j], right.body[j], v));
    let body = |p| quantile(&q, p);
    let anchor = 0.5 / (1. - one);
    let pivot = body(anchor);
    // Scale each side of the body around the desired unconditional median.
    // Integrate over quantile probability, splitting at the median kink.
    let adjust = |x: f64| {
        if one >= 0.5 {
            x
        } else if x == pivot {
            q50
        } else if x < pivot {
            mix(LOW, q50, (x - LOW) / (pivot - LOW))
        } else {
            mix(q50, 1., (x - pivot) / (1. - pivot))
        }
    };
    let at = |p: f64| {
        if p >= 1. - one {
            1.
        } else {
            adjust(body(p / (1. - one)))
        }
    };
    let mut integral = 0.;
    let mut positive = 0.;
    for j in 0..100 {
        let u = j as f64 / 100.;
        let w = (j + 1) as f64 / 100.;
        let x = adjust(q[j]);
        let y = adjust(q[j + 1]);
        // Area above the median in the continuous body, excluding the atom.
        if w > anchor {
            positive += ((x - q50).max(0.) + (y - q50)) * (w - u.max(anchor)) / 2.;
        }
        integral += if u < anchor && anchor < w {
            ((x + q50) * (anchor - u) + (y + q50) * (w - anchor)) / 2.
        } else {
            (x + y) * (w - u) / 2.
        };
    }
    (
        Fit {
            q10: at(0.1),
            q50,
            q90: at(0.9),
            q99: at(0.99),
            mean: one + (1. - one) * integral,
            one,
        },
        probs.map(at),
        positive * (1. - one),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn endpoints_and_log_depth() {
        assert_eq!(bracket(10001), (18, 18, 0.));
        assert_eq!(bracket(20), (1, 1, 0.));
        let (a, b, t) = bracket(120);
        assert_eq!((a, b), (6, 7));
        assert!((t - 1.2_f64.ln() / 1.5_f64.ln()).abs() < 1e-12);
        let c = knot(&[], 10, &[])[0];
        let p = interpolate(&c, &c, &c, &c, 0.);
        assert_eq!([p.q10, p.q50, p.q90, p.q99, p.mean, p.one], [1.; 6]);
    }
    #[test]
    fn nearest_across_dateline() {
        let mut s = vec![Gauge::new(0., 20.); 18];
        s[0] = Gauge::new(0., 179.9);
        s[17] = Gauge::new(0., -179.9);
        let n = Gauge::neighbors(0, &s);
        assert_eq!(n[0], 0);
        assert_eq!(n[17], 1);
        assert_eq!(n.iter().filter(|&&j| j == 1).count(), 16);
    }
    #[test]
    fn weighted_atom_and_local_fallback() {
        let v = [
            Sample::new(0, 100, 25),
            Sample::new(1, 100, 50),
            Sample::new(2, 100, 100),
        ];
        let c = knot(&v, 100, &[0, 1, 2]);
        assert!((c[0].one - 10. / 21.).abs() < 1e-12);
        assert!((c[1].one - 20. * 40. / 41. / 21.).abs() < 1e-12);
        assert_eq!(c[3].one, 0.5);
        assert_eq!(knot(&v, 100, &[0, 0, 0])[0].one, 1. / 3.);
    }
    fn uniform(one: f64, low: f64) -> Curve {
        Curve {
            one,
            body: std::array::from_fn(|i| mix(low, 1., i as f64 / 100.)),
        }
    }
    #[test]
    fn integration_and_crossing() {
        let a = uniform(0.25, 0.2);
        let b = uniform(0.75, 0.3);
        let fit = interpolate(&a, &a, &a, &a, 0.);
        assert!((fit.mean - 0.7).abs() < 1e-12);
        assert!((fit.q50 - (0.2 + 0.8 * 2. / 3.)).abs() < 1e-12);
        let crossing = interpolate(&a, &b, &a, &b, 0.5);
        assert_eq!(crossing.q50, 1.);
        let below = interpolate(&a, &b, &a, &b, 0.5 - 1e-9);
        assert!(below.q50 < 1. && below.q50 > 0.999999);
        for i in 0..=100 {
            let t = i as f64 / 100.;
            let x = interpolate(&a, &b, &a, &b, t);
            let y = interpolate(&a, &b, &b, &a, t);
            assert_eq!(x.one, y.one);
            assert_eq!(x.q50, y.q50);
            assert!(y.q10 <= y.q50 && y.q50 <= y.q90 && y.q90 <= y.q99 && y.q99 <= 1.);
            assert!((LOW..=1.).contains(&y.mean));
        }
    }
    #[test]
    fn no_dispersion_donors() {
        let c = uniform(0., 0.2);
        let pure = knot(&[], 10, &[])[0];
        let y = interpolate(&c, &c, &pure, &pure, 0.5);
        assert!((y.mean - 0.6).abs() < 1e-12);
        assert!(y.q99 < 1.);
    }
}

#[cfg(test)]
mod integration_tests {
    use super::*;
    #[test]
    fn excess_excludes_probability_at_one() {
        let c = Curve {
            one: 0.2,
            body: std::array::from_fn(|j| 0.2 + 0.8 * (j as f64 / 100.)),
        };
        // A mass of 0.8 uniform on [0.2,1) and 0.2 at one.
        let (fit, _, area) = summarize(&c, &c, &c, &c, 0., 0.7, [0.5]);
        assert!((fit.mean - 0.68).abs() < 1e-12);
        assert!((area - 0.045).abs() < 1e-12);
    }
}
