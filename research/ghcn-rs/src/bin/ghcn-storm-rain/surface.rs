//! I4: condition the frozen I3 rain distribution on antecedent weather.
use super::*;
use chrono::{NaiveDate, NaiveDateTime};
use std::{
    collections::BTreeSet,
    fs,
    io::{BufWriter, Write},
    process::Command,
};
#[path = "surface/input.rs"]
mod input;

const HOURS: usize = 35016;
const LAGS: [usize; 3] = [1, 2, 4];
#[derive(Clone, Copy, Default)]
struct Weather {
    local: Option<[f64; 9]>,
    pressure: Option<[f64; 2]>,
    response: Option<[f64; 9]>,
    response_p: Option<[f64; 3]>,
    source: i32,
    km: f64,
}
fn state((t, rh): (f64, f64)) -> [f64; 3] {
    let sat = 0.6112 * (17.67 * t / (243.5 + t)).exp();
    let vapor = sat * rh / 100.;
    let z = (vapor / 0.6112).ln();
    [t, 243.5 * z / (17.67 - z), sat - vapor]
}
fn local(h: [(f64, f64); 3]) -> [f64; 9] {
    let air = h.map(state);
    std::array::from_fn(|i| {
        if i < 3 {
            air[0][i]
        } else {
            air[0][i % 3] - air[i / 3][i % 3]
        }
    })
}
pub(super) fn stage(
    src: &Path,
    out: &Path,
    sites: &[Site],
    all: &[Storm],
    retro: bool,
) -> Result<()> {
    input::stage(src, out, sites, all, retro)
}

