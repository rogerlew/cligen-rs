//! Fresh 2018 test. The forecast stage cannot receive five-minute test rain.
use super::*;
use chrono::NaiveDate;
use std::process::Command;
const HOURS: usize = 8760;
const STOP: usize = HOURS - 168;
const KEY_OFFSET: i32 = 70000;
fn save(path: &Path, mut df: DataFrame) -> Result<()> {
    ParquetWriter::new(File::create_new(path)?)
        .set_parallel(false)
        .finish(&mut df)?;
    Ok(())
}
fn stamp(s: &str) -> Result<i32> {
    let d = NaiveDate::parse_from_str(&s[..8], "%Y%m%d")?;
    let h: i32 = s[9..11].parse()?;
    let m: i32 = s[11..].parse()?;
    ensure!((0..24).contains(&h) && (0..60).contains(&m) && m % 5 == 0);
    Ok((d - NaiveDate::from_ymd_opt(2018, 1, 1).unwrap()).num_days() as i32 * 1440 + 60 * h + m)
}
#[derive(Default, Clone)]
struct Hour {
    n: usize,
    t: f64,
    rh: f64,
    warm: usize,
}
impl Hour {
    fn air(&self) -> Option<[f64; 3]> {
        if self.n != 12 {
            return None;
        }
        let (t, rh) = (self.t / 12., self.rh / 12.);
        let sat = 0.6112 * (17.67 * t / (243.5 + t)).exp();
        let vapor = sat * rh / 100.;
        let z = (vapor / 0.6112).ln();
        Some([t, 243.5 * z / (17.67 - z), sat - vapor])
    }
}
struct Pair {
    key: u64,
    depth: Vec<i32>,
    w: Option<[f64; 6]>,
    bins: Vec<i32>,
}
fn extract(code: u64, rain: &[i32], hours: &[Hour]) -> (usize, Vec<Pair>) {
    let h: Vec<_> = rain
        .chunks_exact(12)
        .map(|x| {
            if x.iter().all(|&v| v >= 0) {
                x.iter().sum::<i32>()
            } else {
                -1
            }
        })
        .collect();
    let mut i = 0;
    let mut pairs = vec![];
    while i < h.len() {
        if h[i] <= 0 {
            i += 1;
            continue;
        }
        let first = i;
        let mut last = i;
        i += 1;
        while i < h.len() && i - last <= 6 && h[i] >= 0 {
            if h[i] > 0 {
                last = i;
            }
            i += 1;
        }
        if first < 6 || last + 7 > STOP {
            continue;
        }
        let a = first - 6;
        let b = last + 7;
        if h[a..first].iter().chain(&h[last + 1..b]).any(|&v| v != 0)
            || (first..=last).any(|j| h[j] < 0 || (h[j] > 0 && hours[j].warm != 12))
        {
            continue;
        }
        let peak = *h[first..=last].iter().max().unwrap();
        if peak <= 1000 {
            continue;
        }
        let p = first + h[first..=last].iter().position(|&v| v == peak).unwrap();
        if h[p - 1].max(h[p + 1]) == 0 {
            continue;
        }
        let w = match [first - 1, first - 2, first - 4, p - 1, p, p + 1, last + 1]
            .map(|j| hours[j].air())
        {
            [
                Some(_),
                Some(_),
                Some(_),
                Some(x),
                Some(y),
                Some(z),
                Some(_),
            ] => Some(std::array::from_fn(|j| {
                if j % 2 == 0 {
                    y[j / 2] - x[j / 2]
                } else {
                    z[j / 2] - y[j / 2]
                }
            })),
            _ => None,
        };
        pairs.push(Pair {
            key: (code << 32) | (KEY_OFFSET as u64 + a as u64),
            depth: h[a..b].to_vec(),
            w,
            bins: rain[12 * a..12 * b].to_vec(),
        });
    }
    (h.iter().filter(|&&x| x >= 0).count(), pairs)
}

