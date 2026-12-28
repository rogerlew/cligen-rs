//! Inference only reads masked channels. Sparse output leaves visible hours untouched.
use super::*;

struct Channel {
    a: usize,
    x: Vec<f64>,
    means: [f64; 288],
    wet: [f64; 288],
}
fn bin(t: usize, months: &[usize]) -> usize {
    months[t / 24] * 24 + t % 24
}
impl Channel {
    fn new(a: usize, x: Vec<f64>, rain: bool, months: &[usize]) -> Result<Self> {
        ensure!(x.len() > 1 && x.len() <= HOURS && a <= HOURS - x.len());
        ensure!(
            x[0].is_finite() && x[x.len() - 1].is_finite(),
            "unbounded gap"
        );
        let mut means = [0.; 288];
        let mut counts = [0u32; 288];
        let mut wet = [0.; 288];
        let (mut total, mut n, mut all_wet) = (0., 0, 0);
        for (i, &v) in x.iter().enumerate() {
            if v.is_nan() {
                continue;
            }
            ensure!(v.is_finite() && (!rain || v >= 0.));
            let k = bin(a + i, months);
            means[k] += v;
            counts[k] += 1;
            total += v;
            n += 1;
            if rain && v > 0. {
                wet[k] += 1.;
                all_wet += 1;
            }
        }
        for k in 0..288 {
            if counts[k] > 0 {
                means[k] /= counts[k] as f64;
                wet[k] /= counts[k] as f64;
            } else {
                means[k] = total / n as f64;
                wet[k] = all_wet as f64 / n as f64;
            }
        }
        Ok(Self { a, x, means, wet })
    }
    fn estimate(
        &self,
        t: usize,
        k: usize,
        rain: bool,
        donors: &[(&Channel, f64)],
    ) -> (f64, f64, u8) {
        let (mut weight, mut amount, mut wet, mut n) = (0., 0., 0., 0);
        for &(other, w) in donors {
            let Some(&x) = other.x.get(t.wrapping_sub(other.a)) else {
                continue;
            };
            if !x.is_finite() {
                continue;
            }
            weight += w;
            amount += w * if rain { x } else { x - other.means[k] };
            if rain && x > 0. {
                wet += w;
            }
            n += 1;
        }
        if n == 0 {
            return (self.means[k], self.wet[k], 0);
        }
        if rain {
            (amount / weight, wet / weight, n)
        } else {
            (self.means[k] + amount / weight, 0., n)
        }
    }
    fn forecast(
        &self,
        rain: bool,
        months: &[usize],
        donors: Option<&[(&Channel, f64)]>,
    ) -> Vec<u8> {
        let mut bytes = Vec::new();
        let mut left = 0;
        for (right, &v) in self.x.iter().enumerate().skip(1) {
            if v.is_nan() {
                continue;
            }
            for i in left + 1..right {
                let t = self.a + i;
                let base = if rain {
                    0.
                } else {
                    self.x[left] + (v - self.x[left]) * (i - left) as f64 / (right - left) as f64
                };
                let (mean, p, n) =
                    self.estimate(t, bin(t, months), rain, donors.unwrap_or_default());
                put_u32(&mut bytes, t);
                for y in [base, mean, p] {
                    bytes.extend(y.to_le_bytes());
                }
                if donors.is_some() {
                    bytes.push(n);
                }
            }
            left = right;
        }
        bytes
    }
}

#[cfg(test)]
pub(super) fn predict(a: usize, x: &[f64], rain: bool, months: &[usize]) -> Result<Vec<u8>> {
    Ok(Channel::new(a, x.to_vec(), rain, months)?.forecast(rain, months, None))
}

type Edges = BTreeMap<String, Vec<(String, f64)>>;
fn neighbors(inputs: &Path) -> Result<Edges> {
    let graph = verified(&inputs.join("graph.csv"), GRAPH)?;
    let mut edges = Edges::new();
    for record in csv::ReaderBuilder::new()
        .has_headers(false)
        .from_reader(graph.as_slice())
        .records()
    {
        let r = record?;
        let dist = r[2].parse::<u32>()?;
        let site = edges.entry(r[0].to_string()).or_default();
        if site.len() < 8 && (!r[0].ends_with(".precipitation") || dist <= 150000) {
            site.push((r[1].to_string(), 1. / (dist as f64).powi(2)));
        }
    }
    Ok(edges)
}

