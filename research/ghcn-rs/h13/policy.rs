//! The only input to the transition is the masked station anchor axis.
//! The H12 short-gap flag and H13 weight share the same run boundaries.
use super::resolve;

#[derive(Clone, Copy, Default)]
pub(super) struct Gap {
    short: bool,
    weight: f64,
}
fn weight(d: usize) -> f64 {
    let u = (d.saturating_sub(3).min(4) as f64) / 4.;
    1. - u * u * (3. - 2. * u)
}
pub(super) fn gaps(anchors: &[f64]) -> Vec<Gap> {
    let mut runs = vec![Gap::default(); anchors.len()];
    let mut start = None;
    for (i, x) in anchors.iter().enumerate() {
        if x.is_finite() {
            if let Some(a) = start {
                let size = i - a;
                for (j, g) in runs[a..i].iter_mut().enumerate() {
                    g.short = size <= 6;
                    g.weight = weight((j + 1).min(size - j));
                }
            }
            start = Some(i + 1);
        }
    }
    runs
}

// The pair returned here passes through the same observation-preserving
// resolver as both controls. Saturate each branch before mixing.
fn blend(raw: [f64; 3], air: f64, d6: f64, d9: f64, w: f64) -> f64 {
    if w == 0. {
        return d6;
    }
    if w == 1. {
        return d9;
    }
    let a = resolve(raw, air, d6, true).td;
    let b = resolve(raw, air, d9, true).td;
    a + w * (b - a)
}

pub(super) fn predictions(
    continental: bool,
    prism: bool,
    g: Gap,
    raw: [f64; 3],
    models: &[(f64, f64); 10],
) -> [(i32, (f64, f64)); 6] {
    let (air, d6) = models[6];
    let (_, d9) = models[9];
    assert_eq!(air, models[9].0);
    let d13 = if prism {
        d9
    } else {
        blend(raw, air, d6, d9, g.weight)
    };
    [
        (6, models[6]),
        (9, models[9]),
        (10, models[if prism { 9 } else { 6 }]),
        (11, models[if continental { 9 } else { 6 }]),
        (12, models[if prism || g.short { 9 } else { 6 }]),
        (13, (air, d13)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_taper_and_support() {
        let mut x = [f64::NAN; 20];
        x[1] = 3.;
        x[17] = 6.;
        let g = gaps(&x);
        assert_eq!(g[0].weight, 0.);
        assert_eq!(g[18].weight, 0.);
        for (j, w) in [1., 1., 1., 0.84375, 0.5, 0.15625, 0., 0.]
            .into_iter()
            .enumerate()
        {
            assert_eq!(g[2 + j].weight, w);
            assert_eq!(g[16 - j].weight, w);
        }
        for len in 1..=6 {
            let mut y = vec![f64::NAN; len + 2];
            y[0] = 0.;
            y[len + 1] = 0.;
            assert!(gaps(&y)[1..=len].iter().all(|a| a.short && a.weight == 1.));
        }
    }
    #[test]
    fn mix_resolved_dew_and_keep_reports() {
        let raw = [f64::NAN; 3];
        assert_eq!(blend(raw, 5., 7., 1., 0.5), 3.);
        assert_eq!(blend([5., f64::NAN, 2.], 5., 7., 1., 0.5), 2.);
        let mut models = [(5., 0.); 10];
        models[9].1 = 4.;
        let g = Gap {
            short: false,
            weight: 0.5,
        };
        assert_eq!(
            predictions(false, false, g, raw, &models)[5],
            (13, (5., 2.))
        );
        assert_eq!(predictions(true, true, g, raw, &models)[5], (13, (5., 4.)));
    }
}
