//! Apply I7's station peak estimator to SNOTEL Dsb sites with no published coefficient.
#[allow(dead_code)]
#[path = "ghcn-storm-rain/model.rs"]
mod model;
use anyhow::{Context, Result, ensure};
use chrono::{Months, NaiveDate};
use model::{K, N, SCALE, Storm, draw, multi_only, nearest, valid};
use polars_core::prelude::*;
use polars_io::prelude::*;
use rayon::prelude::*;
use std::{fs::File, ops::Range, path::Path};

const MONTHS: usize = 360;
const DONOR_EPOCH: i32 = 341880; // 2019-01-01 UTC in hours since 1980
fn frame(path: impl AsRef<Path>) -> Result<DataFrame> {
    let df = ParquetReader::new(File::open(path)?).finish()?;
    ensure!(df.columns().iter().all(|c| c.null_count() == 0));
    Ok(df)
}
fn list(df: &DataFrame, k: &str, i: usize) -> Result<Vec<i32>> {
    let v = df
        .column(k)?
        .list()?
        .get_as_series(i)
        .context("storm bins")?;
    ensure!(v.null_count() == 0);
    Ok(v.i32()?.into_no_null_iter().collect())
}
struct Library {
    events: Vec<Storm>,
    bins: Vec<Vec<i32>>,
    eligible: Vec<bool>,
}
fn training(root: &Path) -> Result<Library> {
    let mut events = Vec::new();
    let mut bins = Vec::new();
    let mut eligible = Vec::new();
    for r in csv::Reader::from_path(root.join("events.csv"))?.records() {
        let r = r?;
        let count = r[8].parse::<usize>()?;
        if count == 0 {
            continue;
        }
        let name = &r[0];
        let code = name.strip_prefix("US").context("USCRN")?.parse()?;
        ensure!(&r[1] == "by_year");
        let h = frame(root.join(format!("hourly/{name}.parquet")))?;
        let b = frame(root.join(format!("reference/{name}.parquet")))?;
        ensure!(h.height() == count && b.height() == count);
        for i in 0..count {
            let start = h.column("start_hour")?.i32()?.get(i).context("start")?;
            let depth = list(&h, "depth", i)?;
            let five = list(&b, "five", i)?;
            ensure!(
                b.column("start_hour")?.i32()?.get(i) == Some(start)
                    && five.len() == 12 * depth.len()
                    && five
                        .chunks_exact(12)
                        .map(|v| v.iter().sum::<i32>())
                        .eq(depth.iter().copied())
            );
            events.push(Storm::new(eligible.len(), code, start, depth));
            bins.push(five);
        }
        eligible.push(true);
    }
    ensure!(events.len() == 31818 && eligible.len() == 118);
    Ok(Library {
        events,
        bins,
        eligible,
    })
}

