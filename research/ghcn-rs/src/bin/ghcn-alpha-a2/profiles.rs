//! A8 evaluates the frozen Bounds inverse CDF on the supplied depth and rank.
//! The observed file contains integer depths only. The generated file adds a
//! separate f64 rank per day. All records are little endian, per site/month.
use super::*;
fn inverse<const N: usize>(
    knots: &Knots,
    models: &depth::Models,
    cal: &[Calibration; 4],
    d: i32,
    probs: [f64; N],
) -> [f64; N] {
    let (lo, hi, t) = curve::bracket(d);
    let (a, b) = (&knots[lo], &knots[hi]);
    let base = curve::summarize(a, b, a, b, t, center(models, knots, d), probs);
    let q = at_probs((0, 0, 0, 0), d, cal, base, probs)[5].q;
    assert!(q.iter().all(|v| (LOW..=1.).contains(v)));
    q
}
pub(super) fn sample(
    id: &str,
    j: usize,
    knots: &Knots,
    models: &depth::Models,
    cal: &[Calibration; 4],
) {
    for (kind, size) in [("obs", 4), ("gen", 12)] {
        let file = format!("{id}-{j}.{kind}");
        let data = std::fs::read(format!("run/{file}")).unwrap();
        assert_eq!(data.len() % size, 0);
        let mut out = Vec::new();
        for row in data.chunks_exact(size) {
            let d = i32::from_le_bytes(row[..4].try_into().unwrap());
            out.extend_from_slice(&row[..4]);
            if size == 4 {
                let q = inverse::<64>(
                    knots,
                    models,
                    cal,
                    d,
                    std::array::from_fn(|i| (i as f64 + 0.5) / 64.),
                );
                assert!(q.windows(2).all(|w| w[0] <= w[1] + 1e-14));
                for v in q {
                    out.extend_from_slice(&v.to_le_bytes())
                }
            } else {
                let u = f64::from_le_bytes(row[4..].try_into().unwrap());
                assert!((0.0..1.).contains(&u));
                let v = inverse(knots, models, cal, d, [u])[0];
                out.extend_from_slice(&v.to_le_bytes())
            }
        }
        std::fs::write(format!("draw/{file}"), out).unwrap();
    }
}
