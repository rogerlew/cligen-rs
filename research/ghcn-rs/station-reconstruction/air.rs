use super::*;
use inputs::*;
include!("air_kernel.rs");
#[path = "chained.rs"]
mod chained;

pub(super) fn predict(
    s: &Target,
    axis: &Axis,
    x: &[f64],
    era: &[f64],
    prism: Option<&Prism>,
) -> Result<Vec<f64>> {
    let fit = Fit::new(x, era, axis);
    ensure!(fit.mean.n > 0);
    let mut pred: Vec<_> = axis
        .bin
        .iter()
        .enumerate()
        .map(|(i, &b)| era[i] + fit.bias[b].mean(0.))
        .collect();
    let mut local: Vec<_> = (0..s.len()).map(|_| Local::default()).collect();
    for e in links(s, "temperature")? {
        let mut donor = panel(s, &e, "temperature")?;
        let grid = weather(s, &e.cell, "temperature_2m")?;
        for (v, g) in donor.iter_mut().zip(&grid) {
            if (*v - *g).abs() > 25. {
                *v = f64::NAN;
            }
        }
        let calibration = Fit::new(&donor, &grid, axis);
        let weight = if s.prism {
            e.weight
        } else {
            1. / e.distance.powi(2)
        };
        for (i, &v) in donor.iter().enumerate() {
            if v.is_finite() {
                local[i].add(
                    weight,
                    e.dz,
                    v - (grid[i] + calibration.bias[axis.bin[i]].mean(0.)),
                );
            }
        }
    }
    let delta: Vec<_> = local.iter().map(|l| l.estimate(s.prism)).collect();
    if let Some(grid) = prism {
        for (v, d) in pred.iter_mut().zip(delta) {
            if d.is_finite() {
                *v += d;
            }
        }
        let pairs = chained::daily(&s.id, x, s.west, &pred, era, &grid.air, axis)?;
        endpoints(x, &mut pred, false);
        for (i, &y) in x.iter().enumerate() {
            if y.is_finite() {
                pred[i] = y;
            }
        }
        grid_adjust(axis, x, &mut pred, &grid.air);
        constrain(axis, x, &mut pred, s.west, &pairs, true)?;
    } else {
        pred = chained::hourly(&s.id, x, delta, &pred, era, axis)?;
    }
    bridge_singletons(x, &mut pred);
    Ok(pred)
}
