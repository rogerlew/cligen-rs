use super::*;
fn origin() -> NaiveDate {
    NaiveDate::from_ymd_opt(2019, 1, 1).unwrap()
}
fn env(name: &str) -> Result<std::path::PathBuf> {
    Ok(std::env::var_os(name)
        .context(format!("missing {name}"))?
        .into())
}
#[derive(Default, Copy, Clone)]
struct Air {
    mask: u16,
    n: u8,
    t: f64,
    rh: f64,
}
impl Air {
    fn record(&mut self, bin: usize, t: f64, rh: f64, flag: &str) -> Result<()> {
        let bit = 1 << bin;
        ensure!(self.mask & bit == 0, "duplicate time");
        self.mask |= bit;
        if (-90.0..=60.).contains(&t) && rh > 0. && rh <= 100. && flag == "0" {
            self.n += 1;
            self.t += t;
            self.rh += rh;
        }
        Ok(())
    }
    fn mean(self) -> Option<(f64, f64)> {
        (self.n == 12).then_some((self.t / 12., self.rh / 12.))
    }
}
// UTC end labels include the first midnight of the following year.
fn slot(base: i64, h: i64, m: i64) -> Result<usize> {
    ensure!((0..24).contains(&h) && (0..60).contains(&m) && m % 5 == 0);
    Ok(usize::try_from((base + h) * 12 + m / 5 - 1)?)
}
fn air(site: &Site, noaa: &Path, manifest: &str, registry: &str) -> Result<Vec<Air>> {
    let line = registry
        .lines()
        .find(|r| r.split('\t').next() == Some(&site.name[2..]))
        .context("unknown WBAN")?;
    let meta: Vec<_> = line.split('\t').collect();
    let stem = meta[2..5].join("_").replace(' ', "_").replace('ġ', "g") + ".txt";
    let mut hours = vec![Air::default(); HOURS];
    for row in manifest.lines() {
        let fields: Vec<_> = row.split_whitespace().collect();
        let file = fields[1];
        if fields[0] > "2022" || file[17..] != stem {
            continue;
        }
        let raw = Command::new("gzip")
            .arg("-dc")
            .arg(noaa.join(format!("{file}.gz")))
            .output()?;
        ensure!(
            raw.status.success() && raw.stdout.len() == fields[2].parse::<usize>()?,
            "bad archive {file}"
        );
        let mut day = "";
        let mut base = 0;
        for s in std::str::from_utf8(&raw.stdout)?.lines() {
            ensure!(s.len() == 134 && s.is_ascii() && s[..5] == site.name[2..]);
            if day != &s[6..14] {
                day = &s[6..14];
                base = (NaiveDate::parse_from_str(day, "%Y%m%d")? - origin()).num_days() * 24;
            }
            let h = s[15..17].parse::<i64>()?;
            let m = s[17..19].parse::<i64>()?;
            let slot = slot(base, h, m)?;
            if slot < 12 * HOURS {
                hours[slot / 12].record(
                    slot % 12,
                    s[57..64].trim().parse()?,
                    s[94..99].trim().parse()?,
                    &s[100..101],
                )?;
            }
        }
    }
    ensure!(hours.iter().any(|a| a.mask != 0), "missing {stem}");
    Ok(hours)
}
#[derive(Clone, Copy, Default)]
struct Report {
    seconds: i32,
    value: Option<f64>,
}
impl Report {
    fn push(&mut self, sec: i32, p: f64) {
        // +1 distinguishes a valid observation on the hour from an empty cell.
        let seconds = sec + 1;
        if seconds > self.seconds {
            *self = Self {
                seconds,
                value: Some(p),
            };
        } else if seconds == self.seconds && self.value != Some(p) {
            self.value = None;
        }
    }
}
fn pressure(root: &Path, id: &str) -> Result<Vec<Report>> {
    let mut out = vec![Report::default(); HOURS];
    for y in 2019..=2022 {
        let f = root.join(format!("parquet/{y}/GHCNh_{id}_{y}.parquet"));
        if !f.try_exists()? {
            continue;
        }
        let fields = [
            "DATE",
            "station_level_pressure",
            "station_level_pressure_Quality_Code",
        ];
        let df = ParquetReader::new(File::open(f)?)
            .with_columns(Some(fields.map(String::from).to_vec()))
            .finish()?;
        let times = df.column(fields[0])?.str()?;
        let values = df.column(fields[1])?.f64()?;
        let flags = df.column(fields[2])?.str()?;
        for (i, v) in values.iter().enumerate() {
            let Some(v) = v else { continue };
            if !(500.0..=1100.).contains(&v)
                || !matches!(flags.get(i).unwrap_or(""), "" | "0" | "1" | "4" | "5")
            {
                continue;
            }
            let stamp = NaiveDateTime::parse_from_str(
                times.get(i).context("missing DATE")?,
                "%Y-%m-%dT%H:%M:%S",
            )?;
            let seconds = (stamp - origin().and_hms_opt(0, 0, 0).unwrap()).num_seconds();
            ensure!(seconds >= 0);
            if let Some(cell) = out.get_mut((seconds / 3600) as usize) {
                cell.push((seconds % 3600) as i32, v);
            }
        }
    }
    Ok(out)
}
fn deltas(r: [Report; 3]) -> Option<[f64; 2]> {
    let t = r.map(|v| v.seconds);
    if t.iter().max()? - t.iter().min()? > 600 {
        return None;
    }
    let p = r[0].value?;
    Some([p - r[1].value?, p - r[2].value?])
}
fn catalog(root: &Path, stage: &Path) -> Result<Vec<Site>> {
    let allowed: BTreeSet<_> = fs::read_dir(env("GHCNH_DEV")?)?
        .map(|x| x.unwrap().file_name().into_string().unwrap())
        .collect();
    let mut excluded = BTreeSet::new();
    for row in csv::Reader::from_path(stage.join("us.csv"))?.records() {
        excluded.insert(format!("USW000{}", &row?[0][2..]));
    }
    let mut result = Vec::new();
    for line in fs::read_to_string(root.join("ghcnh-station-list.txt"))?.lines() {
        let name = line.get(..11).context("bad station record")?;
        if name.starts_with("USW000") && allowed.contains(name) && !excluded.contains(name) {
            let mut f = line.split_whitespace().skip(1);
            result.push(Site {
                name: name.into(),
                state: String::new(),
                lat: f.next().unwrap().parse()?,
                lon: f.next().unwrap().parse()?,
                n: 0,
            });
        }
    }
    Ok(result)
}
type Nearby = Vec<(f64, String)>;
fn closest(site: &Site, catalog: &[Site]) -> Nearby {
    let mut v: Nearby = catalog
        .iter()
        .map(|s| (distance(site, s), s.name.clone()))
        .filter(|p| p.0 <= 100.)
        .collect();
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v.truncate(5);
    v
}
/// P-1, P, P+1, first dry hour after the event, last dry hour before onset.
fn anchors(q: &Storm) -> [usize; 5] {
    let p = q.span.start as usize + q.h.iter().position(|&v| v == q.max()).unwrap();
    [
        p - 1,
        p,
        p + 1,
        q.span.end as usize - 6,
        q.span.start as usize + 5,
    ]
}
fn response(a: [Option<(f64, f64)>; 5]) -> Option<[f64; 9]> {
    let [Some(before), Some(peak), Some(next), Some(end), Some(start)] = a else {
        return None;
    };
    let [u, v, w, y, z] = [before, peak, next, end, start].map(state);
    Some(std::array::from_fn(|i| match i / 3 {
        0 => v[i] - u[i],
        1 => w[i % 3] - v[i % 3],
        _ => y[i % 3] - z[i % 3],
    }))
}
fn pressure_response(base: [Report; 3], r: [Report; 5]) -> Option<[f64; 3]> {
    let times = base.iter().chain(&r).map(|x| x.seconds);
    if times.clone().max()? - times.min()? > 600 {
        return None;
    }
    Some([
        r[1].value? - r[0].value?,
        r[2].value? - r[1].value?,
        r[3].value? - r[4].value?,
    ])
}
pub(super) fn stage(
    src: &Path,
    out: &Path,
    sites: &[Site],
    all: &[Storm],
    retro: bool,
) -> Result<()> {
    let noaa = env("USCRN")?;
    let root = env("GHCNH")?;
    let catalog = catalog(&root, src)?;
    let links: Vec<_> = sites.iter().map(|s| closest(s, &catalog)).collect();
    let sources: BTreeSet<_> = links.iter().flatten().map(|x| x.1.clone()).collect();
    let obs: BTreeMap<_, _> = sources
        .par_iter()
        .map(|s| Ok((s.clone(), pressure(&root, s)?)))
        .collect::<Result<_>>()?;
    let manifest = fs::read_to_string(noaa.join("manifest"))?;
    let registry = fs::read_to_string(noaa.join("stations.tsv"))?;
    let rows: Vec<_> = sites
        .par_iter()
        .enumerate()
        .map(|(i, site)| -> Result<_> {
            let a = air(site, &noaa, &manifest, &registry)?;
            let weather: Vec<_> = all
                .iter()
                .filter(|q| q.site == i)
                .map(|q| {
                    let h = LAGS.map(|k| q.span.start as usize + 6 - k);
                    let mut w = Weather::default();
                    if let [Some(x), Some(y), Some(z)] = h.map(|j| a[j].mean()) {
                        w.local = Some(local([x, y, z]));
                        if retro {
                            w.response = response(anchors(q).map(|j| a[j].mean()));
                            if w.response.is_none() {
                                w.local = None;
                            }
                        }
                    }
                    for (km, s) in &links[i] {
                        if let Some(p) = deltas(h.map(|j| obs[s][j])) {
                            w.pressure = Some(p);
                            if retro {
                                w.response_p = pressure_response(
                                    h.map(|j| obs[s][j]),
                                    anchors(q).map(|j| obs[s][j]),
                                );
                                if w.response_p.is_none() {
                                    w.pressure = None;
                                    break;
                                }
                            }
                            w.source = s[6..].parse().unwrap();
                            w.km = *km;
                            break;
                        }
                    }
                    w
                })
                .collect();
            Ok((
                a.iter().filter(|x| x.n == 12).count(),
                a.iter().map(|x| x.n as usize).sum::<usize>(),
                weather,
            ))
        })
        .collect::<Result<_>>()?;
    let mut f = BufWriter::new(File::create_new(out.join("inventory.csv"))?);
    writeln!(
        f,
        "station,valid_samples,complete_hours,nearby,events,local,pressure,both"
    )?;
    let mut list = Vec::new();
    for ((s, (hours, samples, w)), link) in sites.iter().zip(rows).zip(&links) {
        writeln!(
            f,
            "{},{samples},{hours},{},{},{},{},{}",
            s.name,
            link.len(),
            w.len(),
            w.iter().filter(|e| e.local.is_some()).count(),
            w.iter().filter(|e| e.pressure.is_some()).count(),
            w.iter()
                .filter(|e| e.local.is_some() && e.pressure.is_some())
                .count()
        )?;
        list.extend(w);
    }
    f.flush()?;
    let mut f = BufWriter::new(File::create_new(out.join("pressure.csv"))?);
    writeln!(f, "station,rank,source,km,valid_hours")?;
    for (s, l) in sites.iter().zip(links) {
        for (j, (km, id)) in l.iter().enumerate() {
            writeln!(
                f,
                "{},{},{id},{km:.4},{}",
                s.name,
                j + 1,
                obs[id].iter().filter(|x| x.value.is_some()).count()
            )?;
        }
    }
    f.flush()?;
    let mut frame = df!("key"=>all.iter().map(|q|q.key).collect::<Vec<_>>(),
        "pressure_wban"=>list.iter().map(|w|w.source).collect::<Vec<_>>(),
        "km"=>list.iter().map(|w|w.pressure.map(|_|w.km)).collect::<Vec<_>>())?;
    for (j, name) in [
        "t", "td", "vpd", "dt1", "dtd1", "dvpd1", "dt3", "dtd3", "dvpd3", "dp1", "dp3",
    ]
    .iter()
    .enumerate()
    {
        let col: Vec<_> = list
            .iter()
            .map(|w| {
                if j < 9 {
                    w.local.map(|a| a[j])
                } else {
                    w.pressure.map(|a| a[j - 9])
                }
            })
            .collect();
        frame.with_column(Column::new((*name).into(), col))?;
    }
    if retro {
        for (j, name) in CHANGES.iter().enumerate() {
            let v: Vec<_> = list
                .iter()
                .map(|w| {
                    if j < 9 {
                        w.response.map(|a| a[j])
                    } else {
                        w.response_p.map(|a| a[j - 9])
                    }
                })
                .collect();
            frame.with_column(Column::new((*name).into(), v))?;
        }
        for (j, name) in [(1, "peak_hour"), (3, "dry_hour")] {
            let v: Vec<_> = all.iter().map(|q| anchors(q)[j] as i32).collect();
            frame.with_column(Column::new(name.into(), v))?;
        }
    }
    write(&out.join("weather.parquet"), frame)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn end_labels_and_missing() {
        let leap = NaiveDate::from_ymd_opt(2020, 3, 1).unwrap();
        let base = (leap - origin()).num_days() * 24;
        assert_eq!(slot(base, 0, 0).unwrap(), (365 + 60) * 288 - 1);
        assert_eq!(slot(365 * 24, 0, 0).unwrap(), 365 * 288 - 1);
        assert_eq!(slot(HOURS as i64, 0, 0).unwrap(), 12 * HOURS - 1);
        assert!(slot(0, 0, 0).is_err());
        assert!(slot(0, 1, 11).is_err());
        for (t, r, flag, ok) in [
            (20., 50., "0", true),
            (-9999., 50., "0", false),
            (21., 0., "0", false),
            (22., 94., "3", false),
        ] {
            let mut a = Air::default();
            for j in 0..11 {
                a.record(j, 20., 50., "0").unwrap();
            }
            assert!(a.mean().is_none());
            a.record(11, t, r, flag).unwrap();
            assert_eq!(a.mean().is_some(), ok);
            assert!(a.record(5, 20., 40., "0").is_err());
        }
    }
    #[test]
    fn time_and_pressure_checks() {
        let mut a = Report::default();
        a.push(600, 987.);
        a.push(0, 980.);
        let mut b = Report::default();
        b.push(0, 985.);
        assert_eq!(deltas([a, b, a]), Some([2., 0.]));
        a.push(601, 988.);
        assert_eq!(deltas([a, b, a]), None);
        a.push(601, 989.);
        assert!(a.value.is_none());
        assert!(deltas([a, a, a]).is_none());
    }
}

