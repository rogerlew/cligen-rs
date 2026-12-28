//! Inference only reads masked channels. Sparse output leaves visible hours untouched.
use super::*;

pub(super) fn predict(a: usize, x: &[f64], rain: bool, months: &[usize]) -> Result<Vec<u8>> {
    ensure!(x.len() > 1 && x.len() <= HOURS && a <= HOURS - x.len());
    ensure!(
        x[0].is_finite() && x[x.len() - 1].is_finite(),
        "unbounded gap"
    );
    let mut sums = [0.; 288];
    let mut counts = [0u32; 288];
    let mut wet = [0u32; 288];
    let mut total = 0.;
    let mut n = 0;
    let mut all_wet = 0;
    let bin = |t: usize| months[t / 24] * 24 + t % 24;
    for (i, &v) in x.iter().enumerate() {
        if v.is_nan() {
            continue;
        }
        ensure!(v.is_finite() && (!rain || v >= 0.));
        let k = bin(a + i);
        sums[k] += v;
        counts[k] += 1;
        total += v;
        n += 1;
        if rain && v > 0. {
            wet[k] += 1;
            all_wet += 1;
        }
    }
    let mut bytes = Vec::new();
    let mut left = 0;
    for (right, &v) in x.iter().enumerate().skip(1) {
        if v.is_nan() {
            continue;
        }
        for i in left + 1..right {
            let k = bin(a + i);
            let base = if rain {
                0.
            } else {
                x[left] + (v - x[left]) * (i - left) as f64 / (right - left) as f64
            };
            let (mean, p) = if counts[k] > 0 {
                (sums[k] / counts[k] as f64, wet[k] as f64 / counts[k] as f64)
            } else {
                (total / n as f64, all_wet as f64 / n as f64)
            };
            put_u32(&mut bytes, a + i);
            for y in [base, mean, p] {
                bytes.extend(y.to_le_bytes());
            }
        }
        left = right;
    }
    Ok(bytes)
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
    let months = axis();
    let work = create(out)?;
    let files = list
        .par_iter()
        .map(|key| -> Result<String> {
            let data = verified(&inputs.join(key), &roster[key].1)?;
            ensure!(data.len() >= 20 && (data.len() - 4).is_multiple_of(8));
            let values: Vec<_> = data[4..].chunks_exact(8).map(number).collect();
            let bytes = predict(
                int(&data),
                &values,
                key.ends_with(".precipitation"),
                &months,
            )?;
            fs::write(work.join(key), &bytes)?;
            Ok(format!("{key},{},{}\n", digest(&data), digest(&bytes)))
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
