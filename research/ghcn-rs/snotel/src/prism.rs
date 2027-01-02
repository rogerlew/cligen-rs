//! PRISM AN91d precipitation and local-day alignment for SNOTEL.
use super::*;
const DAYS: usize = (END - rain_grid::START) / DAY;
const FIRST: usize = rain_grid::START / DAY;
const LABELS: usize = DAYS + 1;

fn bin(x: f64) -> usize {
    // A nominal boundary may be a few ulps low after hourly redistribution.
    [2.54, 10., 25.].partition_point(|&cut| x >= cut - 1e-8)
}

#[derive(Default, Clone, Copy)]
struct Stats {
    n: usize,
    obs: f64,
    grid: f64,
}
impl Stats {
    fn add(&mut self, obs: f64, grid: f64) {
        self.n += 1;
        self.obs += obs;
        self.grid += grid;
    }
    fn correction(self, annual: Stats) -> (f64, &'static str) {
        let (s, source) = if self.n >= 30 {
            (self, "season")
        } else if annual.n >= 30 {
            (annual, "annual")
        } else {
            return (1., "unity");
        };
        (((s.obs + 100.) / (s.grid + 100.)).clamp(0.5, 1.5), source)
    }
}

// Label d ends at noon UTC on d. Local midnight is 08 UTC. Take
// 20:00–24:00 of the first grid interval and 00:00–20:00 of the next,
// in hours since each interval began. Never divide by a partial ERA5 day.
fn aligned(labels: &[f64], era: &[f64], d: usize) -> [f64; DAY] {
    assert!(d > 0 && d + 1 < labels.len() && (d + 1) * DAY + 12 <= era.len());
    let split = d * DAY + 12;
    let mut out = [0.; DAY];
    for (dst, grid, mm, offset) in [
        (0..4, &era[split - DAY..split], labels[d], 20),
        (4..DAY, &era[split..split + DAY], labels[d + 1], 0),
    ] {
        let sum = grid.iter().sum::<f64>();
        for (j, h) in dst.enumerate() {
            out[h] = if sum > 0. {
                mm * grid[offset + j] / sum
            } else {
                mm / DAY as f64
            };
        }
    }
    out
}
#[derive(Default)]
pub(super) struct Prism {
    labels: Vec<f64>,
    factors: [[f64; 4]; 4],
}
impl Prism {
    pub(super) fn load(
        panel: &Panel,
        cells: &[String],
        rain: &BTreeMap<String, Vec<f64>>,
        validation: bool,
    ) -> Result<Vec<Self>> {
        let n = panel.sites.len();
        let mut data = (0..n).map(|_| Self::default()).collect::<Vec<_>>();
        let df = frame("prism-days.parquet")?;
        let rows = df
            .column("sid")?
            .i32()?
            .iter()
            .zip(df.column("day_index")?.i32()?.iter())
            .zip(df.column("mm")?.f64()?.iter());
        for ((sid, d), mm) in rows {
            let site = &mut data[sid.context("PRISM sid")? as usize];
            ensure!(
                d == Some(site.labels.len() as i32),
                "missing or duplicate PRISM date"
            );
            site.labels.push(mm.context("missing PRISM amount")?);
        }
        if validation {
            for (site, p) in panel.sites.iter().zip(&data) {
                ensure!(
                    p.labels.len()
                        == if site.offset == -9 {
                            0
                        } else {
                            (rain_grid::VALIDATION_END - rain_grid::START) / DAY
                        }
                );
            }
            return Ok(data);
        }
        let cal = frame("calibration.parquet")?;
        let mut dates = vec![vec![]; n];
        for (sid, t) in cal
            .column("sid")?
            .i32()?
            .iter()
            .zip(cal.column("t")?.i32()?.iter())
        {
            dates[sid.context("calibration sid")? as usize]
                .push(t.context("calibration hour")? as usize);
        }
        let audit = data
            .par_iter_mut()
            .enumerate()
            .map(|(sid, station)| -> Result<String> {
                use std::fmt::Write;
                let site = &panel.sites[sid];
                if site.offset == -9 {
                    ensure!(station.labels.is_empty() && dates[sid].is_empty());
                    return Ok(String::new());
                }
                ensure!(site.offset == -8 && station.labels.len() == LABELS);
                let mut annual = [Stats::default(); 4];
                let mut seasons = [[Stats::default(); 4]; 4];
                let era = &rain[&cells[sid]];
                for &t in &dates[sid] {
                    let obs = site.daily(t).context("calibration must be visible")?;
                    let est = aligned(&station.labels, era, t / DAY - FIRST)
                        .iter()
                        .sum::<f64>();
                    if est > 0. {
                        let k = bin(est);
                        annual[k].add(obs, est);
                        seasons[season(panel.months[t / DAY])][k].add(obs, est);
                    }
                }
                let mut audit = String::new();
                for (s, bins) in seasons.iter().enumerate() {
                    for (k, b) in bins.iter().enumerate() {
                        let (factor, source) = b.correction(annual[k]);
                        station.factors[s][k] = factor;
                        writeln!(audit, "{sid},{s},{k},{},{source},{factor:.10}", b.n)?;
                    }
                }
                Ok(audit)
            })
            .collect::<Result<Vec<_>>>()?;
        fs::write("fit.csv", audit.concat())?;
        Ok(data)
    }