fn station(root: &Path, m: &csv::StringRecord, row: &str) -> Result<(String, Vec<Pair>)> {
    let fields: Vec<_> = row.split_whitespace().collect();
    let id = fields[1];
    let out = Command::new("gzip")
        .arg("-dc")
        .arg(root.join(format!("{}.gz", fields[0])))
        .output()?;
    ensure!(out.status.success() && out.stdout.len() == fields[2].parse::<usize>()?);
    let mut bins = vec![-2; HOURS * 12];
    let mut hours = vec![Hour::default(); HOURS];
    let offset: i32 = m[5].parse()?;
    let lat: f64 = m[3].parse()?;
    let lon: f64 = m[4].parse()?;
    for s in std::str::from_utf8(&out.stdout)?.lines() {
        ensure!(s.len() == 134 && s.is_ascii() && &s[..5] == id);
        let end = stamp(&s[6..19])?;
        ensure!(end > 0 && end <= HOURS as i32 * 60 && stamp(&s[20..33])? == end + offset * 60);
        let num = |a: usize, b: usize| s[a..b].trim().parse::<f64>();
        ensure!(
            (num(49, 56)? - lat).abs() < 0.025 && (num(41, 48)? - lon).abs() < 0.025,
            "coordinates {id}"
        );
        let i = (end / 5 - 1) as usize;
        ensure!(bins[i] == -2);
        let p = num(65, 72)? * 10.;
        ensure!(p.is_finite() && (p.round() - p).abs() < 1e-6);
        bins[i] = if p < 0. { -1 } else { 10 * p.round() as i32 };
        let (t, rh) = (num(57, 64)?, num(94, 99)?);
        let hour = &mut hours[i / 12];
        if (-90.0..=60.).contains(&t) {
            hour.warm += usize::from(t > 3.);
            if rh > 0. && rh <= 100. && &s[100..101] == "0" {
                hour.n += 1;
                hour.t += t;
                hour.rh += rh;
            }
        }
    }
    let (complete, pairs) = extract(id.parse()?, &bins, &hours);
    let accepted = bins.iter().filter(|&&p| p >= 0).count();
    let absent = bins.iter().filter(|&&p| p == -2).count();
    let air = hours.iter().filter(|h| h.n == 12).count();
    let weather = pairs.iter().filter(|p| p.w.is_some()).count();
    Ok((
        format!(
            "US{id},{},{accepted},{absent},{},{complete},{air},{},{weather}",
            &m[2],
            bins.len() - accepted - absent,
            pairs.len()
        ),
        pairs,
    ))
}
fn prepare(root: &Path, meta: &Path, out: &Path) -> Result<()> {
    let mut sites = BTreeMap::new();
    for r in csv::Reader::from_path(meta)?.records() {
        let r = r?;
        sites.insert(r[0].to_owned(), r);
    }
    let roster = include_str!(
        "../../../../../../docs/work-packages/20261229-rate-validation/artifacts/roster.txt"
    );
    let rows: Vec<_> = roster.lines().filter(|s| !s.ends_with(" 0")).collect();
    ensure!(rows.len() == 117);
    let jobs = rows
        .par_iter()
        .map(|r| {
            let id = r.split_whitespace().nth(1).unwrap();
            station(root, &sites[&format!("US{id}")], r).with_context(|| id.to_string())
        })
        .collect::<Result<Vec<_>>>()?;
    let mut inventory = String::from(
        "station,state,accepted,absent,missing,complete_hours,air_hours,events,weather\n",
    );
    let mut pairs = Vec::new();
    for (line, v) in jobs {
        inventory.push_str(&line);
        inventory.push('\n');
        pairs.extend(v);
    }
    std::fs::write(out.join("inventory.csv"), inventory)?;
    pairs.sort_by_key(|p| p.key);
    let keys: Vec<_> = pairs.iter().map(|p| p.key).collect();
    let depth: Vec<_> = pairs
        .iter()
        .map(|p| Series::new("".into(), &p.depth))
        .collect();
    let mut inputs = df!("key"=>keys.clone(),"depth"=>depth)?;
    for j in 0..6 {
        inputs.with_column(
            Series::new(
                FEATURES[11 + j].into(),
                pairs.iter().map(|p| p.w.map(|w| w[j])).collect::<Vec<_>>(),
            )
            .into(),
        )?;
    }
    save(&out.join("input.parquet"), inputs)?;
    let five: Vec<_> = pairs
        .iter()
        .map(|p| Series::new("".into(), &p.bins))
        .collect();
    save(
        &out.join("reference.parquet"),
        df!("key"=>keys,"five"=>five)?,
    )
}
pub(crate) fn run(args: &[std::ffi::OsString]) -> Result<()> {
    let out = Path::new(&args[3]);
    std::fs::create_dir(out)?;
    let a = Path::new(&args[1]);
    let b = Path::new(&args[2]);
    match args[0].to_str() {
        Some("--2018-stage") => prepare(a, b, out),
        Some("--2018-predict") => predict(a, b, out),
        Some("--2018-score") => verify(a, b, out),
        _ => anyhow::bail!("unknown validation stage"),
    }
}

