//! Exploratory SNOTEL reconstruction. Separate station channels, fixed standard time.
use super::*;
use chrono::Datelike;
use grid::N;
const FIELDS: [&str; 5] = ["precip", "temp", "humidity", "speed", "direction"];
const NA: f64 = f64::NAN;
struct Site {
    id: String,
    lat: f64,
    lon: f64,
    z: f64,
    west: usize,
    obs: [Vec<f64>; 5],
    era: [Vec<f64>; 5],
    direct: Vec<bool>,
    total: Vec<f64>,
    peer_bias: [f64; 5],
}
fn floats(df: &DataFrame, name: &str) -> Result<Vec<f64>> {
    Ok(df
        .column(name)?
        .f64()?
        .iter()
        .map(|v| v.unwrap_or(NA))
        .collect())
}
fn vapor(t: f64) -> f64 {
    (17.67 * t / (243.5 + t)).exp()
}
fn load(df: DataFrame) -> Result<Site> {
    let coord = |k: &str| -> Result<f64> { df.column(k)?.f64()?.get(0).context("coordinate") };
    let idx = |k: &str| -> Result<i32> { df.column(k)?.i32()?.get(0).context("index") };
    let west = idx("utc_index")? as usize;
    let id = df
        .column("id")?
        .str()?
        .get(0)
        .context("station")?
        .to_owned();
    ensure!(
        (8..=9).contains(&west)
            && df.height() == N
            && df.column("id")?.str()?.iter().all(|v| v == Some(&id))
            && df
                .column("utc_index")?
                .i32()?
                .iter()
                .enumerate()
                .all(|(t, v)| v == Some((t + west) as i32))
    );
    let key = format!("grid/{}_{}", idx("r")?, idx("c")?);
    let path = format!("{key}.parquet");
    let meta: Value = serde_json::from_slice(&fs::read(format!("{key}.json"))?)?;
    ensure!(meta["sha256"] == digest(Path::new(&path))? && meta["accumulation_shift"] == 1);
    let g = ParquetReader::new(File::open(path)?)
        .finish()?
        .slice(west as i64, N);
    let t = floats(&g, "temperature_2m")?;
    let d = floats(&g, "dew_point_2m")?;
    let u = floats(&g, "wind_u_component_10m")?;
    let v = floats(&g, "wind_v_component_10m")?;
    let humidity = (0..N)
        .map(|i| (100. * vapor(d[i]) / vapor(t[i])).min(100.))
        .collect();
    let speed = (0..N).map(|i| u[i].hypot(v[i])).collect();
    let mut bearing: Vec<f64> = (0..N)
        .map(|i| {
            if u[i] == 0. && v[i] == 0. {
                NA
            } else {
                (-u[i]).atan2(-v[i]).to_degrees().rem_euclid(360.)
            }
        })
        .collect();
    // ERA5 can round both wind components to zero. Borrow the nearest
    // nonzero grid direction for a moving station hour in that case.
    let original = bearing.clone();
    for (t, v) in bearing.iter_mut().enumerate().filter(|(_, v)| v.is_nan()) {
        if let Some(x) = (1..=24)
            .flat_map(|n| [t.checked_sub(n), Some(t + n)])
            .flatten()
            .filter_map(|j| original.get(j))
            .find(|x| x.is_finite())
        {
            *v = *x;
        }
    }
    let mut site = Site {
        peer_bias: [0.; 5],
        id,
        west,
        lat: coord("lat")?,
        lon: coord("lon")?,
        z: coord("z")?,
        obs: [
            floats(&df, "precip")?,
            floats(&df, "temp")?,
            floats(&df, "humidity")?,
            floats(&df, "speed")?,
            floats(&df, "direction")?,
        ],
        era: [floats(&g, "precipitation")?, t, humidity, speed, bearing],
        direct: df
            .column("direct_precip")?
            .bool()?
            .iter()
            .collect::<Option<Vec<_>>>()
            .context("direct flags")?,
        total: floats(&df, "total_mm")?,
    };
    // Other stations remain visible when holding out one target at a time.
    // Transfer residual anomalies, not a second site's systematic grid bias.
    for k in 1..=3 {
        let (sum, n) = site.obs[k]
            .iter()
            .zip(&site.era[k])
            .map(|(o, g)| o - g)
            .filter(|d| d.is_finite())
            .fold((0., 0usize), |(s, n), d| (s + d, n + 1));
        site.peer_bias[k] = sum / n.max(1) as f64;
    }
    Ok(site)
}
fn neighbors(sites: &[Site], i: usize) -> Vec<(usize, f64)> {
    let a = &sites[i];
    let mut others = vec![];
    for (j, b) in sites.iter().enumerate() {
        let h = ((a.lat - b.lat).to_radians() / 2.).sin().powi(2)
            + a.lat.to_radians().cos()
                * b.lat.to_radians().cos()
                * ((a.lon - b.lon).to_radians() / 2.).sin().powi(2);
        let km = 12742. * h.clamp(0., 1.).sqrt().asin();
        if (1.0..=300.).contains(&km) {
            let w = (-km / 100. - (a.z - b.z).abs() / 800.).exp();
            others.push((j, w));
        }
    }
    others.sort_by(|a, b| b.1.total_cmp(&a.1));
    others.truncate(8);
    others
}
fn span(x: &[f64]) -> std::ops::Range<usize> {
    x.iter().position(|x| x.is_finite()).unwrap_or(0)
        ..x.iter().rposition(|x| x.is_finite()).map_or(0, |i| i + 1)
}
fn hide(id: &str, month: usize, day: usize, h: usize) -> u32 {
    let len = [1, 6, 24, 72][month % 4];
    let s = Sha256::digest(format!("sntl-v1/{id}/{month}").as_bytes());
    let a = 24 + (u16::from_le_bytes([s[0], s[1]]) as usize) % (26 * 24 - len);
    if (a..a + len).contains(&(day * 24 + h)) {
        len as u32
    } else {
        0
    }
}
fn calendar() -> Vec<(usize, usize)> {
    (0..N / 24)
        .map(|i| {
            let d = NaiveDate::from_ymd_opt(2019, 1, 1).unwrap() + chrono::Duration::days(i as i64);
            (
                (d.year() - 2019) as usize * 12 + d.month0() as usize,
                d.day0() as usize,
            )
        })
        .collect()
}
fn mask(s: &Site, dates: &[(usize, usize)], holdout: bool) -> Vec<u32> {
    let mut out = vec![0; N];
    if holdout {
        for (d, &(m, day)) in dates.iter().enumerate() {
            for h in 0..24 {
                out[d * 24 + h] = hide(&s.id, m, day, h);
            }
        }
    }
    out
}
// Never use a gauge rebound as an observed increment. On a day with
// an independent mass, plausible rises may inform the timing only.
fn allocate(total: f64, grid: &[f64], rises: &[f64], out: &mut [f64]) {
    let sum = grid.iter().sum::<f64>();
    let weight = |v: f64| if v > 0. && v <= total + 0.254 { v } else { 0. };
    let rise = rises.iter().map(|&v| weight(v)).sum::<f64>();
    let mix = if rise == 0. {
        0.
    } else if sum == 0. {
        1.
    } else {
        0.5
    };
    for (i, x) in out.iter_mut().enumerate() {
        let g = if sum > 0. {
            grid[i] / sum
        } else {
            1. / grid.len() as f64
        };
        *x = total * ((1. - mix) * g + mix * weight(rises[i]) / rise.max(f64::MIN_POSITIVE));
    }
}
fn rain(s: &Site, hidden: &[u32]) -> Result<(Vec<f64>, Vec<f64>, Vec<f64>)> {
    let mut daily = s.era[0].clone();
    let mut blend = daily.clone();
    let mut method = vec![NA; N];
    let support = span(&s.obs[0]);
    let direct = s.direct.iter().any(|x| *x);
    for a in (0..N).step_by(24) {
        let day = a..a + 24;
        let amount = s.total[a];
        if day.start >= support.start && day.end <= support.end && amount.is_finite() {
            let grid = &s.era[0][day.clone()];
            // Keep visible increments fixed. Distribute only the remaining
            // mass. An edited daily amount can be smaller than visible rain.
            if direct {
                let mut holes = vec![];
                let mut fixed = 0.;
                for t in day.clone() {
                    if s.direct[t] && hidden[t] == 0 {
                        fixed += s.obs[0][t];
                        blend[t] = s.obs[0][t];
                        daily[t] = s.obs[0][t];
                    } else {
                        holes.push(t);
                    }
                }
                if holes.is_empty() {
                    method[day].fill(3.);
                } else {
                    let weights = holes.iter().map(|&t| s.era[0][t]).collect::<Vec<_>>();
                    let mut values = vec![0.; holes.len()];
                    allocate(
                        (amount - fixed).max(0.),
                        &weights,
                        &vec![NA; holes.len()],
                        &mut values,
                    );
                    for (t, x) in holes.into_iter().zip(values) {
                        daily[t] = x;
                        blend[t] = x;
                    }
                    method[day].fill(if fixed > amount + 1e-8 { 4. } else { 2. });
                }
                continue;
            }
            let rises: Vec<_> = day
                .clone()
                .map(|i| if hidden[i] > 0 { NA } else { s.obs[0][i] })
                .collect();
            allocate(amount, grid, &[NA; 24], &mut daily[day.clone()]);
            allocate(amount, grid, &rises, &mut blend[day.clone()]);
            ensure!((blend[day.clone()].iter().sum::<f64>() - amount).abs() < 1e-8);
            method[day].fill(2.);
        }
    }
    for i in 0..N {
        if !support.contains(&i) {
            daily[i] = NA;
            blend[i] = NA;
        } else if !method[i].is_finite() {
            method[i] = 1.;
        }
    }
    Ok((daily, blend, method))
}
fn difference(k: usize, a: f64, b: f64) -> f64 {
    if k == 4 {
        (a - b + 180.).rem_euclid(360.) - 180.
    } else {
        a - b
    }
}
fn adjust(k: usize, v: f64) -> f64 {
    match k {
        2 => v.clamp(0., 100.),
        3 => v.max(0.),
        4 => v.rem_euclid(360.),
        _ => v,
    }
}
fn estimate(
    sites: &[Site],
    i: usize,
    k: usize,
    dates: &[(usize, usize)],
    hidden: &[u32],
) -> (Vec<f64>, Vec<f64>) {
    let s = &sites[i];
    let obs = &s.obs[k];
    let grid = &s.era[k];
    let peers = neighbors(sites, i);
    let mut stats = [(0., 0usize); 288];
    let mut total = (0., 0usize);
    for t in 0..N {
        if k != 4 && hidden[t] == 0 && obs[t].is_finite() {
            let d = obs[t] - grid[t];
            let b = &mut stats[dates[t / 24].0 % 12 * 24 + t % 24];
            b.0 += d;
            b.1 += 1;
            total.0 += d;
            total.1 += 1;
        }
    }
    let bias = total.0 / total.1.max(1) as f64;
    let mut local = vec![NA; N];
    let mut hybrid = local.clone();
    for t in span(obs) {
        let (sum, n) = stats[dates[t / 24].0 % 12 * 24 + t % 24];
        let correction = (sum + 8. * bias) / (n as f64 + 8.);
        let mut pred = grid[t] + correction;
        local[t] = adjust(k, pred);
        let mut delta = 0.;
        let mut weights = 1.;
        for &(j, w) in &peers {
            let b = &sites[j];
            let Some(u) = (t + s.west).checked_sub(b.west).filter(|&u| u < N) else {
                continue;
            };
            let d = difference(k, b.obs[k][u], b.era[k][u]) - b.peer_bias[k];
            if d.is_finite() && (k != 4 || d.abs() < 90.) {
                delta += w * d;
                weights += w;
            }
        }
        pred += delta / weights;
        // Only visible observations can anchor the two temporal residuals.
        let mut sum = 0.;
        let mut mass = 1.;
        for sign in [-1isize, 1] {
            for gap in 1..=12 {
                let Some(j) = t.checked_add_signed(gap * sign).filter(|&j| j < N) else {
                    break;
                };
                if hidden[j] == 0 && obs[j].is_finite() {
                    let w = 3. * (-(gap as f64) / 4.).exp();
                    let d = difference(k, obs[j], grid[j]);
                    if d.is_finite() {
                        sum += w * difference(k, grid[t] + d, pred);
                        mass += w;
                    }
                    break;
                }
            }
        }
        hybrid[t] = adjust(k, pred + sum / mass);
    }
    (local, hybrid)
}

