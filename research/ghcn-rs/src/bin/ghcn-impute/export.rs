//! Only the trusted fixture builder reads development answers and the masked archive together.
use super::*;
use polars_core::prelude::*;
use polars_io::prelude::*;

const META: &str = "ff451fafc8f251560029e9ed31ebf0f4d12a2ddd492516c0b166c3744cad182a";
const SOURCE: &str = "national/mask-1397b0e217b4e086/dev";
const SUMMARY: &str =
    include_str!("../../../../../docs/work-packages/20261226-ghcn/artifacts/national-inputs.csv");
const BLOCKS: &str =
    include_str!("../../../../../docs/work-packages/20261226-ghcn/artifacts/national-holdout.csv");

#[derive(Default)]
struct Site {
    counts: [[usize; 5]; 6],
    blocks: [usize; 5],
    wet: usize,
    entries: Vec<(String, String, String)>,
}
fn read(p: &Path) -> Result<DataFrame> {
    ensure!(p.symlink_metadata()?.is_file(), "invalid source");
    Ok(ParquetReader::new(fs::File::open(p)?)
        .read_parallel(ParallelStrategy::None)
        .finish()?)
}
fn calendar() -> Result<()> {
    let start = date(1980, 1, 1);
    let end = date(2026, 1, 1);
    ensure!((end - start).num_hours() == HOURS as i64);
    let months = axis();
    for year in [1980, 2000, 2019, 2020, 2025] {
        let days = (date(year, 3, 1) - date(year, 2, 1)).num_days();
        ensure!(days == if year % 4 == 0 { 29 } else { 28 });
        let march = (date(year, 3, 1) - start).num_days() as usize;
        ensure!(months[march - 1] == 1 && months[march] == 2);
    }
    ensure!(
        months[0] == 0 && months[365] == 11 && months[366] == 0 && months[HOURS / 24 - 1] == 11
    );
    Ok(())
}
fn windows(src: &Path, id: &str, site: &mut Site) -> Result<Vec<u16>> {
    let mut blocks = vec![0; HOURS];
    let mut stop = 0;
    ensure!(src.join("blocks.csv").symlink_metadata()?.is_file());
    for row in csv::ReaderBuilder::new()
        .has_headers(false)
        .from_path(src.join("blocks.csv"))?
        .records()
    {
        let r = row?;
        ensure!(
            r.len() == 4 && &r[0] == id && &r[3] == "dev",
            "bad role or station"
        );
        let start = r[1].parse::<usize>()?;
        let len = r[2].parse::<usize>()?;
        let k = LENGTHS
            .iter()
            .position(|&v| v == len)
            .context("bad duration")?;
        ensure!(start > stop && start <= HOURS - len, "bad block");
        stop = start + len;
        blocks[start..stop].fill(len as u16);
        site.blocks[k] += 1;
    }
    Ok(blocks)
}
fn export_site(src: &Path, out: &Path, id: &str) -> Result<Site> {
    let mut site = Site::default();
    let blocks = windows(src, id, &mut site)?;
    let truth = read(&src.join("answers.parquet"))?;
    let (vars, times, values) = (
        truth.column("element")?.str()?,
        truth.column("t")?.i32()?,
        truth.column("actual")?.f64()?,
    );
    let mut by_field: [Vec<(usize, f64)>; 6] = Default::default();
    for j in 0..truth.height() {
        let k = field(vars.get(j).context("field")?)?;
        let t = times.get(j).context("time")? as usize;
        let y = values.get(j).context("actual")?;
        ensure!(
            t < HOURS
                && blocks[t] > 0
                && y.is_finite()
                && (k != 1 || y >= 0.)
                && by_field[k].last().is_none_or(|(prev, _)| *prev < t),
            "invalid, unordered or duplicate answer"
        );
        by_field[k].push((t, y));
    }
    let df = read(&src.join("inputs.parquet"))?;
    for j in 0..df.height() {
        let name = df
            .column("element")?
            .str()?
            .get(j)
            .context("missing field")?;
        let k = field(name)?;
        let a = df.column("a")?.i32()?.get(j).context("missing start")? as usize;
        let series = df
            .column("vals")?
            .list()?
            .get_as_series(j)
            .context("missing array")?;
        let vals = series.f64()?;
        let len = vals.len();
        ensure!(
            site.counts[k][0] == 0
                && len > 1
                && len <= HOURS
                && a <= HOURS - len
                && vals.get(0).is_some()
                && vals.get(len - 1).is_some(),
            "bad support"
        );
        let mut data = Vec::new();
        let mut answer = Vec::new();
        if k < 2 {
            put_u32(&mut data, a);
            put_u32(&mut answer, a);
            put_u32(&mut answer, len);
        }
        let mut answers = by_field[k].iter().peekable();
        for (i, v) in vals.iter().enumerate() {
            let t = a + i;
            if let Some(x) = v {
                ensure!(
                    blocks[t] == 0 && x.is_finite() && (k != 1 || x >= 0.),
                    "visible masked cell or invalid value"
                );
                if k == 1 && x > 0. {
                    site.wet += 1;
                }
            } else {
                let y = if answers.peek().is_some_and(|&&(h, _)| h == t) {
                    answers.next().unwrap().1
                } else {
                    f64::NAN
                };
                if k < 2 {
                    put_u32(&mut answer, t);
                    put_u32(&mut answer, blocks[t] as usize);
                    answer.extend(y.to_le_bytes());
                }
            }
            if k < 2 {
                data.extend(v.unwrap_or(f64::NAN).to_le_bytes());
            }
        }
        ensure!(
            answers.next().is_none(),
            "answer outside support or visible"
        );
        let visible = len - vals.null_count();
        let hidden = by_field[k].len();
        site.counts[k] = [1, len, visible + hidden, visible, hidden];
        if k < 2 {
            let key = format!("{id}.{name}");
            site.entries
                .push((key.clone(), digest(&data), digest(&answer)));
            fs::write(out.join("inputs").join(&key), data)?;
            fs::write(out.join("private").join(&key), answer)?;
        }
    }
    ensure!(
        (0..6).all(|k| by_field[k].is_empty() || site.counts[k][0] == 1),
        "missing panel"
    );
    Ok(site)
}

