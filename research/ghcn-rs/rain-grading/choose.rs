// Compile with the authenticated gap-mask reader from the eligibility audit.
use chrono::NaiveDate;
fn jan(y: i32) -> usize {
    let first = |n| NaiveDate::from_ymd_opt(n, 1, 1).unwrap();
    (first(y) - first(1980)).num_days() as usize
}
fn main() -> Result<()> {
    ensure!(
        jan(2026) - jan(1996) == 10958 && jan(2001) - jan(2000) == 366 && jan(2026) * 24 == END
    );
    let rows = csv::Reader::from_path("bounds.csv")?
        .records()
        .collect::<csv::Result<Vec<_>>>()?;
    ensure!(rows.len() == 1077);
    let lines: Vec<_> = rows
        .par_iter()
        .map(|r| -> Result<String> {
            let id = &r[0];
            let zone: usize = r[2].parse::<i32>()?.unsigned_abs() as usize;
            let (mask, _) = load(&Path::new("screen").join(id), id)?;
            let r0 = r[3].parse::<usize>()?..r[4].parse::<usize>()?;
            let rain = trim(&mask, r0, 2).context("no accepted rain")?;
            let from = (rain.start - zone).div_ceil(24);
            let to = (rain.end - zone) / 24;
            let mut counts = [(0usize, 0usize); 30];
            for (y, bucket) in counts.iter_mut().enumerate() {
                for d in jan(1996 + y as i32).max(from)..jan(1997 + y as i32).min(to) {
                    let a = d * 24 + zone;
                    let n = mask[a..a + 24].iter().filter(|&&x| x & 2 != 0).count();
                    bucket.0 += usize::from(n == 24);
                    bucket.1 += n;
                }
            }
            let (nd, nh, y) = counts
                .windows(5)
                .enumerate()
                .map(|(i, w)| {
                    (
                        w.iter().map(|x| x.0).sum::<usize>(),
                        w.iter().map(|x| x.1).sum::<usize>(),
                        1996 + i as i32,
                    )
                })
                .max()
                .unwrap();
            let a = from.max(jan(y)) * 24 + zone;
            let b = to.min(jan(y + 5)) * 24 + zone;
            ensure!(a < b && nh > 0, "no valid dates {id}");
            Ok(format!(
                "{id},{},{},{a},{b},{nd},{nh},{},{}",
                &r[1], &r[2], &r[5], &r[6]
            ))
        })
        .collect::<Result<_>>()?;
    println!("station,cohort,offset_hours,lo,hi,complete_days,accepted,y,x");
    for l in lines {
        println!("{l}");
    }
    Ok(())
}