fn nullable(v: &[f64]) -> Vec<Option<f64>> {
    v.iter().map(|&x| x.is_finite().then_some(x)).collect()
}
fn run_site(sites: &[Site], i: usize, dates: &[(usize, usize)]) -> Result<()> {
    let s = &sites[i];
    let omit = mask(s, dates, true);
    let clear = vec![0; N];
    let mut output =
        df!("local_index"=>(0..N as i32).collect::<Vec<_>>(),"hidden_hours"=>omit.clone())?;
    let (daily, blend, method) = rain(s, &clear)?;
    output.with_column(Column::new("rain_method".into(), nullable(&method)))?;
    for (k, name) in FIELDS.iter().enumerate() {
        let (local, hybrid, mut final_values) = if k == 0 {
            let (local, hybrid, _) = rain(s, &omit)?;
            (local, hybrid, blend.clone())
        } else {
            let (local, hybrid) = estimate(sites, i, k, dates, &omit);
            let (_, final_values) = estimate(sites, i, k, dates, &clear);
            (local, hybrid, final_values)
        };
        let mut reference = vec![NA; N];
        let mut truth = vec![NA; N];
        let support = span(&s.obs[k]);
        for t in support.clone() {
            let v = s.obs[k][t];
            if v.is_finite() && (k != 0 || s.direct[t]) {
                reference[t] = v;
                if omit[t] > 0 && t != support.start && t + 1 != support.end {
                    truth[t] = v;
                }
                final_values[t] = v;
            }
            if k == 4
                && output
                    .column("speed_filled")?
                    .f64()?
                    .get(t)
                    .is_none_or(|v| v == 0.)
            {
                final_values[t] = NA;
                continue;
            }
            ensure!(
                final_values[t].is_finite(),
                "{} {name} unresolved at {t}",
                s.id
            );
        }
        for (tag, values) in [
            ("obs", &reference),
            ("filled", &final_values),
            ("truth", &truth),
            ("era", &s.era[k]),
            ("local", &local),
            ("hybrid", &hybrid),
        ] {
            output.with_column(Column::new(
                format!("{name}_{tag}").into(),
                nullable(values),
            ))?;
        }
    }
    output.with_column(Column::new("daily_shape".into(), nullable(&daily)))?;
    output.with_column(Column::new("direct_precip".into(), s.direct.clone()))?;
    let p = format!("pilot/predictions/{}.parquet", s.id.replace(':', "_"));
    ParquetWriter::new(File::create(format!("{p}.tmp"))?)
        .set_parallel(false)
        .finish(&mut output)?;
    fs::rename(format!("{p}.tmp"), p)?;
    Ok(())
}
pub fn run() -> Result<()> {
    let df = ParquetReader::new(File::open("pilot/input.parquet")?).finish()?;
    ensure!(df.height() % N == 0 && df.height() > 0);
    let sites = (0..df.height() / N)
        .into_par_iter()
        .map(|i| load(df.slice((i * N) as i64, N)))
        .collect::<Result<Vec<_>>>()?;
    let dates = calendar();
    fs::create_dir_all("pilot/predictions")?;
    (0..sites.len())
        .into_par_iter()
        .try_for_each(|i| run_site(&sites, i, &dates))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mass() {
        let mut y = [0.; 4];
        allocate(4., &[0.; 4], &[NA; 4], &mut y);
        assert_eq!(y, [1.; 4]);
        allocate(4., &[0., 2., 0., 2.], &[1., NA, -5., 20.], &mut y);
        assert_eq!(y, [2., 1., 0., 1.]);
        allocate(0., &[0., 2., 0., 2.], &[0.; 4], &mut y);
        assert_eq!(y, [0.; 4]);
    }
    #[test]
    fn support_and_angles() {
        assert_eq!(span(&[NA, 2., NA, 3., NA]), 1..4);
        assert!(span(&[NA, NA]).is_empty());
        assert_eq!(difference(4, 1., 359.), 2.);
        assert_eq!(difference(4, 359., 1.), -2.);
    }
    #[test]
    fn schedule() {
        let dates = calendar();
        assert_eq!(dates.len(), 1096);
        for m in 0..36 {
            let n = (0..28 * 24)
                .filter(|h| hide("test", m, h / 24, h % 24) > 0)
                .count();
            assert_eq!(n, [1, 6, 24, 72][m % 4]);
        }
    }
}
