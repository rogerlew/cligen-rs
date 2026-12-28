//! Join only artificially withheld cells after inference completes.
use super::*;
#[derive(Default, Clone, Copy)]
struct Stats {
    n: u64,
    err: f64,
    absolute: f64,
    squares: f64,
    actual: f64,
    predicted: f64,
    hit: u64,
    miss: u64,
    false_wet: u64,
    brier: f64,
    donors: [u64; 3],
}
impl Stats {
    fn add(&mut self, x: f64, y: f64, p: f64) {
        let e = x - y;
        self.n += 1;
        self.err += e;
        self.absolute += e.abs();
        self.squares += e * e;
        self.actual += y;
        self.predicted += x;
        if p >= 0. {
            let obs = y > 0.;
            let wet = p >= 0.5;
            self.hit += u64::from(wet && obs);
            self.false_wet += u64::from(wet && !obs);
            self.miss += u64::from(!wet && obs);
            self.brier += (p - f64::from(obs)).powi(2);
        }
    }
    fn merge(&mut self, x: &Self) {
        self.n += x.n;
        self.err += x.err;
        self.absolute += x.absolute;
        self.squares += x.squares;
        self.actual += x.actual;
        self.predicted += x.predicted;
        self.hit += x.hit;
        self.miss += x.miss;
        self.false_wet += x.false_wet;
        self.brier += x.brier;
        for i in 0..3 {
            self.donors[i] += x.donors[i];
        }
    }
}
type Scores = [[Stats; 6]; 2];
#[cfg(test)]
fn evaluate(truth: &[u8], pred: &[u8], rain: bool) -> Result<Scores> {
    score_rows(truth, pred, rain, false, false)
}
fn score_rows(
    truth: &[u8],
    pred: &[u8],
    rain: bool,
    spatial: bool,
    window: bool,
) -> Result<Scores> {
    let width = if spatial { 29 } else { 28 };
    ensure!(
        truth.len() >= 8
            && (truth.len() - 8).is_multiple_of(16)
            && pred.len().is_multiple_of(width),
        "coverage mismatch"
    );
    let (a, len) = (int(truth), int(&truth[4..]));
    ensure!((2..=HOURS).contains(&len) && a <= HOURS - len);
    let mut prev = a;
    let mut result = Scores::default();
    let mut forecasts = pred.chunks_exact(width);
    for row in truth[8..].chunks_exact(16) {
        if window && !era::contains(int(row)) {
            continue;
        }
        let forecast = forecasts.next().context("missing prediction")?;
        let t = int(row);
        ensure!(
            t == int(forecast) && t > prev && t < a + len - 1,
            "wrong key or extrapolation"
        );
        prev = t;
        let y = number(&row[8..]);
        let probability = number(&forecast[20..]);
        ensure!((0.0..=1.0).contains(&probability));
        for (k, s) in result.iter_mut().enumerate() {
            let x = number(&forecast[4 + k * 8..]);
            ensure!(x.is_finite() && (!rain || x >= 0.));
            if y.is_nan() {
                continue;
            }
            ensure!(y.is_finite() && (!rain || y >= 0.));
            let bucket = LENGTHS
                .iter()
                .position(|&v| v == int(&row[4..]))
                .context("truth outside block")?;
            let p = if rain {
                if k == 0 {
                    f64::from(x > 0.)
                } else {
                    probability
                }
            } else {
                -1.
            };
            s[bucket].add(x, y, p);
            s[5].add(x, y, p);
            if spatial && k == 1 {
                let n = forecast[28] as usize;
                ensure!(n <= 8);
                for j in [bucket, 5] {
                    s[j].donors[n.min(2)] += 1;
                }
            }
        }
    }
    ensure!(forecasts.next().is_none(), "extra prediction");
    Ok(result)
}

