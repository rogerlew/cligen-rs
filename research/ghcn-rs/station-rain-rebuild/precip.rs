// Retrospective replay. Only original reports and actual missing hours enter the fits.
include!("../kernels.rs");
type Exclusions = BTreeMap<String, Vec<(usize, f64)>>;
type AppliedBlock = (usize, usize, i32, i32);

fn review(id: &str, a: usize, x: &mut [f64], excluded: &Exclusions) -> Result<()> {
    for &(h, y) in excluded.get(id).into_iter().flatten() {
        if h >= a && h < a + x.len() {
            ensure!(x[h - a] == y, "{id} report mismatch at {h}");
            x[h - a] = f64::NAN;
        }
    }
    for y in x.iter_mut() {
        if spike(id, *y) {
            *y = f64::NAN;
        }
    }
    Ok(())
}

// Preserve measurements first, then fit nested gauge windows in chronological
// order (the first 3h within a 6h window is fixed before its parent).
fn distribute(obs: &[f64], path: &mut [f64], weather: &[Weather], mm: f64) -> Result<i32> {
    let mut padded = [0.; 24];
    let mut fitted = [0.; 24];
    let n = obs.len();
    padded[..n].copy_from_slice(obs);
    fitted[..n].copy_from_slice(path);
    let route = constrain(&padded, &mut fitted, weather, mm)?;
    if route > 0 {
        path.copy_from_slice(&fitted[..n]);
    }
    Ok(route)
}

fn allocate(
    obs: &[f64],
    path: &mut [f64],
    weather: &[Weather],
    limits: &[i32],
    utc: usize,
    total: f64,
) -> Result<(i32, Vec<AppliedBlock>)> {
    let mut fixed = obs.to_vec();
    let mut blocks = Vec::new();
    if obs.iter().filter(|x| x.is_finite()).sum::<f64>() > total + 1e-9 {
        return Ok((-1, blocks));
    }
    for (j, &b) in limits.iter().enumerate() {
        if b < 0 {
            continue;
        }
        let end = j + 1;
        let n = if (utc + end).is_multiple_of(6) { 6 } else { 3 };
        if end < n {
            continue;
        }
        let r = end - n..end;
        if fixed[r.clone()].iter().all(|x| x.is_finite()) {
            continue;
        }
        // Independent rounding to tenths can put the sum of known amounts
        // slightly above the reported accumulation. Never make rain negative.
        let known: f64 = fixed[r.clone()].iter().filter(|x| x.is_finite()).sum();
        let reported = b as f64 / 10.;
        if known > reported + 0.05 * (n + 1) as f64 + 1e-9 {
            continue;
        }
        let target = reported.max(known);
        let elsewhere = fixed
            .iter()
            .enumerate()
            .filter(|(i, x)| !r.contains(i) && x.is_finite())
            .map(|(_, x)| x)
            .sum::<f64>();
        let outside_gap = fixed
            .iter()
            .enumerate()
            .any(|(i, x)| !r.contains(&i) && x.is_nan());
        if target + elsewhere > total + 1e-9
            || (!outside_gap && (target + elsewhere - total).abs() > 1e-9)
        {
            continue;
        }
        if distribute(
            &fixed[r.clone()],
            &mut path[r.clone()],
            &weather[r.clone()],
            target,
        )? > 0
        {
            fixed[r.clone()].copy_from_slice(&path[r]);
            blocks.push((end - n, n, b, (target * 10.).round() as i32));
        }
    }
    if fixed.iter().all(|x| x.is_finite()) {
        return Ok((5, blocks));
    }
    let route = constrain(&fixed, path, weather, total)?;
    ensure!(route > 0);
    Ok((route, blocks))
}

fn overlay(pool: &mut Pool, sites: &[csv::StringRecord]) -> Result<()> {
    for s in sites {
        let id = &s[0];
        if let Some((a, v)) = pool.panels.get_mut(id) {
            let lo = s[1].parse::<usize>()?;
            let d = frame(&format!("ingested/{id}.parquet"))?;
            for (i, x) in d.column("precipitation")?.f64()?.iter().enumerate() {
                if let Some(j) = (i + lo).checked_sub(*a)
                    && j < v.len()
                {
                    v[j] = x.unwrap_or(f64::NAN);
                }
            }
        }
    }
    Ok(())
}
fn windows(
    obs: &[f64],
    shift: usize,
    totals: &[f64],
    reports: Option<&Daily>,
) -> Result<Vec<(usize, i32, i32)>> {
    let mut result = vec![];
    for (day, &mm) in totals.iter().enumerate() {
        if mm.is_finite() && day * 24 >= shift && day * 24 + 24 <= obs.len() + shift {
            result.push((day * 24 - shift, (10. * mm).round() as i32, 0));
        }
    }
    if let Some(series) = reports {
        ensure!(result.is_empty());
        let skip = usize::from(shift != 0);
        let complete = &obs[skip * 24 - shift..];
        for ((_, hour), rows) in series {
            let shifted: Vec<_> = rows
                .iter()
                .filter_map(|&(d, p)| d.checked_sub(skip).map(|i| (i, p)))
                .collect();
            let level = support(complete, *hour, &shifted);
            if level == 0 {
                continue;
            }
            for &(day, mm) in rows {
                if let Some(i) =
                    window(day, *hour, obs.len() + shift).and_then(|i| i.checked_sub(shift))
                {
                    result.push((i, mm, level));
                }
            }
        }
        result.sort_unstable();
    }
    Ok(result)
}