fn boundary(m: usize) -> i32 {
    let date = NaiveDate::from_ymd_opt(1996, 1, 1).unwrap() + Months::new(m as u32);
    (date - NaiveDate::from_ymd_opt(1980, 1, 1).unwrap()).num_hours() as i32
}
fn events(h: &[i32], temp: &[f64]) -> (Vec<Range<usize>>, Vec<bool>) {
    let mut accepted = vec![];
    let mut covered = vec![true; h.len()];
    let mut i = 0;
    while i < h.len() {
        if h[i] == 0 {
            i += 1;
            continue;
        }
        let start = i;
        let mut last = i;
        let mut warm = true;
        while i < h.len() && i <= last + 6 {
            if h[i] > 0 {
                last = i;
                warm &= temp[i] > 3. && temp.get(i + 1).is_some_and(|&x| x > 3.);
            }
            i += 1;
        }
        if warm && start >= 6 && last + 6 < h.len() {
            accepted.push(start - 6..last + 7);
        } else {
            for k in start..=last {
                if h[k] > 0 {
                    covered[k] = false;
                }
            }
        }
    }
    (accepted, covered)
}
fn quantile(mut v: [f64; N]) -> [f64; 3] {
    v.sort_unstable_by(f64::total_cmp);
    [5, 50, 95].map(|p| v[(N * p).div_ceil(100) - 1])
}
// A window crossing midnight belongs to the hour in which it starts.
fn peak(bins: &[i32], months: &[usize], j: usize, mx: &mut [[i32; N]]) {
    let mut sum = 0;
    for (i, &x) in bins.iter().enumerate() {
        sum += x;
        if i >= 6 {
            sum -= bins[i - 6];
        }
        if i >= 5 && sum > 0 {
            let m = months[(i - 5) / 12];
            if m < MONTHS {
                mx[m][j] = mx[m][j].max(sum);
            }
        }
    }
}
struct Site {
    station: String,
    sid: i32,
    start: i32,
    offset: i32,
    h: Vec<i32>,
    temp: Vec<f64>,
}
struct Output {
    selected: Vec<(String, i32, usize, i32, i32, i32)>,
    months: Vec<(String, usize, usize, f64, f64, f64, f64)>,
    factor: (String, usize, usize, usize, usize, f64, f64, f64),
}
fn estimate(s: &Site, lib: &Library) -> Result<Output> {
    let (storms, covered) = events(&s.h, &s.temp);
    let mut month = vec![MONTHS; s.h.len()];
    let mut maxima = vec![[0; N]; MONTHS];
    let mut selected = vec![];
    for m in 0..MONTHS {
        let (a, b) = (boundary(m), boundary(m + 1));
        if a < s.start || b >= s.start + s.h.len() as i32 {
            continue;
        }
        let (l, r) = ((a - s.start) as usize, (b - s.start) as usize);
        if covered[l..=r].contains(&false) {
            continue;
        }
        month[l..r].fill(m);
        selected.push((
            s.station.clone(),
            s.sid,
            m,
            a,
            b,
            *s.h[l..r].iter().max().unwrap(),
        ));
    }
    let code = 1_000_000
        + s.station
            .split(':')
            .next()
            .context("triplet")?
            .parse::<u64>()?;
    let mut draws = 0;
    for range in storms {
        if month[range.clone()].iter().all(|&m| m == MONTHS) {
            continue;
        }
        let start = s.start + range.start as i32 - s.offset;
        let mut q = Storm::new(0, code, start, s.h[range.clone()].to_vec());
        // Keep the nonnegative 1980 UTC key. Shift only the storm exclusion clock.
        q.span = q.span.start - DONOR_EPOCH..q.span.end - DONOR_EPOCH;
        let ids = nearest(&q, &lib.events, &lib.eligible);
        ensure!(ids.len() == K && ids.iter().all(|&k| q.compatible(&lib.events[k as usize])));
        let mut bins = vec![0; q.h.len() * 12];
        for j in 0..N {
            let d = ids[draw(q.key, j)] as usize;
            multi_only(&q, &lib.events[d], &lib.bins[d], &mut bins);
            ensure!(valid(&q, &bins), "hourly precipitation conservation");
            peak(&bins, &month[range.clone()], j, &mut maxima);
        }
        draws += 1;
    }
    let mut months = vec![];
    let mut sums = [0.; N];
    let (mut base, mut corrected) = (0., 0.);
    for k in 0..12 {
        let group: Vec<_> = selected.iter().filter(|row| row.2 % 12 == k).collect();
        if group.is_empty() {
            continue;
        }
        let n = group.len() as f64;
        let hourly = group.iter().map(|r| f64::from(r.5)).sum::<f64>() / 100.;
        let rates = std::array::from_fn(|j| {
            let sum = group.iter().map(|r| f64::from(maxima[r.2][j])).sum::<f64>()
                / (50. * f64::from(SCALE));
            sums[j] += sum;
            sum / n
        });
        let [lo, mid, hi] = quantile(rates);
        ensure!(lo + 1e-8 >= hourly / n);
        base += hourly;
        corrected += n * mid;
        months.push((
            s.station.clone(),
            k + 1,
            group.len(),
            hourly / n,
            lo,
            mid,
            hi,
        ));
    }
    ensure!(base > 0. && corrected.is_finite() && draws > 0);
    let [lo, _, hi] = quantile(sums.map(|x| x / base));
    let factor = (
        s.station.clone(),
        selected.len(),
        selected.iter().filter(|r| r.5 > 0).count(),
        months.len(),
        draws,
        corrected / base,
        lo,
        hi,
    );
    Ok(Output {
        selected,
        months,
        factor,
    })
}
fn main() -> Result<()> {
    let lib = training(Path::new("stage"))?;
    let df = frame("hours.parquet")?;
    let ints =
        |k: &str| -> Result<Vec<i32>> { Ok(df.column(k)?.i32()?.into_no_null_iter().collect()) };
    let sid = ints("sid")?;
    let times = ints("t")?;
    let hours = ints("ticks")?;
    let temp: Vec<_> = df.column("temp_c")?.f64()?.into_no_null_iter().collect();
    let mut sites = vec![];
    let mut i = 0;
    for r in csv::Reader::from_path("inputs.csv")?.records() {
        let r = r?;
        let (id, a, b) = (
            r[1].parse::<i32>()?,
            r[2].parse::<i32>()?,
            r[3].parse::<i32>()?,
        );
        let j = i + (b - a) as usize;
        ensure!(sid[i..j].iter().all(|v| *v == id) && times[i..j].iter().copied().eq(a..b));
        sites.push(Site {
            station: r[0].to_owned(),
            sid: id,
            start: a,
            offset: r[4].parse()?,
            h: hours[i..j].to_vec(),
            temp: temp[i..j].to_vec(),
        });
        i = j;
    }
    ensure!(i == df.height() && sites.len() == 139);
    let out = sites
        .par_iter()
        .map(|s| estimate(s, &lib))
        .collect::<Result<Vec<_>>>()?;
    let mut a = csv::Writer::from_path("mask.csv")?;
    let mut b = csv::Writer::from_path("months.csv")?;
    let mut c = csv::Writer::from_path("factors.csv")?;
    a.write_record(["station", "sid", "m", "a", "b", "peak"])?;
    b.write_record([
        "station",
        "month",
        "eligible",
        "hourly_mm_h",
        "p05_mm_h",
        "median_mm_h",
        "p95_mm_h",
    ])?;
    c.write_record([
        "station",
        "eligible",
        "wet",
        "calendar_months",
        "storms",
        "factor",
        "member_p05",
        "member_p95",
    ])?;
    for item in out {
        for r in item.selected {
            a.serialize(r)?;
        }
        for r in item.months {
            b.serialize(r)?;
        }
        c.serialize(item.factor)?;
    }
    a.flush()?;
    b.flush()?;
    c.flush()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn margins_and_phase() {
        let mut x = [0; 28];
        x[6] = 1;
        x[12] = 2;
        x[19] = 3;
        let mut t = [4.; 28];
        assert_eq!(events(&x, &t).0, [0..19, 13..26]);
        t[13] = 3.;
        let (ranges, mask) = events(&x, &t);
        assert_eq!(ranges.len(), 1);
        assert!(!mask[6] && !mask[12] && mask[19]);
        assert!(!events(&x[..25], &[5.; 25]).1[19]);
    }
    #[test]
    fn crossing_and_leap() {
        assert_eq!(boundary(1 + 28 * 12 + 1) - boundary(1 + 28 * 12), 29 * 24);
        assert_eq!(boundary(360), 403248);
        assert_eq!(boundary(23 * 12), DONOR_EPOCH);
        let mut x = [0; 24];
        x[11] = 3;
        x[12] = 4;
        let mut mx = vec![[0; N]; 2];
        peak(&x, &[0, 1], 0, &mut mx);
        assert_eq!((mx[0][0], mx[1][0]), (7, 4));
    }
}