const CHANGES: [&str; 12] = [
    "peak_t", "peak_td", "peak_vpd", "next_t", "next_td", "next_vpd", "net_t", "net_td", "net_vpd",
    "peak_p", "next_p", "net_p",
];
fn weather(path: &Path, all: &[Storm], retro: bool) -> Result<Vec<Weather>> {
    let df = ParquetReader::new(File::open(path)?).finish()?;
    ensure!(df.height() == all.len());
    let fields = [
        "t", "td", "vpd", "dt1", "dtd1", "dvpd1", "dt3", "dtd3", "dvpd3", "dp1", "dp3",
    ];
    let cols = fields
        .iter()
        .chain(CHANGES.iter().take(if retro { 12 } else { 0 }))
        .map(|s| Ok(df.column(s)?.f64()?))
        .collect::<Result<Vec<_>>>()?;
    all.iter()
        .enumerate()
        .map(|(i, q)| {
            ensure!(df.column("key")?.u64()?.get(i) == Some(q.key));
            let v: Vec<_> = cols.iter().map(|c| c.get(i)).collect();
            ensure!(v.iter().flatten().all(|v| v.is_finite()));
            ensure!(
                v[..9].iter().all(|x| x.is_some() == v[0].is_some())
                    && v[9].is_some() == v[10].is_some()
            );
            if retro {
                ensure!(
                    v[11..20].iter().all(|x| x.is_some() == v[0].is_some())
                        && v[20..].iter().all(|x| x.is_some() == v[9].is_some())
                );
            }
            Ok(Weather {
                response: (retro && v[0].is_some())
                    .then(|| std::array::from_fn(|j| v[11 + j].unwrap())),
                response_p: (retro && v[9].is_some())
                    .then(|| std::array::from_fn(|j| v[20 + j].unwrap())),
                local: v[0].map(|_| std::array::from_fn(|j| v[j].unwrap())),
                pressure: v[9].map(|_| [v[9].unwrap(), v[10].unwrap()]),
                ..Weather::default()
            })
        })
        .collect()
}
fn difference<const D: usize>(a: &[f64], b: &[f64], scale: [f64; D]) -> f64 {
    scale
        .iter()
        .enumerate()
        .map(|(i, s)| ((a[i] - b[i]) / s).clamp(-3., 3.).powi(2))
        .sum::<f64>()
        / D as f64
}
fn weight(q: Weather, d: Weather, pressure: bool) -> Option<f64> {
    let (a, b) = (q.local?, d.local?);
    let mut dist =
        difference(&a, &b, [8., 8., 1.]) + difference(&a[3..], &b[3..], [2., 2., 0.4, 4., 4., 0.8]);
    if let Some(x) = q.response {
        let y = d.response?;
        dist += difference(&x, &y, [2., 2., 0.4, 2., 2., 0.4])
            + difference(&x[6..], &y[6..], [4., 4., 0.8]);
        if pressure {
            dist += difference(&q.response_p?, &d.response_p?, [1., 1., 2.]);
        }
    }
    if pressure {
        dist += difference(&q.pressure?, &d.pressure?, [1., 2.]);
    }
    Some((-0.5 * dist).exp())
}
#[derive(Clone)]
pub(super) struct Pool {
    cdf: [f64; K],
    pub(super) level: i32,
    pub(super) effective: f64,
}
impl Pool {
    pub(super) fn rain() -> Self {
        Self {
            cdf: std::array::from_fn(|i| (i + 1) as f64 / K as f64),
            level: 0,
            effective: K as f64,
        }
    }
    pub(super) fn update(&self, weights: [Option<f64>; K], level: i32) -> Self {
        if weights.iter().flatten().count() < 32 {
            return self.clone();
        }
        let sum = weights.iter().flatten().sum::<f64>();
        let sq = weights.iter().flatten().map(|w| w * w).sum::<f64>();
        let mut cum = 0.;
        let cdf = weights.map(|w| {
            cum += w.unwrap_or(0.);
            cum / sum
        });
        Self {
            cdf,
            level,
            effective: sum * sum / sq,
        }
    }
    fn select(&self, key: u64, j: usize) -> usize {
        let u = (counter(key, j) >> 11) as f64 / (1u64 << 53) as f64;
        self.cdf.partition_point(|p| *p <= u)
    }
}
fn pools(q: Weather, donors: &[Weather; K]) -> [Pool; 2] {
    let local = Pool::rain().update(donors.map(|d| weight(q, d, false)), 1);
    let pressure = local.update(donors.map(|d| weight(q, d, true)), 2);
    [local, pressure]
}
pub(super) fn sample(
    q: &Storm,
    ids: &[i32],
    all: &[Storm],
    obs: &[Vec<i32>],
    p: &[Pool; 2],
) -> (Series, Series) {
    let mut multi = vec![0; q.h.len() * 12];
    let mut values = Vec::with_capacity(N * 8);
    let mut first = Vec::new();
    for j in 0..N {
        for pool in p {
            let k = ids[pool.select(q.key, j)] as usize;
            model::multi_only(q, &all[k], &obs[k], &mut multi);
            assert!(valid(q, &multi));
            values.extend(summary(&multi));
            if j == 0 {
                first.extend_from_slice(&multi);
            }
        }
    }
    (
        Series::new("".into(), values),
        Series::new("".into(), first),
    )
}
pub(super) fn predict(
    out: &Path,
    all: &[Storm],
    obs: &[Vec<i32>],
    ids: &[Vec<i32>],
    retro: bool,
) -> Result<()> {
    let wx = weather(&out.join("weather.parquet"), all, retro)?;
    let choices: Vec<_> = ids
        .iter()
        .enumerate()
        .map(|(i, v)| pools(wx[i], &std::array::from_fn(|j| wx[v[j] as usize])))
        .collect();
    let rows: Vec<_> = all
        .par_iter()
        .enumerate()
        .map(|(i, q)| sample(q, &ids[i], all, obs, &choices[i]))
        .collect();
    let (samples, first): (Vec<_>, Vec<_>) = rows.into_iter().unzip();
    let keys: Vec<_> = all.iter().map(|q| q.key).collect();
    let field = |k: usize| choices.iter().map(|p| p[k].effective).collect::<Vec<_>>();
    let level: Vec<_> = choices.iter().map(|p| p[1].level).collect();
    write(
        &out.join("draws.parquet"),
        df!("key"=>keys,"summaries"=>samples,"first"=>first,"level"=>level,
        "local_ess"=>field(0),"pressure_ess"=>field(1))?,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    fn full() -> Weather {
        Weather {
            local: Some(local([(20., 100.), (18., 100.), (14., 100.)])),
            pressure: Some([1., 2.]),
            ..Weather::default()
        }
    }
    #[test]
    fn units_and_tendencies() {
        let x = full().local.unwrap();
        for (a, b) in x.into_iter().zip([20., 20., 0., 2., 2., 0., 6., 6., 0.]) {
            assert!((a - b).abs() < 1e-10);
        }
        let x = local([(20., 50.); 3]);
        assert!((x[1] - 9.27).abs() < 0.02 && (x[2] - 1.17).abs() < 0.01);
        assert_eq!(&x[3..], &[0.; 6]);
        assert_eq!(difference(&[0., 0.], &[16., 1.], [1., 2.]), 4.625);
    }
    #[test]
    fn response_distance_is_incremental() {
        let q = Weather {
            response: Some([0.; 9]),
            response_p: Some([0.; 3]),
            ..full()
        };
        let mut d = q;
        assert_eq!(weight(q, d, true), weight(full(), full(), true));
        d.response = Some([2., 2., 0.4, 2., 2., 0.4, 4., 4., 0.8]);
        d.response_p = Some([1., 1., 2.]);
        assert_eq!(weight(q, d, false), Some((-1f64).exp()));
        assert_eq!(weight(q, d, true), Some((-1.5f64).exp()));
    }
    #[test]
    fn masks_and_common_draws() {
        let mut d = [Weather::default(); K];
        d[..31].fill(full());
        assert_eq!(pools(full(), &d).map(|p| p.level), [0, 0]);
        d[31] = full();
        let p = pools(full(), &d);
        assert_eq!(p[1].level, 2);
        for j in 0..N {
            assert!(p[1].select(45, j) < 32);
        }
        d[31].pressure = None;
        assert_eq!(pools(full(), &d).map(|p| p.level), [1, 1]);
        d.fill(full());
        for pool in pools(full(), &d) {
            for j in 0..N {
                assert_eq!(pool.select(101, j), draw(101, j));
            }
        }
    }
}
