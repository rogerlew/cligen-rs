//! Offline station fits. Only visible values can contribute to any feature.
use super::*;
use epistat_impute::prelude::{
    Column as Feature, ImputeOptions, ImputeSpec, Incomplete, Seed, impute,
};

fn envelope(era: &[f64], i: usize) -> f64 {
    (-7..=7)
        .filter_map(|d| era.get((i as isize + 24 * d) as usize))
        .copied()
        .fold(0., f64::max)
}

// Use 365-day offsets. A leap crossing shifts the seasonal kernel at most one day.
fn history(obs: &[f64], era: &[f64], i: usize, light: f64) -> f64 {
    let mut sum = 0.;
    let mut weight = 4.;
    let band = 30. + 0.18 * light;
    for year in -3..=3 {
        for day in -14..=14 {
            let j = (i as isize + 24 * (year * 365 + day)) as usize;
            if i == j || j >= obs.len() || !obs[j].is_finite() {
                continue;
            }
            let w = 1. / (1. + ((era[j] - era[i]) / band).powi(2));
            sum += w * (obs[j] - era[j]);
            weight += w;
        }
    }
    sum / weight
}

fn edges(obs: &[f64], era: &[f64], i: usize, base: f64) -> f64 {
    let mut mix = base;
    for sign in [-1, 1] {
        for (k, w) in [0.45, 0.2, 0.08].into_iter().enumerate() {
            let j = (i as isize + sign * (k as isize + 1)) as usize;
            if j < obs.len() && obs[j].is_finite() {
                mix += w * (obs[j] - era[j] - base);
                break;
            }
        }
    }
    mix
}

fn mice(
    id: &str,
    obs: &[f64],
    era: &[f64],
    light: &[f64],
    extra: Option<&[f64]>,
) -> Result<Vec<f64>> {
    let rows: Vec<_> = (0..N).filter(|&i| light[i] > 0.).collect();
    let mut cols = vec![vec![]; 5 + usize::from(extra.is_some())];
    for &i in &rows {
        let features = [
            obs[i],
            era[i],
            light[i],
            era[i.saturating_sub(1)],
            era[(i + 1).min(N - 1)],
        ];
        for (col, v) in cols.iter_mut().zip(features) {
            col.push(v);
        }
        if let Some(hist) = extra {
            cols[5].push(hist[i]);
        }
    }
    let missing = cols
        .iter()
        .map(|v| v.iter().map(|x| x.is_nan()).collect::<Vec<_>>())
        .collect::<Vec<_>>();
    let data = Incomplete::new(
        cols.into_iter().map(Feature::Continuous).collect(),
        &missing,
    )?;
    let spec = ImputeSpec::default_for(&data)?;
    let opts = ImputeOptions {
        m: 16,
        max_iterations: 3,
        ..Default::default()
    };
    let digest = Sha256::digest(format!("solar-v1/{id}"));
    let result = impute(
        &data,
        &spec,
        &opts,
        Seed(u64::from_le_bytes(digest[..8].try_into()?)),
    )?;
    let mut values = vec![0.; N];
    for (j, &row) in result.missing_rows[0].iter().enumerate() {
        ensure!(obs[rows[row]].is_nan());
        values[rows[row]] = result.values[0].iter().map(|v| v[j]).sum::<f64>() / 16.;
    }
    Ok(values)
}

fn estimate(y: f64, grid: f64, light: f64, bias: f64, adj: f64, pmm: [f64; 2]) -> [f64; 6] {
    if y.is_finite() {
        return [y; 6];
    }
    if light == 0. {
        return [0.; 6];
    }
    let s2 = (grid + adj).max(0.);
    [
        grid,
        (grid + bias).max(0.),
        s2,
        pmm[0],
        pmm[1],
        (s2 + pmm[1]) / 2.,
    ]
}

pub(super) fn predict(id: &str, obs: &[f64], era: &[f64], window: Window) -> Result<DataFrame> {
    // The pinned experiment requires support across the entire interval.
    ensure!(obs.len() == N && era.len() == N && obs[0].is_finite() && obs[N - 1].is_finite());
    let light: Vec<_> = (0..N).map(|i| envelope(era, i)).collect();
    let bias: Vec<_> = (0..N)
        .map(|i| {
            if light[i] == 0. {
                0.
            } else {
                history(obs, era, i, light[i])
            }
        })
        .collect();
    let pmm = if window == Window::Development {
        Some((
            mice(id, obs, era, &light, None)?,
            mice(id, obs, era, &light, Some(&bias))?,
        ))
    } else {
        None
    };
    let count = if pmm.is_some() { 6 } else { 3 };
    let mut result = df!("hour"=>window.axis(),"light"=>&light)?;
    let mut cols: [Vec<f64>; 6] = std::array::from_fn(|_| Vec::with_capacity(N));
    for i in 0..N {
        let pred = estimate(
            obs[i],
            era[i],
            light[i],
            bias[i],
            edges(obs, era, i, bias[i]),
            pmm.as_ref().map_or([0.; 2], |(a, b)| [a[i], b[i]]),
        );
        for (c, x) in cols.iter_mut().take(count).zip(pred) {
            ensure!(x.is_finite() && x >= 0.);
            c.push(x);
        }
    }
    for (k, v) in cols.into_iter().take(count).enumerate() {
        result.with_column(Series::new(format!("S{k}").into(), v).into())?;
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn history_excludes_target_and_missing() {
        let mut obs = vec![f64::NAN; 100];
        let era = vec![100.; 100];
        obs[24] = 110.;
        obs[48] = 1000.;
        assert_eq!(history(&obs, &era, 48, 100.), 2.);
        obs[48] = f64::NAN;
        assert_eq!(history(&obs, &era, 48, 100.), 2.);
        assert_eq!(history(&obs, &era, 49, 100.), 0.);
        assert_eq!(edges(&obs, &era, 25, 0.), 4.5);
        assert_eq!(edges(&obs, &era, 28, 1.), 1.);
    }
    #[test]
    fn preserve_visible_and_stop_in_dark() {
        assert_eq!(estimate(9., 0., 0., 0., 0., [0.; 2]), [9.; 6]);
        assert_eq!(estimate(f64::NAN, 0., 0., 1., 2., [1.; 2]), [0.; 6]);
        assert_eq!(
            estimate(f64::NAN, 1., 4., -2., -2., [4.; 2]),
            [1., 0., 0., 4., 4., 2.]
        );
    }
}

#[test]
fn refuse_to_extend_support() {
    let era = vec![1.; N];
    for index in [0, N - 1] {
        let mut obs = vec![1.; N];
        obs[index] = f64::NAN;
        assert!(predict("test", &obs, &era, Window::Development).is_err());
    }
}
