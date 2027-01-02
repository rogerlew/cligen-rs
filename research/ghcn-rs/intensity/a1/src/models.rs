use super::*;
use cligen::{
    cbk4::Cbk4State,
    cbk7::Cbk7State,
    cbk9::Cbk9State,
    crandom3::Crandom3State,
    daily::r5monb,
    deviates::{DstgState, dstg},
    libm_pinned::expf_pinned,
    quality::process::ProcessCounters,
    rng::randn,
};
#[derive(Clone, Copy, Debug)]
struct Forecast {
    p10: f64,
    p50: f64,
    p90: f64,
    p99: f64,
    mean: f64,
    one: f64,
}
fn forecast(x: &[f64], local_weight: f64, local: &[f64]) -> Forecast {
    // Sorted empirical sample. For Local each site value gets one vote,
    // every nonlocal value gets a fraction of the 20-day prior.
    let mut sum = 0.;
    let mut total = 0.;
    let mut one = 0.;
    let mut j = 0;
    let mut acc = Vec::with_capacity(x.len());
    for &a in x {
        let w = if j < local.len() && local[j] == a {
            j += 1;
            local_weight
        } else {
            20.
        };
        total += w;
        sum += w * a;
        if a == 1. {
            one += w
        }
        acc.push(total);
    }
    assert_eq!(j, local.len());
    assert!(total > 0.);
    let q = |p: f64| x[acc.partition_point(|&v| v < p * total)];
    Forecast {
        p10: q(0.1),
        p50: q(0.5),
        p90: q(0.9),
        p99: q(0.99),
        mean: sum / total,
        one: one / total,
    }
}
#[derive(Clone, Copy)]
pub(super) struct Fold {
    pub(super) test: i32,
    pub(super) omit: i32,
}
impl Fold {
    fn train(self, d: &Day) -> bool {
        d.year != self.test && d.year != self.omit
    }
}
fn target(d: &Day) -> bool {
    d.warm() && !(d.month == 0 && d.dom <= 2 || d.month == 11 && d.dom >= 30)
}
fn band(x: i32) -> usize {
    [50, 100, 200, 500, 1000, 2500, 5000].partition_point(|&v| x >= v)
}
type Groups = [[Vec<f64>; 9]; 12];
fn groups<'a>(days: impl Iterator<Item = &'a Day>, fold: Fold) -> Groups {
    let mut g: Groups = Default::default();
    for d in days.filter(|d| fold.train(d) && d.warm()) {
        for m in [(d.month + 11) % 12, d.month, (d.month + 1) % 12] {
            g[m][band(d.rain)].push(d.alpha());
            g[m][8].push(d.alpha());
        }
    }
    for v in g.iter_mut().flatten() {
        v.sort_unstable_by(f64::total_cmp);
    }
    g
}
fn local_prediction(pool: &[f64], local: &[f64]) -> Forecast {
    assert!(pool.len() >= local.len());
    let n = pool.len() - local.len();
    if local.is_empty() || n == 0 {
        return forecast(pool, 1., &[]);
    }
    forecast(pool, n as f64, local)
}
#[derive(Default)]
pub(super) struct Rain {
    wet: u32,
    amount: i64,
    prev: [u32; 2],
    wet_next: [u32; 2],
    pub(super) maxima: Vec<i32>,
}
pub(super) fn inputs(days: &[Day], fold: Fold) -> [Rain; 12] {
    let mut rain: [Rain; 12] = Default::default();
    let mut prev = None;
    for block in days.chunk_by(|a, b| (a.year, a.month) == (b.year, b.month)) {
        let first = block[0];
        let m = first.month;
        let r = &mut rain[m];
        if !fold.train(&first) {
            prev = None;
            continue;
        }
        let end = date(first.year + i32::from(m == 11), (m as u32 + 1) % 12 + 1, 1);
        if block.iter().all(|d| d.complete())
            && block.len() == (end - date(first.year, m as u32 + 1, 1)).num_days() as usize
        {
            r.maxima.push(block.iter().map(|d| d.peak).max().unwrap());
        }
        for d in block {
            if !d.complete() {
                prev = None;
                continue;
            }
            let wet = u32::from(d.rain > 0);
            r.wet += wet;
            r.amount += i64::from(d.rain);
            if let Some(i) = prev {
                r.prev[i] += 1;
                r.wet_next[i] += wet;
            }
            prev = Some((1 - wet) as usize);
        }
    }
    rain
}
pub(super) fn ratios(rain: &[Rain; 12]) -> [Option<f32>; 12] {
    scaled_ratios(rain, 1.)
}
pub(super) fn scaled_ratios(rain: &[Rain; 12], scale: f64) -> [Option<f32>; 12] {
    let mut b7 = Cbk7State::default();
    let mut b9 = Cbk9State::default();
    for (m, r) in rain.iter().enumerate() {
        // Unavailable months are rejected below, including adjacent maxima.
        if !r.maxima.is_empty() {
            b9.wi[m] = (r.maxima.iter().sum::<i32>() as f64 / r.maxima.len() as f64 * scale / 2540.)
                as f32;
        }
        if r.wet > 0 {
            b7.rst[m][0] = (r.amount as f64 / r.wet as f64 / 2540.) as f32;
        }
        for j in 0..2 {
            if r.prev[j] > 0 {
                b7.prw[m][j] = r.wet_next[j] as f32 / r.prev[j] as f32;
            }
        }
    }
    r5monb(&Cbk4State::default(), &b7, &mut b9);
    std::array::from_fn(|m| {
        let r = &rain[m];
        let wi = b9.wi[m];
        (r.wet > 0
            && !r.prev.contains(&0)
            && wi.is_finite()
            && wi > b9.ab
            && [(m + 11) % 12, m, (m + 1) % 12]
                .iter()
                .all(|&k| !rain[k].maxima.is_empty()))
        .then_some(wi)
    })
}
// Reuse the same standardized accepted sample across depths in a month.
// See cligen::daily::alphb. Reset the stream for every fit for paired perturbations.
pub(super) fn accepted(m: usize, wi: f32) -> Vec<f32> {
    let mut seed = Cbk7State::default().k7;
    let _ = randn(&mut seed);
    let mut cr = Crandom3State {
        mox: m as i32 + 1,
        ..Default::default()
    };
    let mut dg = DstgState::default();
    let mut ctr = ProcessCounters::default();
    let b = Cbk9State::default();
    let ai = b.ab1 / (wi - b.ab);
    (0..4096)
        .map(|_| dstg(ai, &mut seed, &mut dg, &mut cr, &mut ctr))
        .collect()
}
pub(super) fn scale(x: f32, r: f32) -> f32 {
    let hi = if r < 1. {
        1.
    } else {
        1. - expf_pinned(-(125. / 25.4) / r)
    };
    let ab = 0.02083;
    (r * (ab + x * (hi - ab))) / r
}
fn matched(xs: &[f32], depth: i32) -> Forecast {
    let r = (depth as f64 / 2540.) as f32;
    let mut x: Vec<_> = xs.iter().map(|&a| f64::from(scale(a, r))).collect();
    x.sort_unstable_by(f64::total_cmp);
    forecast(&x, 1., &[])
}
struct Prediction<'a> {
    id: &'a str,
    d: &'a Day,
    omitted: i32,
    wi: f64,
    model: &'static str,
    p: Forecast,
}
fn predict<'a>(s: &'a Site, fold: Fold, g: &Groups) -> Vec<Prediction<'a>> {
    let local = groups(s.days.iter(), fold);
    let wi = ratios(&inputs(&s.days, fold));
    let mut results = Vec::new();
    for (m, month) in g.iter().enumerate() {
        let test: Vec<_> = s
            .days
            .iter()
            .filter(|d| d.year == fold.test && d.month == m && target(d))
            .collect();
        if test.is_empty() {
            continue;
        }
        let season = forecast(&month[8], 1., &[]);
        let mx = wi[m].map(|w| accepted(m, w));
        for (b, pool) in month[..8].iter().enumerate() {
            let selected: Vec<_> = test.iter().copied().filter(|d| band(d.rain) == b).collect();
            if selected.is_empty() {
                continue;
            }
            let depth = forecast(pool, 1., &[]);
            let loc = local_prediction(pool, &local[m][b]);
            for d in selected {
                let mut add = |model, p| {
                    results.push(Prediction {
                        id: &s.id,
                        d,
                        omitted: fold.omit,
                        wi: f64::from(wi[m].unwrap_or(0.)),
                        model,
                        p,
                    })
                };
                add("Season", season);
                add("Depth", depth);
                add("Local", loc);
                if let Some(xs) = &mx {
                    add("MX", matched(xs, d.rain));
                }
            }
        }
    }
    results
}
pub(super) fn evaluate(sites: &[Site], out: &Path) {
    let folds: Vec<_> = (2019..=2022)
        .flat_map(|test| {
            [0, 2019, 2020, 2021, 2022]
                .into_iter()
                .filter(move |&y| y != test)
                .map(move |omit| Fold { test, omit })
        })
        .collect();
    let rows: Vec<_> = folds
        .par_iter()
        .map(|&fold| {
            let g = groups(sites.iter().flat_map(|s| s.days.iter()), fold);
            sites
                .par_iter()
                .filter(|s| {
                    fold.omit == 0
                        || s.days
                            .iter()
                            .filter(|d| d.year != fold.test && d.peak > 0)
                            .max_by_key(|d| d.peak)
                            .is_some_and(|d| d.year == fold.omit)
                })
                .map(|s| predict(s, fold, &g))
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>()
        .into_iter()
        .flatten()
        .flatten()
        .collect();
    let int = |f: fn(&Prediction) -> i32| {
        Arc::new(Int32Array::from_iter_values(rows.iter().map(f))) as ArrayRef
    };
    let real = |f: fn(Forecast) -> f64| {
        Arc::new(Float64Array::from_iter_values(rows.iter().map(|r| f(r.p)))) as ArrayRef
    };
    write(
        &out.join("predictions.parquet"),
        vec![
            (
                "station",
                Arc::new(StringArray::from_iter_values(rows.iter().map(|r| r.id))),
            ),
            ("y", int(|r| r.d.year)),
            ("m", int(|r| r.d.month as i32 + 1)),
            ("dom", int(|r| r.d.dom as i32)),
            (
                "wi",
                Arc::new(Float64Array::from_iter_values(rows.iter().map(|r| r.wi))),
            ),
            ("omitted", int(|r| r.omitted)),
            (
                "model",
                Arc::new(StringArray::from_iter_values(rows.iter().map(|r| r.model))),
            ),
            ("p10", real(|p| p.p10)),
            ("p50", real(|p| p.p50)),
            ("p90", real(|p| p.p90)),
            ("p99", real(|p| p.p99)),
            ("expected", real(|p| p.mean)),
            ("at_one", real(|p| p.one)),
        ],
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_sampler() {
        use cligen::{cbk3::Cbk3State, cbk5::Cbk5State, daily::alphb};
        let b3 = Cbk3State {
            ida: 1,
            ..Default::default()
        };
        let b4 = Cbk4State {
            mo: 1,
            ..Default::default()
        };
        let mut b5 = Cbk5State::default();
        let mut b7 = Cbk7State::default();
        let mut b9 = Cbk9State {
            wi: [0.33; 12],
            ..Default::default()
        };
        let _ = randn(&mut b7.k7);
        let mut cr = Crandom3State {
            mox: 1,
            ..Default::default()
        };
        let mut dg = DstgState::default();
        let mut ctr = ProcessCounters::default();
        for (i, g) in accepted(0, 0.33).into_iter().enumerate() {
            b5.r[0] = [0.01, 0.99, 1., 2., 4.][i % 5];
            alphb(&b3, &b4, &b5, &mut b7, &mut b9, &mut dg, &mut cr, &mut ctr);
            assert_eq!(scale(g, b5.r[0]).to_bits(), b9.r1.to_bits());
        }
    }
    #[test]
    fn weighting() {
        assert_eq!(band(50), 1);
        assert_eq!(band(5000), 7);
        let pred = local_prediction(&[0.25, 0.5, 0.5, 1.], &[0.5, 1.]);
        assert_eq!(pred.p50, 0.5);
        assert_eq!(pred.one, 1. / 22.);
        assert_eq!(pred.mean, 9. / 22.);
    }
    #[test]
    fn gaps_and_folds() {
        let mut ds: Vec<_> = (1..=31)
            .map(|dom| Day {
                year: 2020,
                month: 0,
                dom,
                slots: 288,
                rain: 100,
                peak: 50,
                phase: 1,
                ..Default::default()
            })
            .collect();
        let fold = Fold {
            test: 2021,
            omit: 2019,
        };
        assert_eq!(inputs(&ds, fold)[0].maxima, [50]);
        ds[5].slots = 0;
        ds[5].phase = -1;
        ds.push(Day {
            year: 2021,
            peak: 1500,
            ..ds[0]
        });
        ds.push(Day {
            year: 2019,
            peak: 900,
            ..ds[0]
        });
        let r = inputs(&ds, fold);
        assert!(r[0].maxima.is_empty());
        assert_eq!(r[0].prev, [28, 0]);
        assert_eq!(groups(ds.iter(), fold)[11][2].len(), 30);
    }
}
