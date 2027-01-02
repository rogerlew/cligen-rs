// Retrospective correction on the bounded weather axis. The v3 gauge input
// remains a separate column. No dates or station IDs enter these decisions.
use anyhow::{Result, ensure};
use polars_core::prelude::*;
use polars_io::prelude::*;
use rayon::prelude::*;
use std::{collections::BTreeMap, fs::File};

fn frame(path: &str) -> Result<DataFrame> {
    Ok(ParquetReader::new(File::open(path)?)
        .read_parallel(ParallelStrategy::None)
        .finish()?)
}
fn length(end: i32) -> usize {
    if end % 6 == 0 { 6 } else { 3 }
}
fn corroborate(lo: i32, p: &[i32], block: &[i32], flags: &[i32]) -> Vec<bool> {
    let mut ok = vec![false; p.len()];
    for (j, &b) in block.iter().enumerate() {
        let n = length(lo + j as i32 + 1);
        if b <= 0 || b > 5000 || j + 1 < n {
            continue;
        }
        let r = j + 1 - n..j + 1;
        if r.clone().any(|i| flags[i] & 9 != 0 || p[i] == -2) {
            continue;
        }
        let total: i32 = r.clone().map(|i| p[i].max(0)).sum();
        if (total - b).abs() <= 3 {
            ok[r].fill(true);
        }
    }
    ok
}
fn reject_zero(i: usize, f: &[i32]) -> i32 {
    if f[i] & 1 != 0 {
        return 4;
    }
    if f[i] & 8 != 0 {
        return 6;
    }
    // PWINO describes identification. Require lost pressure or missing wind during maintenance, a sustained
    // identifier outage and a failed accumulation in the surrounding reports.
    if f[i] & 18 == 18 {
        let area = &f[i.saturating_sub(12)..(i + 13).min(f.len())];
        if area.iter().filter(|x| **x & 18 == 18).count() >= 3 && area.iter().any(|x| x & 4 != 0) {
            return 5;
        }
    }
    0
}
fn run(
    id: &str,
    lo: i32,
    hi: i32,
    offset: i32,
    ex: &[(i32, f64)],
    days: &BTreeMap<i32, i32>,
) -> Result<()> {
    let old = frame(&format!("weather/obs/{id}.parquet"))?;
    let raw = frame(&format!("extract/{id}.parquet"))?;
    let col = |k: &str| -> Result<&[i32]> { Ok(raw.column(k)?.i32()?.cont_slice()?) };
    let times = col("hr")?;
    ensure!(
        times.iter().copied().eq(lo..hi) && old.column("hr")?.i32()?.iter().eq((lo..hi).map(Some))
    );
    let f = col("flags")?;
    let ending = col("ending")?;
    let kind = col("kind")?;
    let p = col("raw_p")?;
    let edited = col("edited")?;
    let block = col("block")?;
    let n = times.len();
    let checked = corroborate(lo, p, block, f);
    let mut obs: Vec<_> = old.column("precipitation")?.f64()?.iter().collect();
    let mut change = vec![0i32; n];
    let mut forbidden = vec![false; n];
    for &(t, x) in ex {
        let i = (t - lo) as usize;
        ensure!(obs[i] == Some(x));
        obs[i] = None;
        change[i] = 7;
        let a = i.saturating_sub(((t + offset) % 24) as usize);
        forbidden[a..(a + 24).min(n)].fill(true);
    }
    let mut count = vec![0i32; n + 1];
    for i in 0..n {
        count[i + 1] = count[i] + i32::from(ending[i] >= 0);
    }
    let mut limits = vec![-1i32; n];
    for i in 0..n {
        let end = times[i] + 1;
        let day = days.get(&((times[i] + offset) / 24)).copied().unwrap_or(-1);
        // Rain began during maintenance just after explicit loss of gauge.
        if f[i] & 1 == 0
            && i > 0
            && f[i - 1] & 1 != 0
            && f[i] & 64 != 0
            && p[i] == -1
            && obs[i] == Some(0.)
        {
            obs[i] = None;
            change[i] = 5;
            continue;
        }
        let unavailable = reject_zero(i, f);
        if unavailable > 0 && p[i] <= 0 {
            if obs[i] == Some(0.) {
                obs[i] = None;
                change[i] = unavailable;
            }
            continue;
        }
        // Frozen exclusion dates cannot contribute new amounts, but an
        // explicit outage still invalidates a retained zero.
        if forbidden[i] {
            continue;
        }
        let supported = |v: i32| {
            v >= 0 && !matches!(v, 1524 | 2032 | 2286) && (v < 750 || (v <= day + 5 && checked[i]))
        };
        // Avoid duplicate estimates and reject conflicting or isolated stamps.
        let regular = count[(i + 25).min(n)] - count[i.saturating_sub(24)] >= 4;
        if obs[i].is_none()
            && regular
            && kind[i] != 0
            && supported(ending[i])
            && (day != -2 || ending[i] == 0)
            && (p[i] == -1 || (p[i] >= 0 && (p[i] - ending[i]).abs() <= 1))
            && (ending[i] > 0 || f[i] & 2 == 0)
        {
            obs[i] = Some(ending[i] as f64 / 10.);
            change[i] = 1;
        }
        // P denotes a validator replacement. Restore a raw hourly group only
        // with agreement of an accumulation or the edited positive amount.
        if edited[i] > 0
            && day > 0
            && p[i] <= 4 * edited[i]
            && (p[i] - edited[i]).abs() <= 100
            && p[i] > 0
            && supported(p[i])
            && (checked[i] || p[i] == edited[i])
            && (obs[i].is_none() || (checked[i] && obs[i].is_some_and(|x| x < p[i] as f64 / 10.)))
        {
            change[i] = if obs[i].is_none() { 2 } else { 3 };
            obs[i] = Some(p[i] as f64 / 10.);
        }
        if block[i] >= 0 && end % 3 == 0 && block[i] <= 5000 && f[i] & 13 == 0 {
            let l = length(end);
            if i + 1 >= l
                && !(i + 1 - l..=i).any(|j| {
                    forbidden[j] || f[j] & 9 != 0 || (f[j] & 32 != 0 && !matches!(change[j], 2 | 3))
                })
            {
                limits[i] = block[i];
            }
        }
    }
    // A six-group can repeat the same malfunctioning gauge. An edited report
    // requires a positive validator amount AND room in the daily budget.
    // Roll back the entire set, avoiding a preference for early hours.
    let mut a = 0;
    while a < n {
        let d = (times[a] + offset) / 24;
        let b = (a + 24 - ((times[a] + offset) % 24) as usize).min(n);
        if let Some(&budget) = days.get(&d)
            && change[a..b].iter().any(|c| matches!(c, 1..=3))
        {
            let used = obs[a..b].iter().flatten().sum::<f64>();
            let sum = (used * 10.).round() as i32;
            let excessive = budget >= 0 && sum > budget + if budget == 0 { 0 } else { 5 };
            let deficit = budget >= 0 && budget - sum > (budget / 10).max(10);
            if excessive || deficit {
                for i in a..b {
                    if (excessive && matches!(change[i], 1..=3) && obs[i] != Some(0.))
                        || (deficit && change[i] == 1 && ending[i] == 0 && p[i] != 0)
                    {
                        obs[i] = old.column("precipitation")?.f64()?.get(i);
                        change[i] = 0;
                        limits[i..(i + 6).min(n)].fill(-1);
                    }
                }
            }
        }
        a = b;
    }
    let mut df = df!("station"=>vec![id;n],"hr"=>times,"precipitation"=>obs,"change"=>change,"block"=>limits)?;
    ParquetWriter::new(File::create(format!("ingested/{id}.parquet"))?)
        .set_parallel(false)
        .finish(&mut df)?;
    Ok(())
}
fn main() -> Result<()> {
    let mut bad = BTreeMap::<String, Vec<(i32, f64)>>::new();
    for row in csv::Reader::from_path("excluded.csv")?.records() {
        let r = row?;
        bad.entry(r[0].to_owned())
            .or_default()
            .push((r[1].parse()?, r[2].parse()?));
    }
    let daily = frame("budgets.parquet")?;
    let ids = daily.column("station")?.str()?;
    let mut dates = BTreeMap::new();
    for i in 0..daily.height() {
        dates.insert(ids.get(i).unwrap(), i);
    }
    let sites = csv::Reader::from_path("sites.csv")?
        .records()
        .collect::<csv::Result<Vec<_>>>()?;
    sites.par_iter().try_for_each(|s| {
        let id = &s[0];
        let Some(&j) = dates.get(id) else {
            return run(
                id,
                s[1].parse()?,
                s[2].parse()?,
                s[3].parse()?,
                bad.get(id).map_or(&[], Vec::as_slice),
                &BTreeMap::new(),
            );
        };
        let list = |k: &str| {
            daily
                .column(k)
                .unwrap()
                .list()
                .unwrap()
                .get_as_series(j)
                .unwrap()
        };
        let days = list("days");
        let rain = list("mm10");
        let d = days
            .i32()?
            .into_no_null_iter()
            .zip(rain.i32()?.into_no_null_iter())
            .collect();
        run(
            id,
            s[1].parse()?,
            s[2].parse()?,
            s[3].parse()?,
            bad.get(id).map_or(&[], Vec::as_slice),
            &d,
        )
    })
}
#[test]
fn missing_instrument() {
    assert_eq!(reject_zero(0, &[1]), 4);
    assert_eq!(reject_zero(0, &[8]), 6);
    assert_eq!(reject_zero(0, &[2, 2, 2]), 0);
    assert_eq!(reject_zero(1, &[22, 18, 18]), 5);
}
#[test]
fn nested() {
    assert_eq!(
        corroborate(
            6,
            &[0, 0, 0, 356, 25, 0],
            &[-1, -1, 0, -1, -1, 381],
            &[0; 6]
        ),
        vec![true; 6]
    );
    assert!(
        !corroborate(
            6,
            &[0, 0, 0, 356, 25, 0],
            &[-1, -1, 0, -1, -1, 481],
            &[0; 6]
        )[4]
    );
}