fn manifest(p: &Path) -> Result<BTreeMap<String, (String, String)>> {
    let mut map = BTreeMap::new();
    for row in csv::ReaderBuilder::new()
        .has_headers(false)
        .from_path(p)?
        .records()
    {
        let row = row?;
        ensure!(
            row.len() == 3
                && map
                    .insert(row[0].to_string(), (row[1].to_string(), row[2].to_string()))
                    .is_none()
        );
    }
    Ok(map)
}
pub fn run(fx: &Path, pred: &Path, selection: &str, window: bool) -> Result<()> {
    ensure!(
        fs::read_to_string(pred.join("scope"))? == selection,
        "experiment mismatch"
    );
    let spatial = spatial(selection);
    let list = keys(&roster(&fx.join("inputs"))?, selection)?;
    let private = fx.join("private");
    verified(&private.join("manifest.csv"), PRIVATE)?;
    let known = manifest(&private.join("manifest.csv"))?;
    let frozen = manifest(&pred.join("frozen.csv"))?;
    ensure!(frozen.len() == list.len());
    let cases = list
        .par_iter()
        .map(|key| -> Result<_> {
            let (input, want) = known.get(key).context("missing fixture")?;
            let (seen, hash) = frozen.get(key).context("missing prediction")?;
            let truth = fs::read(private.join(key))?;
            let bytes = fs::read(pred.join(key))?;
            ensure!(
                seen == input && &digest(&truth) == want && &digest(&bytes) == hash,
                "changed fixture or prediction"
            );
            let k = field(&key[12..])?;
            let width = if spatial { 29 } else { 28 };
            if window && !matches!(selection, era::SELECT | era::HYBRID | era::GAUGES) {
                ensure!(bytes.len().is_multiple_of(width));
                let clipped: Vec<_> = bytes
                    .chunks_exact(width)
                    .filter(|row| era::contains(int(row)))
                    .flatten()
                    .copied()
                    .collect();
                Ok((k, score_rows(&truth, &clipped, k == 1, spatial, true)?))
            } else {
                Ok((k, score_rows(&truth, &bytes, k == 1, spatial, window)?))
            }
        })
        .collect::<Result<Vec<_>>>()?;
    let mut pooled = [Scores::default(); 2];
    let mut macro_mae = [[0.; 2]; 2];
    let mut count = [0; 2];
    for (k, scores) in &cases {
        for (i, series) in scores.iter().enumerate() {
            for (j, s) in series.iter().enumerate() {
                pooled[*k][i][j].merge(s);
            }
            if series[5].n > 0 {
                macro_mae[*k][i] += series[5].absolute / series[5].n as f64;
            }
        }
        count[*k] += usize::from(scores[0][5].n > 0);
    }
    if scope(selection) == "all" {
        ensure!(pooled[0][0][5].n == 12974012 && pooled[1][0][5].n == 1731867);
    }
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    let extra = if spatial {
        ",zero_donors,one_donor,multiple_donors"
    } else {
        ""
    };
    writeln!(
        out,
        "element,method,block_h,n,bias,mae,rmse,station_mae,actual_mm,predicted_mm,hits,misses,false_wet,brier{extra}"
    )?;
    for (k, variable) in pooled.iter().enumerate() {
        for (i, series) in variable.iter().enumerate() {
            let method = match (k, i) {
                (_, 0) if matches!(selection, era::SELECT | era::HYBRID | era::GAUGES) => "era5",
                (_, 1) if selection == era::GAUGES => "gauges",
                (_, 1) if selection == era::HYBRID => "era5_neighbors",
                (_, 1) if selection == era::SELECT => "era5_corrected",
                (0, 0) => "linear",
                (1, 0) => "dry",
                (0, 1) if selection.starts_with("taper:") => "taper",
                _ if spatial => "neighbors",
                _ => "climatology",
            };
            for (j, s) in series.iter().enumerate() {
                if s.n == 0 {
                    continue;
                }
                let n = s.n as f64;
                let duration = LENGTHS
                    .get(j)
                    .map_or_else(|| "all".to_string(), usize::to_string);
                let avg = if j == 5 {
                    format!("{:.6}", macro_mae[k][i] / count[k] as f64)
                } else {
                    String::new()
                };
                write!(
                    out,
                    "{},{method},{duration},{},{:.6},{:.6},{:.6},{avg},",
                    FIELDS[k],
                    s.n,
                    s.err / n,
                    s.absolute / n,
                    (s.squares / n).sqrt()
                )?;
                if k == 1 {
                    write!(
                        out,
                        "{:.3},{:.3},{},{},{},{:.8}",
                        s.actual,
                        s.predicted,
                        s.hit,
                        s.miss,
                        s.false_wet,
                        s.brier / n
                    )?;
                } else {
                    write!(out, ",,,,,")?;
                }
                if spatial {
                    if i == 1 {
                        write!(out, ",{},{},{}", s.donors[0], s.donors[1], s.donors[2])?;
                    } else {
                        write!(out, ",,,")?;
                    }
                }
                writeln!(out)?;
            }
        }
    }
    out.flush()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn answer(y: f64, block: usize) -> Vec<u8> {
        let mut data = Vec::new();
        for v in [0, 3, 1, block] {
            put_u32(&mut data, v);
        }
        data.extend(y.to_le_bytes());
        data
    }
    #[test]
    fn hidden_truth_changes_only_error() {
        let visible = [2., f64::NAN, 6.];
        let forecast = || model::predict(0, &visible, false, &axis()).unwrap();
        let before = forecast();
        let a = evaluate(&answer(5., 1), &before, false).unwrap();
        let b = evaluate(&answer(1., 1), &forecast(), false).unwrap();
        assert_eq!(before, forecast());
        assert_eq!(a[0][5].err, -1.);
        assert_eq!(b[0][5].err, 3.);
        assert_eq!(
            evaluate(&answer(f64::NAN, 1), &before, false).unwrap()[0][5].n,
            0
        );
        assert!(evaluate(&answer(1., 0), &before, false).is_err());
        assert!(evaluate(&answer(1., 1), &[], false).is_err());
        let mut wrong = before;
        wrong[0] = 2;
        assert!(evaluate(&answer(1., 1), &wrong, false).is_err());
    }
}
