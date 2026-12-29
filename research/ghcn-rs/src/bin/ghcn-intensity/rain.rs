//! Fixed-offset local means of monthly maxima and dimensionless hourly features.
use anyhow::{Result, ensure};
use chrono::{Datelike, NaiveDate};
use polars_core::prelude::Series;

#[derive(Default, Clone, Copy)]
pub struct Month {
    pub years: u32,
    pub sum_mm_h: f64,
}
#[derive(Default)]
pub struct Rain {
    pub monthly: [Month; 12],
    pub complete_days: usize,
    pub wet: usize,
    pub features: [f64; 3],
}
fn day(r: &mut Rain, x: &[f64]) {
    r.complete_days += 1;
    // Sum integral tenths so that exactly 5 mm always qualifies.
    let tenths: [f64; 24] = std::array::from_fn(|i| (10. * x[i]).round());
    let x = &tenths;
    let total: f64 = x.iter().sum();
    if total < 50. {
        return;
    }
    let peak = x.iter().copied().fold(0., f64::max);
    let depth = |n| x.windows(n).map(|w| w.iter().sum()).fold(0., f64::max);
    for (v, d) in r.features.iter_mut().zip([depth(3), depth(6), total]) {
        *v += peak / d;
    }
    r.wet += 1;
}
fn hour(y: i32, m: u32) -> i64 {
    let epoch = NaiveDate::from_ymd_opt(1980, 1, 1).unwrap();
    (NaiveDate::from_ymd_opt(y, m, 1).unwrap() - epoch).num_days() * 24
}
pub fn summarize(first: i64, offset: i32, vals: &Series) -> Result<Rain> {
    let mut r = Rain::default();
    let begin = first + i64::from(offset);
    let source = vals.f64()?;
    ensure!(
        source
            .iter()
            .flatten()
            .all(|v| v.is_finite() && v >= 0. && (10. * v - (10. * v).round()).abs() < 1e-8),
        "expected nonnegative GHCNh rain in tenths of mm"
    );
    let x: Vec<_> = source.iter().map(|v| v.unwrap_or(f64::NAN)).collect();
    let end = begin + x.len() as i64;
    // Iterate entire local days only. No carry across missing or partial days.
    let mut t = ((begin.max(hour(1996, 1)) + 23) / 24) * 24;
    let mut peak = 0.0_f64;
    let mut days = 0;
    let epoch = NaiveDate::from_ymd_opt(1980, 1, 1).unwrap();
    while t + 24 <= end.min(hour(2026, 1)) {
        let date = epoch + chrono::Days::new((t / 24) as u64);
        let i = (t - begin) as usize;
        let values = &x[i..i + 24];
        if values.iter().all(|x| x.is_finite()) {
            day(&mut r, values);
            days += 1;
            peak = values.iter().copied().fold(peak, f64::max);
        }
        if date.succ_opt().unwrap().day() == 1 {
            if days == date.day() {
                let m = &mut r.monthly[date.month0() as usize];
                m.years += 1;
                m.sum_mm_h += peak;
            }
            days = 0;
            peak = 0.;
        }
        t += 24;
    }
    if r.wet > 0 {
        for f in &mut r.features {
            *f /= r.wet as f64;
        }
    }
    Ok(r)
}
#[cfg(test)]
mod tests {
    use super::*;
    use polars_core::prelude::NamedFrom;
    fn sample(t: i64, n: usize, hole: Option<usize>) -> Rain {
        let mut a = vec![Some(0.); n];
        a[n - 1] = Some(6.);
        if let Some(i) = hole {
            a[i] = None;
        }
        summarize(t + 8, -8, &Series::new("p".into(), a)).unwrap()
    }
    #[test]
    fn calendar_and_missingness() {
        for (y, n) in [(1999, 28), (2000, 29), (2020, 29)] {
            let t = hour(y, 2);
            let r = sample(t, n * 24, None);
            assert_eq!(r.monthly[1].years, 1);
            assert_eq!(r.monthly[1].sum_mm_h, 6.);
            assert_eq!(r.features, [1.; 3]);
            assert_eq!(sample(t, n * 24, Some(6)).monthly[1].years, 0);
            assert_eq!(sample(t + 1, n * 24 - 1, None).monthly[1].years, 0);
        }
        let r = sample(hour(1995, 12), 62 * 24, None);
        assert_eq!((r.monthly[11].years, r.monthly[0].years), (0, 1));
        let r = sample(hour(2025, 12), 62 * 24, None);
        assert_eq!((r.monthly[11].years, r.monthly[0].years), (1, 0));
        assert_eq!(r.monthly[11].sum_mm_h, 0.);
        let r = sample(hour(2010, 12), 62 * 24, None);
        assert_eq!((r.monthly[11].years, r.monthly[0].years), (1, 1));
        assert_eq!(
            sample(hour(2025, 12), 31 * 24 - 1, None).monthly[11].years,
            0
        );
    }
    #[test]
    fn exactly_five_mm_qualifies() {
        let mut x = [0.; 24];
        x[0] = 4.;
        x[1..11].fill(0.1);
        let mut r = Rain::default();
        day(&mut r, &x);
        assert_eq!(r.wet, 1);
        x[10] = 0.0;
        day(&mut r, &x);
        assert_eq!(r.wet, 1);
    }
    #[test]
    fn uniform_day() {
        let mut r = Rain::default();
        day(&mut r, &[1.; 24]);
        assert_eq!(r.features, [1. / 3., 1. / 6., 1. / 24.]);
    }
}
