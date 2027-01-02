//! NOAA Hourly02 measurements and support-aware radiation.
use super::*;
use chrono::Timelike;
include!("solar_kernel.rs");

fn observations(site: &Target, files: &[String]) -> Result<()> {
    let mut watts = vec![None; site.len()];
    let mut last = None;
    let mut receipts = String::new();
    let epoch = NaiveDate::from_ymd_opt(1980, 1, 1)
        .unwrap()
        .and_hms_opt(0, 0, 0)
        .unwrap();
    for file in files {
        let bytes = fs::read(Path::new("sun/noaa").join(file))?;
        receipts.push_str(&format!("{},{},{}\n", site.id, file, hash(&bytes)));
        let mut n = 0;
        for line in std::str::from_utf8(&bytes)?.lines() {
            let line = line.trim_start_matches('\0');
            if line.is_empty() {
                continue;
            }
            let mut fields = line.split_ascii_whitespace();
            let id = fields.next().context("station")?;
            ensure!(id == &site.id[6..], "WBAN mismatch {file}: {id}");
            let end =
                NaiveDateTime::parse_from_str(line.get(6..19).context("time")?, "%Y%m%d %H%M")?;
            let hr = (end - epoch).num_hours() as usize - 1;
            ensure!(
                end.minute() == 0 && last.is_none_or(|j| hr > j),
                "clock {file} {end}"
            );
            last = Some(hr);
            n += 1;
            if hr < site.lo || hr >= site.hi {
                continue;
            }
            let lon = fields.nth(5).context("longitude")?.parse::<f64>()?;
            let lat = fields.next().context("latitude")?.parse::<f64>()?;
            ensure!(
                (site.lon - lon).abs() < 0.1 && (site.lat - lat).abs() < 0.1,
                "moved {file} {lat} {lon}"
            );
            let v = fields.nth(5).context("radiation")?.parse::<f64>()?;
            if fields.next() == Some("0") && v >= 0. {
                ensure!(v <= 1600., "solar magnitude {file}");
                watts[hr - site.lo] = Some(v);
            }
        }
        ensure!(n > 0 && n <= 8784, "annual count {file}");
    }
    let key = format!("sun/packed/{}", site.id);
    write(
        Path::new(&format!("{key}.parquet")),
        df!("hr"=>(site.lo as i32..site.hi as i32).collect::<Vec<_>>(),"watts"=>watts)?,
    )?;
    fs::write(format!("{key}.sources"), receipts)?;
    Ok(())
}
pub(super) fn pack(sites: &[Target]) -> Result<()> {
    fs::create_dir_all("sun/packed")?;
    let mut files = BTreeMap::<String, Vec<String>>::new();
    for line in fs::read_to_string("sun/queue")?.lines() {
        let mut f = line.split_whitespace();
        let id = f.next().context("station")?;
        files
            .entry(id.into())
            .or_default()
            .push(f.nth(1).context("file")?.into());
    }
    ensure!(files.len() == 119 && files.values().map(Vec::len).sum::<usize>() == 2462);
    sites.par_iter().try_for_each(|s| {
        if let Some(list) = files.get(&s.id) {
            observations(s, list)
        } else {
            Ok(())
        }
    })
}

// Reject gross full-day faults even when the source flags accept them.
// Hourly02 interval ends have already been shifted to interval starts.
fn screen_days(raw: &[f64], grid: &[f64], start: usize, west: usize) -> Vec<f64> {
    let mut values = raw.to_vec();
    let mut a = 0;
    while a < raw.len() {
        let b = (a + 24 - (start + a - west) % 24).min(raw.len());
        let energy = raw[a..b].iter().filter(|x| x.is_finite()).sum::<f64>() * 0.0036;
        if energy > 40. || (a..b).any(|i| raw[i] > 1350. || raw[i] > 100. && light(grid, i) == 0.) {
            values[a..b].fill(f64::NAN);
        }
        a = b;
    }
    values
}

