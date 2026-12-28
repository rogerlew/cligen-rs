use super::*;
use std::io::{BufRead, BufReader};

fn at(year: i32) -> chrono::NaiveDateTime {
    NaiveDate::from_ymd_opt(year, 1, 1)
        .unwrap()
        .and_hms_opt(0, 0, 0)
        .unwrap()
}
fn observations(
    raw: &Path,
    id: &str,
    name: &str,
    lat: f64,
    lon: f64,
    offset: i64,
) -> Result<Vec<Option<f64>>> {
    let first = at(1980) + Duration::hours(FIRST.into());
    let mut obs = vec![];
    for year in 2019..=2022 {
        let f = fs::File::open(raw.join(format!("noaa/CRNH0203-{year}-{name}.txt")))?;
        let mut hour = at(year);
        for line in BufReader::new(f).lines() {
            let line = line?;
            let fields: Vec<_> = line.split_ascii_whitespace().take(15).collect();
            ensure!(
                fields.len() == 15 && fields[0] == &id[6..],
                "{id} identifier"
            );
            let end = hour + Duration::hours(1);
            ensure!(
                NaiveDateTime::parse_from_str(
                    line.get(6..19).context("UTC clock")?,
                    "%Y%m%d %H%M"
                )? == end,
                "{id} UTC {hour}"
            );
            ensure!(
                NaiveDateTime::parse_from_str(
                    line.get(20..33).context("local clock")?,
                    "%Y%m%d %H%M"
                )? == end + Duration::hours(offset),
                "{id} offset {hour}"
            );
            ensure!(
                (fields[6].parse::<f64>()? - lon).abs() < 0.02
                    && (fields[7].parse::<f64>()? - lat).abs() < 0.02,
                "{id} coordinates {hour}"
            );
            if hour >= first {
                ensure!(hour == first + Duration::hours(obs.len() as i64));
                let solar = fields[13].parse::<f64>()?;
                ensure!(solar.is_finite());
                obs.push((fields[14] == "0" && solar >= 0.).then_some(solar));
            }
            hour = end;
            if obs.len() == N {
                return Ok(obs);
            }
        }
        ensure!(hour == at(year + 1));
    }
    bail!("short series {id}")
}
use chrono::NaiveDateTime;
fn blocks(dev: &Path, id: &str) -> Result<Vec<i32>> {
    let mut mask = vec![0; N];
    for row in fs::read_to_string(dev.join(id).join("blocks.csv"))?.lines() {
        let f: Vec<_> = row.split(',').collect();
        ensure!(f.len() == 4 && f[0] == id && f[3] == "dev");
        let start = f[1].parse::<i32>()? - FIRST;
        let len = f[2].parse::<i32>()?;
        ensure!(len > 0);
        for i in start.max(0)..(start + len).min(N as i32) {
            ensure!(mask[i as usize] == 0);
            mask[i as usize] = len;
        }
    }
    Ok(mask)
}

pub(super) fn stage(raw: &Path, dev: &Path) -> Result<()> {
    let root = raw.join("fixture");
    fs::create_dir(&root)?;
    for dir in ["inputs", "private"] {
        fs::create_dir(root.join(dir))?;
    }
    let strips = [
        ("year_2019", 8760),
        ("year_2020", 8784),
        ("year_2021", 8760),
        ("chunk_904", 504),
    ]
    .map(|(name, n)| -> Result<_> {
        let bytes = fs::read(raw.join(format!("era/{name}.bin")))?;
        ensure!(bytes.len() == 29 * n * 4);
        Ok((bytes, n))
    })
    .into_iter()
    .collect::<Result<Vec<_>>>()?;
    let points = fs::read_to_string(raw.join("era/points"))?;
    ensure!(points.lines().count() == 29 && SITES.lines().count() == 29);
    let rows: Vec<_> = SITES.lines().zip(points.lines()).enumerate().collect();
    let reports = rows
        .par_iter()
        .map(|&(j, (row, point))| -> Result<_> {
            let (id, name) = row.split_once(' ').context("site")?;
            let p: Vec<_> = point.split_whitespace().collect();
            ensure!(p.len() == 3 && p[0] == id);
            let offset = OFFSETS
                .lines()
                .find(|l| l.starts_with(id))
                .context("offset")?
                .rsplit(',')
                .next()
                .unwrap()
                .parse::<i32>()?;
            let truth = observations(raw, id, name, p[1].parse()?, p[2].parse()?, offset.into())?;
            let mask = blocks(dev, id)?;
            let visible = truth
                .iter()
                .zip(&mask)
                .map(|(&v, &m)| if m == 0 { v } else { None })
                .collect::<Vec<_>>();
            let mut era = Vec::with_capacity(N);
            for (k, (bytes, n)) in strips.iter().enumerate() {
                let range = strip_hours(k, *n);
                for i in range {
                    let b = 4 * (j * n + i);
                    let x = f32::from_le_bytes(bytes[b..b + 4].try_into()?) as f64;
                    ensure!(x.is_finite() && (0.0..=1600.0).contains(&x), "{id} era {x}");
                    era.push(x);
                }
            }
            ensure!(era.len() == N);
            let valid = truth.iter().flatten().count();
            let hidden = valid - visible.iter().flatten().count();
            let blocked = mask.iter().filter(|&&m| m > 0).count();
            let report = format!("{id},{valid},{blocked},{hidden}");
            write(
                &root.join("inputs"),
                id,
                "masked",
                df!("hour"=>axis(),"obs"=>visible,"era"=>era)?,
            )?;
            write(
                &root.join("private"),
                id,
                "reference",
                df!("hour"=>axis(),"truth"=>truth,"block"=>mask,"offset_hours"=>vec![offset;N])?,
            )?;
            Ok(report)
        })
        .collect::<Result<Vec<_>>>()?;
    println!("station,accepted,blocked,hidden\n{}", reports.join("\n"));
    Ok(())
}

const OFFSETS: &str = include_str!(
    "../../../../../docs/work-packages/20261228-ghcnh-imputation/artifacts/temperature-offsets.csv"
);
// Interval starts begin at 08Z. The first shortwave field ends at 09Z.
// Chunk 904 starts 216 hours before 2022-01-01 00Z.
fn strip_hours(k: usize, n: usize) -> std::ops::Range<usize> {
    match k {
        0 => 9..n,
        3 => 216..225,
        _ => 0..n,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn leap_and_shortwave_clock() {
        let start = at(1980) + Duration::hours(FIRST.into());
        assert_eq!(start, at(2019) + Duration::hours(8));
        assert_eq!(
            start + Duration::hours(N as i64),
            at(2022) + Duration::hours(8)
        );
        let starts = [
            at(2019),
            at(2020),
            at(2021),
            at(2022) - Duration::hours(216),
        ];
        let mut i = 0i64;
        for (k, n) in [8760, 8784, 8760, 504].into_iter().enumerate() {
            for t in strip_hours(k, n) {
                assert_eq!(
                    starts[k] + Duration::hours(t as i64),
                    start + Duration::hours(i + 1)
                );
                i += 1;
            }
        }
        assert_eq!(i, N as i64);
    }
}
