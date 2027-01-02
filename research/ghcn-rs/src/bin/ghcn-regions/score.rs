//! Independent development scorer. Never run inside the estimator.
use super::*;
const METHODS: [&str; 10] = [
    "era5",
    "corrected_era5",
    "full",
    "expanded",
    "terrain",
    "scaled",
    "scaled_terrain",
    "joint",
    "joint_scaled",
    "rank",
];
#[derive(Clone, Copy)]
struct Sample {
    hour: usize,
    width: usize,
    x: f64,
    y: f64,
    p: f64,
    n: u8,
}
fn join(truth: &[u8], forecast: &[u8], rain: bool) -> Result<Vec<Vec<Sample>>> {
    let methods = if rain { METHODS.len() } else { 2 };
    let size = 4 + methods * 17;
    ensure!(
        truth.len() >= 8
            && (truth.len() - 8).is_multiple_of(16)
            && forecast.len().is_multiple_of(size)
    );
    let a = int(truth);
    let b = a + int(&truth[4..]);
    ensure!(a <= START && b >= STOP);
    let mut series = vec![vec![]; methods];
    let mut predictions = forecast.chunks_exact(size);
    let mut last = a;
    for row in truth[8..].chunks_exact(16) {
        let t = int(row);
        ensure!(t > last && t + 1 < b, "duplicate hour or endpoint");
        last = t;
        if !(START..STOP).contains(&t) {
            continue;
        }
        let record = predictions.next().context("missing prediction")?;
        ensure!(int(record) == t, "mismatched keys");
        let y = num(&row[8..]);
        let width = int(&row[4..]);
        ensure!(
            y.is_nan()
                || (y.is_finite() && (!rain || y >= 0.) && matches!(width, 1 | 6 | 24 | 168 | 720))
        );
        for (col, part) in series.iter_mut().zip(record[4..].chunks_exact(17)) {
            let (x, p, n) = (num(part), num(&part[8..]), part[16]);
            ensure!(x.is_finite() && (!rain || x >= 0.) && (0.0..=1.).contains(&p) && n <= 8);
            if !y.is_nan() {
                col.push(Sample {
                    hour: t,
                    width,
                    x,
                    y,
                    p,
                    n,
                });
            }
        }
    }
    ensure!(
        predictions.next().is_none() && !series[0].is_empty(),
        "coverage mismatch"
    );
    Ok(series)
}
fn q99(values: &mut [f64]) -> f64 {
    let k = (values.len() * 99).div_ceil(100) - 1;
    *values.select_nth_unstable_by(k, f64::total_cmp).1
}
fn line(label: &str, field: usize, m: usize, rows: &[Sample]) -> String {
    let mut obs = Vec::new();
    let mut est = Vec::new();
    let (mut bias, mut abs, mut sq, mut brier) = (0., 0., 0., 0.);
    let (mut hit, mut miss, mut false_wet, mut none) = (0, 0, 0, 0);
    for row in rows {
        let Sample { x, y, p, n, .. } = *row;
        obs.push(y);
        est.push(x);
        let d = x - y;
        bias += d;
        abs += d.abs();
        sq += d * d;
        if field == 1 {
            brier += (p - f64::from(y > 0.)).powi(2);
            match (p >= 0.5, y > 0.) {
                (true, true) => hit += 1,
                (true, false) => false_wet += 1,
                (false, true) => miss += 1,
                _ => {}
            }
            if m >= 2 && n == 0 {
                none += 1;
            }
        }
    }
    let len = rows.len() as f64;
    let mut s = format!(
        "{label},{},{},{},{:.8},{:.8},{:.8}",
        FIELDS[field],
        METHODS[m],
        rows.len(),
        bias / len,
        abs / len,
        (sq / len).sqrt()
    );
    if field == 1 {
        s.push_str(&format!(
            ",{:.5},{:.5},{hit},{miss},{false_wet},{:.8},{:.5},{:.5},",
            obs.iter().sum::<f64>(),
            est.iter().sum::<f64>(),
            brier / len,
            q99(&mut obs),
            q99(&mut est)
        ));
        if m >= 2 {
            s.push_str(&none.to_string());
        }
    } else {
        s.push_str(",,,,,,,,,");
    }
    s.push('\n');
    s
}
fn registry(path: &Path, private: bool) -> Result<BTreeMap<String, String>> {
    let bytes = checked(
        path,
        if private {
            PRIVATE
        } else {
            "5253a415bef58dccccffa7e962ad86dccafbf6c69f5bf07f17d6a9a29671c808"
        },
    )?;
    let mut map = BTreeMap::new();
    for row in csv::ReaderBuilder::new()
        .has_headers(false)
        .from_reader(bytes.as_slice())
        .records()
    {
        let r = row?;
        ensure!(r.len() == if private { 3 } else { 2 });
        ensure!(
            map.insert(r[0].to_owned(), r[r.len() - 1].to_owned())
                .is_none()
        );
    }
    Ok(map)
}
#[path = "events.rs"]
mod events;

