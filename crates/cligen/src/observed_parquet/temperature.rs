//! bounded_smooth_v1. Binary64 degrees Celsius throughout. See
//! SPEC-OBSERVED-HOURLY-PARQUET for the objective and sweep order.
use super::Weather;

#[derive(Clone, Copy)]
pub(super) struct Target {
    base: f64,
    lower: f64,
    upper: f64,
}

pub(super) fn targets(day: &Weather, x: &[f64; 24]) -> Result<[Target; 24], String> {
    let (lower, upper) = (day.tmin, day.tmax);
    if lower == upper {
        return Ok([Target {
            base: lower,
            lower,
            upper,
        }; 24]);
    }
    let (mut low, mut high) = (0, 0);
    for i in 1..24 {
        if x[i] < x[low] {
            low = i;
        }
        if x[i] > x[high] {
            high = i;
        }
    }
    let span = x[high] - x[low];
    if span == 0. || !span.is_finite() {
        return Err(format!(
            "flat temperature donor or span overflow on {}",
            day.date
        ));
    }
    let mut target = x.map(|t| {
        let fraction = (t - x[low]) / span;
        Target {
            base: lower + (upper - lower) * fraction,
            lower,
            upper,
        }
    });
    target[low].upper = lower;
    target[high].lower = upper;
    Ok(target)
}

// Minimize along one coordinate holding its neighbors fixed. The diagonal
// is one plus the number of edges. Only the series ends have one neighbor.
fn sweep(targets: &[Target], y: &mut [f64]) -> Result<f64, String> {
    let mut change = 0_f64;
    for (i, t) in targets.iter().enumerate() {
        if t.lower == t.upper {
            continue;
        }
        let mut sum = t.base;
        let mut weight = 1.;
        if i > 0 {
            sum += y[i - 1];
            weight += 1.;
        }
        if i + 1 < y.len() {
            sum += y[i + 1];
            weight += 1.;
        }
        if !sum.is_finite() {
            return Err(format!("hour {i}: temperature overflow"));
        }
        let next = (sum / weight).clamp(t.lower, t.upper);
        change = change.max((next - y[i]).abs());
        y[i] = next;
    }
    Ok(change)
}

pub(super) fn reconstruct(all: &[[Target; 24]]) -> Result<Vec<[f64; 24]>, String> {
    let mut air: Vec<_> = all
        .iter()
        .map(|t| t.map(|v| v.base.clamp(v.lower, v.upper)))
        .collect();
    for _ in 0..128 {
        if sweep(all.as_flattened(), air.as_flattened_mut())? <= 1e-12 {
            return Ok(air);
        }
    }
    Err("hourly air did not converge in 128 sweeps".into())
}

#[cfg(test)]
#[path = "temperature_tests.rs"]
mod tests;
