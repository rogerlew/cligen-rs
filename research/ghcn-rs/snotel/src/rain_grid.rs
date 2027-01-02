//! ERA5 hourly precipitation for the fixed SNOTEL development and validation windows.
use super::*;
pub const START: usize = 140256;
pub const HOURS: usize = 368184 - START + 9;

pub const VALIDATION_END: usize = 403248;
const FULL: usize = VALIDATION_END - START + 9;

fn read(key: &str, part: &str, n: usize) -> Result<Vec<u8>> {
    let path = format!("era/precipitation_{part}/{key}");
    let bytes = fs::read(&path).with_context(|| path.clone())?;
    ensure!(bytes.len() == n * 4, "grid width {path}");
    Ok(bytes)
}
fn history(key: &str) -> Result<Vec<u8>> {
    let mut raw = Vec::with_capacity((HOURS + 1) * 4);
    for year in 1996..=2021 {
        let n = if NaiveDate::from_ymd_opt(year, 2, 29).is_some() {
            8784
        } else {
            8760
        };
        raw.extend(read(key, &format!("year_{year}"), n)?);
    }
    // Chunk 904 starts 216 hours before 2022. We need end stamps 00..09 UTC.
    raw.extend_from_slice(&read(key, "chunk_904", 504)?[216 * 4..226 * 4]);
    ensure!(raw.len() == 4 * (HOURS + 1));
    Ok(raw)
}
fn decode(key: &str, raw: &[u8]) -> Result<Vec<f64>> {
    let mut rain = Vec::with_capacity(raw.len() / 4 - 1);
    for b in raw[4..].chunks_exact(4) {
        let v = f32::from_le_bytes(b.try_into()?);
        ensure!((-0.1..500.).contains(&v), "invalid grid {key} {v}");
        rain.push(v.max(0.) as f64);
    }
    Ok(rain)
}
// Chunk 904 overlaps all ten end stamps at the 2022 seam. The
// development cache already discarded the first stamp of 1996.
fn pack(key: &str, extra: Option<&BTreeSet<String>>) -> Result<()> {
    let (mut rain, mut sha) = (Vec::new(), Sha256::new());
    if extra.is_some_and(|keys| !keys.contains(key)) {
        rain = load_from("development", key, HOURS)?;
        sha.update(fs::read(format!("development/{key}.json"))?);
    } else {
        let raw = history(key)?;
        sha.update(&raw);
        rain.extend(decode(key, &raw)?);
    }
    let validation = extra.is_some();
    if validation {
        let mut tail = Vec::new();
        for chunk in 904..=974 {
            tail.extend(read(key, &format!("chunk_{chunk}"), 504)?);
        }
        let seam = decode(key, &tail[215 * 4..226 * 4])?;
        ensure!(rain.ends_with(&seam), "2022 overlap {key}");
        let append = &tail[226 * 4..(226 + FULL - HOURS) * 4];
        sha.update(append);
        rain.extend(decode(key, &tail[225 * 4..(226 + FULL - HOURS) * 4])?);
        ensure!(rain.len() == FULL);
    }
    let hours = rain.len();
    let path = format!("grid/{key}.parquet");
    let mut df = df!("precipitation"=>rain)?;
    ParquetWriter::new(File::create(format!("{path}.tmp"))?)
        .set_parallel(false)
        .finish(&mut df)?;
    fs::rename(format!("{path}.tmp"), &path)?;
    let mut meta = json!({"source":"Copernicus ERA5 via Open-Meteo","cell":key,"hours":hours,
        "first_utc":"1996-01-01T00:00Z","accumulation_shift":1,"units":"mm",
        "end_stamps_sha256":format!("{:x}",sha.finalize()), "sha256":digest(Path::new(&path))?});
    if validation && Path::new(&format!("development/{key}.json")).exists() {
        meta["parent_json_and_extension_sha256"] = meta
            .as_object_mut()
            .unwrap()
            .remove("end_stamps_sha256")
            .unwrap();
    }
    fs::write(format!("grid/{key}.json.tmp"), serde_json::to_vec(&meta)?)?;
    fs::rename(format!("grid/{key}.json.tmp"), format!("grid/{key}.json"))?;
    Ok(())
}
pub fn run(validation: bool) -> Result<()> {
    let keys = fs::read_to_string("era/cells")?
        .lines()
        .map(|s| s.replace(' ', "_"))
        .collect::<BTreeSet<_>>();
    ensure!(keys.len() == if validation { 479 } else { 404 });
    let extra = if validation {
        let cells = fs::read_to_string("era/extra")?
            .lines()
            .map(|s| s.replace(' ', "_"))
            .collect::<BTreeSet<_>>();
        ensure!(cells.len() == 75 && cells.is_subset(&keys));
        Some(cells)
    } else {
        None
    };
    fs::create_dir_all("grid")?;
    keys.par_iter().try_for_each(|s| pack(s, extra.as_ref()))?;
    println!(
        "packed {} cells, {} UTC intervals each",
        keys.len(),
        if validation { FULL } else { HOURS }
    );
    Ok(())
}
pub fn load(key: &str, validation: bool) -> Result<Vec<f64>> {
    load_from("grid", key, if validation { FULL } else { HOURS })
}
fn load_from(dir: &str, key: &str, hours: usize) -> Result<Vec<f64>> {
    let meta: Value = serde_json::from_slice(&fs::read(format!("{dir}/{key}.json"))?)?;
    let path = format!("{dir}/{key}.parquet");
    ensure!(
        meta["cell"] == key
            && meta["hours"] == hours
            && meta["units"] == "mm"
            && meta["first_utc"] == "1996-01-01T00:00Z"
            && meta["accumulation_shift"] == 1
            && meta["sha256"] == digest(Path::new(&path))?,
        "invalid receipt {key}"
    );
    let df = ParquetReader::new(File::open(path)?).finish()?;
    let v = df.column("precipitation")?.f64()?;
    ensure!(df.height() == hours && v.null_count() == 0);
    let v = v.into_no_null_iter().collect::<Vec<_>>();
    ensure!(v.iter().all(|x| (0.0..500.).contains(x)));
    Ok(v)
}
