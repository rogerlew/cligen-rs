include!("shared.rs");
const WIDTHS: [usize; 3] = [1, 6, 12];
const MODELS: [&str; 6] = ["F0", "F4", "C3", "L0", "C5", "C6"];
#[derive(Clone, Copy, Debug, PartialEq)]
struct Fit {
    windows: usize,
    wet: usize,
    gain: f64,
    scale: [f64; 3],
}
impl Fit {
    fn supported(&self, n: usize) -> bool {
        self.windows >= 90 * n && self.wet >= 20
    }
}
// Only the two outside residuals are visible to this prediction.
fn edges(obs: &[f64], era: &[f64], i: usize, n: usize) -> [f64; 2] {
    let at = |j: usize| {
        obs.get(j)
            .filter(|v| v.is_finite())
            .map_or(0., |x| x - era[j])
    };
    [at(i.wrapping_sub(1)), at(i + n)]
}
fn terms([l, r]: [f64; 2], h: usize, n: usize) -> [f64; 2] {
    [
        l * 0.5_f64.powi((h + 1) as i32),
        r * 0.5_f64.powi((n - h) as i32),
    ]
}
fn estimates(x: f64, [a, b]: [f64; 2], gain: f64) -> [f64; 3] {
    [x, (x + a + b).max(0.), (x + gain * a + gain * b).max(0.)]
}
fn fit(obs: &[f64], era: &[f64], n: usize) -> Fit {
    let mut f = Fit {
        windows: 0,
        wet: 0,
        gain: 1.,
        scale: [1.; 3],
    };
    let (mut xx, mut xy, mut observed) = (100., 100., 0.);
    let mut windows = Vec::with_capacity(obs.len());
    for (j, row) in obs.windows(n + 2).enumerate() {
        if !row.iter().all(|x| x.is_finite()) {
            continue;
        }
        let i = j + 1;
        let edge = edges(obs, era, i, n);
        windows.push((i, edge));
        let y = &row[1..=n];
        let mass = sum(y);
        observed += mass;
        f.wet += usize::from(mass > 0.);
        for (h, &v) in y.iter().enumerate() {
            let [a, b] = terms(edge, h, n);
            let x = a + b;
            xx += x * x;
            xy += x * (v - era[i + h]);
        }
    }
    f.windows = windows.len();
    if !f.supported(n) {
        return f;
    }
    f.gain = (xy / xx).clamp(0., 1.);
    let mut total = [0.; 3];
    for (i, edge) in windows {
        for h in 0..n {
            let p = estimates(era[i + h], terms(edge, h, n), f.gain);
            for (t, v) in total.iter_mut().zip(p) {
                *t += v;
            }
        }
    }
    let prior = 100. * n as f64;
    f.scale = total.map(|p| ((observed + prior) / (p + prior)).clamp(0.5, 2.));
    f
}
fn run(s: &csv::StringRecord, pool: &Pool) -> Result<String> {
    let id = &s[0];
    let lo = s[3].parse::<usize>()?;
    let hi = s[4].parse::<usize>()?;
    let x = frame(&format!("inputs/{id}.parquet"))?;
    let grid = frame(&format!("prior-grid/{id}.parquet"))?;
    for d in [&x, &grid] {
        ensure!(
            d.column("hr")?
                .i32()?
                .iter()
                .eq((lo as i32..hi as i32).map(Some))
        );
    }
    let obs: Vec<_> = x
        .column("observed")?
        .f64()?
        .iter()
        .map(|x| x.unwrap_or(f64::NAN))
        .collect();
    let era: Vec<_> = grid
        .column("precipitation")?
        .f64()?
        .into_no_null_iter()
        .collect();
    let mask: Vec<_> = x.column("gap")?.i32()?.into_no_null_iter().collect();
    ensure!(
        mask.len() == hi - lo
            && era.len() == obs.len()
            && era.iter().all(|v| v.is_finite() && *v >= 0.)
    );
    let blend: Vec<_> = pool
        .weather(id, lo, &era)
        .iter()
        .map(|w| {
            if w.gauge.n > 0 {
                (w.era + w.gauge.mm) / 2.
            } else {
                w.era
            }
        })
        .collect();
    let f4 = shape(&obs, &blend, calibrate(&obs, &blend), None);
    let fits = WIDTHS.map(|n| fit(&obs, &era, n));
    let mut paths: [Vec<f64>; 6] = std::array::from_fn(|_| obs.clone());
    let (mut i, mut count) = (0, [0; 3]);
    while i < obs.len() {
        let n = mask[i] as usize;
        if n == 0 {
            i += 1;
            continue;
        }
        let k = WIDTHS.iter().position(|&w| w == n).context("duration")?;
        ensure!(
            i + n <= obs.len()
                && obs[i..i + n].iter().all(|x| x.is_nan())
                && mask[i..i + n].iter().all(|&g| g == n as i32)
        );
        let f = fits[k];
        let edge = edges(&obs, &era, i, n);
        for h in 0..n {
            let j = i + h;
            let [x, c3, c6] = estimates(era[j], terms(edge, h, n), f.gain);
            for (p, v) in paths.iter_mut().zip([
                x,
                f4[j],
                c3,
                f.scale[0] * x,
                f.scale[1] * c3,
                f.scale[2] * c6,
            ]) {
                ensure!(v.is_finite() && v >= 0.);
                p[j] = v;
            }
        }
        count[k] += 1;
        i += n;
    }
    let mut df = df!("hr"=>(lo as i32..hi as i32).collect::<Vec<_>>())?;
    for (k, p) in MODELS.into_iter().zip(paths) {
        df.with_column(Column::new(k.into(), p))?;
    }
    write(&format!("out/{id}.parquet"), df)?;
    let mut lines = Vec::new();
    for ((n, f), blocks) in WIDTHS.into_iter().zip(fits).zip(count) {
        let [l0, c5, c6] = f.scale;
        lines.push(format!(
            "{id},{n},{blocks},{},{},{},{},{l0},{c5},{c6}",
            f.windows,
            f.wet,
            f.supported(n),
            f.gain
        ));
    }
    Ok(lines.join("\n"))
}
fn main() -> Result<()> {
    let pool = Pool::load()?;
    let sites = csv::Reader::from_path("sites.csv")?
        .records()
        .collect::<csv::Result<Vec<_>>>()?;
    ensure!(sites.len() == 349);
    let results: Vec<_> = sites
        .par_iter()
        .map(|s| run(s, &pool))
        .collect::<Result<_>>()?;
    println!("station,gap,blocks,windows,wet,supported,gain,l0,c5,c6");
    for r in results {
        println!("{r}");
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn residuals() {
        let obs = [4., f64::NAN, 1.];
        let era = [2., 0., 3.];
        assert_eq!(edges(&obs, &era, 1, 1), [2., -2.]);
        assert_eq!(edges(&obs, &era, 0, 1), [0., 0.]);
        assert_eq!(edges(&obs, &era, 2, 1), [0., 0.]);
        assert_eq!(estimates(1., [-2., 0.], 0.25), [1., 0., 0.5]);
        assert_eq!(terms([4., -4.], 1, 6), [1., -0.125]);
    }
    #[test]
    fn neutral() {
        let obs = [1.; 1200];
        let mut short = obs;
        short[600] = f64::NAN;
        for n in WIDTHS {
            let f = fit(&obs, &obs, n);
            assert!(f.supported(n));
            assert_eq!(f.scale, [1.; 3]);
            assert_eq!(f.gain, 1.);
            assert_eq!(fit(&short, &obs, n).windows, f.windows - n - 2);
            assert_eq!(fit(&[0.; 1200], &obs, n).scale, [1.; 3]);
        }
    }
    #[test]
    fn known_depth() {
        let f = fit(&[2.; 102], &[1.; 102], 1);
        assert_eq!(f.scale, [1.5, 1., 1.]);
        assert_eq!(f.gain, 1.);
        let mut alternating = [1.; 102];
        for j in (0..102).step_by(2) {
            alternating[j] = 3.;
        }
        let f = fit(&alternating, &[2.; 102], 1);
        assert_eq!(f.gain, 0.);
        assert_eq!(f.scale, [1.; 3]);
    }
}