pub fn run(private: &Path, pred: &Path, mode: &str) -> Result<()> {
    let manifest = registry(&private.join("manifest.csv"), true)?;
    let storms = mode == "events";
    let frozen = registry(&pred.join("frozen.csv"), false)?;
    ensure!(frozen.len() == 100);
    let mut report = String::from(
        "scope,field,method,hours,bias,mae,rmse,actual_mm,predicted_mm,hits,misses,false_wet,brier,p99_actual,p99_predicted,no_donor\n",
    );
    if storms {
        report = events::HEADER.to_owned();
    }
    if mode == "thresholds" {
        report = events::THRESHOLD_HEADER.to_owned();
    }
    let sites: Vec<_> = ids().into_iter().collect();
    for (k, expected) in [57719, 57553].into_iter().enumerate() {
        let results = sites
            .par_iter()
            .map(|id| -> Result<_> {
                let name = key(id, k);
                let answers = checked(
                    &private.join(&name),
                    manifest.get(&name).context("missing eligibility")?,
                )?;
                let predict = checked(
                    &pred.join(&name),
                    frozen.get(&name).context("missing forecast")?,
                )?;
                join(&answers, &predict, k == 1)
            })
            .collect::<Result<Vec<_>>>()?;
        if mode == "thresholds" {
            let m = METHODS.iter().position(|&name| name == "joint").unwrap();
            if k == 1 {
                ensure!(results.iter().map(|site| site[m].len()).sum::<usize>() == expected);
                let series: Vec<_> = sites
                    .iter()
                    .zip(&results)
                    .map(|(&id, site)| (id, site[m].as_slice()))
                    .collect();
                events::thresholds(&mut report, &series);
            }
            continue;
        }
        for m in 0..results[0].len() {
            if storms {
                if k == 1 {
                    let mut pooled = events::Stats::default();
                    for (&id, site) in sites.iter().zip(&results) {
                        let stats = events::Stats::from_station(&site[m]);
                        report.push_str(&stats.line(id, METHODS[m]));
                        pooled.merge(stats);
                    }
                    ensure!(pooled.hours == expected && pooled.wet.len() == 3745);
                    report.push_str(&pooled.line("all", METHODS[m]));
                } else {
                    ensure!(results.iter().map(|site| site[m].len()).sum::<usize>() == expected);
                }
                continue;
            }
            let mut all = Vec::with_capacity(expected);
            let mut rest = Vec::new();
            for (&id, site) in sites.iter().zip(&results) {
                let rows = &site[m];
                report.push_str(&line(id, k, m, rows));
                all.extend_from_slice(rows);
                if id != SPOKANE {
                    rest.extend_from_slice(rows);
                }
            }
            ensure!(all.len() == expected && rest.len() == expected - 2361);
            report.push_str(&line("all", k, m, &all));
            report.push_str(&line("outside_spokane", k, m, &rest));
            for width in [1, 6, 24, 168, 720] {
                let sub: Vec<_> = all.iter().copied().filter(|r| r.width == width).collect();
                report.push_str(&line(&format!("block_{width}"), k, m, &sub));
            }
            for year in 2019..=2021 {
                let first = (chrono::NaiveDate::from_ymd_opt(year, 1, 1).unwrap()
                    - chrono::NaiveDate::from_ymd_opt(1980, 1, 1).unwrap())
                .num_hours() as usize
                    + 8;
                let stop = first + if year == 2020 { 8784 } else { 8760 };
                let sub: Vec<_> = all
                    .iter()
                    .copied()
                    .filter(|r| (first..stop).contains(&r.hour))
                    .collect();
                report.push_str(&line(&format!("window_{year}"), k, m, &sub));
            }
        }
    }
    std::io::stdout().write_all(report.as_bytes())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn join_on_exact_keys() {
        let mut truth = Vec::new();
        for x in [(START - 1) as u32, (LEN + 2) as u32, START as u32, 1] {
            truth.extend(x.to_le_bytes());
        }
        truth.extend(3f64.to_le_bytes());
        let mut prediction = vec![0; 38];
        prediction[..4].copy_from_slice(&(START as u32).to_le_bytes());
        let result = join(&truth, &prediction, false).unwrap();
        assert_eq!(result[0][0].y, 3.);
        prediction[0] ^= 1;
        assert!(join(&truth, &prediction, false).is_err());
        assert!(join(&truth, &[], false).is_err());
    }
}