struct Fit {
    eligible: Vec<bool>,
    model: Model,
}
fn predict(root: &Path, input: &Path, out: &Path) -> Result<()> {
    let (sites, events) = load(root)?;
    let (cases, _) = replay(root, &events)?;
    let data = examples(&cases, &events)?;
    let states: std::collections::BTreeSet<_> = sites.iter().map(|s| s.state.as_str()).collect();
    let models: BTreeMap<_, _> = states
        .par_iter()
        .map(|&state| {
            let eligible: Vec<_> = sites
                .iter()
                .map(|d| {
                    d.state != state
                        && sites
                            .iter()
                            .filter(|s| s.state == state)
                            .all(|s| fit::distance(s, d) >= 150.)
                })
                .collect();
            let train: Vec<_> = (0..cases.len())
                .filter(|&i| eligible[cases[i].site])
                .collect();
            (
                state,
                Fit {
                    model: Model::fit(&data, &train, 1),
                    eligible,
                },
            )
        })
        .collect();
    let (storms, obs): (Vec<_>, Vec<_>) = events.into_iter().map(|e| (e.storm, e.bins)).unzip();
    let df = read(input)?;
    ensure!(df.height() == 815);
    let keys: Vec<_> = df.column("key")?.u64()?.into_no_null_iter().collect();
    ensure!(keys.len() == 815 && keys.windows(2).all(|x| x[0] < x[1]));
    let rows = keys
        .par_iter()
        .enumerate()
        .map(|(i, &key)| -> Result<_> {
            let id = format!("US{:05}", key >> 32);
            let site = sites.iter().position(|s| s.id == id).context("station")?;
            let f = &models[&sites[site].state.as_str()];
            let start = key as i32;
            let q = Storm::new(site, key >> 32, start, list(&df, "depth", i)?);
            ensure!(
                q.key == key
                    && start >= KEY_OFFSET
                    && q.span.end <= KEY_OFFSET + STOP as i32
                    && q.max() > 1000
            );
            // 2018 is wholly separated by the embargo. KEY_OFFSET keeps its draw
            // stream disjoint from the 2019..2025 event streams.
            let ids = nearest(&q, &storms, &f.eligible);
            let mut bins = vec![0; q.h.len() * 12];
            let peaks: Vec<_> = ids
                .iter()
                .map(|&id| {
                    let j = id as usize;
                    multi_only(&q, &storms[j], &obs[j], &mut bins);
                    assert!(valid(&q, &bins));
                    summary(&bins)[0]
                })
                .collect();
            let draws: Vec<_> = (0..N).map(|j| peaks[draw(key, j)]).collect();
            let v = hourly(&q);
            let mut w = [None; 6];
            for (j, s) in w.iter_mut().enumerate() {
                *s = df.column(FEATURES[11 + j])?.f64()?.get(i);
            }
            ensure!(w.iter().all(Option::is_some) || w.iter().all(Option::is_none));
            let weather = w[0]
                .map(|_| std::array::from_fn(|j| w[j % 6].unwrap() * [1., v.x[1], v.x[3]][j / 6]));
            let r0 = f.model.predict(&v, None);
            let r2 = f.model.predict(&v, weather);
            ensure!(weather.is_some() || r0 == r2);
            Ok((
                sites[site].state.as_str(),
                weather.is_some(),
                Series::new("".into(), draws),
                Series::new("".into(), r0),
                Series::new("".into(), r2),
            ))
        })
        .collect::<Result<Vec<_>>>()?;
    ensure!(rows.iter().filter(|x| x.1).count() == 801);
    save(
        &out.join("forecast.parquet"),
        df!(
 "key"=>keys,"state"=>rows.iter().map(|x|x.0).collect::<Vec<_>>(),
 "weather"=>rows.iter().map(|x|x.1).collect::<Vec<_>>(),
 "i3"=>rows.iter().map(|x|x.2.clone()).collect::<Vec<_>>(),
 "r0"=>rows.iter().map(|x|x.3.clone()).collect::<Vec<_>>(),
 "r2"=>rows.iter().map(|x|x.4.clone()).collect::<Vec<_>>(),
 "depth"=>df.column("depth")?.as_materialized_series().clone())?,
    )
}

