//! Development-only precipitation variants. All coefficients are fixed
//! before scoring. Only paired, visible days enter the seasonal ratios.
use super::*;
use std::collections::BTreeMap;
#[path = "prism.rs"]
mod prism;

struct Pair {
    donor: usize,
    weight: f64,
    adjusted: f64,
    ratio: [f64; 4],
}
fn season(month: usize) -> usize {
    ((month + 1) % 12) / 3
}
fn ratio(n: usize, target: f64, donor: f64) -> f64 {
    if n < 90 {
        1.
    } else {
        ((target + 100.) / (donor + 100.)).clamp(0.5, 2.)
    }
}
fn fit(panel: &Panel, i: usize, j: usize, w: f64, dz: f64) -> Pair {
    let a = &panel.sites[i];
    let b = &panel.sites[j];
    let mut sums = [(0, 0., 0.); 4];
    let start = a.span.start.max(b.span.start).div_ceil(DAY);
    let end = a.span.end.min(b.span.end) / DAY;
    for d in start..end {
        if let (Some(x), Some(y)) = (a.daily(d * DAY), b.daily(d * DAY)) {
            let s = &mut sums[season(panel.months[d])];
            s.0 += 1;
            s.1 += x;
            s.2 += y;
        }
    }
    Pair {
        donor: j,
        weight: w,
        adjusted: w / (1. + (dz / 600.).powi(2)),
        ratio: sums.map(|(n, x, y)| ratio(n, x, y)),
    }
}
pub(super) struct Experiment {
    // Only P3–P5 need fitted pairs. P6 and P7 reuse Profile directly.
    pairs: Option<Vec<Vec<Pair>>>,
    taper_raw: bool,
    validation: bool,
    prism: Option<Vec<prism::Prism>>,
    cells: Vec<String>,
    rain: BTreeMap<String, Vec<f64>>,
}

#[derive(Default)]
struct Vote {
    weight: f64,
    amount: f64,
    wet: f64,
}
impl Vote {
    fn add(&mut self, weight: f64, mm: f64, scale: f64) {
        self.weight += weight;
        self.amount += weight * mm * scale;
        if mm >= 0.254 - 1e-8 {
            self.wet += weight;
        }
    }
    fn tapered(&self, fallback: f64) -> f64 {
        if self.weight > 0. {
            taper(self.amount / self.weight, self.wet / self.weight)
        } else {
            fallback
        }
    }
    fn grid(&self, mm: f64) -> f64 {
        if self.weight == 0. {
            return mm;
        }
        let amount = 0.75 * self.amount / self.weight + 0.25 * mm;
        grid_taper(amount, self.wet / self.weight, mm)
    }
}
fn taper(mm: f64, vote: f64) -> f64 {
    mm * (2. * vote).min(1.)
}
fn grid_taper(amount: f64, wet_share: f64, grid: f64) -> f64 {
    taper(amount, (2. * wet_share + (grid / 2.).min(1.)) / 3.)
}
fn peer_grid(p: &Profile, grid: f64, apply_taper: bool) -> f64 {
    if p.donors == 0 {
        grid
    } else {
        let amount = 0.75 * p.amount + 0.25 * grid;
        if apply_taper {
            grid_taper(amount, p.wet_share, grid)
        } else {
            amount
        }
    }
}

fn utc_index(t: usize, offset: i32) -> usize {
    (t as i32 - offset - rain_grid::START as i32) as usize
}
fn hourly(p: &Profile, grid: &[f64], mm: f64) -> [f64; DAY] {
    if mm == 0. {
        return p.weights;
    }
    let fraction = if p.timed > 0 { 0.75 } else { 1. };
    std::array::from_fn(|h| fraction * grid[h] / mm + (1. - fraction) * p.weights[h])
}

impl Experiment {
    pub(super) fn new(panel: &Panel, suite: Suite) -> Result<Self> {
        let features = frame("features.parquet")?;
        ensure!(features.height() == panel.sites.len());
        let mut cells = vec![];
        let mut elevations = vec![];
        for (i, s) in panel.sites.iter().enumerate() {
            let cell = features
                .column("cell")?
                .str()?
                .get(i)
                .context("grid cell")?;
            ensure!(
                index(&features, "sid", i)? == i
                    && (-9..=-8).contains(&s.offset)
                    && cell
                        == format!(
                            "{}_{}",
                            ((s.lat + 90.) * 4.).round() as i32,
                            ((s.lon + 180.) * 4.).round() as i32
                        )
            );
            cells.push(cell.to_string());
            if suite != Suite::Experiments {
                continue;
            }
            let z = features
                .column("elevation_m")?
                .f64()?
                .get(i)
                .context("elevation")?;
            ensure!(z.is_finite());
            elevations.push(z);
        }
        let keys = cells.iter().cloned().collect::<BTreeSet<_>>();
        let validation = suite == Suite::Validation;
        ensure!(keys.len() == if validation { 479 } else { 404 });
        let rain = keys
            .par_iter()
            .map(|k| Ok((k.clone(), rain_grid::load(k, validation)?)))
            .collect::<Result<BTreeMap<_, _>>>()?;
        let pairs = (suite == Suite::Experiments).then(|| {
            panel
                .peers
                .par_iter()
                .enumerate()
                .map(|(i, peers)| {
                    peers
                        .iter()
                        .map(|&(j, w)| fit(panel, i, j, w, elevations[i] - elevations[j]))
                        .collect()
                })
                .collect()
        });
        let prism = (suite == Suite::Prism || validation)
            .then(|| prism::Prism::load(panel, &cells, &rain, validation))
            .transpose()?;
        Ok(Self {
            pairs,
            cells,
            rain,
            prism,
            validation,
            taper_raw: matches!(suite, Suite::P7 | Suite::Prism | Suite::Validation),
        })
    }