fn check(sites: &BTreeMap<String, Site>) -> Result<String> {
    ensure!(sites.len() == 1356);
    let mut report = vec![];
    let mut total = [0; 5];
    for line in SUMMARY.lines().skip(1).filter(|s| s.starts_with("dev,")) {
        let expected: Vec<_> = line.split(',').collect();
        let k = field(expected[1])?;
        let mut counts = [0; 5];
        for site in sites.values() {
            for (j, &n) in site.counts[k].iter().enumerate() {
                counts[j] += n;
                total[j] += n;
            }
        }
        for j in 0..5 {
            ensure!(
                counts[j] == expected[j + 2].parse::<usize>()?,
                "{} count mismatch",
                FIELDS[k]
            );
        }
        report.push(format!("\"{}\":{:?}", FIELDS[k], counts));
    }
    ensure!(total[0] == 4986 && total[4] == 52988753);
    for line in BLOCKS.lines().skip(1).filter(|s| s.starts_with("dev,")) {
        let e: Vec<_> = line.split(',').collect();
        let len = e[1].parse::<usize>()?;
        let k = LENGTHS.iter().position(|&v| v == len).context("duration")?;
        let n: usize = sites.values().map(|s| s.blocks[k]).sum();
        ensure!(
            sites.values().filter(|s| s.blocks[k] > 0).count() == e[2].parse::<usize>()?
                && n == e[3].parse::<usize>()?
                && n * len == e[4].parse::<usize>()?
        );
    }
    Ok(format!(
        "{{\n  \"transform\":\"ghcnh_utc_hour_v1\", \"hours\":{HOURS}, \"development_sites\":1356,\n  \"columns\":[\"series\",\"span\",\"accepted\",\"visible\",\"artificially_hidden\"],\n  \"total\":{total:?},\n  {}\n}}\n",
        report.join(",\n  ")
    ))
}
// Deterministic development sample. Spread joint sites across geography,
// elevation, observed wet fraction and local network density.
fn distance((lat, lon): (f64, f64), (y, x): (f64, f64)) -> Option<u32> {
    let a = ((lat - y) * 0.5).sin().powi(2) + lat.cos() * y.cos() * ((lon - x) * 0.5).sin().powi(2);
    let meters = 12742000. * a.sqrt().min(1.).asin();
    (meters > 1000. && meters <= 300000.).then_some(meters.round() as u32)
}
#[test]
fn aliases_and_distant_stations() {
    for offset in [0., 0.00001, 1.] {
        assert!(distance((0., 0.), (offset, 0.)).is_none());
    }
    assert_eq!(distance((0., 0.), (0.01, 0.)), Some(63710));
}

