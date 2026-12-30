// Estimate support from the masked series only. Date zero starts at local midnight.
include!("reader.rs");
use anyhow::bail;
include!("constraint.rs");
type Daily = BTreeMap<(String, usize), Vec<(usize, i32)>>;
fn load() -> Result<BTreeMap<String, Daily>> {
    let df = frame("reported.parquet")?;
    let mut map = BTreeMap::<String, Daily>::new();
    let source = df.column("source")?.str()?;
    let cutoff = df.column("cutoff")?.i32()?;
    let dates = df.column("day_index")?.i32()?;
    let totals = df.column("tenths")?.i32()?;
    for i in 0..df.height() {
        let hour = usize::try_from(cutoff.get(i).context("time")?)?;
        ensure!((1..24).contains(&hour));
        let key = (source.get(i).context("source")?.to_owned(), hour);
        map.entry(station(&df, i)?)
            .or_default()
            .entry(key)
            .or_default()
            .push((
                usize::try_from(dates.get(i).context("day")?)?,
                totals.get(i).context("total")?,
            ));
    }
    Ok(map)
}
fn support(obs: &[f64], hour: usize, rows: &[(usize, i32)]) -> i32 {
    let (mut wet, mut matches, mut gain) = (0, 0, 0i64);
    for &(day, mm) in rows {
        if day == 0 || (day + 2) * 24 > obs.len() {
            continue;
        }
        let three = &obs[(day - 1) * 24..(day + 2) * 24];
        if three.iter().any(|v| !v.is_finite()) {
            continue;
        }
        let sum = |k: usize| {
            three[k..k + 24]
                .iter()
                .map(|v| (v * 10.).round() as i32)
                .sum::<i32>()
        };
        let total = sum(hour);
        let diff = (total - mm).abs();
        gain += i64::from((sum(24) - mm).abs() - diff);
        if total > 0 || mm > 0 {
            wet += 1;
            matches += i32::from(diff * 10 <= 100.max(mm));
        }
    }
    if gain <= 0 || wet < 30 || matches * 100 < 80 * wet {
        0
    } else if matches * 100 >= 95 * wet {
        2
    } else {
        1
    }
}
fn window(day: usize, hour: usize, n: usize) -> Option<usize> {
    let end = day * 24 + hour;
    if end > n { None } else { end.checked_sub(24) }
}
fn overlaps(windows: &[(usize, i32, i32)], j: usize) -> bool {
    let start = windows[j].0;
    (j > 0 && windows[j - 1].0 + 24 > start)
        || (j + 1 < windows.len() && windows[j + 1].0 < start + 24)
}
fn run(r: &csv::StringRecord, all: &BTreeMap<String, Daily>, pool: &Pool) -> Result<String> {
    let id = &r[0];
    let lo = r[3].parse::<usize>()?;
    let hi = r[4].parse::<usize>()?;
    let x = frame(&format!("prior/inputs/{id}.parquet"))?;
    let original = frame(&format!("prior/out/{id}.parquet"))?;
    for df in [&x, &original] {
        ensure!(
            df.column("hr")?
                .i32()?
                .iter()
                .eq((lo..hi).map(|v| Some(v as i32)))
        );
    }
    let obs: Vec<_> = x
        .column("observed")?
        .f64()?
        .iter()
        .map(|v| v.unwrap_or(f64::NAN))
        .collect();
    let mut path: Vec<_> = original.column("D5")?.f64()?.into_no_null_iter().collect();
    ensure!(path.len() == obs.len());
    let mut strict = path.clone();
    let mut soft = path.clone();
    let mut status = vec![0i32; obs.len()];
    let mut windows = vec![];
    let (
        mut eligible,
        mut high,
        mut accepted,
        mut conflict,
        mut overlap,
        mut accepted_high,
        mut conflict_high,
    ) = (0, 0, 0, 0, 0, 0, 0);
    if let Some(series) = all.get(id) {
        ensure!(
            original
                .column("route")?
                .i32()?
                .iter()
                .all(|v| v == Some(0))
        );
        for ((_, hour), rows) in series {
            let level = support(&obs, *hour, rows);
            if level == 0 {
                continue;
            }
            eligible += 1;
            high += i32::from(level == 2);
            for &(day, mm) in rows {
                if let Some(i) = window(day, *hour, obs.len()) {
                    windows.push((i, mm, level))
                }
            }
        }
    }
    if !windows.is_empty() {
        windows.sort_unstable();
        let grid = frame(&format!("prior/grid/{id}.parquet"))?;
        let era: Vec<_> = grid
            .column("precipitation")?
            .f64()?
            .into_no_null_iter()
            .collect();
        ensure!(era.len() == obs.len());
        let weather = pool.weather(id, lo, &era);
        for (j, &(i, mm, level)) in windows.iter().enumerate() {
            if overlaps(&windows, j) {
                overlap += 1;
                continue;
            }
            let p = i..i + 24;
            let route = constrain(
                &obs[p.clone()],
                &mut path[p.clone()],
                &weather[p.clone()],
                f64::from(mm) / 10.,
            )?;
            if route > 0 {
                accepted += 1;
                if level == 2 {
                    accepted_high += 1;
                    strict[p.clone()].copy_from_slice(&path[p.clone()]);
                }
                mix(&obs[p.clone()], &mut soft[p.clone()], &path[p.clone()]);
                status[p].fill(level);
            } else if route < 0 {
                conflict += 1;
                conflict_high += i32::from(level == 2);
                status[p].fill(-level);
            }
        }
    }
    write(
        &format!("soft/{id}.parquet"),
        df!("hr"=>x.column("hr")?.i32()?.clone(),"O7"=>soft)?,
    )?;
    write(
        &format!("timed/{id}.parquet"),
        df!("hr"=>x.column("hr")?.i32()?.clone(),"O5"=>path,"O6"=>strict,"status"=>status)?,
    )?;
    Ok(format!(
        "{id},{eligible},{high},{accepted},{conflict},{overlap},{accepted_high},{conflict_high}"
    ))
}
fn main() -> Result<()> {
    let pool = Pool::load()?;
    let all = load()?;
    let rows = csv::Reader::from_path("sites.csv")?
        .records()
        .collect::<csv::Result<Vec<_>>>()?;
    let results: Vec<_> = rows
        .par_iter()
        .map(|r| run(r, &all, &pool))
        .collect::<Result<_>>()?;
    println!("station,eligible,high,applied,conflicts,overlaps,strict_applied,strict_conflicts");
    for r in results {
        println!("{r}")
    }
    Ok(())
}
#[test]
fn clock() {
    assert_eq!(window(0, 7, 72), None);
    assert_eq!(window(1, 7, 72), Some(7));
    assert_eq!(window(2, 7, 72), Some(31));
    assert_eq!(window(3, 7, 72), None);
    let seq = [(7, 0, 1), (31, 0, 2), (54, 0, 1)];
    assert!(!overlaps(&seq, 0) && overlaps(&seq, 1) && overlaps(&seq, 2));
}
#[test]
fn visible_only() {
    let mut x = vec![0.; 24 * 160];
    let mut rows = vec![];
    for d in (2..156).step_by(4) {
        x[d * 24 - 17] = 5.;
        rows.push((d, 50));
    }
    assert_eq!(support(&x, 7, &rows), 2);
    assert_eq!(support(&x, 8, &rows), 0);
    for r in &mut rows[..3] {
        r.1 = 100;
    }
    assert_eq!(support(&x, 7, &rows), 1);
    for &(d, _) in &rows {
        x[d * 24 + 27] = f64::NAN;
    }
    assert_eq!(support(&x, 7, &rows), 0);
}
fn mix(obs: &[f64], base: &mut [f64], target: &[f64]) {
    let weight = obs.iter().filter(|v| !v.is_finite()).count() as f64 / 24.;
    for (k, v) in base.iter_mut().enumerate() {
        if !obs[k].is_finite() {
            *v = (1. - weight) * *v + weight * target[k];
        }
    }
}
#[test]
fn blend() {
    let mut obs = [1.; 24];
    let mut base = [1.; 24];
    obs[23] = f64::NAN;
    mix(&obs, &mut base, &[25.; 24]);
    assert_eq!(base[23], 2.);
    assert_eq!(base[22], 1.);
    mix(&[f64::NAN; 24], &mut base, &[25.; 24]);
    assert_eq!(base, [25.; 24]);
}
