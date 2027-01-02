//! Storm diagnostics for the frozen regional development forecasts.
use super::Sample;
use std::fmt::Write as _;

pub(super) const HEADER: &str = "scope,method,hours,wet_hours,observed_events,censored_observed,missed,predicted_events,censored_predicted,false_events,paired,onset_bias_h,onset_mae_h,duration_bias_h,duration_mae_h,wet_p95_obs,wet_p95_pred,wet_p99_obs,wet_p99_pred,n1,max1_obs,max1_pred,n6,max6_obs,max6_pred,n24,max24_obs,max24_pred\n";

#[derive(Clone, Copy)]
struct Run {
    start: usize,
    end: usize,
    complete: bool,
}
impl Run {
    fn overlaps(self, other: Self) -> bool {
        self.start < other.end && other.start < self.end
    }
    fn length(self) -> i64 {
        (self.end - self.start) as i64
    }
}
fn runs(rows: &[Sample], wet: impl Fn(&Sample) -> bool) -> Vec<Run> {
    let mut result = Vec::new();
    let mut i = 0;
    while i < rows.len() {
        if !wet(&rows[i]) {
            i += 1;
            continue;
        }
        let start = i;
        while i < rows.len() && wet(&rows[i]) {
            i += 1;
        }
        result.push(Run {
            start,
            end: i,
            complete: start > 0 && i < rows.len(),
        });
    }
    result
}

#[derive(Default)]
pub(super) struct Stats {
    pub(super) hours: usize,
    pub(super) wet: Vec<(f64, f64)>,
    // complete, censored and unmatched runs for observations then predictions
    counts: [usize; 6],
    paired: usize,
    errors: [i64; 4],
    peaks: [(usize, f64, f64); 3],
}
impl Stats {
    pub(super) fn from_station(rows: &[Sample]) -> Self {
        Self::at_threshold(rows, 0.5)
    }
    fn at_threshold(rows: &[Sample], threshold: f64) -> Self {
        let mut stats = Self {
            hours: rows.len(),
            wet: rows
                .iter()
                .filter(|r| r.y > 0.)
                .map(|r| (r.y, r.x))
                .collect(),
            ..Self::default()
        };
        for block in rows.chunk_by(|a, b| a.hour + 1 == b.hour) {
            let obs = runs(block, |r| r.y > 0.);
            let pred = runs(block, |r| r.p >= threshold);
            for (side, (left, right)) in [(&obs, &pred), (&pred, &obs)].into_iter().enumerate() {
                for &a in left {
                    let base = side * 3;
                    if !a.complete {
                        stats.counts[base + 1] += 1;
                        continue;
                    }
                    stats.counts[base] += 1;
                    let mut overlaps = right.iter().filter(|&&b| a.overlaps(b));
                    let Some(&b) = overlaps.next() else {
                        stats.counts[base + 2] += 1;
                        continue;
                    };
                    if side == 0
                        && b.complete
                        && overlaps.next().is_none()
                        && left.iter().filter(|&&other| other.overlaps(b)).count() == 1
                    {
                        let onset = b.start as i64 - a.start as i64;
                        let duration = b.length() - a.length();
                        stats.paired += 1;
                        stats.add_errors([onset, onset.abs(), duration, duration.abs()]);
                    }
                }
            }
            for (peak, width) in stats.peaks.iter_mut().zip([1, 6, 24]) {
                for window in block.windows(width) {
                    peak.0 += 1;
                    peak.1 = peak.1.max(window.iter().map(|r| r.y).sum());
                    peak.2 = peak.2.max(window.iter().map(|r| r.x).sum());
                }
            }
        }
        stats
    }
    fn add_errors(&mut self, values: [i64; 4]) {
        for (x, y) in self.errors.iter_mut().zip(values) {
            *x += y;
        }
    }
    pub(super) fn merge(&mut self, other: Self) {
        self.hours += other.hours;
        self.wet.extend(other.wet);
        self.paired += other.paired;
        self.add_errors(other.errors);
        for (a, b) in self.counts.iter_mut().zip(other.counts) {
            *a += b;
        }
        for (a, b) in self.peaks.iter_mut().zip(other.peaks) {
            a.0 += b.0;
            a.1 = a.1.max(b.1);
            a.2 = a.2.max(b.2);
        }
    }
    pub(super) fn line(&self, id: &str, method: &str) -> String {
        let mut s = format!("{id},{method},{},{}", self.hours, self.wet.len());
        for n in self.counts {
            write!(s, ",{n}").unwrap();
        }
        write!(s, ",{}", self.paired).unwrap();
        for v in self.errors {
            s.push(',');
            if self.paired > 0 {
                write!(s, "{:.5}", v as f64 / self.paired as f64).unwrap();
            }
        }
        let (mut obs, mut pred): (Vec<_>, Vec<_>) = self.wet.iter().copied().unzip();
        obs.sort_unstable_by(f64::total_cmp);
        pred.sort_unstable_by(f64::total_cmp);
        for q in [95, 99] {
            if obs.is_empty() {
                s.push_str(",,");
            } else {
                let k = (obs.len() * q).div_ceil(100) - 1;
                write!(s, ",{:.5},{:.5}", obs[k], pred[k]).unwrap();
            }
        }
        for (n, y, x) in self.peaks {
            if n == 0 {
                s.push_str(",0,,");
            } else {
                write!(s, ",{n},{y:.5},{x:.5}").unwrap();
            }
        }
        s.push('\n');
        s
    }
}

