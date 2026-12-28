//! Constrain only missing hour starts in complete noon-to-noon PRISM days.
use super::*;

const NORMALIZED: &str = "f3ada1e86eb7230a4247a113265d54fae90b912cc9aca05cee01ba405e324825";
const STORM: &str = "8002f64bc9f390432095603c739310aadd325e5adfd7f3394bcb01928fada708";
pub(super) const METHODS: [&str; 4] = ["bridge", "strict", "half", "fraction"];
const DAYS: usize = 1097;
const WIDTH: usize = 4 + 17 * storm::METHODS.len();

pub(super) struct Source {
    forecasts: Map,
    grid: BTreeMap<String, Vec<f64>>,
}

pub(super) struct Day {
    pub start: usize,
    pub end: usize,
    pub observed: f64,
    pub missing: usize,
    mask: u32,
    pub grid: Option<f64>,
}

pub(super) fn label(t: usize) -> usize {
    (t + 12) / 24 - (FIRST + 12) / 24
}

impl Source {
    pub fn load(inputs: &Path, cohort: &Cohort) -> Result<Self> {
        let root = inputs.join("prism");
        let raw = checked(&root.join("normalized.csv"), NORMALIZED)?;
        let first = NaiveDate::from_ymd_opt(2019, 1, 1).unwrap();
        let mut grid = BTreeMap::<String, Vec<f64>>::new();
        for r in csv::Reader::from_reader(raw.as_slice()).records() {
            let r = r?;
            let id = &r[0];
            ensure!(cohort.selected.contains(id));
            let daily = grid.entry(id.into()).or_default();
            let date = NaiveDate::parse_from_str(&r[1], "%Y-%m-%d")?;
            let mm = r[2].parse::<f64>()?;
            ensure!((date - first).num_days() == daily.len() as i64 && mm.is_finite() && mm >= 0.);
            daily.push(mm);
        }
        ensure!(grid.len() == 41 && grid.values().all(|v| v.len() == DAYS));
        let manifest = String::from_utf8(checked(&root.join("frozen.csv"), STORM)?)?;
        let mut forecasts = Map::new();
        for row in manifest.lines() {
            let (id, sha) = row.split_once(',').context("missing bridge digest")?;
            ensure!(
                cohort.selected.contains(id) && forecasts.insert(id.into(), sha.into()).is_none()
            );
        }
        ensure!(forecasts.len() == 50);
        Ok(Self { forecasts, grid })
    }

    pub fn covered(&self, id: &str) -> bool {
        self.grid.contains_key(id)
    }

    pub fn days(&self, inputs: &Path, cohort: &Cohort, id: &str) -> Result<Vec<Day>> {
        let raw = checked(
            &inputs.join(format!("{id}.precipitation")),
            &cohort.targets[id],
        )?;
        let x = Gauge::load(&raw, false)?;
        ensure!(x.start <= FIRST && x.start + x.x.len() >= END);
        let mut days = Vec::with_capacity(DAYS);
        let mut start = FIRST;
        while start < END {
            let end = END.min(start + 24 - (start + 12) % 24);
            let mut observed = 0.;
            let mut mask = 0u32;
            for t in start..end {
                if let Some(v) = x.value(t) {
                    ensure!(v >= 0.);
                    observed += v;
                } else {
                    mask |= 1 << (t - start);
                }
            }
            days.push(Day {
                start,
                end,
                observed,
                mask,
                missing: mask.count_ones() as usize,
                grid: self.grid.get(id).map(|v| v[label(start)]),
            });
            start = end;
        }
        ensure!(days.len() == DAYS && days[0].end == FIRST + 4 && days[DAYS - 1].start == END - 20);
        Ok(days)
    }

    pub fn predict(&self, inputs: &Path, cohort: &Cohort, id: &str) -> Result<Vec<u8>> {
        let raw = checked(&inputs.join("prism").join(id), &self.forecasts[id])?;
        let mut rows = raw.chunks_exact(WIDTH);
        ensure!(rows.remainder().is_empty());
        let mut out = Vec::new();
        let mut last = None;
        for day in self.days(inputs, cohort, id)? {
            if day.missing == 0 {
                continue;
            }
            let mut forecasts = Vec::with_capacity(day.missing);
            for _ in 0..day.missing {
                let row = rows.next().context("bridge missing key")?;
                let t = int(row);
                ensure!(
                    (day.start..day.end).contains(&t)
                        && day.mask & (1 << (t - day.start)) != 0
                        && last.is_none_or(|prev| prev < t)
                );
                last = Some(t);
                let b = &row[WIDTH - 17..];
                let f = Forecast {
                    mm: num(b),
                    p: num(&b[8..]),
                    n: b[16],
                };
                ensure!(f.mm > 0. && f.mm.is_finite() && (0.0..=1.).contains(&f.p) && f.n <= 8);
                forecasts.push((t, f));
            }
            constrain(&day, &forecasts, &mut out)?;
        }
        ensure!(rows.next().is_none());
        Ok(out)
    }
}

