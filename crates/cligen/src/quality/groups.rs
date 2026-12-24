//! Stable Group A and daily Group C quality metrics.
//!
//! Metrics v3 moves complete-period interannual, precipitation-structure,
//! event-descriptor, and winter calculations into focused modules so each
//! production function stays below the CRAP complexity cap.

use crate::quality::estimators::{adjusted_skew, finite, mean, pearson, sample_sd, spearman};
use crate::quality::intake::DailyValue;
use crate::quality::report::{
    ContrastCell, CorrPair, CorrSet, Covariation, CovariationDecade, DailyRangeMean, Months,
    ParCell, ParConvergence, ParDecade, ParParameter,
};
use crate::quality::targets::ParTargets;

/// One fixed 10-year block of contiguous rows.
pub struct DecadeSlice<'a> {
    pub decade: u32,
    pub start_year: i32,
    pub n_years: u32,
    pub rows: &'a [DailyValue],
}

/// Split the chronological row stream into fixed 10-year blocks from the
/// first simulated year.
#[must_use]
pub fn decade_slices(rows: &[DailyValue]) -> Vec<DecadeSlice<'_>> {
    let mut slices = Vec::new();
    if rows.is_empty() {
        return slices;
    }
    let origin = rows[0].year;
    let mut start = 0usize;
    while start < rows.len() {
        let decade = (rows[start].year - origin) / 10;
        let end = decade_end(rows, origin, decade, start);
        let block = &rows[start..end];
        slices.push(DecadeSlice {
            decade: u32::try_from(decade).expect("chronological intake keeps decades non-negative"),
            start_year: origin + decade * 10,
            n_years: distinct_years(block),
            rows: block,
        });
        start = end;
    }
    slices
}

fn decade_end(rows: &[DailyValue], origin: i32, decade: i32, start: usize) -> usize {
    let mut end = start + 1;
    while end < rows.len() && (rows[end].year - origin) / 10 == decade {
        end += 1;
    }
    end
}

/// Count distinct calendar years with at least one row.
#[must_use]
pub fn distinct_years(rows: &[DailyValue]) -> u32 {
    let mut count = 0u32;
    let mut current: Option<i32> = None;
    for row in rows {
        if current != Some(row.year) {
            count += 1;
            current = Some(row.year);
        }
    }
    count
}

// ---- group A ----

// Index once per scope, in chronological order. A transition belongs to
// the destination month, even across a year boundary, but the first row
// of a decade has no predecessor within that decade.
#[derive(Default)]
struct MonthSample<'a> {
    days: Vec<&'a DailyValue>,
    wet_amounts: Vec<f64>,
    opportunities: [u64; 2],
    wet_outcomes: [u64; 2],
}

type Sample<'a> = [MonthSample<'a>; 12];
type MonthEstimate = fn(&MonthSample<'_>) -> (Option<f64>, u64);

fn month_samples(rows: &[DailyValue]) -> Sample<'_> {
    let mut months = Sample::default();
    for (i, row) in rows.iter().enumerate() {
        let sample = &mut months[(row.month - 1) as usize];
        sample.days.push(row);
        if row.is_wet() {
            sample.wet_amounts.push(row.precip_mm);
        }
        if i > 0 {
            let from = usize::from(rows[i - 1].is_wet());
            sample.opportunities[from] += 1;
            sample.wet_outcomes[from] += u64::from(row.is_wet());
        }
    }
    months
}

fn transition_rate(sample: &MonthSample<'_>, from_wet: bool) -> (Option<f64>, u64) {
    let from = usize::from(from_wet);
    let opportunities = sample.opportunities[from];
    if opportunities == 0 {
        return (None, 0);
    }
    (
        finite(sample.wet_outcomes[from] as f64 / opportunities as f64),
        opportunities,
    )
}

fn build_par_parameter(
    rows: &Sample<'_>,
    decades: &[(&DecadeSlice<'_>, Sample<'_>)],
    targets: &[Option<f64>; 12],
    estimate: MonthEstimate,
) -> ParParameter {
    let cells = |scope: &Sample<'_>| {
        Months::from_fn(|month| {
            let (generated, n) = estimate(&scope[month]);
            ParCell::new(targets[month], generated, n)
        })
    };
    ParParameter {
        months: cells(rows),
        by_decade: decades
            .iter()
            .map(|(block, sample)| ParDecade {
                decade: block.decade,
                start_year: block.start_year,
                n_years: block.n_years,
                months: cells(sample),
            })
            .collect(),
    }
}

fn wet_statistic(
    sample: &MonthSample<'_>,
    statistic: fn(&[f64]) -> Option<f64>,
) -> (Option<f64>, u64) {
    (
        statistic(&sample.wet_amounts),
        sample.wet_amounts.len() as u64,
    )
}

fn daily_statistic(
    sample: &MonthSample<'_>,
    value: fn(&DailyValue) -> f64,
    statistic: fn(&[f64]) -> Option<f64>,
) -> (Option<f64>, u64) {
    let values: Vec<_> = sample.days.iter().map(|row| value(row)).collect();
    (statistic(&values), values.len() as u64)
}

