use super::*;

// A histogram of quarter midpoints on the compressed wet clock.
// The second histogram shares each tied event's unit mass across maxima.
#[derive(Clone, Default)]
struct Timing {
    first: [u32; 12],
    tied: [f64; 12],
}

fn bin(rank: usize, wet: usize) -> usize {
    ((rank * 2 + 1) * 6 - 1) / wet
}

impl Timing {
    fn add(&mut self, x: &[i32], quarter: usize) {
        let values = || {
            x.chunks_exact(quarter)
                .map(|q| q.iter().sum::<i32>())
                .filter(|&v| v > 0)
        };
        let (mut wet, mut peak, mut first, mut ties) = (0, 0, 0, 0);
        for v in values() {
            if v > peak {
                peak = v;
                first = wet;
                ties = 0;
            }
            ties += usize::from(v == peak);
            wet += 1;
        }
        assert!(wet > 0);
        let k = bin(first, wet);
        self.first[k] += 1;
        if ties == 1 {
            self.tied[k] += 1.;
        } else {
            for (i, v) in values().enumerate() {
                if v == peak {
                    self.tied[bin(i, wet)] += 1. / ties as f64;
                }
            }
        }
    }
}

struct Annual {
    count: usize,
    // Order is observation, hourly control, then 256 ensemble members.
    timing: Vec<Timing>,
}

struct Profile {
    maxima: Vec<[i32; N]>,
    years: Vec<Annual>,
}
impl Profile {
    fn new() -> Self {
        Self {
            maxima: vec![[0; N]; MONTHS],
            years: (0..7)
                .map(|_| Annual {
                    count: 0,
                    timing: vec![Timing::default(); N + 2],
                })
                .collect(),
        }
    }
    fn peak(&mut self, month: &[usize], start: usize, x: &[i32], j: usize) {
        let mut sum = 0;
        for (i, &v) in x.iter().enumerate() {
            sum += v;
            if i >= 6 {
                sum -= x[i - 6];
            }
            if i >= 5 && sum > 0 {
                let m = month[start + (i - 5) / 12];
                if m < MONTHS {
                    self.maxima[m][j] = self.maxima[m][j].max(sum);
                }
            }
        }
    }
    fn cdf(&self, omit: usize, tied: bool) -> (usize, Vec<[f64; 12]>) {
        let mut result = vec![[0.; 12]; N + 2];
        let mut count = 0;
        for (y, a) in self.years.iter().enumerate() {
            if y == omit {
                continue;
            }
            count += a.count;
            for (v, t) in result.iter_mut().zip(&a.timing) {
                for (i, b) in v.iter_mut().enumerate() {
                    *b += if tied {
                        t.tied[i]
                    } else {
                        f64::from(t.first[i])
                    };
                }
            }
        }
        if count > 0 {
            for v in &mut result {
                let mut sum = 0.;
                for b in v.iter_mut() {
                    sum += *b;
                    *b = (sum / count as f64).min(1.);
                }
                assert!((sum - count as f64).abs() < 1e-7);
                v[11] = 1.;
            }
        }
        (count, result)
    }
}
struct Frozen {
    ids: DataFrame,
    draws: DataFrame,
}
fn reconstruct(g: &Gauge, data: &Data, train: &[Donor], pred: &Frozen) -> Result<Profile> {
    let step = if g.panel == "external" { 60 } else { 12 };
    let mut profile = Profile::new();
    for (i, q) in data.storms.iter().enumerate() {
        let row = g.first + i;
        for df in [&pred.ids, &pred.draws] {
            ensure!(df.column("key")?.u64()?.get(row) == Some(q.key));
        }
        let ids = list(&pred.ids, "donors", row)?;
        let ref_summary = list(&pred.draws, "summaries", row)?;
        let first = list(&pred.draws, "first", row)?;
        ensure!(ids.len() == K && ref_summary.len() == 8 * N && first.len() == 24 * q.h.len());
        let start = q.span.start as usize;
        let y = (0..7)
            .find(|&y| q.span.start + 6 < boundary((y + 1) * 12, g.offset))
            .context("first wet hour beyond 2025")?;
        ensure!(q.span.start + 6 >= boundary(y * 12, g.offset));
        let native = &data.native[start * step..q.span.end as usize * step];
        ensure!(
            native.iter().all(|&v| v >= 0)
                && native
                    .chunks_exact(step)
                    .map(|h| h.iter().sum::<i32>())
                    .eq(q.h.iter().copied())
        );
        profile.years[y].count += 1;
        profile.years[y].timing[0].add(native, step / 4);
        profile.years[y].timing[1].add(&uniform(q), 3);
        let mut bins = vec![0; q.h.len() * 12];
        for j in 0..N {
            let donor = &train[ids[draw(q.key, j)] as usize];
            multi_only(q, &donor.storm, &donor.bins, &mut bins);
            ensure!(valid(q, &bins) && summary(&bins) == ref_summary[j * 8 + 4..j * 8 + 8]);
            if j == 0 {
                ensure!(bins == first[bins.len()..]);
            }
            profile.peak(&data.cal.month, start, &bins, j);
            profile.years[y].timing[j + 2].add(&bins, 3);
        }
    }
    Ok(profile)
}

