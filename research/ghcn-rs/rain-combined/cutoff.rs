// Supplemental reporting-window calibration. No access to held-out values.
include!("reader.rs");
use anyhow::bail;
include!("constraint.rs");
type Daily = BTreeMap<String, Vec<(usize, i32)>>;
fn load() -> Result<BTreeMap<String, Daily>> {
    let df = frame("offset-input.parquet")?;
    let mut by_id: BTreeMap<String, Daily> = BTreeMap::new();
    let source = df.column("source")?.str()?;
    let days = df.column("day_index")?.i32()?;
    let mm = df.column("tenths")?.i32()?;
    for i in 0..df.height() {
        by_id
            .entry(station(&df, i)?)
            .or_default()
            .entry(source.get(i).context("source")?.to_owned())
            .or_default()
            .push((
                usize::try_from(days.get(i).context("day")?)?,
                mm.get(i).context("PRCP")?,
            ));
    }
    Ok(by_id)
}
#[derive(Clone, Copy, Default)]
struct Stats {
    error: i64,
    informative: usize,
    matches: usize,
}
fn align(obs: &[f64], daily: &[(usize, i32)]) -> Option<i32> {
    let mut stats = [Stats::default(); 49];
    for &(day, mm) in daily {
        if day == 0 || (day + 2) * 24 > obs.len() {
            continue;
        }
        let triple = &obs[(day - 1) * 24..(day + 2) * 24];
        if triple.iter().any(|v| !v.is_finite()) {
            continue;
        }
        let mut cum = [0; 73];
        for (j, &v) in triple.iter().enumerate() {
            cum[j + 1] = cum[j] + (10. * v).round() as i32;
        }
        for (j, s) in stats.iter_mut().enumerate() {
            let total = cum[j + 24] - cum[j];
            let err = (total - mm).abs();
            s.error += i64::from(err);
            if total > 0 || mm > 0 {
                s.informative += 1;
                s.matches += usize::from(err * 10 <= 100.max(mm));
            }
        }
    }
    let (k, s) = stats
        .iter()
        .enumerate()
        .min_by_key(|(k, s)| (s.error, k.abs_diff(24), *k))?;
    (s.informative >= 30 && s.matches * 5 >= 4 * s.informative && s.error < stats[24].error)
        .then_some(k as i32 - 24)
}
fn run(r: &csv::StringRecord, all: &BTreeMap<String, Daily>, pool: &Pool) -> Result<String> {
    let id = &r[0];
    let lo = r[3].parse::<usize>()?;
    let x = frame(&format!("inputs/{id}.parquet"))?;
    let original = frame(&format!("out/{id}.parquet"))?;
    let obs: Vec<_> = x
        .column("observed")?
        .f64()?
        .iter()
        .map(|v| v.unwrap_or(f64::NAN))
        .collect();
    let mut path: Vec<_> = original.column("D5")?.f64()?.into_no_null_iter().collect();
    let mut extra = vec![0i32; obs.len()];
    let (mut sources, mut accepted, mut conflict, mut overlap) = (0, 0, 0, 0);
    if let Some(series) = all.get(id) {
        ensure!(
            original
                .column("route")?
                .i32()?
                .into_no_null_iter()
                .all(|v| v == 0)
        );
        let mut intervals = vec![];
        for daily in series.values() {
            if let Some(shift) = align(&obs, daily) {
                sources += 1;
                for &(day, mm) in daily {
                    let i = day as i32 * 24 + shift;
                    if i >= 0 && i as usize + 24 <= obs.len() {
                        intervals.push((i as usize, mm, shift));
                    }
                }
            }
        }
        if !intervals.is_empty() {
            intervals.sort_unstable();
            let grid = frame(&format!("grid/{id}.parquet"))?;
            let era: Vec<_> = grid
                .column("precipitation")?
                .f64()?
                .into_no_null_iter()
                .collect();
            let weather = pool.weather(id, lo, &era);
            for (j, &(i, mm, shift)) in intervals.iter().enumerate() {
                if (j > 0 && intervals[j - 1].0 + 24 > i)
                    || (j + 1 < intervals.len() && intervals[j + 1].0 < i + 24)
                {
                    overlap += 1;
                    continue;
                }
                let period = i..i + 24;
                let route = constrain(
                    &obs[period.clone()],
                    &mut path[period.clone()],
                    &weather[period.clone()],
                    f64::from(mm) / 10.,
                )?;
                if route > 0 {
                    accepted += 1;
                    extra[period].fill(shift);
                } else if route < 0 {
                    conflict += 1;
                }
            }
        }
    }
    write(
        &format!("shifted/{id}.parquet"),
        df!("hr"=>x.column("hr")?.i32()?.clone(),"S5"=>path,"extra"=>extra)?,
    )?;
    Ok(format!("{id},{sources},{accepted},{conflict},{overlap}"))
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
    println!("station,sources,used,conflict,overlap");
    for line in results {
        println!("{line}");
    }
    Ok(())
}
#[test]
fn visible_only() {
    let mut x = vec![0.; 24 * 160];
    let mut daily = vec![];
    for day in (2..156).step_by(4) {
        x[day * 24 - 1] = 5.;
        x[day * 24 + 23] = 1.;
        daily.push((day, 50));
    }
    assert_eq!(align(&x, &daily), Some(-1));
    for d in (2..156).step_by(4) {
        x[d * 24] = f64::NAN;
    }
    assert_eq!(align(&x, &daily), None);
}
