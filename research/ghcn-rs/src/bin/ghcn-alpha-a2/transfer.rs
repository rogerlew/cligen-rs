//! A6 development. Paired donor days and station histories have separate types.
//! Depths are in hundredths of mm. Day boundaries never wrap.
use super::*;
#[path = "profiles.rs"]
mod profiles;
#[path = "validation.rs"]
pub(crate) mod validation;
use curve::Curve;
const MEMBERS: usize = 32;
type Hours = [f64; 24];
type Features = [f64; 9];
type Profiles = [[u16; 12]; 24];
type Knots = [Curve; KNOTS.len()];
const LABELS: [&str; 11] = [
    "Region", "Native", "Uniform", "Bounds", "Pulses", "Blurred", "Thin20", "Thin80", "Ticks",
    "Gauge", "Sparse",
];
struct Paired {
    key: Key,
    ordinal: i32,
    depth: i32,
    peak: i32,
    strict: bool,
    bins: Profiles,
    hours: Hours,
}
struct Hourly {
    amounts: Hours,
    total: f64,
    peak: usize,
    wet: Vec<usize>,
    low: f64,
    high: f64,
    features: Features,
}
fn first_max(h: &Hours) -> usize {
    (1..24).fold(0, |i, j| if h[j] > h[i] { j } else { i })
}
fn smooth(h: &Hours) -> Hours {
    std::array::from_fn(|j| (2. * h[j] + h[j.saturating_sub(1)] + h[(j + 1).min(23)]) / 4.)
}
impl Hourly {
    fn new(h: Hours) -> Self {
        let wet: Vec<_> = (0..24).filter(|&j| h[j] > 0.).collect();
        let peak = first_max(&h);
        let max = h[peak];
        let total = h.iter().sum::<f64>();
        assert!(total > 0. && h.iter().all(|&x| x >= 0.));
        let around = |lag: isize| h.get(peak.wrapping_add_signed(lag)).copied().unwrap_or(0.) / max;
        let rolling = |n| {
            h.windows(n)
                .map(|v| v.iter().sum::<f64>())
                .fold(0., f64::max)
        };
        let high = rolling(2);
        let features = [
            total.ln(),
            max.ln(),
            (wet.len() as f64).ln(),
            high / total,
            rolling(6) / total,
            around(-2),
            around(-1),
            around(1),
            around(2),
        ];
        Self {
            amounts: h,
            total,
            peak,
            wet,
            low: max / 2.,
            high,
            features,
        }
    }
    fn fraction(&self, peak: f64) -> f64 {
        assert!(peak >= self.low - 1e-7 && peak <= self.high + 1e-7);
        if (peak - self.total).abs() < 1e-7 {
            1.
        } else {
            (peak / self.total).max(LOW)
        }
    }
    fn position(&self, peak: f64) -> f64 {
        let z = (peak - self.low) / (self.high - self.low);
        assert!((0.0..=1.0).contains(&z));
        z
    }
    fn bounds(&self, z: f64) -> f64 {
        self.fraction(mix(self.low, self.high, z))
    }
    fn pulses(&self, other: &Self, bins: &Profiles) -> f64 {
        let mut rolling = [0.; 6];
        let (mut first, mut sum, mut best) = (0, 0., 0_f64);
        let mut previous = None;
        let left = self.wet.partition_point(|&h| h < self.peak);
        let anchor = other.wet.partition_point(|&h| h < other.peak);
        for (rank, &h) in self.wet.iter().enumerate() {
            // Proportional rank on each flank, with no time shift across midnight.
            let map = |r: usize, n: usize, l: usize| (r * l + n / 2) / n;
            let j = match rank.cmp(&left) {
                std::cmp::Ordering::Less => anchor - map(left - rank, left, anchor),
                std::cmp::Ordering::Equal => anchor,
                std::cmp::Ordering::Greater => {
                    anchor
                        + map(
                            rank - left,
                            self.wet.len() - 1 - left,
                            other.wet.len() - 1 - anchor,
                        )
                }
            };
            let k = other.wet[j];
            if previous != Some(h) {
                rolling = [0.; 6];
                sum = 0.;
                first = 0;
            }
            previous = Some(h + 1);
            let scale = self.amounts[h] / other.amounts[k];
            let mut allocated = 0.;
            for &v in &bins[k] {
                let p = v as f64 * scale;
                allocated += p;
                sum += p - rolling[first];
                rolling[first] = p;
                first = (first + 1) % 6;
                best = best.max(sum);
            }
            assert!((allocated - self.amounts[h]).abs() < 1e-7);
        }
        self.fraction(best)
    }
}