fn analog(mut rates: Vec<i32>, y: f64) -> Summary {
    rates.sort_unstable();
    assert_eq!(rates.len(), N);
    let x = |j: usize| f64::from(rates[j]) / 36000.;
    let n = N as f64;
    let crps = (0..N)
        .map(|j| (x(j) - y).abs() - (2. * j as f64 + 1. - n) * x(j) / n)
        .sum::<f64>()
        / n;
    Summary {
        peak: x(127),
        lo: x(12),
        hi: x(243),
        tail: rates.iter().filter(|&&v| v > TAIL).count() as f64 / n,
        crps,
    }
}
const NAMES18: [&str; 3] = ["I3", "R0", "R2"];
struct Result18 {
    key: u64,
    state: String,
    weather: bool,
    y: f64,
    s: [Summary; 3],
}
fn verify(input: &Path, reference: &Path, out: &Path) -> Result<()> {
    let p = read(input)?;
    let b = read(reference)?;
    ensure!(p.height() == 815 && b.height() == p.height());
    let mut results = Vec::new();
    let mut csv = csv::Writer::from_path(out.join("observed.csv"))?;
    csv.write_record([
        "station", "state", "key", "weather", "model", "actual", "peak", "crps", "coverage",
        "brier",
    ])?;
    for i in 0..p.height() {
        let key = p.column("key")?.u64()?.get(i).context("key")?;
        ensure!(b.column("key")?.u64()?.get(i) == Some(key));
        let q = Storm::new(0, key >> 32, key as i32, list(&p, "depth", i)?);
        let bins = list(&b, "five", i)?;
        ensure!(
            bins.len() == 12 * q.h.len()
                && bins
                    .chunks_exact(12)
                    .zip(&q.h)
                    .all(|(x, h)| x.iter().all(|&v| v >= 0) && x.iter().sum::<i32>() == *h)
        );
        let y = f64::from(summary(&bins)[0]) / 50.;
        let rate = |col: &str| -> Result<Summary> {
            let s = p
                .column(col)?
                .list()?
                .get_as_series(i)
                .context("distribution")?;
            let f: Vec<_> = s.f64()?.into_no_null_iter().collect();
            ensure!(
                f.len() == BINS
                    && f[0] >= 0.
                    && f[BINS - 1] <= 1.
                    && f.windows(2).all(|w| w[0] <= w[1])
            );
            Ok(evaluate(&hourly(&q), &f, y))
        };
        let s = [analog(list(&p, "i3", i)?, y), rate("r0")?, rate("r2")?];
        let state = p
            .column("state")?
            .str()?
            .get(i)
            .context("state")?
            .to_string();
        let weather = p.column("weather")?.bool()?.get(i).context("weather")?;
        results.push(Result18 {
            key,
            state,
            weather,
            y,
            s,
        });
    }
    for row in &results {
        for (name, s) in NAMES18.into_iter().zip(row.s) {
            csv.serialize((
                format!("US{:05}", row.key >> 32),
                &row.state,
                row.key,
                row.weather,
                name,
                row.y,
                s.peak,
                s.crps,
                u8::from(row.y >= s.lo && row.y <= s.hi),
                (s.tail - f64::from(row.y > 28.)).powi(2),
            ))?;
        }
    }
    csv.flush()?;
    intervals18(out, &results)
}