struct Row<'a> {
    gauge: &'a Gauge,
    parameter: &'static str,
    omit: i32,
    coord: i32,
    support: i32,
    obs: f64,
    control: Option<f64>,
    hourly: Option<f64>,
    quantiles: [f64; 3],
}
fn quantiles(mut v: [f64; N]) -> [f64; 3] {
    v.sort_unstable_by(f64::total_cmp);
    [5, 50, 95].map(|p| v[(N * p).div_ceil(100) - 1])
}
fn parameters<'a>(g: &'a Gauge, cal: &Calendar, p: &Profile) -> Vec<Row<'a>> {
    let mut out = Vec::new();
    let start = if g.panel == "temporal" { 4 } else { 0 };
    // 7 is the unabridged estimate. 0..7 omit one local year.
    for skip in (start..=7).rev() {
        let omit = if skip == 7 { 0 } else { 2019 + skip as i32 };
        for m in 0..12 {
            let selected: Vec<_> = (m..MONTHS)
                .step_by(12)
                .filter(|&k| k / 12 != skip && cal.status[k] == "ok")
                .collect();
            if selected.is_empty() {
                continue;
            }
            let n = selected.len() as f64;
            let sum = |v: &[i32]| selected.iter().map(|&k| v[k]).sum::<i32>() as f64;
            let hourly = sum(&cal.hourly) / (100. * n);
            let q = quantiles(std::array::from_fn(|j| {
                selected
                    .iter()
                    .map(|&k| f64::from(p.maxima[k][j]))
                    .sum::<f64>()
                    / (50. * n * f64::from(SCALE))
            }));
            for (name, actual) in [("mx", &cal.observed), ("matched", &cal.matched)] {
                if name == "matched" && g.panel != "external" {
                    continue;
                }
                out.push(Row {
                    gauge: g,
                    parameter: name,
                    omit,
                    coord: m as i32 + 1,
                    support: n as i32,
                    obs: sum(actual) / (50. * n),
                    control: g.factor.map(|v| v * hourly),
                    hourly: Some(hourly),
                    quantiles: q,
                });
            }
        }
        for (name, tied) in [("timepk", false), ("ties", true)] {
            let (n, cdf) = p.cdf(skip, tied);
            if n == 0 {
                continue;
            }
            for (k, &obs) in cdf[0].iter().enumerate() {
                out.push(Row {
                    gauge: g,
                    parameter: name,
                    omit,
                    coord: k as i32 + 1,
                    support: n as i32,
                    obs,
                    control: Some(cdf[1][k]),
                    hourly: None,
                    quantiles: quantiles(std::array::from_fn(|j| cdf[2 + j][k])),
                });
            }
        }
    }
    out
}

fn publish(out: &Path, rows: &[Row]) -> Result<()> {
    macro_rules! column {
        ($r:ident,$expr:expr) => {
            rows.iter().map(|$r| $expr).collect::<Vec<_>>()
        };
    }
    let mut df = df!(
        "panel"=>column!(r,r.gauge.panel),"station"=>column!(r,r.gauge.station.as_str()),
        "state"=>column!(r,r.gauge.state.as_str()),"class"=>column!(r,r.gauge.class),
        "parameter"=>column!(r,r.parameter),"omit"=>column!(r,r.omit),
        "coord"=>column!(r,r.coord),"support"=>column!(r,r.support),
        "observed"=>column!(r,r.obs),"control"=>column!(r,r.control),
        "hourly"=>column!(r,r.hourly),"lo"=>column!(r,r.quantiles[0]),
        "estimate"=>column!(r,r.quantiles[1]),"hi"=>column!(r,r.quantiles[2]),
        "mx_in_h"=>column!(r,r.hourly.map(|_|r.quantiles[1]/25.4))
    )?;
    ParquetWriter::new(File::create_new(out.join("parameters.parquet"))?)
        .set_parallel(false)
        .finish(&mut df)?;
    Ok(())
}

