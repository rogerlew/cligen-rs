//! ERA5 through Open-Meteo. Hourly accumulations use end stamps.
use super::*;
pub const N: usize = 26_304;
const FIELDS: [&str; 5] = [
    "temperature_2m",
    "dew_point_2m",
    "precipitation",
    "wind_u_component_10m",
    "wind_v_component_10m",
];
fn load(key: &str, field: &str) -> Result<Vec<f64>> {
    let mut x = Vec::with_capacity(N + 504);
    for (chunk, n, skip) in [
        ("year_2019", 8760, 0),
        ("year_2020", 8784, 0),
        ("year_2021", 8760, 0),
        ("chunk_904", 504, 216),
    ] {
        let p = format!("era/{field}_{chunk}/{key}");
        let bytes = fs::read(&p).with_context(|| p.clone())?;
        ensure!(bytes.len() == 4 * n);
        for b in bytes[skip * 4..].chunks_exact(4) {
            let v = f32::from_le_bytes(b.try_into()?) as f64;
            ensure!(v.is_finite() && v.abs() < 500., "invalid {p}");
            x.push(v);
        }
    }
    // Jan 1, 2022 UTC hours 00 through 08 cover the last local standard day.
    if field == "precipitation" {
        x.remove(0);
        for v in &mut x {
            ensure!(*v >= -0.1);
            *v = v.max(0.);
        }
    }
    x.truncate(N + 9);
    Ok(x)
}
fn pack_cell(row: &str) -> Result<()> {
    let key = row.replace(' ', "_");
    let mut columns = Vec::with_capacity(FIELDS.len());
    for field in FIELDS {
        columns.push(Column::new(field.into(), load(&key, field)?));
    }
    let mut df = DataFrame::new(N + 9, columns)?;
    let path = format!("grid/{key}.parquet");
    ParquetWriter::new(File::create(format!("{path}.tmp"))?)
        .set_parallel(false)
        .finish(&mut df)?;
    fs::rename(format!("{path}.tmp"), &path)?;
    let receipt = json!({
        "source": "Copernicus ERA5 via Open-Meteo",
        "cell": key,
        "first_utc": "2019-01-01T00:00Z",
        "hours": N+9,
        "accumulation_shift": 1,
        "sha256": digest(Path::new(&path))?
    });
    fs::write(format!("grid/{key}.json"), serde_json::to_vec(&receipt)?)?;
    Ok(())
}

pub fn run() -> Result<()> {
    fs::create_dir_all("grid")?;
    fs::read_to_string("era/cells")?
        .par_lines()
        .try_for_each(pack_cell)
}
