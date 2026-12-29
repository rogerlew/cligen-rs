//! ERA5 hourly precipitation for the fixed SNOTEL development window.
use super::*;
pub const START: usize = 140256;
pub const HOURS: usize = 368184 - START + 9;

fn read(key: &str, part: &str, n: usize) -> Result<Vec<u8>> {
    let path = format!("era/precipitation_{part}/{key}");
    let bytes = fs::read(&path).with_context(|| path.clone())?;
    ensure!(bytes.len() == n * 4, "grid width {path}");
    Ok(bytes)
}
fn pack(key: &str) -> Result<()> {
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
    let mut rain = Vec::with_capacity(HOURS);
    for b in raw[4..].chunks_exact(4) {
        let v = f32::from_le_bytes(b.try_into()?);
        ensure!((-0.1..500.).contains(&v), "invalid grid {key} {v}");
        rain.push(v.max(0.) as f64);
    }
    let path = format!("grid/{key}.parquet");
    let mut df = df!("precipitation"=>rain)?;
    ParquetWriter::new(File::create(format!("{path}.tmp"))?)
        .set_parallel(false)
        .finish(&mut df)?;
    fs::rename(format!("{path}.tmp"), &path)?;
    let meta = json!({"source":"Copernicus ERA5 via Open-Meteo","cell":key,"hours":HOURS,
        "first_utc":"1996-01-01T00:00Z","accumulation_shift":1,"units":"mm",
        "end_stamps_sha256":format!("{:x}",Sha256::digest(&raw)), "sha256":digest(Path::new(&path))?});
    fs::write(format!("grid/{key}.json.tmp"), serde_json::to_vec(&meta)?)?;
    fs::rename(format!("grid/{key}.json.tmp"), format!("grid/{key}.json"))?;
    Ok(())
}
pub fn run() -> Result<()> {
    let keys = fs::read_to_string("era/cells")?
        .lines()
        .map(|s| s.replace(' ', "_"))
        .collect::<BTreeSet<_>>();
    ensure!(keys.len() == 404);
    fs::create_dir_all("grid")?;
    keys.par_iter().try_for_each(|s| pack(s))?;
    println!("packed {} cells, {} UTC intervals each", keys.len(), HOURS);
    Ok(())
}
pub fn load(key: &str) -> Result<Vec<f64>> {
    let meta: Value = serde_json::from_slice(&fs::read(format!("grid/{key}.json"))?)?;
    let path = format!("grid/{key}.parquet");
    ensure!(
        meta["cell"] == key
            && meta["hours"] == HOURS
            && meta["units"] == "mm"
            && meta["first_utc"] == "1996-01-01T00:00Z"
            && meta["accumulation_shift"] == 1
            && meta["sha256"] == digest(Path::new(&path))?,
        "invalid receipt {key}"
    );
    let df = ParquetReader::new(File::open(path)?).finish()?;
    let v = df.column("precipitation")?.f64()?;
    ensure!(df.height() == HOURS && v.null_count() == 0);
    let v = v.into_no_null_iter().collect::<Vec<_>>();
    ensure!(v.iter().all(|x| (0.0..500.).contains(x)));
    Ok(v)
}