    pub(super) fn predict(
        &self,
        panel: &Panel,
        sid: usize,
        start: usize,
        profiles: &[Profile],
        total: Option<f64>,
    ) -> (Vec<Vec<f64>>, bool) {
        let site = &panel.sites[sid];
        let rain = &self.rain[&self.cells[sid]];
        let n = if self.pairs.is_some() { 3 } else { 1 };
        let mut days: Vec<Vec<f64>> = (0..n).map(|_| Vec::with_capacity(profiles.len())).collect();
        let mut shapes = Vec::with_capacity(profiles.len());
        for (i, p) in profiles.iter().enumerate() {
            let t = start + i * DAY;
            let u = utc_index(t, site.offset);
            let era = &rain[u..u + DAY];
            let mm = era.iter().sum();
            shapes.push(hourly(p, era, mm));
            if let Some(control) = site.daily(t) {
                for v in &mut days {
                    v.push(control)
                }
                continue;
            }
            let Some(pairs) = &self.pairs else {
                days[0].push(peer_grid(p, mm, self.taper_raw));
                continue;
            };
            let k = season(panel.months[t / DAY]);
            let (mut raw, mut adjusted) = (Vote::default(), Vote::default());
            for pair in &pairs[sid] {
                if let Some(x) = panel.sites[pair.donor].daily(t) {
                    raw.add(pair.weight, x, 1.);
                    adjusted.add(pair.adjusted, x, pair.ratio[k]);
                }
            }
            days[0].push(raw.tapered(p.amount));
            days[1].push(adjusted.tapered(p.amount));
            days[2].push(adjusted.grid(mm));
        }
        if let Some(grid) = &self.prism {
            if site.offset == -8 {
                return grid[sid].paths(
                    rain,
                    (!self.validation).then_some(&panel.months),
                    start,
                    (&days[0], &shapes),
                    total,
                    site.daily(start).is_none(),
                );
            }
            // Outside the PRISM coverage area all candidates reproduce P7.
            if let Some(budget) = total {
                normalize(&mut days[0], budget);
            }
            return (
                vec![prism::distribute(&days[0], &shapes); if self.validation { 2 } else { 3 }],
                true,
            );
        }
        (
            days.into_iter()
                .enumerate()
                .map(|(k, mut amounts)| {
                    if let Some(budget) = total {
                        normalize(&mut amounts, budget)
                    }
                    let mut out = Vec::with_capacity(profiles.len() * DAY);
                    for (i, &mm) in amounts.iter().enumerate() {
                        // The final candidate in each suite uses grid timing.
                        let weights = if k + 1 == n {
                            shapes[i]
                        } else {
                            profiles[i].weights
                        };
                        out.extend(weights.map(|x| x * mm));
                    }
                    out
                })
                .collect(),
            false,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn untapered_peer_grid_blend() {
        let mut p = Profile {
            amount: 8.,
            wet_share: 0.,
            weights: [1. / 24.; DAY],
            donors: 0,
            timed: 0,
        };
        assert_eq!(peer_grid(&p, 4., false), 4.);
        p.donors = 1;
        assert_eq!(peer_grid(&p, 4., false), 7.);
        assert_eq!(peer_grid(&p, 0., false), 6.);
        p.amount = 0.;
        assert_eq!(peer_grid(&p, 4., false), 1.);
    }
    #[test]
    fn tapered_peer_grid_blend() {
        let mut p = Profile {
            amount: 2.,
            wet_share: 0.,
            weights: [1. / 24.; DAY],
            donors: 0,
            timed: 0,
        };
        assert_eq!(peer_grid(&p, 1., true), 1.);
        p.donors = 2;
        p.wet_share = 0.25;
        assert_eq!(peer_grid(&p, 0., true), 0.5);
        assert_eq!(peer_grid(&p, 2., true), 2.);
        p.wet_share = 1.;
        assert_eq!(peer_grid(&p, 0., true), 1.5);
    }
    #[test]
    fn utc_and_seasons() {
        assert_eq!(utc_index(140256, -8), 8);
        assert_eq!(utc_index(END - 1, -9) + 1, rain_grid::HOURS);
        assert_eq!(utc_index(341880, -8), 201624 + 8);
        assert_eq!(season(11), season(0));
        assert_eq!(season(1), 0);
        assert_eq!(season(2), 1);
        assert_eq!(season(8), 3);
    }
    #[test]
    fn paired_and_wet() {
        assert_eq!(ratio(89, 400., 10.), 1.);
        assert_eq!(ratio(90, 400., 10.), 2.);
        assert_eq!(ratio(90, 0., 300.), 0.5);
        let mut v = Vote::default();
        assert_eq!(v.tapered(3.), 3.);
        assert_eq!(v.grid(1.5), 1.5);
        v.add(3., 0., 1.);
        v.add(1., 8., 1.);
        assert_eq!(v.tapered(0.), 1.);
        assert_eq!(v.grid(2.), 2.);
    }
    #[test]
    fn grid_mass() {
        let mut p = Profile {
            amount: 0.,
            wet_share: 0.,
            weights: [1. / 24.; DAY],
            donors: 1,
            timed: 0,
        };
        let mut grid = [0.; DAY];
        assert_eq!(hourly(&p, &grid, 0.), p.weights);
        grid[8] = 10.;
        assert_eq!(hourly(&p, &grid, 10.)[8], 1.);
        p.timed = 1;
        let x = hourly(&p, &grid, 10.);
        assert!((x.iter().sum::<f64>() - 1.).abs() < 1e-12);
        assert!(x[8] > 0.75 && x[8] < 0.77);
    }
}
