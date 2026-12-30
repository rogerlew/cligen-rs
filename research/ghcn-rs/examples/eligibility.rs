//! Descriptive mask audit. Never reads hourly magnitudes or holdout answers.
use anyhow::{Context, Result, ensure};
use polars_io::prelude::*;
use rayon::prelude::*;
use std::{collections::BTreeMap, fs, ops::Range, path::Path};
const END: usize = 403248;
const START: usize = 140256;
const MIN: usize = 87660;
type Span = Range<usize>;

fn trim(mask: &[u8], r: Span, bit: u8) -> Option<Span> {
    let slice = &mask[r.clone()];
    let first = slice.iter().position(|x| x & bit == bit)?;
    let last = slice.iter().rposition(|x| x & bit == bit)?;
    Some(r.start + first..r.start + last + 1)
}

// Both clocks use half-open intervals. The daily minimum rounds up.
fn segments(mask: &[u8], r: Span, bit: u8, slots: usize, split: bool) -> Vec<Span> {
    let mut result = Vec::new();
    let Some(r) = trim(mask, r, bit) else {
        return result;
    };
    let (mut a, mut missed, mut long, mut max) = (r.start, 0, 0, 0);
    let keep = |a: usize, b: usize, missed: usize, long: usize, max: usize| {
        let span = b - a;
        let valid = span - missed;
        valid >= (MIN * slots).div_ceil(24)
            && 10 * valid >= 9 * span
            && max <= 90 * slots
            && long * 20 <= span
    };
    let mut i = a;
    while i < r.end {
        if mask[i] & bit == bit {
            i += 1;
            continue;
        }
        let b = i;
        while mask[i] & bit != bit {
            i += 1
        }
        let n = i - b;
        if split && n > 90 * slots {
            if keep(a, b, missed, long, max) {
                result.push(a..b);
            }
            (a, missed, long, max) = (i, 0, 0, 0);
        } else {
            missed += n;
            max = max.max(n);
            if n >= 30 * slots {
                long += n;
            }
        }
    }
    if keep(a, r.end, missed, long, max) {
        result.push(a..r.end);
    }
    result
}

#[derive(Default)]
struct Joint {
    span: usize,
    checked: usize,
    both: usize,
    start: usize,
}

fn joint(mask: &[u8], temp: &[Span], rain: &[Span]) -> Joint {
    let mut best = Joint::default();
    for t in temp {
        for p in rain {
            let overlap = t.start.max(p.start)..t.end.min(p.end);
            best.span = best.span.max(overlap.len());
            if overlap.len() < MIN {
                continue;
            }
            let Some(r) = trim(mask, overlap, 3) else {
                continue;
            };
            if r.len() < MIN
                || [1, 2]
                    .iter()
                    .any(|bit| segments(mask, r.clone(), *bit, 24, false).is_empty())
            {
                continue;
            }
            let both = mask[r.clone()].iter().filter(|&&x| x == 3).count();
            if (both, r.len()) > (best.both, best.checked) {
                best.checked = r.len();
                best.both = both;
                best.start = r.start;
            }
        }
    }
    best
}

// Only complete nominal UTC dates inside temperature support. Test whether
// a daily segment qualifies and recheck temperature within those dates.
fn daily_overlap(mask: &[u8], temp: &[Span], daily: &[u8], split: bool) -> (usize, usize, usize) {
    let mut best = (0, 0, 0);
    for t in temp {
        let days = t.start.div_ceil(24)..t.end / 24;
        for d in segments(daily, days, 1, 1, split) {
            let hours = d.start * 24..d.end * 24;
            if !segments(mask, hours, 1, 24, false).is_empty() {
                let valid = daily[d.clone()].iter().filter(|&&v| v == 1).count();
                best = best.max((valid, d.len(), d.start));
            }
        }
    }
    best
}

