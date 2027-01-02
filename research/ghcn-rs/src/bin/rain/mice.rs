//! Two-part precipitation experiment using epistat-impute 0.1.0.
//! See epistat-plan.json for the predictor sets and evaluation boundary.
use super::*;
use epistat_impute::prelude::*;
use ghcn_hourly::weather::{Product, Series};

const CHAINS: usize = 16;
const SWEEPS: usize = 3;
const N: usize = END - FIRST;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Scope {
    Station,
    Weather,
    Prism,
}
impl Scope {
    pub(super) fn parse(scope: &str) -> Option<Self> {
        match scope.strip_suffix("-no-anchors").unwrap_or(scope) {
            "mice-station" => Some(Self::Station),
            "mice-weather" => Some(Self::Weather),
            "mice-prism" => Some(Self::Prism),
            _ => None,
        }
    }
}

fn window(g: &Gauge) -> Result<&[f64]> {
    ensure!(
        g.start <= FIRST && g.start + g.x.len() >= END,
        "incomplete support"
    );
    Ok(&g.x[FIRST - g.start..END - g.start])
}

// Use only immediate visible anchors. For an unavailable anchor the centered
// wet indicator is neutral, rather than recording an observed dry hour.
fn anchor(rain: &[f64], i: usize, rate: f64) -> f64 {
    rain.get(i)
        .filter(|v| v.is_finite())
        .map_or(0., |v| f64::from(*v > 0.) - rate)
}

const ANCHORS: std::ops::Range<usize> = 4..6;
struct Design {
    columns: Vec<Vec<f64>>,
    counts: Vec<u8>,
}
fn design(
    rain: &[f64],
    axis: &Axis,
    links: &[(usize, String)],
    network: &BTreeMap<String, Gauge>,
    era: Option<&Series>,
    daily: Option<&Series>,
) -> Result<Design> {
    let observed = rain.iter().filter(|v| v.is_finite()).count();
    let wet = rain.iter().filter(|v| v.is_finite() && **v > 0.).count();
    ensure!(
        wet > 0
            && wet < observed
            && observed < N
            && rain.iter().all(|x| x.is_nan() || x.is_finite() && *x >= 0.)
    );
    let rate = wet as f64 / observed as f64;
    let mut columns = vec![
        Vec::with_capacity(N);
        6 + 5 * usize::from(era.is_some()) + usize::from(daily.is_some())
    ];
    let mut counts = vec![0; N];
    let mut neighbors = Vec::new();
    for (i, count) in counts.iter_mut().enumerate() {
        let t = FIRST + i;
        let year = axis.year[t / 24];
        let angle = std::f64::consts::TAU;
        let (s, c) =
            (angle * (t - hours(year)) as f64 / (hours(year + 1) - hours(year)) as f64).sin_cos();
        let (h, k) = (angle * (t % 24) as f64 / 24.).sin_cos();
        for (col, v) in columns.iter_mut().zip([
            s,
            c,
            h,
            k,
            anchor(rain, i.wrapping_sub(1), rate),
            anchor(rain, i + 1, rate),
        ]) {
            col.push(v);
        }
        if let Some(grid) = era {
            if i == 0 || t == hours(year) {
                neighbors = pool(links, network, Some(year));
            }
            let gauge = estimate(&neighbors, t, Forecast::default());
            *count = gauge.n;
            for (col, v) in columns[6..].iter_mut().zip([
                grid.temp[i],
                (10. * grid.rain[i]).ln_1p(),
                (10. * gauge.mm).ln_1p(),
                gauge.p,
                f64::from(gauge.n > 0),
            ]) {
                col.push(v);
            }
        }
        if let Some(grid) = daily {
            columns
                .last_mut()
                .unwrap()
                .push(grid.rain[prism::label(t)].ln_1p());
        }
    }
    ensure!(
        columns
            .iter()
            .all(|v| v.len() == N && v.iter().all(|x| x.is_finite()))
    );
    Ok(Design { columns, counts })
}

fn draw(data: &Incomplete, seed: u64, m: usize, max_iterations: usize) -> Result<Imputed> {
    let spec = ImputeSpec::default_for(data)?;
    let opts = ImputeOptions {
        m,
        max_iterations,
        ..Default::default()
    };
    Ok(impute(data, &spec, &opts, Seed(seed))?)
}

