//! I5 historical atmosphere at the nearest WeatherBench 2 ERA5 grid cell.
//! Only the hourly precipitation sequence supplies the event clock.
use super::*;
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{BufWriter, Write},
};

const FIRST: usize = 87660;
const HOURS: usize = 35016;
const TIMES: usize = HOURS / 6;
const FIELDS: [(&str, &str); 7] = [
    ("surface_pressure", "sp"),
    ("total_column_water_vapour", "tcwv"),
    ("temperature", "t"),
    ("specific_humidity", "q"),
    ("vertical_velocity", "omega"),
    ("u_component_of_wind", "u"),
    ("v_component_of_wind", "v"),
];

fn grid(s: &Site) -> (usize, usize) {
    (
        (s.lon.rem_euclid(360.) / 1.5).round() as usize % 240,
        ((s.lat + 90.) / 1.5).round() as usize,
    )
}

struct Field {
    columns: Vec<Column>,
    sha: String,
}
fn field(src: &Path, count: usize, name: &str, short: &str) -> Result<Field> {
    let levels: &[&str] = match short {
        "sp" | "tcwv" => &[""],
        _ => &["500", "700", "850"],
    };
    let mut values = vec![Vec::with_capacity(count * TIMES); levels.len()];
    let mut hash = Sha256::new();
    for chunk in FIRST / 8..(FIRST + TIMES).div_ceil(8) {
        let block = fs::read(src.join(name).join(chunk.to_string()))
            .with_context(|| format!("{name}/{chunk}"))?;
        ensure!(block.len() == 8 * count * levels.len() * 4);
        hash.update(&block);
        for (i, row) in block.chunks_exact(levels.len() * 4).enumerate() {
            if !(FIRST..FIRST + TIMES).contains(&(chunk * 8 + i / count)) {
                continue;
            }
            for (v, b) in values.iter_mut().zip(row.chunks_exact(4)) {
                let x = f32::from_le_bytes(b.try_into().unwrap());
                ensure!(x.is_finite(), "{name} missing");
                v.push(x);
            }
        }
    }
    ensure!(values.iter().all(|x| x.len() == TIMES * count));
    let columns = values
        .into_iter()
        .zip(levels)
        .map(|(v, l)| Column::new(format!("{short}{l}").into(), v))
        .collect();
    Ok(Field {
        columns,
        sha: format!("{:x}  {name}", hash.finalize()),
    })
}

