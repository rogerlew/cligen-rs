use super::*;
const VARIABLES: [&str; 6] = [
    "temperature_2m",
    "dew_point_2m",
    "precipitation",
    "wind_u_component_10m",
    "wind_v_component_10m",
    "shortwave_radiation",
];
pub(super) fn cell(lat: f64, lon: f64) -> String {
    format!(
        "{}_{}",
        ((lat + 90.) * 4.).round() as i32,
        ((lon + 180.) * 4.).round() as i32
    )
}
fn variable(key: &str, k: usize) -> Result<Vec<f64>> {
    let mut x = Vec::with_capacity(LEN + 1);
    for i in (1996..=2021).chain(904..=974) {
        let (chunk, width, skip) = if i > 1000 {
            (format!("year_{i}"), if i % 4 == 0 { 8784 } else { 8760 }, 0)
        } else {
            (format!("chunk_{i}"), 504, if i == 904 { 216 } else { 0 })
        };
        let path = format!("era/{}_{chunk}/{key}", VARIABLES[k]);
        let bytes = fs::read(&path).with_context(|| path.clone())?;
        ensure!(bytes.len() == width * 4, "width {path}");
        for b in bytes[skip * 4..].chunks_exact(4) {
            let v = f32::from_le_bytes(b.try_into()?) as f64;
            ensure!(
                v.is_finite()
                    && v.abs()
                        <= if k == 5 {
                            1600.
                        } else if k == 2 {
                            500.
                        } else {
                            150.
                        },
                "grid {path}: {v}"
            );
            if (k == 2 || k == 5) && v < 0. {
                ensure!(v >= -0.1, "negative accumulation {v}");
            }
            x.push(if k == 2 || k == 5 { v.max(0.) } else { v });
        }
    }
    let shift = usize::from(k == 2 || k == 5);
    ensure!(x.len() >= LEN + 1);
    Ok(x[shift..LEN + shift].to_vec())
}
pub(super) fn pack(targets: &[Target], donors: bool) -> Result<()> {
    fs::create_dir_all("grid")?;
    let keys = if donors {
        fs::read_to_string("era/donors")?
            .lines()
            .map(|s| s.replace(' ', "_"))
            .collect::<Vec<_>>()
    } else {
        targets.iter().map(|s| cell(s.lat, s.lon)).collect()
    };
    keys.par_iter().try_for_each(|key|->Result<()>{
 let path=format!("grid/{key}.parquet");
 let mut df=df!("hr"=>(FIRST as i32..HOURS as i32).collect::<Vec<_>>())?;
 let n=if donors{2}else{6};
 for (k,name) in VARIABLES.iter().enumerate().take(n){df.with_column(Column::new((*name).into(),variable(key,k)?))?;}
 write(Path::new(&path),df)?;
 let digest=hash(&fs::read(path)?);
 fs::write(format!("grid/{key}.json"),format!(r#"{{"source":"Copernicus ERA5 via Open-Meteo","cell":"{key}","hours":{LEN},"first_hour_since_1980":{FIRST},"accumulation_shift":1,"sha256":"{digest}"}}"#))?;
 Ok(())
 })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chunk_boundary() {
        let hour = hour("2022-01-01 00:00:00", 0).unwrap() + 87648;
        assert_eq!((hour / 504, hour % 504), (904, 216));
        assert_eq!((HOURS + 87648) / 504, 974);
    }
}