pub fn run(inputs: &Path, out: &Path, selection: &str) -> Result<()> {
    let denied = fs::File::open(
        inputs
            .parent()
            .context("fixture")?
            .join("private/manifest.csv"),
    );
    ensure!(
        matches!(denied,Err(ref e) if e.kind()==std::io::ErrorKind::PermissionDenied),
        "private directory unprotected, launch in isolation"
    );
    let roster = roster(inputs)?;
    let list = keys(&roster, selection)?;
    let spatial = selection.starts_with("neighbors:");
    let graph = if spatial {
        neighbors(inputs)?
    } else {
        Edges::new()
    };
    let mut required = BTreeSet::new();
    for key in &list {
        required.insert(key);
        for (id, _) in graph.get(key).into_iter().flatten() {
            required.insert(id);
        }
    }
    let months = axis();
    let channels: BTreeMap<_, _> = required
        .par_iter()
        .map(|&key| -> Result<_> {
            let data = verified(&inputs.join(key), &roster[key].1)?;
            ensure!(data.len() >= 20 && (data.len() - 4).is_multiple_of(8));
            let values = data[4..].chunks_exact(8).map(number).collect();
            Ok((
                key,
                Channel::new(int(&data), values, key.ends_with(".precipitation"), &months)?,
            ))
        })
        .collect::<Result<_>>()?;
    let work = create(out)?;
    let files = list
        .par_iter()
        .map(|key| -> Result<String> {
            let donors: Vec<_> = graph
                .get(key)
                .into_iter()
                .flatten()
                .map(|(id, w)| (&channels[id], *w))
                .collect();
            let bytes = channels[key].forecast(
                key.ends_with(".precipitation"),
                &months,
                spatial.then_some(&donors),
            );
            fs::write(work.join(key), &bytes)?;
            Ok(format!("{key},{},{}\n", roster[key].1, digest(&bytes)))
        })
        .collect::<Result<Vec<_>>>()?;
    fs::write(work.join("frozen.csv"), files.concat())?;
    fs::rename(work, out)?;
    eprintln!("{} prediction files", list.len());
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn masked_interpolation() {
        let x = [2., f64::NAN, 6.];
        let y = predict(5, &x, false, &axis()).unwrap();
        assert_eq!((y.len(), int(&y), number(&y[4..])), (28, 6, 4.));
        assert!(predict(0, &x[1..], false, &axis()).is_err());
        assert!(predict(HOURS - 2, &x, false, &axis()).is_err());
    }
    #[test]
    fn separated_gaps_and_dry_control() {
        let x = [2., f64::NAN, f64::NAN, 8., f64::NAN, 0.];
        let y = predict(0, &x, false, &axis()).unwrap();
        let values: Vec<_> = y.chunks_exact(28).map(|p| number(&p[4..])).collect();
        assert_eq!(values, [4., 6., 4.]);
        let dry = predict(0, &x, true, &axis()).unwrap();
        assert!(dry.chunks_exact(28).all(|p| number(&p[4..]) == 0.));
    }
}

#[test]
fn available_donors_only() -> Result<()> {
    let months = axis();
    let target = Channel::new(0, vec![5., f64::NAN, 7.], true, &months)?;
    let wet = Channel::new(0, vec![0., 2., 0.], true, &months)?;
    let dry = Channel::new(0, vec![0., 0., 0.], true, &months)?;
    let late = Channel::new(2, vec![9., 9.], true, &months)?;
    assert_eq!(
        target.estimate(1, 1, true, &[(&wet, 3.), (&dry, 1.), (&late, 4.)]),
        (1.5, 0.75, 2)
    );
    assert_eq!(target.estimate(1, 1, true, &[(&late, 1.)]), (6., 1., 0));
    Ok(())
}