fn run(
    s: &csv::StringRecord,
    pool: &Pool,
    totals: &[f64],
    reports: Option<&Daily>,
) -> Result<String> {
    let id = &s[0];
    let a = s[1].parse::<usize>()?;
    let b = s[2].parse::<usize>()?;
    let shift = (a as i32 + s[3].parse::<i32>()?).rem_euclid(24) as usize;
    let data = frame(&format!("weather/obs/{id}.parquet"))?;
    ensure!(
        data.column("hr")?
            .i32()?
            .iter()
            .eq((a as i32..b as i32).map(Some))
    );
    ensure!(totals.len() == (shift + b - a).div_ceil(24));
    let revised = frame(&format!("ingested/{id}.parquet"))?;
    let obs: Vec<_> = revised
        .column("precipitation")?
        .f64()?
        .iter()
        .map(|v| v.unwrap_or(f64::NAN))
        .collect();
    let limits = revised.column("block")?.i32()?.cont_slice()?;
    ensure!(obs.len() == b - a && limits.len() == b - a);
    let mut blocks = csv::WriterBuilder::new()
        .has_headers(false)
        .from_path(format!("trace/{id}.csv"))?;
    let grid = ParquetReader::new(File::open(format!(
        "weather/grid/{}_{}.parquet",
        &s[4], &s[5]
    ))?)
    .read_parallel(ParallelStrategy::None)
    .with_columns(Some(vec!["hr".into(), "precipitation".into()]))
    .finish()?
    .slice((a - 140256) as i64, b - a);
    ensure!(
        grid.column("hr")?
            .i32()?
            .iter()
            .eq((a as i32..b as i32).map(Some))
    );
    let era: Vec<_> = grid
        .column("precipitation")?
        .f64()?
        .into_no_null_iter()
        .collect();
    ensure!(era.len() == obs.len() && era.iter().all(|v| v.is_finite() && *v >= 0.));
    let weather = pool.weather(id, a, &era);
    let blend: Vec<_> = weather
        .iter()
        .map(|w| {
            if w.gauge.n > 0 {
                0.5 * (w.era + w.gauge.mm)
            } else {
                w.era
            }
        })
        .collect();
    // The calibration and the redistribution operate on complete local days.
    // At clipped edges keep the unscaled forcing for longer outages.
    let first = (24 - shift) % 24;
    let end = first + (obs.len() - first) / 24 * 24;
    let complete = first..end;
    let mut base: Vec<_> = obs
        .iter()
        .zip(&blend)
        .map(|(&v, &x)| if v.is_finite() { v } else { x })
        .collect();
    let adj = calibrate(&obs[complete.clone()], &blend[complete.clone()]);
    let days = shape(&obs[complete.clone()], &blend[complete.clone()], adj, None);
    base[complete].copy_from_slice(&days);
    let (mut path, width, unsupported) = fill(&obs, &era, &base);
    let mut control = vec![0i32; obs.len()];
    let windows = windows(&obs, shift, totals, reports)?;
    let mut receipts = csv::WriterBuilder::new()
        .has_headers(false)
        .from_path(format!("receipts/{id}.csv"))?;
    for (j, &(i, mm, level)) in windows.iter().enumerate() {
        let r = i..i + 24;
        let missing = obs[r.clone()].iter().filter(|v| !v.is_finite()).count();
        if missing == 0 {
            continue;
        }
        let before = sum(&path[r.clone()]);
        let mut target = path[r.clone()].to_vec();
        let (route, parts) = if overlaps(&windows, j) {
            (-2, vec![])
        } else if level == 0 {
            allocate(
                &obs[r.clone()],
                &mut target,
                &weather[r.clone()],
                &limits[r.clone()],
                a + i,
                mm as f64 / 10.,
            )?
        } else {
            (
                constrain(
                    &obs[r.clone()],
                    &mut target,
                    &weather[r.clone()],
                    mm as f64 / 10.,
                )?,
                vec![],
            )
        };
        for (at, n, reported, b) in parts {
            ensure!((sum(&target[at..at + n]) - b as f64 / 10.).abs() < 1e-7);
            blocks.serialize((id, a + i + at, n, reported, b))?;
        }
        let weight = if route <= 0 {
            0.
        } else if level == 0 {
            1.
        } else {
            missing as f64 / 24.
        };
        if route > 0 {
            if level == 0 {
                path[r.clone()].copy_from_slice(&target);
            } else {
                mix(&obs[r.clone()], &mut path[r.clone()], &target);
            }
            for h in r.clone() {
                if width[h] > 0 {
                    control[h] = if level == 0 { 1 } else { 2 };
                }
            }
        }
        let after = sum(&path[r]);
        ensure!((after - ((1. - weight) * before + weight * mm as f64 / 10.)).abs() < 1e-7);
        receipts.serialize((id, a + i, level, mm, missing, route, weight, before, after))?;
    }
    blocks.flush()?;
    receipts.flush()?;
    ensure!(
        path.iter()
            .zip(&obs)
            .all(|(&v, &o)| v >= 0. && v.is_finite() && (!o.is_finite() || o == v))
    );
    let miss = width.iter().filter(|&&v| v > 0).count();
    let short = width.iter().filter(|&&v| (1..=12).contains(&v)).count();
    let n = obs.len();
    write(
        &format!("rain/{id}.parquet"),
        df!("station"=>vec![id;n],"hr"=>data.column("hr")?.i32()?.clone(),
        "precip_mm"=>path,"obs_precip_mm"=>data.column("precipitation")?.f64()?.clone(),
        "rain_donors"=>weather.iter().map(|w|w.gauge.n as i32).collect::<Vec<_>>(),
        "rain_ingest"=>revised.column("change")?.i32()?.clone(),
        "rain_gap"=>width,"rain_control"=>control)?,
    )?;
    Ok(format!("{id},{n},{miss},{short},{unsupported}"))
}