#[cfg(test)]
mod retrospective {
    use super::*;

    fn event(h: &[i32], start: i32) -> Storm {
        let mut padded = vec![0; 6];
        padded.extend(h);
        padded.extend([0; 6]);
        Storm::new(0, 101, start, padded)
    }

    #[test]
    fn anchors_use_earliest_clock_maximum_and_trailing_margin() {
        assert_eq!(anchors(&event(&[10], 0)), [5, 6, 7, 7, 5]);
        // First tied peak at 23:00 on leap day. Interior zero is not D.
        let midnight = (365 + 60) * 24;
        let e = event(&[5, 10, 0, 10], midnight - 8);
        assert_eq!(anchors(&e).map(|h| h as i32 - midnight), [-2, -1, 0, 2, -3]);
        let e = event(&[1, 20], HOURS as i32 - 14);
        assert_eq!(anchors(&e)[3], HOURS - 6);
    }

    #[test]
    fn signed_changes_and_partial_weather() {
        let mut a = [20., 14., 15., 13., 21.].map(|t| Some((t, 100.)));
        let x = response(a).unwrap();
        for (v, w) in x.into_iter().zip([-6., -6., 0., 1., 1., 0., -8., -8., 0.]) {
            assert!((v - w).abs() < 1e-10);
        }
        a[2] = None;
        assert!(response(a).is_none());
        let mut p = [985., 986., 984., 985., 987.].map(|x| Report {
            seconds: 3001,
            value: Some(x),
        });
        let base = [Report {
            seconds: 2401,
            value: Some(987.),
        }; 3];
        assert_eq!(pressure_response(base, p), Some([1., -2., -2.]));
        p[1].seconds += 1;
        assert!(pressure_response(base, p).is_none());
        p[1] = Report::default();
        assert!(pressure_response(base, p).is_none());
    }
}