fn constrain(day: &Day, forecasts: &[(usize, Forecast)], out: &mut Vec<u8>) -> Result<()> {
    let baseline = forecasts.iter().map(|(_, f)| f.mm).sum::<f64>();
    ensure!(forecasts.len() == day.missing && baseline.is_finite() && baseline > 0.);
    let mut totals = [baseline; 4];
    if let Some(grid) = day.grid.filter(|_| day.end - day.start == 24) {
        let residual = (grid - day.observed).max(0.);
        totals[1] = residual;
        totals[2] = (baseline + residual) * 0.5;
        let weight = day.missing as f64 / 24.;
        totals[3] = (1. - weight) * baseline + weight * residual;
    }
    let mut sums = [0.; 4];
    for &(t, f) in forecasts {
        out.extend((t as u32).to_le_bytes());
        for (j, total) in totals.iter().enumerate() {
            let ratio = total / baseline;
            let adj = if ratio == 1. {
                f
            } else {
                let odds_num = f.p * ratio;
                let p = if ratio == 0. {
                    0.
                } else {
                    odds_num / ((1. - f.p) + odds_num)
                };
                Forecast {
                    mm: f.mm * ratio,
                    p,
                    n: f.n,
                }
            };
            ensure!(adj.mm.is_finite() && adj.mm >= 0. && (0.0..=1.).contains(&adj.p));
            sums[j] += adj.mm;
            adj.write(out);
        }
    }
    for (actual, expected) in sums.into_iter().zip(totals) {
        ensure!(
            (actual - expected).abs() <= 1e-10 * (1. + expected),
            "daily budget mismatch"
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leap_day_and_noon_rollover() {
        assert_eq!(
            (label(FIRST), label(FIRST + 3), label(FIRST + 4)),
            (0, 0, 1)
        );
        let leap = hours(2020) + 59 * 24;
        assert_eq!((label(leap + 11), label(leap + 12)), (424, 425));
        assert_eq!(
            (label(END - 21), label(END - 20), label(END - 1)),
            (1095, 1096, 1096)
        );
    }
    fn example(grid: Option<f64>, hours: usize) -> Vec<u8> {
        let day = Day {
            start: 12,
            end: 12 + hours,
            observed: 4.,
            missing: 2,
            mask: 5,
            grid,
        };
        let mut out = vec![];
        let f = Forecast {
            mm: 1.,
            p: 0.25,
            n: 2,
        };
        constrain(&day, &[(12, f), (14, Forecast { mm: 3., ..f })], &mut out).unwrap();
        out
    }
    #[test]
    fn daily_mass_and_odds_only_at_missing_keys() {
        let raw = example(Some(12.), 24);
        assert_eq!(raw.len(), 144);
        for (row, t) in raw.chunks_exact(72).zip([12, 14]) {
            assert_eq!(int(row), t);
            let triples = &row[4..];
            let base = num(triples);
            for (f, factor) in triples.chunks_exact(17).zip([1., 2., 1.5, 1. + 2. / 24.]) {
                assert!((num(f) - base * factor).abs() < 1e-12);
                assert!((num(&f[8..]) - factor / (3. + factor)).abs() < 1e-12);
                assert_eq!(f[16], 2);
            }
        }
    }
    #[test]
    fn conflict_cannot_reduce_observations() {
        let raw = example(Some(1.), 24);
        for row in raw.chunks_exact(72) {
            assert_eq!(num(&row[21..]), 0.);
            assert_eq!(num(&row[29..]), 0.);
            assert_eq!(num(&row[38..]), 0.5 * num(&row[4..]));
        }
    }
    #[test]
    fn uncovered_and_clipped_days_preserve_all_bytes() {
        for raw in [
            example(None, 24),
            example(Some(0.), 4),
            example(Some(10.), 20),
        ] {
            for row in raw.chunks_exact(72) {
                for f in row[4..].chunks_exact(17) {
                    assert_eq!(f, &row[4..21]);
                }
            }
        }
    }
}
