//! Validation-only fallback. Each local day spans two PRISM labels.
use super::*;

pub(super) fn available(grid: &[[f64; 2]], i: usize, west: usize) -> bool {
    let day = (i + FIRST % 24 - west) / 24;
    // Continental local midnights are 05Z through 08Z. Label 0
    // ends at 12Z on the first date. No extrapolation at either end.
    grid[day][0].is_finite() && grid[(day + 1).min(grid.len() - 1)][0].is_finite()
}

pub(super) fn restore(
    grid: &[[f64; 2]],
    west: usize,
    start: usize,
    x: &[f64],
    pred: &mut [f64],
    fallback: &[u8],
) -> Result<()> {
    ensure!((5..=8).contains(&west) && x.len() == pred.len());
    let mut rows = fallback.chunks_exact(12);
    ensure!(rows.remainder().is_empty());
    for (i, p) in pred.iter_mut().enumerate() {
        if x[i].is_finite() {
            continue;
        }
        let row = rows.next().context("missing T13")?;
        ensure!(u32::from_le_bytes(row[..4].try_into()?) as usize == start + i);
        let value = f64::from_le_bytes(row[4..].try_into()?);
        ensure!(value.is_finite());
        if !available(grid, i, west) {
            *p = value;
        }
    }
    ensure!(rows.next().is_none());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn midnight_edges_and_return() {
        let mut g = vec![[1., 2.]; 1097];
        g[3] = [f64::NAN; 2];
        for w in 5..=8 {
            let start = 48 + w - 8;
            assert!(available(&g, 0, w));
            assert!(available(&g, start - 1, w));
            assert!(!available(&g, start, w));
            assert!(!available(&g, start + 47, w));
            assert!(available(&g, start + 48, w));
            assert!(available(&g, N - 1, w));
        }
    }
    #[test]
    fn restore_only_missing_and_reject_bad_keys() -> Result<()> {
        let mut pred = [3., 4.];
        let mut bytes = vec![];
        put_at(&mut bytes, 0, 1, &[6.])?;
        let g = [[f64::NAN; 2], [1., 2.]];
        restore(&g, 8, 0, &[3., f64::NAN], &mut pred, &bytes)?;
        assert_eq!(pred, [3., 6.]);
        assert!(restore(&g, 8, 1, &[3., f64::NAN], &mut pred, &bytes).is_err());
        Ok(())
    }
}
