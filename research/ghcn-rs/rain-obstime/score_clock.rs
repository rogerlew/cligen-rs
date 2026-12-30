// Only the scorer opens the withheld keys. Reuse the combined Block and date scorer.
include!("blocks.rs");
fn score(s: &csv::StringRecord) -> Result<String> {
    let id = &s[0];
    let a = s[3].parse::<i32>()?;
    let b = s[4].parse::<i32>()?;
    let x = input("prior/inputs", id, a, b)?;
    let key = input("prior/keys", id, a, b)?;
    let out = input("prior/out", id, a, b)?;
    let timed = input("timed", id, a, b)?;
    let soft = input("soft", id, a, b)?;
    let mask = x.column("gap")?.i32()?;
    let obs = x.column("observed")?.f64()?;
    let truth = key.column("truth")?.f64()?;
    let d5 = out.column("D5")?.f64()?;
    let status = timed.column("status")?.i32()?;
    let mut y = vec![];
    let mut natural = [0usize; 3];
    let mut ranges = vec![];
    let mut end = 0;
    for i in 0..x.height() {
        let n = usize::try_from(mask.get(i).context("gap")?)?;
        ensure!(if n == 0 {
            truth.get(i).is_none()
        } else {
            obs.get(i).is_none()
        });
        if i >= end && n > 0 {
            end = i + n;
            ensure!(
                matches!(n, 1 | 6 | 12 | 24)
                    && end <= x.height()
                    && (i..end).all(|j| mask.get(j) == Some(n as i32))
            );
            ranges.push(i..end);
        }
        let z = obs.get(i).or_else(|| truth.get(i));
        ensure!(z.is_none_or(|v| v.is_finite() && v >= 0.));
        y.push(z.unwrap_or(f64::NAN));
        let q = status.get(i).context("status")?;
        ensure!((-2..=2).contains(&q));
        if z.is_none() {
            natural[0] += 1;
            natural[1] += usize::from(q > 0);
            natural[2] += usize::from(q == 2);
        }
    }
    let mut rows = vec![];
    for (model, level) in [("O5", 1), ("O6", 2), ("O7", 1)] {
        let pred = if model == "O7" { &soft } else { &timed }
            .column(model)?
            .f64()?;
        ensure!(pred.null_count() == 0);
        let p: Vec<_> = pred.into_no_null_iter().collect();
        for (i, &v) in p.iter().enumerate() {
            ensure!(v.is_finite() && v >= 0. && obs.get(i).is_none_or(|z| z == v));
            if status.get(i).unwrap() < level {
                ensure!(Some(v) == d5.get(i));
            }
        }
        for span in &ranges {
            let mut r = Block {
                start: a + span.start as i32,
                model,
                gap: span.len() as i32,
                ..Default::default()
            };
            for j in span.clone() {
                if !y[j].is_finite() {
                    continue;
                }
                r.known += 1;
                r.used += i32::from(status.get(j).unwrap() >= level);
                r.rejected += i32::from(status.get(j).unwrap() <= -level);
                r.ae += (y[j] - p[j]).abs();
                r.se += (y[j] - p[j]).powi(2);
                r.actual += y[j];
                r.depth += p[j];
            }
            if r.known == r.gap {
                for d in span.start / 24..span.end.div_ceil(24) {
                    r.add_date(&y[d * 24..d * 24 + 24], &p[d * 24..d * 24 + 24]);
                }
            }
            rows.push(r);
        }
    }
    let mut df = df!("station"=>vec![id;rows.len()])?;
    macro_rules! fields{($($k:ident),*)=>{$(df.with_column(Column::new(stringify!($k).into(),rows.iter().map(|m|m.$k).collect::<Vec<_>>()))?;)*}}
    fields!(
        start,
        model,
        gap,
        known,
        used,
        rejected,
        ae,
        se,
        actual,
        depth,
        dates,
        day_depth_ae,
        day_peak_ae
    );
    ParquetWriter::new(File::create(format!("scores/{id}.parquet"))?)
        .set_parallel(false)
        .finish(&mut df)?;
    Ok(format!("{id},{},{},{}", natural[0], natural[1], natural[2]))
}
fn main() -> Result<()> {
    let rows = csv::Reader::from_path("sites.csv")?
        .records()
        .collect::<csv::Result<Vec<_>>>()?;
    ensure!(rows.len() == 1496);
    let results: Vec<_> = rows.par_iter().map(score).collect::<Result<_>>()?;
    println!("station,missing,extra,strict_extra");
    for r in results {
        println!("{r}")
    }
    Ok(())
}