fn one(s: &Target, donors: &[Donor]) -> Result<()> {
    let grid = inputs::weather(s, &grid::cell(s.lat, s.lon), "shortwave_radiation")?;
    let path = PathBuf::from(format!("sun/packed/{}.parquet", s.id));
    let raw = if path.exists() {
        let df = frame(&path)?;
        ensure!(
            df.height() == s.len()
                && df
                    .column("hr")?
                    .i32()?
                    .iter()
                    .eq((s.lo as i32..s.hi as i32).map(Some))
        );
        col(&df, "watts")?
    } else {
        vec![f64::NAN; s.len()]
    };
    let obs = screen_days(&raw, &grid, s.lo, s.west);
    let first = obs.iter().position(|v| v.is_finite()).unwrap_or(s.len());
    let last = obs.iter().rposition(|v| v.is_finite()).unwrap_or(0);
    let site = Site {
        id: s.id.clone(),
        lat: s.lat,
        lon: s.lon,
        era: vec![],
        light: vec![],
    };
    let available: Vec<_> = donors
        .iter()
        .filter(|d| eligible(&site, &d.site))
        .map(|d| (d, distance(&site, &d.site)))
        .collect();
    ensure!(available.iter().all(|(d, _)| d.site.id != site.id));
    let old = calibration(&available, 2015);
    let (mut energy, mut method, mut count) = (vec![], vec![], vec![]);
    for (i, &g) in grid.iter().enumerate() {
        let (value, origin, n) = if obs[i].is_finite() {
            (obs[i], "observed", 0)
        } else if first < i && i < last {
            let l = light(&grid, i);
            let adj = if l > 0. {
                let bias = history(&obs, &grid, i, l);
                edges(&obs, &grid, i, bias)
            } else {
                0.
            };
            (if l > 0. { (g + adj).max(0.) } else { 0. }, "S2", 0)
        } else {
            let l = light(&grid, i);
            let b = bin(g, l);
            if l > 0. && old.count[b] > 0 {
                ((g + l.max(80.) * old.local[b]).max(0.), "F4", old.count[b])
            } else {
                (g, "F0", 0)
            }
        };
        ensure!(value.is_finite() && value >= 0.);
        energy.push(value * 3600.);
        method.push(origin);
        count.push(n);
    }
    write(
        &PathBuf::from(format!("energy/{}.parquet", s.id)),
        df!(
 "hour"=>(s.lo as i32..s.hi as i32).collect::<Vec<_>>(),"solar_energy"=>energy,
 "method"=>method,"calibration_sites"=>count,
 "obs_solar_j_m2"=>raw.iter().map(|&x|x.is_finite().then_some(x*3600.)).collect::<Vec<_>>())?,
    )
}
pub(super) fn run(sites: &[Target]) -> Result<()> {
    let df = frame("solar/donors.parquet")?;
    let mut donors = vec![];
    for i in 0..df.height() {
        let site = Site::load(&df, i)?;
        let y = df.column("year")?.i32()?.get(i).context("year")?;
        let obs = list(&df, "obs", i)?;
        ensure!(y == 2015 && obs.len() == 26304 && site.era.len() == obs.len());
        donors.push(fit(site, y, &obs));
    }
    ensure!(donors.len() == 69);
    fs::create_dir_all("energy")?;
    sites.par_iter().try_for_each(|s| one(s, &donors))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn review_stops_at_local_midnight() {
        let mut raw = vec![0.; 50];
        let mut grid = vec![0.; 50];
        raw[0] = 101.;
        raw[1] = 100.;
        raw[25..49].fill(600.);
        grid[25..48].fill(500.);
        let x = screen_days(&raw, &grid, 24 + 23 + 8, 8);
        assert!(x[0].is_nan() && x[1] == 100. && x[24] == 0.);
        assert!(x[25..49].iter().all(|v| v.is_nan()));
        assert_eq!(x[49], 0.);
    }
}
