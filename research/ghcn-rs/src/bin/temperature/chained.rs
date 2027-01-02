//! Masked PMM experiments. Daily fits learn only from entirely visible days.
use super::*;
use epistat_impute::prelude::*;

const CHAINS: usize = 16;
fn fit(id: &str, k: usize, cols: Vec<Vec<f64>>) -> Result<Imputed> {
    let missing = cols
        .iter()
        .map(|v| v.iter().map(|x| x.is_nan()).collect::<Vec<_>>())
        .collect::<Vec<_>>();
    let data = Incomplete::new(cols.into_iter().map(Column::Continuous).collect(), &missing)?;
    let spec = ImputeSpec::default_for(&data)?;
    let opts = ImputeOptions {
        m: CHAINS,
        max_iterations: 3,
        ..Default::default()
    };
    let seed = u64::from_str_radix(
        &hash(format!("temperature-v1/{id}/T{k}").as_bytes())[..16],
        16,
    )?;
    Ok(impute(&data, &spec, &opts, Seed(seed))?)
}
pub(super) fn hourly(
    id: &str,
    x: &[f64],
    departures: Vec<f64>,
    corrected: &[f64],
    era: &[f64],
    axis: &Axis,
) -> Result<Vec<f64>> {
    let mut cols = vec![x.to_vec(), corrected.to_vec(), era.to_vec()];
    if departures.iter().filter(|v| v.is_finite()).count() >= 32 {
        cols.push(departures);
    }
    for j in 0..4 {
        cols.push(axis.season.iter().map(|v| v[j]).collect());
    }
    let result = fit(id, 7, cols)?;
    let mut pred = x.to_vec();
    for (j, &i) in result.missing_rows[0].iter().enumerate() {
        ensure!(x[i].is_nan());
        pred[i] = result.values[0].iter().map(|chain| chain[j]).sum::<f64>() / CHAINS as f64;
    }
    Ok(pred)
}

// Treat every predictor day as a full outage, including the training rows.
// Only neighboring dates may provide observed boundary residuals.
fn proxy(x: &[f64], base: &[f64], d: usize) -> [f64; 2] {
    let mut p = [0.; 26];
    p[1..25].copy_from_slice(&base[d..d + 24]);
    if d > 0 && d + 24 < x.len() {
        let mut y = [f64::NAN; 26];
        y[0] = x[d - 1];
        y[25] = x[d + 24];
        p[0] = base[d - 1];
        p[25] = base[d + 24];
        endpoints(&y, &mut p, false);
    }
    extremes(&p[1..25])
}

pub(super) fn daily(
    id: &str,
    x: &[f64],
    west: usize,
    base: &[f64],
    era: &[f64],
    grid: &[[f64; 2]],
    axis: &Axis,
) -> Result<BTreeMap<usize, [f64; 2]>> {
    let starts = days(west).collect::<Vec<_>>();
    let mut cols = (0..12)
        .map(|_| Vec::with_capacity(starts.len()))
        .collect::<Vec<_>>();
    for &d in &starts {
        let slice = &x[d..d + 24];
        let [lo, hi] = if slice.iter().all(|z| z.is_finite()) {
            extremes(slice)
        } else {
            [f64::NAN; 2]
        };
        let [a, b] = proxy(x, base, d);
        let [u, v] = extremes(&era[d..d + 24]);
        let [g, h] = grid[label(d)];
        let [q, r] = grid[label(d + 23)];
        for (col, val) in cols.iter_mut().zip([
            lo,
            hi,
            a,
            b,
            u,
            v,
            g,
            h,
            q,
            r,
            axis.season[d][0],
            axis.season[d][1],
        ]) {
            col.push(val);
        }
    }
    let result = fit(id, 9, cols)?;
    ensure!(result.missing_rows[0] == result.missing_rows[1]);
    let mut out = BTreeMap::new();
    for (i, &row) in result.missing_rows[0].iter().enumerate() {
        let d = starts[row];
        let [min, max] = extremes(&x[d..d + 24]);
        let mut pair = [0.; 2];
        for j in 0..CHAINS {
            let a = result.values[0][j][i];
            let b = result.values[1][j][i];
            ensure!(a.is_finite() && b.is_finite());
            pair[0] += a.min(b).min(min) / CHAINS as f64;
            pair[1] += a.max(b).max(max) / CHAINS as f64;
        }
        pair[0] = pair[0].min(min);
        pair[1] = pair[1].max(max);
        ensure!(out.insert(d, pair).is_none());
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn outage_covariates_never_copy_training_days() {
        let mut x = [10.; 26];
        let base = [5.; 26];
        let before = proxy(&x, &base, 1);
        x[1..25].fill(-30.);
        assert_eq!(proxy(&x, &base, 1), before);
        x[1..25].fill(f64::NAN);
        assert_eq!(proxy(&x, &base, 1), before);
        x[0] = -10.;
        assert_ne!(proxy(&x, &base, 1), before);
    }
}
