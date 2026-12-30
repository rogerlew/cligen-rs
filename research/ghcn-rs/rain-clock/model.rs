// Reuse the unchanged C3, C5 and station weather kernels.
include!("base.rs");
const MODELS: [&str; 6] = ["F0", "F4", "C3", "C5", "C7", "C8"];

#[derive(Clone, Copy, Default, Debug)]
struct Evidence {
    windows: f64,
    wet: f64,
    reported: f64,
    estimated: f64,
}
#[derive(Clone, Copy, Debug)]
struct Local {
    value: f64,
    fitted: bool,
}
impl Evidence {
    fn factor(self, c5: f64, supported: bool) -> Local {
        let fitted = supported && self.windows >= 90. && self.wet >= 20.;
        let value = if fitted {
            ((self.reported + 100. * c5) / (self.estimated + 100.)).clamp(0.5, 2.)
        } else {
            c5
        };
        Local { value, fitted }
    }
}
fn smooth(x: &[Evidence; 24], h: usize) -> Evidence {
    let mut total = Evidence::default();
    for (j, w) in [1., 2., 3., 2., 1.].into_iter().enumerate() {
        let e = x[(h + 22 + j) % 24];
        total.windows += w * e.windows;
        total.wet += w * e.wet;
        total.reported += w * e.reported;
        total.estimated += w * e.estimated;
    }
    Evidence {
        windows: total.windows / 9.,
        wet: total.wet / 9.,
        reported: total.reported / 9.,
        estimated: total.estimated / 9.,
    }
}
fn clocks(obs: &[f64], era: &[f64], n: usize) -> (f64, [[Local; 2]; 24]) {
    let base = fit(obs, era, n);
    let mut bins = [Evidence::default(); 24];
    // Index zero is local standard midnight. A crossing belongs to the start date.
    for (j, row) in obs.windows(n + 2).enumerate() {
        if !row.iter().all(|x| x.is_finite()) {
            continue;
        }
        let i = j + 1;
        let e = &mut bins[i % 24];
        let mass = sum(&row[1..=n]);
        e.windows += 1.;
        e.wet += f64::from(mass > 0.);
        e.reported += mass;
        let edge = edges(obs, era, i, n);
        for h in 0..n {
            e.estimated += estimates(era[i + h], terms(edge, h, n), 1.)[1];
        }
    }
    let c5 = base.scale[1];
    let factors = std::array::from_fn(|h| {
        [smooth(&bins, h), bins[h]].map(|e| e.factor(c5, base.supported(n)))
    });
    (c5, factors)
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
    ensure!((lo as i32 + s[2].parse::<i32>()?) % 24 == 0);
    let fits = WIDTHS.map(|n| clocks(&obs, &era, n));
    let mut paths: [Vec<f64>; 6] = std::array::from_fn(|_| obs.clone());
    let (mut i, mut count) = (0, [[0; 24]; 3]);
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
        let c5 = fits[k].0;
        let [c7, c8] = fits[k].1[i % 24];
        let edge = edges(&obs, &era, i, n);
        for h in 0..n {
            let j = i + h;
            let [x, c3, _] = estimates(era[j], terms(edge, h, n), 1.);
            for (p, v) in
                paths
                    .iter_mut()
                    .zip([x, f4[j], c3, c5 * c3, c7.value * c3, c8.value * c3])
            {
                ensure!(v.is_finite() && v >= 0.);
                p[j] = v;
            }
        }
        count[k][i % 24] += 1;
        i += n;
    }
    let mut df = df!("hr"=>(lo as i32..hi as i32).collect::<Vec<_>>())?;
    for (k, p) in MODELS.into_iter().zip(paths) {
        df.with_column(Column::new(k.into(), p))?;
    }
    write(&format!("out/{id}.parquet"), df)?;
    let mut lines = Vec::new();
    for ((n, (c5, clock)), counts) in WIDTHS.into_iter().zip(fits).zip(count) {
        for (hour, ([c7, c8], blocks)) in clock.into_iter().zip(counts).enumerate() {
            lines.push(format!(
                "{id},{n},{hour},{blocks},{c5},{},{},{},{}",
                c7.value, c8.value, c7.fitted, c8.fitted
            ));
        }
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
    println!("station,gap,local_hour,blocks,c5,c7,c8,fitted7,fitted8");
    for r in results {
        println!("{r}");
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn circular() {
        let mut x = [Evidence {
            windows: 90.,
            wet: 20.,
            reported: 0.,
            estimated: 0.,
        }; 24];
        x[23].reported = 90.;
        assert_eq!(smooth(&x, 0).reported, 20.);
        assert_eq!(smooth(&x, 21).reported, 10.);
        assert_eq!(smooth(&x, 23).reported, 30.);
        assert_eq!(smooth(&x, 2).reported, 0.);
        assert_eq!(smooth(&x, 0).factor(0.9, true).value, 1.1);
        x[0].wet = 19.;
        assert_eq!(smooth(&x, 0).factor(0.9, true).value, 0.9);
        assert!(!x[23].factor(1., false).fitted);
    }
    #[test]
    fn starts_at_midnight() {
        let mut obs = [1.; 24 * 101];
        for d in 1..101 {
            obs[d * 24] = 2.;
        }
        let (base, clock) = clocks(&obs, &[1.; 24 * 101], 1);
        assert_eq!(clock[0][1].value, (200. + 100. * base) / 200.);
        assert!(clock[0][1].value > clock[0][0].value);
        assert!(clock[23][1].value < base);
        let (base, sparse) = clocks(&[0.; 24 * 101], &[1.; 24 * 101], 6);
        assert!(
            sparse
                .iter()
                .flatten()
                .all(|x| x.value == base && !x.fitted)
        );
    }
}
