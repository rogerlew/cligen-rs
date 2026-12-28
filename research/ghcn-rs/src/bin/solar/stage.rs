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
    window: Window,
) -> Result<Vec<Option<f64>>> {
    let first = at(1980) + Duration::hours(window.first().into());
    let mut obs = vec![];
    for year in window.year()..=window.year() + 3 {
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
fn blocks(dev: &Path, id: &str, role: &str, window: Window) -> Result<Vec<i32>> {
    let mut mask = vec![0; N];
    for row in fs::read_to_string(dev.join(id).join("blocks.csv"))?.lines() {
        let f: Vec<_> = row.split(',').collect();
        ensure!(f.len() == 4 && f[0] == id && f[3] == role);
        let start = f[1].parse::<i32>()? - window.first();
        let len = f[2].parse::<i32>()?;
        ensure!(len > 0);
        for i in start.max(0)..(start + len).min(N as i32) {
            ensure!(mask[i as usize] == 0);
            mask[i as usize] = len;
        }
    }
    Ok(mask)
}

// A missing first interval makes a station ineligible. Never extend its record.
fn standard_offset(raw: &Path, id: &str, name: &str, window: Window) -> Result<Option<i32>> {
    if window == Window::Development {
        let line = OFFSETS
            .lines()
            .find(|l| l.starts_with(id))
            .context("offset")?;
        return Ok(Some(
            line.rsplit(',').next().context("offset field")?.parse()?,
        ));
    }
    source_offset(raw, id, name, 2015)
}
fn source_offset(raw: &Path, id: &str, name: &str, year: i32) -> Result<Option<i32>> {
    let f = fs::File::open(raw.join(format!("noaa/CRNH0203-{year}-{name}.txt")))?;
    let line = BufReader::new(f)
        .lines()
        .next()
        .context("empty NOAA year")??;
    ensure!(line.get(0..5) == Some(&id[6..]));
    let end = NaiveDateTime::parse_from_str(line.get(6..19).context("first UTC")?, "%Y%m%d %H%M")?;
    if end > at(year) + Duration::hours(9) {
        return Ok(None);
    }
    let local =
        NaiveDateTime::parse_from_str(line.get(20..33).context("local offset")?, "%Y%m%d %H%M")?;
    let hours = (local - end).num_hours();
    ensure!((-11..=-4).contains(&hours) && local == end + Duration::hours(hours));
    Ok(Some(hours as i32))
}

pub(super) fn stage(raw: &Path, dev: &Path, window: Window) -> Result<()> {
    let root = raw.join("fixture");
    fs::create_dir(&root)?;
    for dir in ["inputs", "private"] {
        fs::create_dir(root.join(dir))?;
    }
    let sites = window.sites();
    let size = sites.lines().count();
    let strips = read_strips(raw, size, window)?;
    let points = fs::read_to_string(raw.join("era/points"))?;
    ensure!(points.lines().count() == size);
    let rows: Vec<_> = sites.lines().zip(points.lines()).enumerate().collect();
    let reports = rows
        .par_iter()
        .map(|&(j, (row, point))| -> Result<_> {
            let fields: Vec<_> = row.split_ascii_whitespace().collect();
            ensure!(fields.len()==if window==Window::Development {2}else{5});
            let (id, name) = (fields[0], fields[1]);
            let role = if window == Window::Development {
                "dev"
            } else {
                fields[2]
            };
            ensure!(matches!(role, "dev" | "test"));
            let p: Vec<_> = point.split_whitespace().collect();
            ensure!(p.len() == 3 && p[0] == id);
            if window==Window::Validation {ensure!(p[1..]==fields[3..],"ERA5 point mismatch {id}");}
            let Some(offset)=standard_offset(raw,id,name,window)? else{
                return Ok(format!("{id},,,,{role},,late-start"));
            };
            let truth = observations(
                raw,
                id,
                name,
                p[1].parse()?,
                p[2].parse()?,
                offset.into(),
                window,
            )?;
            let dir = if window == Window::Validation {
                dev.join(role)
            } else {
                dev.to_owned()
            };
            let mask = blocks(&dir, id, role, window)?;
            let visible = truth
                .iter()
                .zip(&mask)
                .map(|(&v, &m)| if m == 0 { v } else { None })
                .collect::<Vec<_>>();
            let era=grid_series(&strips,j,window,id)?;
            let valid = truth.iter().flatten().count();
            let hidden = valid - visible.iter().flatten().count();
            let blocked = mask.iter().filter(|&&m| m > 0).count();
            let report = format!("{id},{valid},{blocked},{hidden}");
            let report = if window == Window::Validation {
                ensure!(blocked > 0);
                let status = if visible[0].is_none() || visible[N - 1].is_none() {
                    "endpoints"
                } else if (valid - hidden) * 100 < N * 85 {
                    "coverage"
                } else {
                    "included"
                };
                let r = format!("{report},{role},{offset},{status}");
                if status != "included" {
                    return Ok(r);
                }
                r
            } else {
                report
            };
            write(
                &root.join("inputs"),
                id,
                "masked",
                df!("hour"=>window.axis(),"obs"=>visible,"era"=>era)?,
            )?;
            write(
                &root.join("private"),
                id,
                "reference",
                df!("hour"=>window.axis(),"truth"=>truth,"block"=>mask,"offset_hours"=>vec![offset;N])?,
            )?;
            Ok(report)
        })
        .collect::<Result<Vec<_>>>()?;
    let extra = if window == Window::Validation {
        ",role,offset_hours,status"
    } else {
        ""
    };
    println!(
        "station,accepted,blocked,hidden{extra}\n{}",
        reports.join("\n")
    );
    Ok(())
}

const OFFSETS: &str = include_str!(
    "../../../../../docs/work-packages/20261228-ghcnh-imputation/artifacts/temperature-offsets.csv"
);
// Interval starts begin at 08Z. The first shortwave field ends at 09Z.
// Chunk 904 starts 216 hours before 2022-01-01 00Z.
fn strip_hours(k: usize, n: usize, window: Window) -> std::ops::Range<usize> {
    match k {
        0 => 9..n,
        3 if window == Window::Validation => 0..9,
        3 => 216..225,
        _ => 0..n,
    }
}
fn read_strips(raw: &Path, size: usize, window: Window) -> Result<Vec<(Vec<u8>, usize)>> {
    let strips = match window {
        Window::Validation => [
            ("year_2015", 8760),
            ("year_2016", 8784),
            ("year_2017", 8760),
            ("year_2018", 8760),
        ],
        Window::Development => [
            ("year_2019", 8760),
            ("year_2020", 8784),
            ("year_2021", 8760),
            ("chunk_904", 504),
        ],
    }
    .map(|(name, n)| -> Result<_> {
        let bytes = fs::read(raw.join(format!("era/{name}.bin")))?;
        ensure!(bytes.len() == size * n * 4);
        Ok((bytes, n))
    })
    .into_iter()
    .collect::<Result<Vec<_>>>()?;
    Ok(strips)
}
fn grid_series(
    strips: &[(Vec<u8>, usize)],
    j: usize,
    window: Window,
    id: &str,
) -> Result<Vec<f64>> {
    let mut era = Vec::with_capacity(N);
    for (k, (bytes, n)) in strips.iter().enumerate() {
        let range = strip_hours(k, *n, window);
        for i in range {
            let b = 4 * (j * n + i);
            let x = f32::from_le_bytes(bytes[b..b + 4].try_into()?) as f64;
            ensure!(x.is_finite() && (0.0..=1600.0).contains(&x), "{id} era {x}");
            era.push(x);
        }
    }
    ensure!(era.len() == N);
    Ok(era)
}

pub(super) fn pack_forcing(raw: &Path) -> Result<()> {
    let window = Window::Development;
    let stations = include_str!("../../../solar-forcing/stations");
    let points = fs::read_to_string(raw.join("era/points"))?;
    ensure!(stations.lines().count() == 142 && points.lines().count() == 142);
    let strips = read_strips(raw, 142, window)?;
    let output = raw.join("source");
    fs::create_dir(&output)?;
    let jobs: Vec<_> = stations.lines().zip(points.lines()).enumerate().collect();
    let rows = jobs
        .par_iter()
        .map(|&(j, (line, point))| -> Result<_> {
            let f: Vec<_> = line.split_whitespace().collect();
            ensure!(f.len() == 4 && point == format!("{} {} {}", f[0], f[2], f[3]));
            let (id, name) = (f[0], f[1]);
            let offset = source_offset(raw, id, name, 2019)?.context("late start")?;
            let truth = observations(
                raw,
                id,
                name,
                f[2].parse()?,
                f[3].parse()?,
                offset.into(),
                window,
            )?;
            let era = grid_series(&strips, j, window, id)?;
            let accepted = truth.iter().flatten().count();
            let status = if accepted == 0 {
                "unmeasured"
            } else if truth[0].is_none() || truth[N - 1].is_none() {
                "endpoints"
            } else if accepted * 100 < N * 85 {
                "coverage"
            } else {
                "included"
            };
            let row = format!("{id},{},{},{offset},{accepted},{status}", f[2], f[3]);
            write(
                &output,
                id,
                "reference",
                df!("hour"=>window.axis(),"truth"=>truth,"era"=>era)?,
            )?;
            Ok(row)
        })
        .collect::<Result<Vec<_>>>()?;
    println!(
        "station,lat,lon,offset_hours,accepted,status\n{}",
        rows.join("\n")
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validation_clock() {
        let start = at(1980) + Duration::hours(Window::Validation.first().into());
        assert_eq!(start, at(2015) + Duration::hours(8));
        let mut i = 0;
        for (k, n) in [8760, 8784, 8760, 8760].into_iter().enumerate() {
            for t in strip_hours(k, n, Window::Validation) {
                assert_eq!(
                    at(2015 + k as i32) + Duration::hours(t as i64),
                    start + Duration::hours(i + 1)
                );
                i += 1;
            }
        }
        assert_eq!(i, N as i64);
    }
    #[test]
    fn leap_and_shortwave_clock() {
        let start = at(1980) + Duration::hours(Window::Development.first().into());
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
            for t in strip_hours(k, n, Window::Development) {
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