/// Group A — convergence to the fixed-monthly station contract. Metrics v3
/// deliberately retains the legacy positive-trace wet predicate here.
#[must_use]
pub fn par_convergence(
    rows: &[DailyValue],
    decades: &[DecadeSlice<'_>],
    targets: &ParTargets,
    observed_passthrough: Option<bool>,
) -> ParConvergence {
    let all = month_samples(rows);
    let blocks: Vec<_> = decades
        .iter()
        .map(|block| (block, month_samples(block.rows)))
        .collect();
    let build = |estimate: MonthEstimate, target: &[Option<f64>; 12]| {
        build_par_parameter(&all, &blocks, target, estimate)
    };
    ParConvergence {
        observed_passthrough,
        precip_wet_mean_mm: build(|s| wet_statistic(s, mean), &targets.precip_wet_mean_mm),
        precip_wet_sd_mm: build(|s| wet_statistic(s, sample_sd), &targets.precip_wet_sd_mm),
        precip_wet_skew: build(
            |s| wet_statistic(s, adjusted_skew),
            &targets.precip_wet_skew,
        ),
        wet_day_fraction: build(
            |s| daily_statistic(s, |row| f64::from(row.is_wet()), mean),
            &targets.wet_day_fraction,
        ),
        p_ww: build(|s| transition_rate(s, true), &targets.p_ww),
        p_wd: build(|s| transition_rate(s, false), &targets.p_wd),
        tmax_mean_c: build(
            |s| daily_statistic(s, |row| row.tmax_c, mean),
            &targets.tmax_mean_c,
        ),
        tmax_sd_c: build(
            |s| daily_statistic(s, |row| row.tmax_c, sample_sd),
            &targets.tmax_sd_c,
        ),
        tmin_mean_c: build(
            |s| daily_statistic(s, |row| row.tmin_c, mean),
            &targets.tmin_mean_c,
        ),
        tmin_sd_c: build(
            |s| daily_statistic(s, |row| row.tmin_c, sample_sd),
            &targets.tmin_sd_c,
        ),
        radiation_mean_ly: build(
            |s| daily_statistic(s, |row| row.radiation_ly, mean),
            &targets.radiation_mean_ly,
        ),
        dewpoint_mean_c: build(
            |s| daily_statistic(s, |row| row.dewpoint_c, mean),
            &targets.dewpoint_mean_c,
        ),
        wind_speed_mean_ms: build(
            |s| daily_statistic(s, |row| row.wind_speed_ms, mean),
            &targets.wind_speed_mean_ms,
        ),
    }
}

// ---- group C ----

pub(crate) fn corr_pair(xs: &[f64], ys: &[f64]) -> CorrPair {
    CorrPair {
        pearson: pearson(xs, ys),
        spearman: spearman(xs, ys),
        n: xs.len() as u64,
    }
}

fn corr_set(rows: &[DailyValue], month: Option<usize>) -> CorrSet {
    let wet: Vec<&DailyValue> = rows
        .iter()
        .filter(|row| row.is_wet() && month.is_none_or(|m| row.month as usize == m + 1))
        .collect();
    let column =
        |value: fn(&DailyValue) -> f64| -> Vec<f64> { wet.iter().map(|row| value(row)).collect() };
    let amount = column(|row| row.precip_mm);
    let duration = column(|row| row.duration_h);
    let ratio = column(|row| row.peak_intensity_ratio);
    let radiation = column(|row| row.radiation_ly);
    CorrSet {
        amount_duration: corr_pair(&amount, &duration),
        amount_peak_intensity_ratio: corr_pair(&amount, &ratio),
        duration_radiation: corr_pair(&duration, &radiation),
    }
}

fn radiation_contrast(rows: &[DailyValue], month: Option<usize>) -> ContrastCell {
    let mut wet_values = Vec::new();
    let mut dry_values = Vec::new();
    for row in rows
        .iter()
        .filter(|row| month.is_none_or(|m| row.month as usize == m + 1))
    {
        if row.is_wet() {
            wet_values.push(row.radiation_ly);
        } else {
            dry_values.push(row.radiation_ly);
        }
    }
    let contrast = match (mean(&wet_values), mean(&dry_values)) {
        (Some(wet_mean), Some(dry_mean)) if dry_mean != 0.0 => finite(wet_mean / dry_mean),
        _ => None,
    };
    ContrastCell {
        contrast,
        wet_n: wet_values.len() as u64,
        dry_n: dry_values.len() as u64,
    }
}

fn daily_range_mean(rows: &[DailyValue], month: Option<usize>) -> Option<f64> {
    let ranges: Vec<f64> = rows
        .iter()
        .filter(|row| month.is_none_or(|m| row.month as usize == m + 1))
        .map(|row| row.tmax_c - row.tmin_c)
        .collect();
    mean(&ranges)
}

/// Group C — daily covariation plus explicit climate-only winter proxies.
#[must_use]
pub fn covariation(rows: &[DailyValue], decades: &[DecadeSlice<'_>]) -> Covariation {
    Covariation {
        whole_run: corr_set(rows, None),
        months: Months::from_fn(|month| corr_set(rows, Some(month))),
        radiation_wet_dry_contrast: Months::from_fn(|month| radiation_contrast(rows, Some(month))),
        daily_range_mean_c: DailyRangeMean {
            whole_run: daily_range_mean(rows, None),
            months: Months::from_fn(|month| daily_range_mean(rows, Some(month))),
        },
        winter_air_temperature_proxies: crate::quality::winter::compute(rows),
        by_decade: decades
            .iter()
            .map(|block| CovariationDecade {
                decade: block.decade,
                start_year: block.start_year,
                n_years: block.n_years,
                pairs: corr_set(block.rows, None),
                radiation_wet_dry_contrast: radiation_contrast(block.rows, None),
                daily_range_mean_c: daily_range_mean(block.rows, None),
            })
            .collect(),
    }
}