fn load(dir: &Path, id: &str) -> Result<(Vec<u8>, [usize; 2])> {
    let mut mask = vec![0u8; END];
    let mut expected = [0usize; 2];
    for row in csv::ReaderBuilder::new()
        .has_headers(false)
        .from_path(dir.join("quality.csv"))?
        .records()
    {
        let row = row?;
        ensure!(&row[0] == id);
        let k = match &row[1] {
            "temperature" => 0,
            "precipitation" => 1,
            _ => continue,
        };
        let a = row[2].parse::<usize>()?;
        let b = row[3].parse::<usize>()?;
        ensure!(a <= b && b < END && expected[k] == 0);
        expected[k] = row[5].parse()?;
        for slot in &mut mask[a..=b] {
            *slot |= 1 << k;
        }
    }
    let gaps = dir.join("gaps.parquet");
    if gaps.exists() {
        let df = ParquetReader::new(fs::File::open(gaps)?)
            .read_parallel(ParallelStrategy::None)
            .finish()?;
        let ints = |name: &str| df.column(name)?.i32();
        let (ks, starts, widths) = (ints("k")?, ints("a")?, ints("n")?);
        for i in 0..df.height() {
            let k = ks.get(i).context("missing element")?;
            ensure!((0..6).contains(&k));
            if k > 1 {
                continue;
            }
            let a = usize::try_from(starts.get(i).context("missing gap start")?)?;
            let n = usize::try_from(widths.get(i).context("missing gap duration")?)?;
            ensure!(n > 0 && a + n <= END);
            for slot in &mut mask[a..a + n] {
                *slot &= !(1 << k);
            }
        }
    }
    for (k, n) in expected.iter().enumerate() {
        ensure!(
            mask.iter().filter(|&&x| x & (1 << k) != 0).count() == *n,
            "{id} count mismatch"
        );
    }
    Ok((mask, expected))
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().collect();
    ensure!(
        (3..=4).contains(&args.len()),
        "supply screen directory, daily masks and optional Z slots"
    );
    let mut daily = BTreeMap::new();
    for r in csv::Reader::from_path(&args[2])?.records() {
        let r = r?;
        let first = r[1].parse::<usize>()?;
        let data = r[3].as_bytes();
        ensure!(
            data.iter().all(|&x| matches!(x, b'0' | b'1'))
                && data.iter().filter(|&&x| x == b'1').count() == r[2].parse()?
        );
        let mut d = vec![0; END / 24];
        for (x, c) in d[first..first + data.len()].iter_mut().zip(data) {
            *x = c - b'0';
        }
        ensure!(daily.insert(r[0].to_string(), d).is_none());
    }
    let mut zeros = BTreeMap::<String, Vec<usize>>::new();
    if let Some(file) = args.get(3) {
        for row in csv::Reader::from_path(file)?.records() {
            let row = row?;
            let slot = row[1].parse::<usize>()?;
            ensure!((START..END).contains(&slot));
            zeros.entry(row[0].to_string()).or_default().push(slot);
        }
    }
    let mut dirs = fs::read_dir(Path::new(&args[1]))?.collect::<std::io::Result<Vec<_>>>()?;
    dirs.retain(|x| x.file_name().to_string_lossy().starts_with("US"));
    dirs.sort_by_key(|x| x.file_name());
    ensure!(dirs.len() == 5543);
    let rows: Vec<_> = dirs
        .par_iter()
        .map(|dir| -> Result<_> {
            let id = dir.file_name().into_string().unwrap();
            let (mask, counts) = load(&dir.path(), &id)?;
            let mut lines = String::new();
            for (year, start) in [(1980, 0), (1996, START)] {
                for split in [false, true] {
                    let t = segments(&mask, start..END, 1, 24, split);
                    let p = segments(&mask, start..END, 2, 24, split);
                    let j = joint(&mask, &t, &p);
                    let (valid, days, first) = daily
                        .get(&id)
                        .map_or((0, 0, 0), |d| daily_overlap(&mask, &t, d, split));
                    let direct = mask[first*24..(first+days)*24].iter().filter(|&&x|x&2!=0).count();
                    let mut extra=0;
                    let mut paired_z=j.both;
                    if year==1996 && split && let Some(slots)=zeros.get(&id) {
                        let mut scenario=mask.clone();
                        for &i in slots {
                            if scenario[i]&2==0 {extra+=1;scenario[i]|=2;}
                        }
                        let rain=segments(&scenario,start..END,2,24,true);
                        paired_z=joint(&scenario,&t,&rain).both;
                    }
                    lines += &format!(
                        "{id},{year},{split},{},{},{},{},{},{},{},{},{},{first},{direct},{extra},{paired_z}\n",
                        t.len(),
                        p.len(),
                        j.span,
                        j.start,
                        j.checked,
                        j.both,
                        daily.contains_key(&id),
                        valid,
                        days
                    );
                }
            }
            Ok((counts, lines))
        })
        .collect::<Result<_>>()?;
    for (k, expected) in [675986130, 416124070].into_iter().enumerate() {
        ensure!(rows.iter().map(|(counts, _)| counts[k]).sum::<usize>() == expected);
    }
    println!(
        "station,yr,split,temp_segments,rain_segments,overlap_hours,checked_start,checked_hours,paired_hours,daily_id,daily_valid,daily_span,daily_first,direct_hours,extra_z,paired_scenario"
    );
    for (_, line) in rows {
        print!("{line}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;
    #[test]
    fn clock_and_edges() {
        let hour = |y, m, d| {
            (NaiveDate::from_ymd_opt(y, m, d).unwrap()
                - NaiveDate::from_ymd_opt(1980, 1, 1).unwrap())
            .num_days() as usize
                * 24
        };
        assert_eq!(hour(1996, 1, 1), START);
        assert_eq!(hour(2026, 1, 1), END);
        assert_eq!(hour(2000, 3, 1) - hour(2000, 2, 28), 48);
        let mut mask = vec![3; END];
        mask[START - 1..START + 2].fill(0);
        mask[END - 2..].fill(0);
        assert_eq!(
            segments(&mask, START..END, 1, 24, true),
            vec![START + 2..END - 2]
        );
    }
    #[test]
    fn thresholds() {
        let mut m = vec![3; 2 * MIN + 2161];
        m[MIN..MIN + 2160].fill(0);
        assert_eq!(segments(&m, 0..m.len(), 1, 24, true).len(), 1);
        m[MIN + 2160] = 0;
        assert_eq!(segments(&m, 0..m.len(), 1, 24, true).len(), 2);
        assert!(segments(&m, 0..m.len(), 1, 24, false).is_empty());
        let mut d = vec![1; 4200];
        for i in 1..=8 {
            d[i * 100..i * 100 + 30].fill(0);
        }
        assert!(segments(&d, 0..4200, 1, 1, true).is_empty());
        d[100] = 1;
        assert_eq!(segments(&d, 0..4200, 1, 1, true).len(), 1);
    }
    #[test]
    fn daily_support() {
        let mut d = vec![1; 3655];
        let m = vec![1; d.len() * 24];
        let t = std::iter::once(1..m.len() - 1).collect::<Vec<_>>();
        assert_eq!(daily_overlap(&m, &t, &d, true), (3653, 3653, 1));
        d[8] = 0;
        assert_eq!(daily_overlap(&m, &t, &d, true), (0, 0, 0));
    }

    #[test]
    fn shared_span_is_not_shared_data() {
        let mut m = vec![3; MIN + 1];
        m[1] = 1;
        m[2] = 2;
        let screen = |b| segments(&m, 0..m.len(), b, 24, false);
        let j = joint(&m, &screen(1), &screen(2));
        assert_eq!((j.span, j.checked, j.both), (MIN + 1, MIN + 1, MIN - 1));
        assert_eq!(joint(&m, &[0..MIN], &[MIN..MIN + 1]).span, 0);
    }
}
