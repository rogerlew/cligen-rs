//! Trusted export of five short-window development gauges. No target reports.
use super::*;
const START: usize = 341888;
const LEN: usize = 26304;
// Station, accepted hours independently counted from gaps, frozen block digest.
const GAUGES: [(&str, usize, &str); 5] = [
    (
        "USW00024157",
        26068,
        "7144394a6805b52e1b2d569c46042f542d4bddd2529df0de8744ccf54c0c9f68",
    ),
    (
        "USW00094176",
        26048,
        "81be86600c789137522f8501ffb22a06ffc5960ce85d5e2dbf936dff8d36b9be",
    ),
    (
        "USW00094119",
        26054,
        "5262842444bb7c69f330f0b572ec9b75caa839bceb50492a6992d1273043cafb",
    ),
    (
        "USW00024149",
        25934,
        "ef60e6422044286855f9d3ef80318223e44f730160e029d99c60a16ad4405630",
    ),
    (
        "USW00024154",
        26113,
        "cf29e588f3afb5edc5428a628be754d7484dc5dabeda34e9654aa904f0ad5701",
    ),
];

pub fn export(hourly: &Path, output: &Path) -> Result<()> {
    let ids = GAUGES.map(|(id, _, _)| id.to_owned());
    let sources = inventory(hourly, &ids)?;
    let data = GAUGES
        .par_iter()
        .map(|&(id, accepted, want)| -> Result<Vec<u8>> {
            let mut station = Station::new();
            for f in sources
                .get(id)
                .context("missing source")?
                .iter()
                .filter(|f| (2019..=2022).contains(&f.year))
            {
                station.ingest(f, id)?;
            }
            let mut x = screen::pilot_rain(station, START, START + LEN);
            ensure!(
                x.iter().filter(|x| x.is_finite()).count() == accepted
                    && 100 * accepted >= 95 * LEN,
                "{id} window mismatch"
            );
            let blocks = fs::read(
                hourly
                    .join("national/mask-1397b0e217b4e086/dev")
                    .join(id)
                    .join("blocks.csv"),
            )?;
            ensure!(format!("{:x}", Sha256::digest(&blocks)) == want);
            for row in csv::ReaderBuilder::new()
                .has_headers(false)
                .from_reader(blocks.as_slice())
                .records()
            {
                let row = row?;
                ensure!(&row[0] == id && &row[3] == "dev");
                let a = row[1].parse::<usize>()?;
                let b = a + row[2].parse::<usize>()?;
                if a < START + LEN && b > START {
                    x[a.max(START) - START..b.min(START + LEN) - START].fill(f64::NAN);
                }
            }
            let mut buffer = id.as_bytes().to_vec();
            eprintln!(
                "{id} {accepted} accepted, {} visible",
                x.iter().filter(|v| v.is_finite()).count()
            );
            for value in x {
                buffer.extend(value.to_le_bytes());
            }
            Ok(buffer)
        })
        .collect::<Result<Vec<_>>>()?
        .concat();
    let mut file = File::create_new(output)?;
    file.write_all(&data)?;
    eprintln!("export {:x}", Sha256::digest(&data));
    Ok(())
}

// The fixed station-year list is derived from gap metadata, never from target answers.
const ANNUAL: &str = "c8d25eacf84403f36c123796a0c96d90451f0891498b988ff1d6ec0620401377";
const MASKS: &str = "b1ad75549fe46e37e0655b5ce745591784c9c600c62e74a546211f5087865e95";
fn hour(year: i32) -> usize {
    use chrono::NaiveDate;
    (NaiveDate::from_ymd_opt(year, 1, 1).unwrap() - NaiveDate::from_ymd_opt(1980, 1, 1).unwrap())
        .num_hours() as usize
}

pub fn annual(hourly: &Path, output: &Path, plan: &Path) -> Result<()> {
    let raw = fs::read(plan)?;
    ensure!(
        format!("{:x}", Sha256::digest(&raw)) == ANNUAL,
        "unknown gauge cohort"
    );
    let mut years: BTreeMap<String, BTreeMap<i32, usize>> = BTreeMap::new();
    for row in csv::Reader::from_reader(raw.as_slice()).records() {
        let row = row?;
        let year = row[1].parse::<i32>()?;
        let valid = row[3].parse::<usize>()?;
        let hours = hour(year + 1) - hour(year);
        ensure!(hours == row[2].parse::<usize>()? && valid * 100 >= 95 * hours && valid <= hours);
        ensure!(
            years
                .entry(row[0].to_owned())
                .or_default()
                .insert(year, valid)
                .is_none()
        );
    }
    let mut masks = BTreeMap::new();
    let mut hash = Sha256::new();
    for id in years.keys() {
        ensure!(mask::role(id) == "dev");
        let path = hourly
            .join("national/mask-1397b0e217b4e086/dev")
            .join(id)
            .join("blocks.csv");
        ensure!(path.symlink_metadata()?.is_file());
        let data = fs::read(path)?;
        hash.update(id);
        hash.update(&data);
        masks.insert(id, data);
    }
    ensure!(
        format!("{:x}", hash.finalize()) == MASKS,
        "changed outage masks"
    );
    let ids: Vec<_> = years.keys().cloned().collect();
    let sources = inventory(hourly, &ids)?;
    ensure!(sources.len() == ids.len() && !output.exists());
    let work = output.with_extension("partial");
    fs::create_dir(&work)?;
    let stats = ids
        .par_iter()
        .map(|id| -> Result<_> {
            let periods = &years[id];
            let mut station = Station::new();
            // End-stamped records can arrive on the first day of the following year.
            for f in &sources[id] {
                if periods.contains_key(&f.year) || periods.contains_key(&(f.year - 1)) {
                    station.ingest(f, id)?;
                }
            }
            let mut excluded = vec![false; HOURS];
            for row in csv::ReaderBuilder::new()
                .has_headers(false)
                .from_reader(masks[id].as_slice())
                .records()
            {
                let r = row?;
                ensure!(&r[0] == id && &r[3] == "dev");
                let start = r[1].parse::<usize>()?;
                let end = start + r[2].parse::<usize>()?;
                ensure!(start < end && end <= HOURS);
                excluded[start..end].fill(true);
            }
            let rain = screen::pilot_rain(station, 0, HOURS);
            let mut body = Vec::new();
            let mut visible = 0;
            for (&year, &expected) in periods {
                let span = hour(year)..hour(year + 1);
                let count = rain[span.clone()].iter().filter(|x| x.is_finite()).count();
                ensure!(
                    count == expected,
                    "{id} {year} expected {expected} got {count}"
                );
                body.extend(year.to_le_bytes());
                for i in span {
                    let x = if excluded[i] { f64::NAN } else { rain[i] };
                    visible += usize::from(x.is_finite());
                    body.extend(x.to_le_bytes());
                }
            }
            fs::write(work.join(id), &body)?;
            Ok((format!("{id},{:x}\n", Sha256::digest(&body)), visible))
        })
        .collect::<Result<Vec<_>>>()?;
    let manifest = stats.iter().map(|x| x.0.as_str()).collect::<String>();
    fs::write(work.join("manifest.csv"), &manifest)?;
    fs::rename(work, output)?;
    eprintln!(
        "{} gauges, {} visible observations, manifest {:x}",
        stats.len(),
        stats.iter().map(|x| x.1).sum::<usize>(),
        Sha256::digest(manifest.as_bytes())
    );
    Ok(())
}