// Fit only on visible wet amounts. Dry observations are structural zeroes,
// not missing wet amounts. Predict all gaps in the same order as occurrence.
fn depth(
    rain: &[f64],
    temp: &[f64],
    features: &Design,
    rows: &[usize],
    gaps: &[usize],
    seed: u64,
) -> Result<Vec<f64>> {
    let n = rows.len();
    let mut columns = vec![Column::Continuous(
        rows.iter()
            .map(|&i| if rain[i].is_nan() { 0. } else { rain[i].ln() })
            .collect(),
    )];
    for x in std::iter::once(temp).chain(features.columns.iter().map(Vec::as_slice)) {
        columns.push(Column::Continuous(rows.iter().map(|&i| x[i]).collect()));
    }
    let mut masks = vec![vec![false; n]; columns.len()];
    masks[0] = rows.iter().map(|&i| rain[i].is_nan()).collect();
    let data = Incomplete::new(columns, &masks)?;
    let mut result = draw(&data, seed, 1, 1)?;
    ensure!(
        result.missing_rows[0]
            .iter()
            .map(|&k| rows[k])
            .eq(gaps.iter().copied()),
        "wet depth rows out of order"
    );
    Ok(result.values[0].remove(0))
}

fn predict(id: &str, rain: &[f64], temp: &[f64], features: Design) -> Result<Vec<u8>> {
    let seed = u64::from_str_radix(
        &hash(format!("epistat-hourly-v1/{id}").as_bytes())[..16],
        16,
    )?;
    let mut columns = vec![
        Column::Continuous(temp.to_vec()),
        Column::Binary(rain.iter().map(|&y| u8::from(y > 0.)).collect()),
    ];
    columns.extend(features.columns.iter().cloned().map(Column::Continuous));
    let mut masks = vec![vec![false; N]; columns.len()];
    masks[0] = temp.iter().map(|x| x.is_nan()).collect();
    masks[1] = rain.iter().map(|x| x.is_nan()).collect();
    let input = Incomplete::new(columns, &masks)?;
    let joint = draw(&input, seed, CHAINS, SWEEPS).context("temperature and occurrence")?;
    let gaps = &joint.missing_rows[1];
    let rows: Vec<_> = (0..N)
        .filter(|&i| rain[i] > 0. || rain[i].is_nan())
        .collect();
    ensure!(
        gaps.iter()
            .copied()
            .eq((0..N).filter(|&i| rain[i].is_nan()))
    );
    let mut estimates = vec![[Forecast::default(); 2]; gaps.len()];
    for j in 0..CHAINS {
        ensure!(joint.missing_rows[0].len() == joint.values[0][j].len());
        let mut completed = temp.to_vec();
        for (&i, &x) in joint.missing_rows[0].iter().zip(&joint.values[0][j]) {
            completed[i] = x;
        }
        let log_mm = depth(
            rain,
            &completed,
            &features,
            &rows,
            gaps,
            seed.wrapping_add(1 + j as u64),
        )
        .context("positive depth")?;
        ensure!(log_mm.len() == gaps.len() && joint.values[1][j].len() == gaps.len());
        for (k, &i) in gaps.iter().enumerate() {
            let wet = joint.values[1][j][k];
            ensure!(wet == 0. || wet == 1.);
            let mm = wet * log_mm[k].exp();
            ensure!(mm.is_finite() && (mm > 0.) == (wet == 1.));
            let [mean, first] = &mut estimates[k];
            mean.mm += mm / CHAINS as f64;
            mean.p += wet / CHAINS as f64;
            mean.n = features.counts[i];
            if j == 0 {
                *first = Forecast {
                    mm,
                    p: wet,
                    n: mean.n,
                };
            }
        }
    }
    let mut out = Vec::with_capacity(38 * gaps.len());
    for (&i, est) in gaps.iter().zip(estimates) {
        out.extend(((FIRST + i) as u32).to_le_bytes());
        for f in est {
            f.write(&mut out);
        }
    }
    Ok(out)
}

