//! V16 smooths the covered side. V17 also preserves the hard-switch
//! daily extrema, including any ties. Direct observations take priority.
use super::*;

fn distance(grid: &[[f64; 2]], west: usize, i: usize, len: usize) -> Option<usize> {
    let off = |j| !outage::available(grid, j, west);
    if off(i) {
        return None;
    }
    (1..=6).find(|&d| i.checked_sub(d).is_some_and(off) || (i + d < len && off(i + d)))
}

fn mix(value: f64, fallback: f64, d: usize, limits: Option<[f64; 2]>) -> f64 {
    let u = d as f64 / 7.;
    let blended = fallback + u * u * (3. - 2. * u) * (value - fallback);
    match limits {
        Some([lo, hi]) if value == lo || value == hi => value,
        Some([lo, hi]) => blended.clamp(lo, hi),
        None => blended,
    }
}

pub(super) fn apply(
    grid: &[[f64; 2]],
    west: usize,
    x: &[f64],
    pred: &mut [f64],
    fallback: &[u8],
    guard: bool,
) -> Result<()> {
    // The caller just verified every T13 key and value in outage::restore.
    ensure!(pred.len() == x.len() && (5..=8).contains(&west));
    let mut rows = fallback.chunks_exact(12);
    let mut start = 0;
    while start < pred.len() {
        let end = (start + 24 - (start + FIRST % 24 - west) % 24).min(pred.len());
        let limits = guard.then(|| extremes(&pred[start..end]));
        for i in start..end {
            if x[i].is_finite() {
                continue;
            }
            let row = rows.next().context("missing taper input")?;
            if let Some(d) = distance(grid, west, i, pred.len()) {
                let t = f64::from_le_bytes(row[4..].try_into()?);
                pred[i] = mix(pred[i], t, d, limits);
            }
        }
        if let Some(pair) = limits {
            ensure!(extremes(&pred[start..end]) == pair);
        }
        start = end;
    }
    ensure!(rows.next().is_none() && rows.remainder().is_empty());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn both_edges_and_window_bounds() {
        let mut grid = vec![[0., 1.]; 8];
        grid[3] = [f64::NAN; 2];
        for west in 5..=8 {
            let loss = 48 + west - 8;
            let back = loss + 48;
            for d in 1..=6 {
                assert_eq!(distance(&grid, west, loss - d, 144), Some(d));
                assert_eq!(distance(&grid, west, back + d - 1, 144), Some(d));
            }
            for i in [0, loss - 7, loss, back - 1, back + 6, 143] {
                assert_eq!(distance(&grid, west, i, 144), None);
            }
        }
    }
    #[test]
    fn smoothstep_weights_and_limits() {
        for (i, w) in [19., 68., 135., 208., 275., 324.].into_iter().enumerate() {
            assert!((mix(343., 0., i + 1, None) - w).abs() < 1e-10);
        }
        let guard = Some([0., 10.]);
        assert_eq!(mix(10., 3., 1, guard), 10.);
        assert_eq!(mix(0., 5., 1, guard), 0.);
        assert_eq!(mix(4., -20., 1, guard), 0.);
        assert_eq!(mix(4., 20., 1, guard), 10.);
    }
    #[test]
    fn preserve_reports_and_true_day_limits() -> Result<()> {
        let mut grid = [[0., 1.]; 7];
        grid[3] = [f64::NAN; 2];
        let mut x = [f64::NAN; 120];
        x[42] = 4.;
        let mut hard = [5.; 120];
        hard[42] = 4.;
        hard[43] = 8.;
        let mut fallback = Vec::new();
        for (i, v) in x.iter().enumerate() {
            if v.is_nan() {
                put_at(&mut fallback, 0, i, &[0.])?;
            }
        }
        let mut plain = hard;
        apply(&grid, 5, &x, &mut plain, &fallback, false)?;
        assert_eq!(plain[42], 4.);
        assert!(plain[43] < 8.);
        apply(&grid, 5, &x, &mut hard, &fallback, true)?;
        assert_eq!(&hard[42..46], &[4., 8., 4., 5.]);
        Ok(())
    }
}