pub(super) const THRESHOLD_HEADER: &str = "scope,threshold,hours,hits,misses,false_wet,complete_observed,missed_events,complete_predicted,false_events\n";

pub(super) fn thresholds(report: &mut String, series: &[(&str, &[Sample])]) {
    for i in 1..=9 {
        let threshold = i as f64 / 10.;
        let mut total = [0usize; 8];
        let line = |out: &mut String, id: &str, counts: [usize; 8]| {
            write!(out, "{id},{threshold:.1}").unwrap();
            for n in counts {
                write!(out, ",{n}").unwrap();
            }
            out.push('\n');
        };
        for &(id, rows) in series {
            let stats = Stats::at_threshold(rows, threshold);
            let [obs, _, missed, pred, _, false_events] = stats.counts;
            let hits = rows.iter().filter(|r| r.p >= threshold && r.y > 0.).count();
            let false_wet = rows
                .iter()
                .filter(|r| r.p >= threshold && r.y == 0.)
                .count();
            let counts = [
                stats.hours,
                hits,
                stats.wet.len() - hits,
                false_wet,
                obs,
                missed,
                pred,
                false_events,
            ];
            line(report, id, counts);
            for (sum, value) in total.iter_mut().zip(counts) {
                *sum += value;
            }
        }
        line(report, "all", total);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn rows(pattern: &[u8]) -> Vec<Sample> {
        pattern
            .iter()
            .enumerate()
            .filter(|(_, c)| **c != b' ')
            .map(|(hour, c)| {
                let x = f64::from(matches!(c, b'X' | b'P'));
                Sample {
                    hour,
                    width: 24,
                    x,
                    p: x,
                    y: f64::from(matches!(c, b'X' | b'O')),
                    n: 1,
                }
            })
            .collect()
    }
    #[test]
    fn threshold_equality_counts_as_wet() {
        let mut s = rows(b".X.");
        s[1].p = 0.3;
        let mut output = String::new();
        thresholds(&mut output, &[("a", &s)]);
        assert!(output.contains("all,0.3,3,1,0,0,1,0,1,0\n"));
        assert!(output.contains("all,0.4,3,0,1,0,1,1,0,0\n"));
    }
    #[test]
    fn gaps_censor_runs_and_windows() {
        let mut s = Stats::from_station(&rows(b"X.O.X X.P.X"));
        assert_eq!(s.counts, [1, 4, 1, 1, 4, 1]);
        s.merge(Stats::from_station(&rows(b".XX..")));
        assert_eq!(s.peaks[1].0, 0);
        assert_eq!(s.paired, 1);
        assert_eq!(
            s.line("all", "test").split(',').count(),
            HEADER.split(',').count()
        );
    }
    #[test]
    fn overlaps_splits_merges_and_onset() {
        let s = Stats::from_station(&rows(b".OXX..XOX..XPX."));
        assert_eq!(s.counts, [4, 0, 0, 4, 0, 0]);
        assert_eq!(s.paired, 1);
        assert_eq!(s.errors, [1, 1, -1, 1]);
        assert_eq!(s.peaks[1].0, 10);
        let s = Stats::from_station(&rows(b"PX."));
        assert_eq!(s.counts, [1, 0, 0, 0, 1, 0]);
        assert_eq!(s.paired, 0);
    }
}