pub(super) fn run(
    inputs: &Path,
    out: &Path,
    scope: &str,
    cohort: &Cohort,
    arm: Scope,
) -> Result<()> {
    let roster = checked(&inputs.join("roster.csv"), ROSTER)?;
    let mut temperatures = Map::new();
    for row in csv::Reader::from_reader(roster.as_slice()).records() {
        let r = row?;
        if &r[1] == "temperature" {
            temperatures.insert(r[0].into(), r[3].into());
        }
    }
    let axis = Axis::new();
    let (edges, data, era) = if arm == Scope::Station {
        (Edges::new(), BTreeMap::new(), BTreeMap::new())
    } else {
        let (edges, data) = network(inputs, cohort)?;
        (edges, data, Product::Era5.load(inputs)?)
    };
    let grid = if arm == Scope::Prism {
        Product::Prism.load(inputs)?
    } else {
        BTreeMap::new()
    };
    publish(cohort, out, scope, |id| {
        let read = |field: &str, digest: &str| {
            Gauge::load(
                &checked(&inputs.join(format!("{id}.{field}")), digest)?,
                false,
            )
        };
        let station = read("precipitation", &cohort.targets[id])?;
        let rain = window(&station)?;
        let temp = read("temperature", &temperatures[id])?;
        let mut features = design(
            rain,
            &axis,
            edges.get(id).map_or(&[], Vec::as_slice),
            &data,
            (arm != Scope::Station).then(|| &era[id]),
            (arm == Scope::Prism).then(|| &grid[id]),
        )?;
        if scope.ends_with("-no-anchors") {
            features.columns.drain(ANCHORS);
        }
        predict(id, rain, window(&temp)?, features).with_context(|| format!("{id}, {scope}"))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_window_is_bounded() {
        let mut g = Gauge {
            start: FIRST,
            x: vec![0.; N],
            active: BTreeSet::new(),
        };
        assert_eq!(window(&g).unwrap().len(), 26304);
        g.start += 1;
        assert!(window(&g).is_err());
        g.start -= 2;
        assert!(window(&g).is_err());
        assert_eq!(
            Scope::parse("mice-weather-no-anchors"),
            Some(Scope::Weather)
        );
        assert!(Scope::parse("mice-weather-extra").is_none());
    }

    #[test]
    fn no_invented_anchors_and_no_weather_in_baseline() -> Result<()> {
        let mut rain = vec![0.; N];
        rain[2] = 1.;
        rain[3] = f64::NAN;
        rain[4] = f64::NAN;
        let axis = Axis::new();
        let data = BTreeMap::new();
        let base = design(&rain, &axis, &[], &data, None, None)?;
        assert_eq!(base.columns.len(), 6);
        let rate = 1. / (N - 2) as f64;
        assert_eq!(base.columns[4][0], 0.);
        assert_eq!(base.columns[4][3], 1. - rate);
        assert_eq!(base.columns[5][3], 0.);
        assert_eq!(base.columns[4][4], 0.);
        assert_eq!(base.columns[5][4], -rate);
        assert_eq!(base.columns[5][N - 1], 0.);
        let era = Series {
            rain: vec![0.; N],
            temp: vec![1.; N],
        };
        let day = Series {
            rain: (0..1097).map(f64::from).collect(),
            temp: vec![],
        };
        let full = design(&rain, &axis, &[], &data, Some(&era), Some(&day))?;
        assert_eq!(full.columns[..6], base.columns);
        assert!(full.columns[10].iter().all(|v| *v == 0.));
        assert_eq!(full.columns[11][3], 0.);
        assert_eq!(full.columns[11][4], 1f64.ln_1p());
        assert_eq!(full.columns[11][N - 1], 1096f64.ln_1p());
        Ok(())
    }

    #[test]
    fn pmm_depth_uses_only_positive_donors_in_gap_order() -> Result<()> {
        let temp: Vec<_> = (0..100).map(f64::from).collect();
        let mut rain: Vec<_> = (0..100).map(|i| f64::from(i % 4)).collect();
        rain[5] = f64::NAN;
        rain[19] = f64::NAN;
        let rows: Vec<_> = (0..100).filter(|&i| rain[i] != 0.).collect();
        let features = Design {
            columns: vec![],
            counts: vec![0; 100],
        };
        let run = |gaps: &[usize]| depth(&rain, &temp, &features, &rows, gaps, 42);
        let a = run(&[5, 19])?;
        assert_eq!(a.len(), 2);
        assert_eq!(a, run(&[5, 19])?);
        assert!(
            a.iter()
                .all(|v| [1f64, 2., 3.].iter().any(|x| x.ln() == *v))
        );
        assert!(run(&[19, 5]).is_err());
        Ok(())
    }
}