    pub(super) fn paths(
        &self,
        era: &[f64],
        months: Option<&[usize]>,
        start: usize,
        base: (&[f64], &[[f64; DAY]]),
        budget: Option<f64>,
        outage: bool,
    ) -> (Vec<Vec<f64>>, bool) {
        let (p7, shapes) = base;
        let mut direct = Vec::with_capacity(p7.len() * DAY);
        let mut hybrid = [Vec::with_capacity(p7.len()), Vec::with_capacity(p7.len())];
        for (i, &base) in p7.iter().enumerate() {
            let d = start / DAY + i;
            let mut block = aligned(&self.labels, era, d - FIRST);
            let rain = block.iter().sum::<f64>();
            if !outage {
                if rain == 0. {
                    let u = utc_index(d * DAY, -8);
                    block.copy_from_slice(&era[u..u + DAY]);
                }
                normalize(&mut block, base);
            }
            direct.extend(block);
            let Some(months) = months else { continue };
            let factor = self.factors[season(months[d])][bin(rain)];
            for (v, scale) in hybrid.iter_mut().zip([1., factor]) {
                v.push(if outage {
                    0.75 * rain * scale + 0.25 * base
                } else {
                    base
                });
            }
        }
        let mut used_fallback = false;
        if let Some(total) = budget {
            if direct.iter().sum::<f64>() == 0. && total > 0. {
                used_fallback = true;
                let mut fallback = p7.to_vec();
                normalize(&mut fallback, total);
                direct = distribute(&fallback, shapes);
            } else {
                normalize(&mut direct, total);
            }
            for v in hybrid.iter_mut().filter(|_| months.is_some()) {
                normalize(v, total);
            }
        }
        if months.is_none() {
            let mut reference = p7.to_vec();
            if let Some(total) = budget {
                normalize(&mut reference, total);
            }
            return (vec![distribute(&reference, shapes), direct], used_fallback);
        }
        (
            vec![
                direct,
                distribute(&hybrid[0], shapes),
                distribute(&hybrid[1], shapes),
            ],
            used_fallback,
        )
    }
}

pub(super) fn distribute(days: &[f64], shapes: &[[f64; DAY]]) -> Vec<f64> {
    days.iter()
        .zip(shapes)
        .flat_map(|(mass, shape)| shape.map(|x| x * mass))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn noon_boundary_and_zero_grid() {
        let mut labels = vec![0.; LABELS];
        let mut era = vec![0.; rain_grid::HOURS];
        let d = 1;
        labels[d] = 24.;
        labels[d + 1] = 48.;
        let uniform = aligned(&labels, &era, d);
        assert_eq!(&uniform[..4], &[1.; 4]);
        assert_eq!(&uniform[4..], &[2.; 20]);
        era[d * DAY + 11] = 1.;
        era[d * DAY + 12] = 1.;
        let split = aligned(&labels, &era, d);
        assert_eq!(split[3], 24.);
        assert_eq!(split[4], 48.);
        assert_eq!(split.iter().sum::<f64>(), 72.);
        assert_eq!(aligned(&labels, &era, DAYS - 2), [0.; DAY]);
    }
    #[test]
    fn validation_tail_and_budget_fallback() {
        let n = (rain_grid::VALIDATION_END - rain_grid::START) / DAY;
        let mut grid = Prism {
            labels: vec![0.; n],
            ..Prism::default()
        };
        let era = vec![0.; n * DAY + 9];
        let last = rain_grid::VALIDATION_END - 2 * DAY;
        let shapes = [[1. / 24.; 24]; 2];
        let (paths, fallback) =
            grid.paths(&era, None, last - DAY, (&[1., 3.], &shapes), Some(8.), true);
        assert!(fallback);
        assert_eq!(paths[0], paths[1]);
        assert!((paths[1][DAY..].iter().sum::<f64>() - 6.).abs() < 1e-10);
        grid.labels[n - 1] = 24.;
        let (paths, fallback) = grid.paths(&era, None, last, (&[2.], &shapes[..1]), None, true);
        assert!(!fallback);
        assert_eq!(&paths[1][..4], &[0.; 4]);
        assert_eq!(&paths[1][4..], &[1.; 20]);
    }
    #[test]
    fn fit_shrinkage() {
        let a = Stats {
            n: 30,
            obs: 300.,
            grid: 100.,
        };
        let b = Stats { n: 29, ..a };
        assert_eq!(b.correction(b), (1., "unity"));
        assert_eq!(b.correction(a), (1.5, "annual"));
        assert_eq!(a.correction(a), (1.5, "season"));
        assert_eq!(bin(2.54), 1);
        assert_eq!(bin(25.), 3);
        for (i, cut) in [2.54, 10., 25.].into_iter().enumerate() {
            assert_eq!(bin(cut - 1e-12), i + 1);
            assert_eq!(bin(cut - 1e-6), i);
        }
    }
}