fn intervals18(out: &Path, rows: &[Result18]) -> Result<()> {
    let mut groups = BTreeMap::new();
    for r in rows {
        groups.entry(r.key >> 32).or_insert_with(Vec::new).push(r);
    }
    ensure!(groups.len() == 89);
    let mut csv = csv::Writer::from_path(out.join("intervals.csv"))?;
    csv.write_record(["days", "control", "metric", "gain_pct", "lower", "upper"])?;
    for days in [7, 14] {
        let hours = days * 24;
        let blocks = STOP.div_ceil(hours);
        let aggregate = |rep: usize| {
            let mut v = [[0.; 2]; 3];
            let (a, b) = if rep == 0 {
                (vec![1; groups.len()], vec![1; blocks])
            } else {
                (
                    score::counts(groups.len(), 2 * rep as u64 - 1),
                    score::counts(blocks, 2 * rep as u64),
                )
            };
            for (g, n) in groups.values().zip(a) {
                if n == 0 {
                    continue;
                }
                let mut sum = [[0.; 2]; 3];
                let mut total = 0.;
                for r in g {
                    let w = f64::from(b[(r.key as i32 - KEY_OFFSET + 6) as usize / hours]);
                    total += w;
                    for (s, x) in sum.iter_mut().zip(r.s) {
                        s[0] += w * x.crps;
                        s[1] += w * (x.peak - r.y).abs();
                    }
                }
                if total > 0. {
                    for (s, x) in v.iter_mut().zip(sum) {
                        for j in 0..2 {
                            s[j] += f64::from(n) * x[j] / total;
                        }
                    }
                }
            }
            v
        };
        let a: Vec<_> = (0..=2000).into_par_iter().map(aggregate).collect();
        for (c, name) in NAMES18[..2].iter().enumerate() {
            for (m, metric) in ["crps", "mae"].into_iter().enumerate() {
                let gain = |v: &[[f64; 2]; 3]| 100. * (1. - v[2][m] / v[c][m]);
                let mut draws: Vec<_> = a[1..].iter().map(gain).collect();
                draws.sort_unstable_by(f64::total_cmp);
                csv.serialize((days, name, metric, gain(&a[0]), draws[49], draws[1949]))?;
            }
        }
    }
    csv.flush()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn utc_ends_and_step() {
        assert_eq!(stamp("20180101 0005").unwrap(), 5);
        assert_eq!(stamp("20190101 0000").unwrap(), 525600);
        assert_eq!(stamp("20171231 1905").unwrap(), 5 - 300);
        assert!(stamp("20180229 0000").is_err());
        assert!(stamp("20180101 0001").is_err());
        assert!(stamp("20180101 -105").is_err());
    }
    #[test]
    fn support_and_embargo() {
        let mut x = vec![0; HOURS * 12];
        let mut hours = vec![
            Hour {
                n: 12,
                t: 120.,
                rh: 600.,
                warm: 12
            };
            HOURS
        ];
        x[6 * 12] = 1010;
        x[7 * 12] = 10;
        x[(STOP - 7) * 12] = 1010;
        x[(STOP - 8) * 12] = 10;
        let (_, a) = extract(1, &x, &hours);
        assert_eq!(a.len(), 2);
        assert_eq!(a[0].w, Some([0.; 6]));
        x[0] = -1;
        assert_eq!(extract(1, &x, &hours).1.len(), 1);
        x[(STOP - 6) * 12] = 10;
        assert!(extract(1, &x, &hours).1.is_empty());
        x[0] = 0;
        hours[2].n = 11;
        assert!(extract(1, &x, &hours).1[0].w.is_none());
        hours[6].warm = 11;
        assert!(extract(1, &x, &hours).1.is_empty());
    }
    #[test]
    fn strict_threshold() {
        let mut v = vec![TAIL; N];
        v[255] += 36000;
        let s = analog(v, 28.);
        assert_eq!(s.peak, 28.);
        assert_eq!(s.tail, 1. / 256.);
        assert_eq!(s.crps, 1. / 65536.);
    }
}