struct Donor {
    x: Features,
    row: usize,
    day: i32,
}
fn nearest(pool: &[Donor], x: &Features, date: i32) -> [usize; MEMBERS] {
    // The first coordinate bounds the full squared distance. Expand in both
    // directions until neither can improve the current worst neighbor.
    let mut keys = [(f64::INFINITY, usize::MAX); MEMBERS];
    let mut right = pool.partition_point(|d| d.x[0] < x[0]);
    let mut left = right;
    while left > 0 || right < pool.len() {
        let a = if left > 0 {
            x[0] - pool[left - 1].x[0]
        } else {
            f64::INFINITY
        };
        let b = if right < pool.len() {
            pool[right].x[0] - x[0]
        } else {
            f64::INFINITY
        };
        let mut dist = a.min(b).powi(2);
        if dist >= keys[MEMBERS - 1].0 {
            break;
        }
        let d = if a < b {
            left -= 1;
            &pool[left]
        } else {
            right += 1;
            &pool[right - 1]
        };
        if (date - d.day).abs() <= 7 {
            continue;
        }
        for (&u, &v) in d.x[1..].iter().zip(&x[1..]) {
            dist += (u - v) * (u - v);
            if dist >= keys[MEMBERS - 1].0 {
                break;
            }
        }
        if dist < keys[MEMBERS - 1].0 {
            let i = keys.partition_point(|&(r, _)| r <= dist);
            keys.copy_within(i..MEMBERS - 1, i + 1);
            keys[i] = (dist, d.row);
        }
    }
    assert!(keys[MEMBERS - 1].0.is_finite());
    keys.map(|(_, i)| i)
}

// An ideal cumulative instrument emits one tick for each crossed threshold.
// Missing and dry histories never enter the warm-day sample.
fn increments(h: &Hours, phase: i32) -> Option<Hourly> {
    assert!((0..254).contains(&phase));
    let mut remainder = phase;
    let amounts = h.map(|p| {
        remainder += p as i32;
        let rise = remainder / 254 * 254;
        remainder -= rise;
        rise as f64
    });
    amounts
        .iter()
        .any(|&v| v > 0.)
        .then(|| Hourly::new(amounts))
}
struct GaugeFit {
    depth: i32,
    ticks: [f64; MEMBERS],
    gauge: [f64; MEMBERS],
}
struct Local {
    sparse: bool,
    subset: usize,
    cumulative: Option<GaugeFit>,
    depth: i32,
    uniform: f64,
    bounds: [f64; MEMBERS],
    pulses: [f64; MEMBERS],
    blurred: [f64; MEMBERS],
}
fn reconstruct(
    target: usize,
    date: i32,
    pool: &[Donor],
    data: &[Paired],
    hours: &[Hourly],
    coarse: &[Option<Hourly>],
    ticked: &[Donor],
) -> Local {
    let h = &hours[target];
    let smooth = Hourly::new(smooth(&h.amounts));
    assert_eq!(smooth.total, h.total);
    let ix = nearest(pool, &h.features, date);
    let blurred = nearest(pool, &smooth.features, date);
    Local {
        sparse: false,
        subset: (tie(target + 1) >> 32) as usize % 5,
        cumulative: coarse[target].as_ref().map(|q| {
            let matched = nearest(ticked, &q.features, date);
            let exact = nearest(pool, &q.features, date);
            GaugeFit {
                depth: q.total as i32,
                ticks: exact.map(|i| q.bounds(hours[i].position(data[i].peak as f64))),
                gauge: matched.map(|i| data[i].peak as f64 / data[i].depth as f64),
            }
        }),
        depth: h.total as i32,
        uniform: h.fraction(h.low),
        bounds: ix.map(|i| h.bounds(hours[i].position(data[i].peak as f64))),
        pulses: ix.map(|i| h.pulses(&hours[i], &data[i].bins)),
        blurred: blurred.map(|i| smooth.pulses(&hours[i], &data[i].bins)),
    }
}