fn sample(catalog: &[u8], sites: &BTreeMap<String, Site>, work: &Path) -> Result<BTreeSet<String>> {
    let mut coords = BTreeMap::new();
    for row in catalog
        .split(|&c| c == b'\n')
        .filter(|r| r.starts_with(b"US") && r.len() >= 37)
    {
        let id = std::str::from_utf8(&row[..11])?;
        if !sites.contains_key(id) {
            continue;
        }
        let parse = |s: &[u8]| -> Result<f64> { Ok(std::str::from_utf8(s)?.trim().parse()?) };
        let lat = parse(&row[12..20])?;
        let lon = parse(&row[21..30])?;
        let z = parse(&row[31..37])?;
        coords.insert(id, (lat, lon, z));
    }
    ensure!(coords.len() == sites.len());
    let mut points = BTreeMap::new();
    for (id, site) in sites {
        let (lat, lon, _) = coords[id.as_str()];
        ensure!((-90.0..=90.).contains(&lat) && (-180.0..=180.).contains(&lon));
        for (key, _, _) in &site.entries {
            points.insert(key.as_str(), (lat.to_radians(), lon.to_radians()));
        }
    }
    let mut graph = String::new();
    for (&key, &pos) in &points {
        let mut edges = Vec::new();
        for (&other, &point) in &points {
            if key[12..] != other[12..] {
                continue;
            }
            if let Some(m) = distance(pos, point) {
                edges.push((m, other));
            }
        }
        edges.sort_unstable();
        for (m, other) in edges.into_iter().take(64) {
            graph.push_str(&format!("{key},{other},{m}\n"));
        }
    }
    ensure!(digest(graph.as_bytes()) == GRAPH, "donor graph mismatch");
    fs::write(work.join("inputs/graph.csv"), graph)?;
    let mut candidates = BTreeMap::new();
    for (&id, &(lat, lon, z)) in &coords {
        let s = &sites[id];
        if s.counts[0][0] + s.counts[1][0] != 2 || z < -500. {
            continue;
        }
        let density = coords
            .values()
            .filter(|&&(y, x, _)| {
                (y - lat).powi(2) + ((x - lon) * lat.to_radians().cos()).powi(2) < 1.
            })
            .count();
        candidates.insert(
            id,
            [
                lat / 10.,
                lon / 15.,
                z / 1000.,
                s.wet as f64 / s.counts[1][3] as f64 * 10.,
                (density as f64).ln(),
            ],
        );
    }
    let mut selected = BTreeSet::new();
    let mut next = PILOTS[0];
    let mut min: BTreeMap<_, _> = candidates.keys().map(|&k| (k, f64::INFINITY)).collect();
    while selected.len() < 50 {
        let x = candidates
            .remove(next)
            .context("insufficient joint development sites")?;
        selected.insert(next.to_string());
        min.remove(next);
        for (&id, y) in &candidates {
            let d = x.iter().zip(y).map(|(a, b)| (a - b).powi(2)).sum::<f64>();
            min.insert(id, min[id].min(d));
        }
        next = min
            .iter()
            .max_by(|a, b| a.1.total_cmp(b.1))
            .context("empty roster")?
            .0;
    }
    Ok(selected)
}
pub fn run(hourly: &Path, out: &Path) -> Result<()> {
    calendar()?;
    let catalog = fs::read(hourly.join("ghcnh-station-list.txt"))?;
    ensure!(digest(&catalog) == META);
    let root = hourly.join(SOURCE);
    ensure!(root.symlink_metadata()?.is_dir() && fs2::available_space(hourly)? > 20 << 30);
    let mut ids = vec![];
    for e in fs::read_dir(&root)? {
        let e = e?;
        let id = e.file_name().into_string().ok().context("invalid name")?;
        ensure!(station(&id) && e.file_type()?.is_dir() && e.path().join("complete").is_file());
        ids.push(id);
    }
    ensure!(ids.len() == 1356);
    let work = create(out)?;
    for sub in ["inputs", "private"] {
        fs::create_dir(work.join(sub))?;
    }
    let sites: BTreeMap<_, _> = ids
        .par_iter()
        .map(|id| -> Result<_> {
            let site = export_site(&root.join(id), &work, id).with_context(|| id.clone())?;
            Ok((id.clone(), site))
        })
        .collect::<Result<_>>()?;
    let report = check(&sites)?;
    let subset = sample(&catalog, &sites, &work)?;
    let mut roster = "station,element,fifty,sha256\n".to_string();
    let mut private = String::new();
    for (id, s) in sites {
        for (key, x, y) in s.entries {
            roster.push_str(&format!(
                "{id},{},{},{x}\n",
                &key[12..],
                usize::from(subset.contains(&id))
            ));
            private.push_str(&format!("{key},{x},{y}\n"));
        }
    }
    ensure!(
        digest(roster.as_bytes()) == ROSTER && digest(private.as_bytes()) == PRIVATE,
        "unrecognized fixture"
    );
    fs::write(work.join("inputs/roster.csv"), roster)?;
    fs::write(work.join("private/manifest.csv"), private)?;
    fs::write(work.join("preflight.json"), &report)?;
    fs::rename(work, out)?;
    print!("{report}");
    Ok(())
}

#[test]
fn clipped_calendar() {
    calendar().unwrap();
    let local = |utc: i32, offset: i32| (utc + offset).div_euclid(24);
    assert_eq!(local(7, -8), -1);
    assert_eq!(local(8, -8), 0);
    assert_eq!(local(24 * 182 + 8, -8), 182);
    let prism = |t: i32| (t + 12).div_euclid(24);
    assert_eq!((prism(11), prism(12)), (0, 1));
    assert_eq!(local(HOURS as i32 - 1, -8), 16801);
}
