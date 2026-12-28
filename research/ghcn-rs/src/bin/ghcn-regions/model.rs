//! All parameter estimates use visible values on the common clock.
use super::*;
type Data<'a> = BTreeMap<&'a str, &'a [u8]>;
struct Edge<'a> {
    rain: &'a [u8],
    w: f64,
    ridge: f64,
    original: bool,
    expanded: bool,
}

#[derive(Default, Clone, Copy)]
struct Sum {
    weight: f64,
    amount: f64,
    wet: f64,
    count: u8,
}
#[derive(Clone, Copy, Debug)]
struct Estimate {
    value: f64,
    probability: f64,
    donors: u8,
}
impl Estimate {
    fn new(x: f64) -> Self {
        Self {
            value: x,
            probability: f64::from(x > 0.),
            donors: 0,
        }
    }
    fn scaled(self, factor: f64) -> Self {
        Self {
            value: self.value * factor,
            ..self
        }
    }
    fn write(self, out: &mut Vec<u8>) {
        out.extend(self.value.to_le_bytes());
        out.extend(self.probability.to_le_bytes());
        out.push(self.donors);
    }
}
impl Sum {
    fn add(&mut self, w: f64, x: f64) {
        self.weight += w;
        self.amount += w * x;
        if x > 0. {
            self.wet += w;
        }
        self.count += 1;
    }
    fn estimate(self, fallback: Estimate) -> Estimate {
        if self.count == 0 {
            return fallback;
        }
        Estimate {
            value: self.amount / self.weight,
            probability: self.wet / self.weight,
            donors: self.count,
        }
    }
}
fn gauges(edges: &[Edge], i: usize, fallback: Estimate) -> [Estimate; 3] {
    let mut sum = [Sum::default(); 3];
    for e in edges {
        let x = num(&e.rain[8 * i..]);
        if x.is_nan() {
            continue;
        }
        if e.original {
            sum[0].add(e.w, x);
        }
        if e.expanded {
            sum[1].add(e.w, x);
            sum[2].add(e.w * e.ridge, x);
        }
    }
    sum.map(|s| s.estimate(fallback))
}
fn bin(i: usize, x: f64, k: usize, months: &[usize]) -> usize {
    if k == 0 {
        return months[(START + i) / 24] * 24 + (START + i) % 24;
    }
    if x == 0. {
        0
    } else if x < 0.5 {
        1
    } else if x < 2. {
        2
    } else {
        3
    }
}
// Blend the local observations with 24 hours of prior weight per cell.
fn group(b: usize, gauge: Estimate) -> usize {
    b * 5
        + if gauge.donors == 0 {
            0
        } else {
            1 + bin(0, gauge.value, 1, &[])
        }
}
fn shrink(cell: Sum, prior: Estimate, donors: u8) -> Estimate {
    let n = cell.weight + 24.;
    Estimate {
        value: (cell.amount + 24. * prior.value) / n,
        probability: (cell.wet + 24. * prior.probability) / n,
        donors,
    }
}
fn quantile_map(x: f64, ordered_inputs: &[f64], ordered_obs: &[f64]) -> f64 {
    if x == 0. {
        return 0.;
    }
    let lo = ordered_inputs.partition_point(|&v| v < x);
    let hi = ordered_inputs.partition_point(|&v| v <= x);
    ordered_obs[((lo + hi) / 2).min(ordered_obs.len() - 1)]
}
fn forecast(x: &[u8], grid: &[u8], edges: &[Edge], k: usize, months: &[usize]) -> Result<Vec<u8>> {
    let mut samples = [0usize; 288];
    let mut sums = [0.; 288];
    let mut wet = [0usize; 288];
    let mut amount = 0.;
    let mut simulated = [0.; 2];
    let mut visible = 0;
    let mut joint = [Sum::default(); 20];
    let mut inputs = Vec::new();
    let mut observations = Vec::new();
    for i in 0..LEN {
        let y = num(&x[8 * i..]);
        if y.is_nan() {
            continue;
        }
        let raw = num(&grid[i * 8..]);
        let b = bin(i, raw, k, months);
        samples[b] += 1;
        visible += 1;
        if k == 0 {
            sums[b] += y - raw;
        } else {
            sums[b] += y;
            wet[b] += usize::from(y > 0.);
            let forecasts = gauges(edges, i, Estimate::new(raw));
            inputs.push((raw + forecasts[1].value) * 0.5);
            observations.push(y);
            let cell = &mut joint[group(b, forecasts[1])];
            cell.amount += y;
            cell.wet += f64::from(y > 0.);
            cell.weight += 1.;
            amount += y;
            simulated[0] += forecasts[1].value;
            simulated[1] += forecasts[2].value;
        }
    }
    ensure!(visible > 0);
    inputs.sort_unstable_by(f64::total_cmp);
    observations.sort_unstable_by(f64::total_cmp);
    let scalars = simulated.map(|v| if v > 0. { amount / v } else { 1. });
    let mut expected = 0.;
    if k == 1 {
        for (idx, cell) in joint.iter().enumerate() {
            let b = idx / 5;
            if samples[b] > 0 {
                expected += cell.weight
                    * shrink(*cell, Estimate::new(sums[b] / samples[b] as f64), 0).value;
            }
        }
    }
    let joint_scalar = if expected > 0. { amount / expected } else { 1. };
    let mut out = Vec::new();
    for i in 0..LEN {
        if !num(&x[i * 8..]).is_nan() {
            continue;
        }
        let z = num(&grid[i * 8..]);
        let b = bin(i, z, k, months);
        let raw = Estimate::new(z);
        let corrected = if samples[b] == 0 {
            raw
        } else {
            Estimate {
                value: sums[b] / samples[b] as f64 + if k == 0 { z } else { 0. },
                probability: wet[b] as f64 / samples[b] as f64,
                donors: 0,
            }
        };
        out.extend(((START + i) as u32).to_le_bytes());
        raw.write(&mut out);
        corrected.write(&mut out);
        if k == 1 {
            let g = gauges(edges, i, raw);
            for entry in g {
                entry.write(&mut out);
            }
            g[1].scaled(scalars[0]).write(&mut out);
            g[2].scaled(scalars[1]).write(&mut out);
            let mixed = shrink(joint[group(b, g[1])], corrected, g[1].donors);
            mixed.write(&mut out);
            mixed.scaled(joint_scalar).write(&mut out);
            let mapped = quantile_map((z + g[1].value) * 0.5, &inputs, &observations);
            Estimate {
                donors: g[1].donors,
                ..Estimate::new(mapped)
            }
            .write(&mut out);
        }
    }
    Ok(out)
}
fn network<'a>(data: &Data<'a>) -> Result<BTreeMap<String, Vec<Edge<'a>>>> {
    let mut graph = BTreeMap::<String, Vec<Edge>>::new();
    for row in csv::Reader::from_reader(EDGES.as_bytes()).records() {
        let row = row?;
        let d = row[2].parse::<f64>()?;
        ensure!(d > 1000. && d <= 150000. && row[0] != row[1]);
        let ridge = match &row[7] {
            "NA" => 1.,
            v => (-v.parse::<f64>()? / 500.).exp(),
        };
        ensure!(ridge > 0. && ridge <= 1.);
        graph.entry(row[0].to_owned()).or_default().push(Edge {
            rain: data[series_key(&row[1], 1, false).as_str()],
            w: 1. / d.powi(2),
            ridge,
            original: row[5].parse()?,
            expanded: row[6].parse()?,
        });
    }
    Ok(graph)
}
pub fn run(inputs: &Path, out: &Path) -> Result<()> {
    let denied = fs::File::open(
        inputs
            .parent()
            .context("fixture")?
            .join("private/manifest.csv"),
    );
    ensure!(
        matches!(denied,Err(ref e) if e.kind()==std::io::ErrorKind::PermissionDenied),
        "missing sandbox"
    );
    let bytes = checked(&inputs.join("regions.bin"), PACK)?;
    let mut data = Data::new();
    let stride = 15 + 8 * LEN;
    ensure!(bytes.len().is_multiple_of(stride));
    for row in bytes.chunks_exact(stride) {
        let name = std::str::from_utf8(&row[..15])?;
        ensure!(data.insert(name, &row[15..]).is_none());
    }
    let graph = network(&data)?;
    let months: Vec<_> = chrono::NaiveDate::from_ymd_opt(1980, 1, 1)
        .unwrap()
        .iter_days()
        .take(STOP.div_ceil(24))
        .map(|d| chrono::Datelike::month0(&d) as usize)
        .collect();
    let mut staged = out.as_os_str().to_owned();
    staged.push(".building");
    let work = Path::new(&staged);
    ensure!(!out.exists());
    fs::create_dir(work)?;
    let records = ids()
        .into_iter()
        .collect::<Vec<_>>()
        .par_iter()
        .map(|&id| -> Result<String> {
            let edges = graph.get(id).map_or(&[][..], Vec::as_slice);
            let mut manifest = String::new();
            for k in 0..2 {
                let x = data[series_key(id, k, false).as_str()];
                let grid = data[series_key(id, k, true).as_str()];
                let output = forecast(x, grid, edges, k, &months)?;
                let key = key(id, k);
                fs::write(work.join(&key), &output)?;
                manifest.push_str(&format!("{key},{}\n", hash(&output)));
            }
            Ok(manifest)
        })
        .collect::<Result<Vec<_>>>()?;
    fs::write(work.join("frozen.csv"), records.concat())?;
    fs::rename(work, out)?;
    Ok(())
}

