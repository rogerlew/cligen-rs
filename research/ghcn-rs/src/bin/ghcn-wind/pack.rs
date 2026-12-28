use super::*;
use sha2::{Digest, Sha256};
use std::fmt::Write as _;
fn component(root: &Path, axis: char, lat: f64, lon: f64) -> Result<Vec<f64>> {
    let (y, x) = ((lat + 90.) * 4., (lon + 180.) * 4.);
    let mut out = vec![0.; N];
    for j in 0..=1 {
        for k in 0..=1 {
            let weight = (1. - (y.fract() - j as f64).abs()) * (1. - (x.fract() - k as f64).abs());
            let mut pos = 0;
            for (name, n, start, stop) in [
                ("year_2019", 8760, 8, 8760),
                ("year_2020", 8784, 0, 8784),
                ("year_2021", 8760, 0, 8760),
                ("chunk_904", 504, 216, 224),
            ] {
                let file = root.join(format!(
                    "met/{axis}_{name}/{}_{}",
                    y as usize + j,
                    x as usize + k
                ));
                let data = fs::read(&file).with_context(|| file.display().to_string())?;
                ensure!(data.len() == 4 * n, "bad OM length");
                for bytes in data[4 * start..4 * stop].chunks_exact(4) {
                    let z = f32::from_le_bytes(bytes.try_into()?) as f64;
                    ensure!(z.abs() < 150., "missing ERA5");
                    out[pos] += weight * z;
                    pos += 1;
                }
            }
            ensure!(pos == N);
        }
    }
    Ok(out)
}
pub fn run(root: &Path) -> Result<()> {
    let z: Vec<f64> = fs::read_to_string(root.join("elevation"))?
        .lines()
        .map(str::parse)
        .collect::<std::result::Result<_, _>>()?;
    let land = fs::read_to_string(root.join("land"))?;
    ensure!(z.len() == 170 * 745 && land.lines().count() == 170);
    let cache = root.join("cache");
    fs::create_dir(&cache)?;
    let rows = land
        .lines()
        .collect::<Vec<_>>()
        .par_iter()
        .enumerate()
        .map(|(i, row)| pack_site(root, &cache, row, &z[i * 745..(i + 1) * 745]))
        .collect::<Result<Vec<_>>>()?;
    fs::write(cache.join("terrain"), rows.concat())?;
    Ok(())
}

fn pack_site(root: &Path, cache: &Path, row: &str, e: &[f64]) -> Result<String> {
    let f: Vec<_> = row.split_whitespace().collect();
    ensure!(f.len() == 5);
    let id = f[0];
    ensure!(id.len() == 11 && id.bytes().all(|c| c.is_ascii_alphanumeric()));
    if id == "USM00074455" {
        return Ok(String::new());
    }
    let lat = f[1].parse()?;
    let lon = f[2].parse()?;

    let valid = e.iter().all(|v| (-500.0..6500.).contains(v))
        && (e[0] - f[3].parse::<f64>()?).abs() <= 100.;
    let tpi = if valid {
        e[0] - e[721..].iter().sum::<f64>() / 24.
    } else {
        0.
    };
    let mut rec = format!("{id} {lat} {lon} {} {tpi}", u8::from(valid));
    for ray in e[1..721].chunks_exact(10) {
        let sx = if valid {
            ray.iter()
                .enumerate()
                .map(|(k, h)| (h - e[0]).atan2(30. * (k + 1) as f64).to_degrees())
                .fold(f64::NEG_INFINITY, f64::max)
        } else {
            0.
        };
        write!(rec, " {sx}")?;
    }
    rec.push('\n');
    let file = cache.join(format!("{id}.parquet"));
    write(
        &file,
        df!("hour"=>(START..START+N as i32).collect::<Vec<_>>(),"u"=>component(root,'u',lat,lon)?,"v"=>component(root,'v',lat,lon)?)?,
    )?;
    let hash = Sha256::digest(fs::read(file)?);
    fs::write(
        cache.join(format!("{id}.json")),
        format!(
            r#"{{"station":"{id}","lat":{lat},"lon":{lon},"source":"Open-Meteo Copernicus ERA5 10m bilinear","units":"m/s","utc_epoch":"1980-01-01T00:00Z","start_hour":{START},"count":{N},"sha256":"{hash:x}"}}"#
        ),
    )?;
    Ok(rec)
}