fn cache(root: &Path, sites: &[Site], out: &Path) -> Result<()> {
    let points = fs::read_to_string(root.join("points"))?;
    ensure!(points.lines().count() == sites.len());
    for (s, line) in sites.iter().zip(points.lines()) {
        let f: Vec<_> = line.split_whitespace().collect();
        ensure!(
            f.len() == 3
                && s.name == f[0]
                && s.lat == f[1].parse::<f64>()?
                && s.lon == f[2].parse::<f64>()?
        );
    }
    let mut cells = BufWriter::new(File::create_new(out.join("cells.csv"))?);
    writeln!(cells, "station,lat,lon,grid_lat,grid_lon,distance_km")?;
    for s in sites {
        let (x, y) = grid(s);
        let g = Site {
            name: String::new(),
            state: String::new(),
            lat: y as f64 * 1.5 - 90.,
            lon: ((x as f64 * 1.5 + 180.) % 360.) - 180.,
            n: 0,
        };
        writeln!(
            cells,
            "{},{},{},{},{},{:.3}",
            s.name,
            s.lat,
            s.lon,
            g.lat,
            g.lon,
            distance(s, &g)
        )?;
    }
    cells.flush()?;
    let fields: Vec<Field> = FIELDS
        .par_iter()
        .map(|(name, short)| field(root, sites.len(), name, short))
        .collect::<Result<_>>()?;
    let mut hash = BufWriter::new(File::create_new(out.join("strips.sha256"))?);
    let n = sites.len() * TIMES;
    let mut df = df!("station"=>(0..n).map(|i|sites[i%sites.len()].name.as_str()).collect::<Vec<_>>(),
        "hour"=>(0..n).map(|i|(i/sites.len()*6) as i32).collect::<Vec<_>>())?;
    for f in fields {
        writeln!(hash, "{}", f.sha)?;
        for c in f.columns {
            df.with_column(c)?;
        }
    }
    hash.flush()?;
    write(&out.join("era5.parquet"), df)
}
fn clocks(q: &Storm) -> [i32; 2] {
    let h = q.span.start + 6;
    let max = q.max();
    let p = q.span.start + q.h.iter().position(|&v| v == max).unwrap() as i32;
    // The 06 and 18 analyses close three hours later. Require close < H.
    [p / 6 * 6, (h - 10).div_euclid(12) * 12 + 6]
}
fn totals(t850: f64, t500: f64, q850: f64) -> Option<f64> {
    if q850 <= 0. {
        return None;
    }
    let e = 850. * q850 / (0.622 + 0.378 * q850);
    let z = (e / 6.112).ln();
    let td = 243.5 * z / (17.67 - z);
    Some(t850 - 273.15 + td - 2. * (t500 - 273.15))
}
const VARS: [&str; 6] = ["tt", "water", "omega700", "omega500", "steering", "shear"];
type Features = [Option<f64>; 6];
fn at(df: &DataFrame, i: usize) -> Result<Features> {
    let value = |name: &str| -> Result<f64> {
        Ok(f64::from(
            df.column(name)?.f32()?.get(i).context("invalid time")?,
        ))
    };
    let sp = value("sp")?;
    let water = value("tcwv")?;
    ensure!((40000.0..115000.).contains(&sp) && (0.0..150.).contains(&water));
    let mut x = [None; 6];
    if sp > 85000. {
        x[0] = totals(value("t850")?, value("t500")?, value("q850")?);
    }
    x[1] = Some(water);
    if sp > 70000. {
        let (u, v, a, b) = (
            value("u700")?,
            value("v700")?,
            value("u500")?,
            value("v500")?,
        );
        x[2] = Some(value("omega700")?);
        x[3] = Some(value("omega500")?);
        x[4] = Some((u + a).hypot(v + b) * 0.5);
        x[5] = Some((u - a).hypot(v - b));
    }
    ensure!(x.iter().flatten().all(|x| x.is_finite()));
    Ok(x)
}
pub(super) fn stage(sites: &[Site], all: &[Storm], out: &Path) -> Result<()> {
    let root = std::env::var("I5_CACHE")?;
    cache(Path::new(&root), sites, out)?;
    let era = read(&out.join("era5.parquet"))?;
    ensure!(era.height() == sites.len() * TIMES);
    let mut df = df!("key"=>all.iter().map(|q|q.key).collect::<Vec<_>>())?;
    for (k, prefix) in ["peak", "early"].into_iter().enumerate() {
        let mut rows = Vec::new();
        let mut hours = Vec::new();
        for q in all {
            let h = clocks(q)[k];
            hours.push(h);
            if h < 0 {
                rows.push([None; 6]);
                continue;
            }
            let i = h as usize / 6 * sites.len() + q.site;
            ensure!(
                era.column("station")?.str()?.get(i) == Some(&sites[q.site].name)
                    && era.column("hour")?.i32()?.get(i) == Some(h)
            );
            rows.push(at(&era, i)?);
        }
        df.with_column(Column::new(format!("{prefix}_hour").into(), hours))?;
        for (j, v) in VARS.iter().enumerate() {
            df.with_column(Column::new(
                format!("{prefix}_{v}").into(),
                rows.iter().map(|x| x[j]).collect::<Vec<_>>(),
            ))?;
        }
    }
    write(&out.join("features.parquet"), df)
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Arm {
    Instability,
    Moisture,
    Ascent,
    Motion,
    Joint,
    Mask,
    Early,
    EarlyMask,
    Terrain,
    TerrainMask,
}
use Arm::*;
impl Arm {
    fn label(self) -> &'static str {
        match self {
            Instability => "instability",
            Moisture => "moisture",
            Ascent => "ascent",
            Motion => "motion",
            Joint => "joint",
            Mask => "mask",
            Early => "early",
            EarlyMask => "early_mask",
            Terrain => "terrain",
            TerrainMask => "terrain_mask",
        }
    }
    fn distance(self, a: Features, b: Features) -> Option<f64> {
        let d = |i: usize, s: f64| -> Option<f64> {
            Some(((a[i]? - b[i]?) / s).clamp(-3., 3.).powi(2))
        };
        Some(match self {
            Instability => d(0, 8.)?,
            Moisture => d(1, 12.)?,
            Ascent => (d(2, 0.25)? + d(3, 0.25)?) * 0.5,
            Motion => (d(4, 8.)? + d(5, 8.)?) * 0.5,
            Terrain | TerrainMask => {
                let t = (d(0, 0.10)? + d(1, 250.)?) * 0.5;
                if matches!(self, TerrainMask) { 0. } else { t }
            }
            Joint | Early | Mask | EarlyMask => {
                let t = Instability.distance(a, b)?
                    + Moisture.distance(a, b)?
                    + Ascent.distance(a, b)?
                    + Motion.distance(a, b)?;
                if matches!(self, Mask | EarlyMask) {
                    0.
                } else {
                    t
                }
            }
        })
    }
    fn pool(self, q: Features, donors: &[Features; K]) -> surface::Pool {
        let weights = donors.map(|d| self.distance(q, d).map(|v| (-0.5 * v).exp()));
        surface::Pool::rain().update(weights, 1)
    }
}
fn pair(name: &str) -> Result<[Arm; 2]> {
    Ok(match name {
        "thermo" => [Instability, Moisture],
        "flow" => [Ascent, Motion],
        "terrain" => [TerrainMask, Terrain],
        "joint" => [Mask, Joint],
        "early" => [EarlyMask, Early],
        _ => anyhow::bail!("unknown I5 group {name}"),
    })
}
pub(super) fn names(name: &str) -> Result<[&'static str; 3]> {
    let [a, b] = pair(name)?;
    Ok(["rain", a.label(), b.label()])
}
fn features(root: &Path, all: &[Storm], group: &str) -> Result<Vec<Features>> {
    let early = group == "early";
    let df = ParquetReader::new(File::open(root.join("features.parquet"))?).finish()?;
    ensure!(df.height() == all.len());
    let prefix = if early { "early" } else { "peak" };
    let hour = df.column(&format!("{prefix}_hour"))?.i32()?;
    // Terrain is a separate two-column experiment with the same event keys.
    let names: &[&str] = if group == "terrain" {
        &["uplift", "exposure"]
    } else {
        &VARS
    };
    let cols = names
        .iter()
        .map(|name| Ok(df.column(&format!("{prefix}_{name}"))?.f64()?))
        .collect::<Result<Vec<_>>>()?;
    all.iter()
        .enumerate()
        .map(|(i, q)| {
            ensure!(
                df.column("key")?.u64()?.get(i) == Some(q.key)
                    && hour.get(i) == Some(clocks(q)[early as usize])
            );
            let v: Features = std::array::from_fn(|j| cols.get(j).and_then(|col| col.get(i)));
            ensure!(v.iter().flatten().all(|n| n.is_finite()));
            Ok(v)
        })
        .collect()
}
pub(super) fn predict(
    out: &Path,
    all: &[Storm],
    obs: &[Vec<i32>],
    ids: &[Vec<i32>],
    group: &str,
) -> Result<()> {
    let arms = pair(group)?;
    let x = features(out, all, group)?;
    let pools: Vec<_> = ids
        .par_iter()
        .enumerate()
        .map(|(i, v)| {
            let donors = std::array::from_fn(|j| x[v[j] as usize]);
            arms.map(|arm| arm.pool(x[i], &donors))
        })
        .collect();
    let rows: Vec<_> = all
        .par_iter()
        .enumerate()
        .map(|(i, q)| surface::sample(q, &ids[i], all, obs, &pools[i]))
        .collect();
    let (samples, first): (Vec<_>, Vec<_>) = rows.into_iter().unzip();
    let mut df = df!("key"=>all.iter().map(|q|q.key).collect::<Vec<_>>(),"summaries"=>samples,"first"=>first)?;
    for (j, arm) in arms.iter().enumerate() {
        df.with_column(Column::new(
            format!("use_{}", arm.label()).into(),
            pools.iter().map(|p| p[j].level).collect::<Vec<_>>(),
        ))?;
        df.with_column(Column::new(
            format!("ess_{}", arm.label()).into(),
            pools.iter().map(|p| p[j].effective).collect::<Vec<_>>(),
        ))?;
    }
    write(&out.join("draws.parquet"), df)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_tied_peak_and_strict_assimilation_close() {
        let storm = |h| {
            let mut rain = vec![0; 14];
            rain[6..8].fill(100);
            Storm::new(0, 1, h - 6, rain)
        };
        assert_eq!(clocks(&storm(9)), [6, -6]);
        assert_eq!(clocks(&storm(10)), [6, 6]);
        assert_eq!(clocks(&storm(11)), [6, 6]);
        assert_eq!(clocks(&storm(21)), [18, 6]);
        assert_eq!(clocks(&storm(22)), [18, 18]);
        for h in 6..HOURS as i32 - 7 {
            let [p, e] = clocks(&storm(h));
            assert_eq!(p, h - h % 6);
            assert_eq!(e.rem_euclid(12), 6);
            assert!(e + 3 < h && h <= e + 15);
        }
    }
    #[test]
    fn pressure_mask_and_vector_winds() -> Result<()> {
        let q = 0.622 * 6.112 / (850. - 0.378 * 6.112);
        assert!((totals(283.15, 253.15, q).unwrap() - 50.).abs() < 1e-10);
        assert_eq!(totals(283.15, 253.15, 0.), None);
        let df = df!("sp"=>[70000f32,85000.,85001.],"tcwv"=>[20f32;3],
            "t850"=>[283.15f32;3],"t500"=>[253.15f32;3],"q850"=>[q as f32;3],
            "omega700"=>[-0.25f32;3],"omega500"=>[0.5f32;3],
            "u700"=>[3f32;3],"v700"=>[4f32;3],"u500"=>[-3f32;3],"v500"=>[-4f32;3])?;
        assert_eq!(at(&df, 0)?, [None, Some(20.), None, None, None, None]);
        assert_eq!(
            at(&df, 1)?,
            [None, Some(20.), Some(-0.25), Some(0.5), Some(0.), Some(10.)]
        );
        assert!(at(&df, 2)?[0].is_some());
        Ok(())
    }
    #[test]
    fn controls_share_eligibility_and_back_off_below_32() {
        let q = [Some(0.); 6];
        let b = [
            Some(8.),
            Some(12.),
            Some(0.25),
            Some(-0.25),
            Some(8.),
            Some(8.),
        ];
        assert_eq!(Joint.distance(q, b), Some(4.));
        assert_eq!(EarlyMask.distance(q, b), Some(0.));
        assert_eq!(Ascent.distance(q, [Some(1.); 6]), Some(9.));
        let hills = [Some(0.1), Some(-250.), None, None, None, None];
        assert_eq!(Terrain.distance(q, hills), Some(1.));
        assert_eq!(TerrainMask.distance(q, hills), Some(0.));
        assert_eq!(TerrainMask.distance(q, [None; 6]), None);
        let mut donors = [[None; 6]; K];
        donors[..31].fill(q);
        for arm in [Joint, Mask, Early, EarlyMask] {
            assert_eq!(arm.pool(q, &donors).level, 0);
            assert_eq!(arm.pool([None; 6], &[q; K]).level, 0);
        }
        donors[31] = b;
        assert_eq!(Joint.pool(q, &donors).level, 1);
        assert_eq!(Mask.pool(q, &donors).effective, 32.);
        assert!(Joint.pool(q, &donors).effective < 32.);
    }
    #[test]
    fn nearest_cell_on_zero_to_360_grid() {
        let mut s = Site {
            name: String::new(),
            state: String::new(),
            lat: 31.62,
            lon: -102.81,
            n: 0,
        };
        assert_eq!(grid(&s), (171, 81));
        s.lon = -0.1;
        assert_eq!(grid(&s).0, 0);
    }
}
