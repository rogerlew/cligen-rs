use super::*;
#[derive(Debug)]
pub(super) struct Link {
    pub id: String,
    pub cell: String,
    pub distance: f64,
    pub dz: f64,
    pub weight: f64,
}
pub(super) struct Axis {
    pub start: usize,
    pub bin: Vec<usize>,
    pub season: Vec<[f64; 4]>,
}
impl Axis {
    pub fn new(start: usize, end: usize) -> Self {
        let mut bin = Vec::new();
        let mut season = Vec::new();
        for hr in start..end {
            let date = NaiveDate::from_ymd_opt(1980, 1, 1).unwrap()
                + chrono::Duration::days((hr / 24) as i64);
            bin.push(date.month0() as usize * 24 + hr % 24);
            let (a, b) = (std::f64::consts::TAU * date.ordinal0() as f64 / 365.25).sin_cos();
            let (c, d) = (std::f64::consts::TAU * (hr % 24) as f64 / 24.).sin_cos();
            season.push([a, b, c, d]);
        }
        Self { start, bin, season }
    }
    pub fn days(&self, west: usize) -> impl Iterator<Item = usize> {
        let offset = (west + 24 - self.start % 24) % 24;
        (offset..=self.bin.len() - 24).step_by(24)
    }
    pub fn label(&self, i: usize) -> usize {
        (self.start + i + 12 - FIRST) / 24
    }
}
fn terrain() -> Result<BTreeMap<String, [f64; 3]>> {
    let mut land = BTreeMap::new();
    for r in csv::ReaderBuilder::new()
        .has_headers(false)
        .from_path("dem/topography")?
        .records()
    {
        let r = r?;
        land.insert(
            r[0].to_owned(),
            [r[2].parse()?, r[3].parse()?, r[4].parse()?],
        );
    }
    Ok(land)
}
pub(super) fn links(s: &Target, k: &str) -> Result<Vec<Link>> {
    let mut v = vec![];
    let terrain = terrain()?;
    let a = terrain[&s.id];
    for row in csv::Reader::from_path("edges.csv")?.records() {
        let r = row?;
        if r[0] != s.id || &r[6] != k {
            continue;
        }
        let distance = r[2].parse::<f64>()?;
        let dz = (r[5].parse::<f64>()? - s.z) / 1000.;
        let b = terrain[&r[1]];
        let weight = (-dz.abs() / 0.75
            - (a[2] - b[2]).abs() / 200.
            - (a[0] - b[0]).hypot(a[1] - b[1]) / 0.25)
            .exp()
            / distance.powi(2);
        ensure!(r[1] != s.id && (1000.0..=300000.0).contains(&distance));
        v.push(Link {
            id: r[1].into(),
            cell: grid::cell(r[3].parse()?, r[4].parse()?),
            distance,
            dz,
            weight,
        });
    }
    ensure!(v.len() <= 8);
    Ok(v)
}
pub(super) fn panel(s: &Target, e: &Link, field_name: &str) -> Result<Vec<f64>> {
    let df = frame(format!("screen/{}/panels.parquet", e.id))?;
    let mut v = vec![f64::NAN; s.len()];
    for i in 0..df.height() {
        if field(&df, "element", i)? == field_name {
            let start = df.column("a")?.i32()?.get(i).context("panel offset")? as usize;
            let x = list(&df, "vals", i)?;
            let a = start.max(s.lo);
            let b = (start + x.len()).min(s.hi);
            if a < b {
                v[a - s.lo..b - s.lo].copy_from_slice(&x[a - start..b - start]);
            }
            return Ok(v);
        }
    }
    bail!("missing {field_name} for {}", e.id)
}
pub(super) fn weather(s: &Target, key: &str, name: &str) -> Result<Vec<f64>> {
    let file = format!("grid/{key}.parquet");
    let df = ParquetReader::new(File::open(&file).with_context(|| file.clone())?)
        .with_columns(Some(vec![name.into()]))
        .read_parallel(ParallelStrategy::None)
        .finish()?;
    ensure!(df.height() == LEN);
    Ok(col(&df, name)?[s.range()].to_vec())
}
pub(super) struct Prism {
    pub air: Vec<[f64; 2]>,
    pub dew: Vec<f64>,
}
pub(super) fn prism(s: &Target) -> Result<Option<Prism>> {
    if !s.prism {
        return Ok(None);
    }
    let df = frame("prism/grid.parquet")?;
    let tail = frame("tail.parquet")?;
    for i in 0..df.height() {
        if field(&df, "station", i)? != s.id {
            continue;
        }
        ensure!(field(&tail, "station", i)? == s.id);
        let mut air: Vec<_> = list(&df, "lo", i)?
            .into_iter()
            .zip(list(&df, "hi", i)?)
            .map(|(a, b)| [a, b])
            .collect();
        let dew = list(&df, "dew", i)?;
        air.push([col(&tail, "lo")?[i], col(&tail, "hi")?[i]]);
        ensure!(
            air.len() == 10959
                && dew.len() == 10958
                && air
                    .iter()
                    .all(|&[a, b]| a.is_finite() && b.is_finite() && a <= b)
        );
        return Ok(Some(Prism { air, dew }));
    }
    bail!("missing PRISM {}", s.id)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn noon_and_midnight() {
        let a = Axis::new(FIRST + 7, FIRST + 100);
        assert_eq!(a.days(8).next(), Some(1));
        assert_eq!(a.days(5).next(), Some(22));
        assert_eq!(a.label(4), 0);
        assert_eq!(a.label(5), 1);
        assert_eq!(Axis::new(HOURS - 24, HOURS).label(23), 10958);
    }
}
