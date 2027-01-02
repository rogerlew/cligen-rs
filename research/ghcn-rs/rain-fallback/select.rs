// Calendar-only selection. Intersect each proposed window with the unused
// support on one side of the development period. Never bridge a gap.
use chrono::NaiveDate;
fn jan(year: i32) -> usize {
    let date = |y| NaiveDate::from_ymd_opt(y, 1, 1).unwrap();
    (date(year) - date(1980)).num_days() as usize
}
fn choose(
    mask: &[u8],
    support: Span,
    used: Span,
    zone: usize,
) -> Option<(usize, usize, usize, usize)> {
    let mut best = None;
    for unused in [support.start..used.start, used.end..support.end] {
        if unused.is_empty() {
            continue;
        }
        let Some(active) = trim(mask, unused, 2) else {
            continue;
        };
        let start = (active.start - zone).div_ceil(24);
        let stop = (active.end - zone) / 24;
        let mut prefix = vec![(0, 0)];
        for d in start..stop {
            let a = d * 24 + zone;
            let n = mask[a..a + 24].iter().filter(|&&x| x & 2 != 0).count();
            let &(complete, hours) = prefix.last().unwrap();
            prefix.push((complete + usize::from(n == 24), hours + n));
        }
        for year in 1996..=2021 {
            let from = start.max(jan(year));
            let to = stop.min(jan(year + 5));
            if from >= to {
                continue;
            }
            let (n, h) = prefix[from - start];
            let (nd, nh) = prefix[to - start];
            if nh > h {
                best = best.max(Some((nd - n, nh - h, to * 24 + zone, from * 24 + zone)));
            }
        }
    }
    best
}
fn main() -> Result<()> {
    ensure!(jan(2026) == END / 24 && jan(2026) - jan(1996) == 10958);
    let rows = csv::Reader::from_path("combined.csv")?
        .records()
        .collect::<csv::Result<Vec<_>>>()?;
    ensure!(rows.len() == 1077);
    let lines: Vec<_> = rows
        .par_iter()
        .map(|r| -> Result<String> {
            let id = &r[0];
            let zone = r[2].parse::<i32>()?.unsigned_abs() as usize;
            let (mask, _) = load(&Path::new("screen").join(id), id)?;
            let support = r[3].parse()?..r[4].parse()?;
            let used = r[7].parse()?..r[8].parse()?;
            if let Some((nd, nh, b, a)) = choose(&mask, support, used.clone(), zone) {
                ensure!(a >= used.end || b <= used.start);
                Ok(format!(
                    "{id},{},{},{a},{b},{nd},{nh},{},{}\n",
                    &r[1], &r[2], &r[5], &r[6]
                ))
            } else {
                Ok(String::new())
            }
        })
        .collect::<Result<_>>()?;
    println!("station,cohort,offset_hours,lo,hi,complete_days,accepted,y,x");
    for l in lines {
        print!("{l}");
    }
    Ok(())
}
#[test]
fn sides() {
    let mut x = vec![2; END];
    assert_eq!(jan(2001) - jan(2000), 366);
    let a = jan(2000) * 24 + 6;
    let b = jan(2001) * 24 + 6;
    x[a - 48..a].fill(0);
    assert_eq!(
        choose(&x, a - 48..b + 24, a..b, 6),
        Some((1, 24, b + 24, b))
    );
    assert_eq!(choose(&x, a - 48..b, a..b, 6), None);
}