fn main() -> Result<()> {
    let mut excluded = Exclusions::new();
    for row in csv::Reader::from_path("excluded.csv")?.records() {
        let r = row?;
        excluded
            .entry(r[0].to_owned())
            .or_default()
            .push((r[1].parse()?, r[2].parse()?));
    }
    ensure!(excluded.values().map(Vec::len).sum::<usize>() == 1531);
    let mut pool = Pool::load()?;
    ensure!(pool.panels.len() == 202);
    for (id, (a, x)) in &mut pool.panels {
        review(id, *a, x, &excluded)?;
    }
    let totals = controls()?;
    let times = load()?;
    std::fs::create_dir_all("receipts")?;
    let rows = csv::Reader::from_path("sites.csv")?
        .records()
        .collect::<csv::Result<Vec<_>>>()?;
    ensure!(rows.len() == 1077);
    overlay(&mut pool, &rows)?;
    let out = rows
        .par_iter()
        .map(|s| run(s, &pool, &totals[&s[0]], times.get(&s[0])))
        .collect::<Result<Vec<_>>>()?;
    println!("station,hours,missing,short,unsupported");
    for line in out {
        println!("{line}");
    }
    Ok(())
}
#[test]
fn partial_days() -> Result<()> {
    assert_eq!(windows(&[0.; 48], 6, &[1., 2., 3.], None)?, [(18, 20, 0)]);
    assert_eq!(
        windows(&[0.; 48], 0, &[1., 2.], None)?,
        [(0, 10, 0), (24, 20, 0)]
    );
    Ok(())
}
#[test]
fn exact_report_review() -> Result<()> {
    let mut v = [0., 82., 82., 0.];
    review(
        "s",
        10,
        &mut v,
        &BTreeMap::from([("s".into(), vec![(11, 82.)])]),
    )?;
    assert!(v[1].is_nan() && v[2] == 82.);
    Ok(())
}
#[test]
fn nested_rounding_and_daily_residual() -> Result<()> {
    let mut o = [0.; 24];
    o[2] = f64::NAN;
    o[3] = 0.3;
    o[4] = 0.3;
    o[5] = f64::NAN;
    o[9] = f64::NAN;
    let mut t = o.map(|x| if x.is_nan() { 1. } else { x });
    let mut b = [-1; 24];
    b[2] = 0;
    b[5] = 5;
    let w: Vec<_> = (0..24)
        .map(|_| Weather {
            era: 0.,
            gauge: Forecast::default(),
        })
        .collect();
    let (_, blocks) = allocate(&o, &mut t, &w, &b, 0, 6.6)?;
    assert_eq!(blocks, [(0, 3, 0, 0), (0, 6, 5, 6)]);
    assert_eq!(t[2], 0.);
    assert_eq!(t[5], 0.);
    assert_eq!(t[9], 6.);
    Ok(())
}
