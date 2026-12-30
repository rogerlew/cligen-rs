fn main() -> Result<()> {
    ensure!(
        jan(2026) - jan(1996) == 10958 && jan(2001) - jan(2000) == 366 && jan(2026) * 24 == END
    );
    let rows = csv::Reader::from_path("prior/bounds.csv")?
        .records()
        .collect::<csv::Result<Vec<_>>>()?;
    ensure!(rows.len() == 1879);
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
            let mut lines = Vec::new();
            for (i, w) in counts.windows(5).enumerate() {
                let year = 1996 + i as i32;
                if jan(year) < from || jan(year + 5) > to {
                    continue;
                }
                let a = jan(year) * 24 + zone;
                let b = jan(year + 5) * 24 + zone;
                let nd = w.iter().map(|x| x.0).sum::<usize>();
                let nh = w.iter().map(|x| x.1).sum::<usize>();
                lines.push(format!(
                    "{id},{},{},{a},{b},{nd},{nh},{},{},{year}",
                    &id[..3],
                    &r[2],
                    &r[5],
                    &r[6]
                ));
            }
            Ok(lines.join("\n"))
        })
        .collect::<Result<_>>()?;
    println!("station,cohort,offset_hours,lo,hi,complete_days,accepted,y,x,first_year");
    for line in lines {
        if !line.is_empty() {
            println!("{line}");
        }
    }
    Ok(())
}