fn bootstrap(out: &Path, rows: &[Row]) -> Result<()> {
    let mut file = csv::Writer::from_writer(File::create_new(out.join("intervals.csv"))?);
    file.write_record([
        "panel",
        "parameter",
        "sites",
        "replicates",
        "low_pct",
        "high_pct",
    ])?;
    for panel in PANELS {
        for name in ["mx", "matched", "timepk", "ties"] {
            let mut by_site = BTreeMap::new();
            for r in rows
                .iter()
                .filter(|r| r.gauge.panel == panel && r.parameter == name && r.omit == 0)
            {
                if let Some(c) = r.control {
                    let entry = by_site.entry(&r.gauge.station).or_insert([0.; 3]);
                    entry[0] += (c - r.obs).abs();
                    entry[1] += (r.quantiles[1] - r.obs).abs();
                    entry[2] += 1.;
                }
            }
            let sites: Vec<_> = by_site
                .values()
                .map(|v| [v[0] / v[2], v[1] / v[2]])
                .collect();
            let n = sites.len();
            if n == 0 {
                continue;
            }
            let mut gains = Vec::new();
            for rep in 0..2000u64 {
                let mut total = [0.; 2];
                for i in 0..n {
                    let x = mix((1 << 63) ^ SEED ^ (rep << 32) ^ i as u64);
                    let k = ((x as u128 * n as u128) >> 64) as usize;
                    total[0] += sites[k][0];
                    total[1] += sites[k][1];
                }
                ensure!(total[0] > 0.);
                gains.push(100. * (1. - total[1] / total[0]));
            }
            gains.sort_unstable_by(f64::total_cmp);
            file.serialize((panel, name, n, 2000, gains[49], gains[1949]))?;
        }
    }
    file.flush()?;
    Ok(())
}
pub(super) fn compare(
    out: &Path,
    sites: &[Gauge],
    data: &[Data],
    dev: &[Donor],
    forecast: &Path,
) -> Result<()> {
    let mut frozen = BTreeMap::new();
    for panel in PANELS {
        let dir = forecast.join(panel);
        frozen.insert(
            panel,
            Frozen {
                ids: read(&dir.join("neighbors.parquet"))?,
                draws: read(&dir.join("draws.parquet"))?,
            },
        );
    }
    let blocks = sites
        .par_iter()
        .zip(data)
        .map(|(g, d)| {
            let profile = reconstruct(g, d, dev, &frozen[g.panel])?;
            Ok(parameters(g, &d.cal, &profile))
        })
        .collect::<Result<Vec<_>>>()?;
    let rows: Vec<_> = blocks.into_iter().flatten().collect();
    publish(out, &rows)?;
    bootstrap(out, &rows)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn site() -> Gauge {
        Gauge {
            station: "US00000".to_string(),
            state: "XX".to_string(),
            offset: -5,
            class: "Dfa",
            factor: Some(2.),
            panel: "spatial",
            n: 1,
            first: 0,
        }
    }
    #[test]
    fn local_leap_month_and_missing_lookahead() {
        let g = site();
        let a = boundary(13, -5) as usize;
        let b = boundary(14, -5) as usize;
        assert_eq!(b - a, 29 * 24);
        assert_eq!(boundary(0, 1), -1);
        let mut x = vec![0; HOURS * 12];
        x[b * 12 + 11] = -1;
        let cal = calendar(&g, &x, &[]).unwrap();
        assert_eq!(cal.status[13], "gap");
        assert_eq!(cal.status[14], "gap");
        assert_eq!(cal.status[12], "ok");
        x[b * 12 + 11] = 10;
        assert_eq!(calendar(&g, &x, &[]).unwrap().status[13], "excluded_wet");
    }

    #[test]
    fn cross_month_window_by_start_and_hourly_control() {
        let g = site();
        let b = boundary(14, -5) as usize;
        let mut x = vec![0; HOURS * 12];
        x[b * 12 - 1] = 100;
        x[b * 12] = 200;
        let mut h = vec![0; 14];
        h[6] = 100;
        h[7] = 200;
        let storm = Storm::new(0, 0, b as i32 - 7, h);
        let cal = calendar(&g, &x, &[storm]).unwrap();
        assert_eq!(&cal.observed[13..15], &[300, 200]);
        assert_eq!(&cal.hourly[13..15], &[100, 200]);
        let mut p = Profile::new();
        p.peak(&cal.month, b - 1, &x[(b - 1) * 12..(b + 1) * 12], 0);
        assert_eq!(p.maxima[13][0], 300);
        assert_eq!(p.maxima[14][0], 200);
    }

    #[test]
    fn wet_quarters_midpoint_and_ties() {
        assert_eq!(bin(0, 6), 0);
        assert_eq!(bin(0, 1), 5);
        assert_eq!(bin(5, 6), 10);
        let mut p = Profile::new();
        p.years[0].count = 1;
        for t in &mut p.years[0].timing {
            t.add(&[0, 6, 0, 0, 0, 6, 0], 1);
        }
        assert_eq!(p.cdf(7, false).1[0][2], 1.);
        let v = p.cdf(7, true).1[0];
        assert_eq!((v[1], v[2], v[7], v[8]), (0., 0.5, 0.5, 1.));
        assert_eq!(p.cdf(0, false).0, 0);
    }
    #[test]
    fn average_years_within_draw_before_quantiles() {
        let mut c = Calendar {
            status: vec!["edge"; MONTHS],
            month: vec![],
            hourly: vec![0; MONTHS],
            observed: vec![0; MONTHS],
            matched: vec![0; MONTHS],
        };
        let mut p = Profile::new();
        for k in [0, 12] {
            c.status[k] = "ok";
            c.hourly[k] = 100;
        }
        for j in 0..N {
            p.maxima[if j < N / 2 { 0 } else { 12 }][j] = 100 * SCALE;
        }
        let g = site();
        let rows = parameters(&g, &c, &p);
        let r = &rows[0];
        assert_eq!(r.quantiles, [1.; 3]);
        assert_eq!(r.control, Some(2.));
        assert_eq!(r.support, 2);
        assert_eq!(rows.iter().find(|x| x.omit == 2019).unwrap().support, 1);
    }
}