fn weight(d: i32, k: i32) -> f64 {
    if 2 * d <= k || d >= 2 * k {
        0.
    } else {
        1. - (d as f64 / k as f64).log2().abs()
    }
}
fn regions(sites: &[Gauge], eligible: &[usize], site: usize) -> Vec<usize> {
    let mut ids = vec![site];
    ids.extend(eligible.iter().copied().filter(|&s| s != site));
    let sub: Vec<_> = ids.iter().map(|&s| sites[s]).collect();
    let groups = Gauge::neighbors(0, &sub);
    let mut near = vec![usize::MAX; sites.len()];
    for (j, &s) in ids.iter().enumerate() {
        near[s] = groups[j];
    }
    near
}
fn fit_knots(t: &[&Paired], locals: &[(&Local, f64)], near: &[usize]) -> [Knots; LABELS.len()] {
    let mut knots = [[curve::knot(&[], 10, &[])[0]; KNOTS.len()]; LABELS.len()];
    for (k, &depth) in KNOTS.iter().enumerate().skip(1) {
        let mut rows = Vec::new();
        let (mut regional, mut distant) = (0., 0.);
        for d in t {
            let w = weight(d.depth, depth);
            if w <= 0. {
                continue;
            }
            let g = near[d.key.0];
            match g {
                1 => regional += w,
                2 => distant += w,
                _ => panic!("held group in prior"),
            }
            rows.push((d.peak as f64 / d.depth as f64, g, w));
        }
        assert!(regional + distant > 0.);
        let norm = if distant > 0. {
            20. / (regional + 40.)
        } else {
            20. / regional
        };
        let mult = [
            1.,
            norm,
            if distant > 0. {
                norm * 40. / distant
            } else {
                0.
            },
        ];
        let n = rows.len();
        for (j, result) in knots.iter_mut().enumerate() {
            rows.truncate(n);
            if j > 0 {
                for &(l, observed) in locals {
                    let d = match j {
                        6 if l.subset >= 1 => continue,
                        7 if l.subset >= 4 => continue,
                        10 if !l.sparse => continue,
                        8..=10 => {
                            let Some(q) = &l.cumulative else { continue };
                            q.depth
                        }
                        _ => l.depth,
                    };
                    let w = weight(d, depth);
                    if w <= 0. {
                        continue;
                    }
                    let draws: &[f64] = match j {
                        1 => std::slice::from_ref(&observed),
                        2 => std::slice::from_ref(&l.uniform),
                        3 | 6 | 7 => &l.bounds,
                        8 => &l.cumulative.as_ref().unwrap().ticks,
                        9 | 10 => &l.cumulative.as_ref().unwrap().gauge,
                        4 => &l.pulses,
                        5 => &l.blurred,
                        _ => unreachable!(),
                    };
                    rows.extend(draws.iter().map(|&v| (v, 0, w / draws.len() as f64)));
                }
            }
            // Only order the augmented copy, preserving the nonlocal rows.
            let mut sorted = rows.clone();
            sorted.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
            result[k] = curve::empirical(&sorted, mult);
        }
    }
    knots
}
fn center(fit: &depth::Models, knots: &Knots, d: i32) -> f64 {
    let (label, x) = fit.predict(knots, d).into_iter().next().unwrap();
    assert_eq!(label, "Blend");
    x.q50
}
fn spread(data: &[&Paired], eligible: &[usize], sites: &[Gauge]) -> ([Calibration; 4], usize) {
    let mut early: [Vec<Sample>; 12] = Default::default();
    let mut later = vec![Vec::new(); sites.len() * 12];
    for &d in data {
        let (i, y, m, day) = d.key;
        if (y, m, day) <= (2012, 12, 28) {
            for j in [m - 2, m - 1, m] {
                early[j.rem_euclid(12) as usize].push(Sample::new(i, d.depth, d.peak));
            }
        } else if (y, m, day) >= (2013, 1, 3) && d.depth >= 1250 {
            later[12 * i + m as usize - 1].push(d)
        }
    }
    for rows in &mut early {
        rows.sort_by(|a, b| a.alpha.total_cmp(&b.alpha))
    }
    let parts: Vec<Vec<_>> = later
        .par_iter()
        .enumerate()
        .map(|(j, days)| {
            if days.is_empty() {
                return vec![];
            }
            let near = regions(sites, eligible, j / 12);
            let knots = KNOTS.map(|k| curve::knot(&early[j % 12], k, &near)[1]);
            let models = depth::Models::train(&knots);
            days.iter()
                .map(|d| {
                    let m = center(&models, &knots, d.depth);
                    assert!(m > LOW && m < 1.);
                    Residual {
                        d: d.depth,
                        m,
                        a: d.peak as f64 / d.depth as f64,
                    }
                })
                .collect()
        })
        .collect();
    let residuals: Vec<_> = parts.into_iter().flatten().collect();
    let cal = [Side::Fraction, Side::Rate, Side::Odds, Side::Lower]
        .map(|s| Calibration::new(&residuals, s));
    (cal, residuals.len())
}
fn read_paired(
    names: &[&str],
    index: &BTreeMap<String, usize>,
    validate: bool,
) -> Result<Vec<Paired>> {
    let df = read("donors.parquet")?;
    let int = |name| df.column(name).unwrap().i32().unwrap();
    let mut arrays = Vec::new();
    for name in names {
        arrays.push(std::fs::read(format!("bins/{name}"))?)
    }
    let mut next = vec![0; names.len()];
    let mut out = Vec::new();
    for j in 0..df.height() {
        let key = key(&df, j, index);
        let site = key.0;
        let depth = int("depth").get(j).unwrap();
        let peak = int("peak").get(j).unwrap();
        let ordinal = int("ordinal").get(j).unwrap();
        ensure!(if validate {
            (0..=6205).contains(&ordinal) && (key.1, key.2, key.3) <= (2022, 12, 28)
        } else {
            (0..4745).contains(&ordinal) && key.1 <= 2018
        });
        let array = &arrays[site][next[site]..next[site] + 576];
        next[site] += 576;
        let bins: Profiles = std::array::from_fn(|h| {
            std::array::from_fn(|k| {
                let offset = 24 * h + 2 * k;
                u16::from_le_bytes([array[offset], array[offset + 1]])
            })
        });
        let hours = bins.map(|b| b.into_iter().map(f64::from).sum());
        ensure!(hours.iter().sum::<f64>() == depth as f64);
        ensure!(
            bins.as_flattened()
                .windows(6)
                .map(|w| w.iter().map(|&x| x as i32).sum::<i32>())
                .max()
                == Some(peak)
        );
        out.push(Paired {
            strict: !validate || df.column("strict")?.bool()?.get(j).unwrap(),
            key,
            ordinal,
            depth,
            peak,
            bins,
            hours,
        })
    }
    if validate {
        ensure!(out.iter().filter(|d| d.strict).count() == 184114);
        // Preserve the A6 row indices for donor tie resolution.
        out.sort_by_key(|d| {
            (
                !d.strict,
                d.key.0 >= 118,
                d.ordinal >= 4745,
                d.key.0,
                d.ordinal,
            )
        });
        ensure!(
            out.iter()
                .take(96853)
                .all(|d| d.strict && d.key.0 < 118 && d.ordinal < 4745)
        );
    }
    ensure!(
        out.len() == if validate { 186911 } else { 96853 }
            && arrays.iter().zip(next).all(|(v, n)| v.len() == n)
    );
    Ok(out)
}
pub(crate) fn run_transfer(validate: bool, profiles: bool) -> Result<()> {
    if profiles {
        for f in [
            "dispersion.parquet",
            "displays.samples",
            "folds.csv",
            "support.csv",
        ] {
            ensure!(
                !std::path::Path::new(f).is_symlink(),
                "refusing linked output {f}"
            );
        }
    }
    let mut ids = Vec::new();
    let mut groups = Vec::new();
    let mut states = Vec::new();
    let mut sites = Vec::new();
    for r in csv::Reader::from_path("sites.csv")?.records() {
        let r = r?;
        ids.push(r[0].to_owned());
        states.push(r[2].to_owned());
        groups.push(if &r[1] == "-1" {
            r[2].to_owned()
        } else {
            r[1].to_owned()
        });
        sites.push(Gauge::new(r[3].parse()?, r[4].parse()?));
    }
    let names: Vec<_> = ids.iter().map(String::as_str).collect();
    let index: BTreeMap<_, _> = ids
        .iter()
        .cloned()
        .enumerate()
        .map(|(i, s)| (s, i))
        .collect();
    ensure!(
        index.len() == if validate { 159 } else { 118 }
            && groups[..118]
                .iter()
                .all(|g| matches!(g.as_str(), "0" | "1" | "2" | "3" | "4"))
    );
    let paired = read_paired(&names, &index, validate)?;
    let hours: Vec<_> = paired.iter().map(|d| Hourly::new(d.hours)).collect();
    let coarse: Vec<_> = paired
        .iter()
        .map(|d| {
            increments(
                &d.hours,
                (tie(d.key.0 * 5000 + d.ordinal as usize + 1) % 254) as i32,
            )
        })
        .collect();
    let requests = read("queries.parquet")?;
    let mut query = vec![Vec::new(); 12 * names.len()];
    for j in 0..requests.height() {
        let k = key(&requests, j, &index);
        ensure!(if validate {
            (2023..=2025).contains(&k.1)
        } else {
            (2019..=2022).contains(&k.1)
        });
        query[k.0 * 12 + k.2 as usize - 1]
            .push((k, requests.column("depth")?.i32()?.get(j).unwrap()));
    }
    let mut output = vec![];
    let mut audit = String::from(
        "group_id,stations,donors,residuals,local_days,targets,thin20,thin80,gauge_days,sparse_days\n",
    );
    let mut displays = String::new();
    let mut counts = format!(
        "station,m,local_days,gauge_days,sparse_days,empty_knots,no_local,partial_local,both_local,{}\n",
        KNOTS.map(|k| format!("k{k}")).join(",")
    );
    let folds: std::collections::BTreeSet<_> = groups.iter().cloned().collect();
    for g in folds {
        let allowed: Vec<_> = (0..sites.len())
            .map(|i| i < 118 && groups[i] != g && states[i] != g)
            .collect();
        let eligible: Vec<_> = (0..118).filter(|&i| allowed[i]).collect();
        ensure!(
            !eligible.is_empty()
                && eligible
                    .iter()
                    .all(|&i| !(0..sites.len()).any(|j| groups[j] == g && states[i] == states[j]))
        );
        let mut donors = vec![];
        let mut history = vec![];
        let mut pool = vec![];
        let mut season: [Vec<&Paired>; 12] = Default::default();
        for (i, d) in paired.iter().enumerate() {
            if groups[d.key.0] == g {
                history.push((i, d));
                continue;
            }
            if !allowed[d.key.0] || !d.strict {
                continue;
            }
            if d.ordinal < 4745 {
                donors.push(d);
            }
            pool.push(Donor {
                x: hours[i].features,
                row: i,
                day: d.ordinal,
            });
            let m = d.key.2;
            for j in [m - 2, m - 1, m] {
                season[j.rem_euclid(12) as usize].push(d)
            }
        }
        // Permute equal-depth days to avoid preferring the first WBANs on ties.
        pool.sort_unstable_by(|a, b| {
            a.x[0]
                .total_cmp(&b.x[0])
                .then_with(|| tie(a.row).cmp(&tie(b.row)))
        });
        let mut ticked: Vec<_> = pool
            .iter()
            .filter_map(|d| {
                coarse[d.row].as_ref().map(|q| Donor {
                    x: q.features,
                    row: d.row,
                    day: d.day,
                })
            })
            .collect();
        ticked.sort_unstable_by(|a, b| {
            a.x[0]
                .total_cmp(&b.x[0])
                .then_with(|| tie(a.row).cmp(&tie(b.row)))
        });
        let (cal, n) = spread(&donors, &eligible, &sites);
        let mut local: Vec<_> = history
            .par_iter()
            .map(|&(i, d)| reconstruct(i, d.ordinal, &pool, &paired, &hours, &coarse, &ticked))
            .collect();
        let mut keep = vec![Vec::new(); sites.len()];
        for (j, ((_, d), l)) in history.iter().zip(&local).enumerate() {
            if d.strict && l.cumulative.is_some() {
                let key = tie(d.ordinal as usize * sites.len() + d.key.0);
                keep[d.key.0].push((key, j));
            }
        }
        for entries in &mut keep {
            entries.sort_unstable();
            for &(_, j) in entries.iter().take(34) {
                local[j].sparse = true
            }
        }
        let mut month = vec![Vec::new(); sites.len() * 12];
        let mut proxy = month.clone();
        for ((_, d), l) in history.iter().zip(&local) {
            let (site, _, m, _) = d.key;
            for k in [m - 2, m - 1, m] {
                let idx = site * 12 + k.rem_euclid(12) as usize;
                if d.strict {
                    month[idx].push((l, d.peak as f64 / d.depth as f64));
                }
                if validate {
                    // Only the Bounds curve is consumed for this sensitivity.
                    proxy[idx].push((l, l.uniform));
                }
            }
        }
        let parts: Vec<_> = query
            .par_iter()
            .enumerate()
            .map(|(j, queries)| {
                let i = j / 12;
                let mut charts = String::new();
                let mut support = String::new();
                if groups[i] != g || (!validate && queries.is_empty()) {
                    return (vec![], charts, support);
                }
                let near = regions(&sites, &eligible, i);
                let fits = fit_knots(&season[j % 12], &month[j], &near);
                let mut rows = Vec::new();
                let mut chosen: Vec<_> = LABELS.iter().copied().zip(fits).collect();
                if validate {
                    support = validation::support(names[i], j % 12, &month[j], queries);
                    chosen.retain(|(model, _)| !matches!(*model, "Thin20" | "Thin80" | "Blurred"));
                    let proxy_bounds = if proxy[j].len() == month[j].len() {
                        fits[3]
                    } else {
                        fit_knots(&season[j % 12], &proxy[j], &near)[3]
                    };
                    chosen.push(("Proxy", proxy_bounds));
                }
                for (model, ref knots) in chosen {
                    let models = depth::Models::train(knots);
                    if profiles && model == "Bounds" {
                        profiles::sample(names[i], j % 12, knots, &models, &cal);
                    }
                    if validate
                        && matches!(model, "Region" | "Bounds" | "Native")
                        && validation::illustrative(names[i], j % 12)
                    {
                        charts +=
                            &validation::scenario(i, names[i], j % 12, knots, model, &models, &cal);
                    }
                    for &(k, d) in queries {
                        let (lo, hi, t) = curve::bracket(d);
                        let (a, b) = (&knots[lo], &knots[hi]);
                        let base = curve::summarize(a, b, a, b, t, center(&models, knots, d), P);
                        let fitted = forecasts(k, d, &cal, base);
                        if validate && model == "Bounds" {
                            rows.push(fitted[1]);
                        }
                        let mut out = fitted[5];
                        out.model = model;
                        rows.push(out)
                    }
                }
                (rows, charts, support)
            })
            .collect();
        let nrows = parts.iter().map(|p| p.0.len()).sum::<usize>()
            / if validate { 10 } else { LABELS.len() };
        audit += &format!(
            "{g},{},{},{n},{},{nrows},{},{},{},{}\n",
            groups.iter().filter(|s| **s == g).count(),
            pool.len(),
            history.len(),
            local.iter().filter(|l| l.subset == 0).count(),
            local.iter().filter(|l| l.subset < 4).count(),
            local.iter().filter(|l| l.cumulative.is_some()).count(),
            local.iter().filter(|l| l.sparse).count()
        );
        for (rows, charts, support) in parts {
            output.extend(rows);
            displays += &charts;
            counts += &support;
        }
    }
    if validate {
        ensure!(output.len() == 35865 * 10);
        std::fs::write("displays.samples", displays)?;
        std::fs::write("support.csv", counts)?;
    } else {
        ensure!(output.len() == 34056 * LABELS.len());
    }
    std::fs::write("folds.csv", audit)?;
    write_output(&output, &names)
}
fn tie(i: usize) -> u64 {
    (i as u64).wrapping_mul(0x9e3779b97f4a7c15)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn half_hour_limits_and_boundary() {
        let mut amounts = [0.; 24];
        amounts[0] = 12.;
        amounts[1] = 6.;
        let h = Hourly::new(amounts);
        let mut bins = [[0; 12]; 24];
        bins[0][11] = 12;
        bins[1][0] = 6;
        assert_eq!(h.pulses(&h, &bins), 1.);
        assert_eq!(h.bounds(0.), 1. / 3.);
        assert_eq!(h.bounds(1.), 1.);
        assert_eq!(h.bounds(h.position(9.)), 0.5);
        amounts[1] = 0.;
        amounts[23] = 6.;
        let gap = Hourly::new(amounts);
        assert_eq!(gap.pulses(&h, &bins), 2. / 3.);
        assert_eq!(gap.high, 12.);
        assert_eq!(smooth(&amounts).iter().sum::<f64>(), 18.);
    }
    #[test]
    fn cumulative_thresholds() {
        let mut h = [0.; 24];
        h[1] = 120.;
        h[2] = 130.;
        assert!(increments(&h, 0).is_none());
        assert_eq!(increments(&h, 4).unwrap().amounts[2], 254.);
        h[22] = 750.;
        let x = increments(&h, 253).unwrap();
        assert_eq!(x.amounts[1], 254.);
        assert_eq!(x.amounts[22], 762.);
        assert_eq!(x.total, 1016.);
    }
    #[test]
    fn bounded_search_agrees_with_exhaustive_search() {
        let donors: Vec<_> = (0..300)
            .map(|i| Donor {
                row: i,
                day: i as i32,
                x: std::array::from_fn(|j| {
                    if j == 0 {
                        i as f64 / 300.
                    } else {
                        (i as f64 * (j + 1) as f64).sin()
                    }
                }),
            })
            .collect();
        for j in [0, 8, 111, 177, 298, 299] {
            let x = donors[j].x;
            let got = nearest(&donors, &x, j as i32);
            let mut exact: Vec<_> = donors
                .iter()
                .filter(|d| (d.day - j as i32).abs() > 7)
                .map(|d| {
                    (
                        d.x.iter()
                            .zip(x)
                            .map(|(&v, t)| (v - t).powi(2))
                            .sum::<f64>(),
                        d.row,
                    )
                })
                .collect();
            exact.sort_by(|a, b| a.0.total_cmp(&b.0));
            assert_eq!(got, std::array::from_fn(|i| exact[i].1));
        }
    }
}