#[test]
fn ties_dry_and_extremes() {
    let input = [0., 1., 1., 3.];
    let obs = [0., 0., 0.2, 4.];
    assert_eq!(quantile_map(0., &input, &obs), 0.);
    assert_eq!(quantile_map(1., &input, &obs), 0.2);
    assert_eq!(quantile_map(10., &input, &obs), 4.);
}
#[test]
fn conditional_fallback_and_shrinkage() {
    let raw = Estimate::new(1.);
    assert_eq!(shrink(Sum::default(), raw, 0).value, 1.);
    let cell = Sum {
        amount: 48.,
        weight: 24.,
        wet: 12.,
        count: 0,
    };
    let p = shrink(cell, raw, 3);
    assert_eq!((p.value, p.probability, p.donors), (1.5, 0.75, 3));
    assert_ne!(
        group(2, Estimate::new(0.)),
        group(
            2,
            Estimate {
                donors: 1,
                ..Estimate::new(0.)
            }
        )
    );
}
#[test]
fn missing_donors_and_barriers() {
    let x = 4f64.to_le_bytes();
    let y = 0f64.to_le_bytes();
    let z = f64::NAN.to_le_bytes();
    let edge = |rain, ridge| Edge {
        rain,
        w: 1.,
        ridge,
        original: false,
        expanded: true,
    };
    let g = gauges(
        &[edge(&x, 0.25), edge(&y, 1.), edge(&z, 1.)],
        0,
        Estimate::new(3.),
    );
    assert_eq!(g.map(|m| m.donors), [0, 2, 2]);
    assert_eq!(g.map(|m| m.value), [3., 2., 0.8]);
    assert_eq!(g[2].probability, 0.2);
    assert_eq!(g[2].scaled(2.).probability, 0.2);
}
