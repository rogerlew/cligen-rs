//! A pinned ERA5 cell for a single development station. Times are UTC interval starts.
use super::*;
pub const START: usize = 341888;
pub const LEN: usize = 26304;
pub const HYBRID: &str = "hybrid:USW00004136";
pub const SELECT: &str = "era5:USW00004136";
const HASH: &str = "11f4415e163aa1421818c82dfd6eb90fd50fa094c9fb3ba9a12098c3d2110cc2";
pub fn contains(t: usize) -> bool {
    (START..START + LEN).contains(&t)
}
fn bin(t: usize, x: f64, rain: bool, months: &[usize]) -> usize {
    if rain {
        if x == 0. {
            0
        } else if x < 0.5 {
            1
        } else if x < 2. {
            2
        } else {
            3
        }
    } else {
        months[t / 24] * 24 + t % 24
    }
}
pub struct Donor<'a> {
    pub id: &'a str,
    pub a: usize,
    pub x: &'a [f64],
    pub w: f64,
}

// Remove each donor's own systematic forecast bias before pooling departures.
fn corrections(inputs: &Path, donors: &[Donor], months: &[usize]) -> Result<Vec<(f64, u8)>> {
    let bytes = verified(
        &inputs.join("donors.csv"),
        "a0c79d890b9bb89f027b60407b67d2ab546632310df369e739e94b366c62ee96",
    )?;
    let mut points: BTreeMap<String, Vec<f64>> = BTreeMap::new();
    for row in csv::Reader::from_reader(bytes.as_slice()).records() {
        let r = row?;
        let cells = points.entry(r[0].to_owned()).or_default();
        let t = r[1].parse::<usize>()?;
        let v = r[2].parse::<f64>()?;
        ensure!(contains(t) && t == START + cells.len() && v.is_finite());
        cells.push(v);
    }
    ensure!(donors.len() == 8 && points.len() == donors.len());
    let mut rows = vec![(0., 0., 0u8); LEN];
    for donor in donors {
        let grid = points.remove(donor.id).context("missing ERA5 donor")?;
        ensure!(grid.len() == LEN);
        let mut count = [0usize; 288];
        let mut sum = [0.; 288];
        let mut residual = Vec::new();
        for (i, x) in grid.iter().enumerate() {
            let t = START + i;
            let Some(&v) = donor.x.get(t.wrapping_sub(donor.a)) else {
                continue;
            };
            if v.is_finite() {
                let k = bin(t, *x, false, months);
                count[k] += 1;
                sum[k] += v - x;
                residual.push((i, k, v - x));
            }
        }
        for (i, k, r) in residual {
            if count[k] < 2 {
                continue;
            }
            let row = &mut rows[i];
            row.0 += (r - sum[k] / count[k] as f64) * donor.w;
            row.1 += donor.w;
            row.2 += 1;
        }
    }
    Ok(rows
        .into_iter()
        .map(|(sum, w, n)| if n > 0 { (sum / w, n) } else { (0., 0) })
        .collect())
}
pub fn forecast(
    inputs: &Path,
    a: usize,
    obs: &[f64],
    rain: bool,
    months: &[usize],
    donors: Option<Vec<Donor>>,
) -> Result<Vec<u8>> {
    let correction = donors
        .as_ref()
        .map(|other| corrections(inputs, other, months))
        .transpose()?;
    let bytes = verified(&inputs.join("era5.csv"), HASH)?;
    ensure!(a <= START && a + obs.len() >= START + LEN);
    let mut cells = Vec::with_capacity(LEN);
    let mut sums = [0.; 288];
    let mut wet = [0usize; 288];
    let mut n = [0usize; 288];
    for (i, row) in csv::Reader::from_reader(bytes.as_slice())
        .records()
        .enumerate()
    {
        let row = row?;
        let t = row[0].parse::<usize>()?;
        ensure!(contains(t) && t == START + i);
        let x = row[1 + usize::from(rain)].parse::<f64>()?;
        ensure!(x.is_finite() && (!rain || x >= 0.));
        let b = bin(t, x, rain, months);
        let v = obs[t - a];
        if v.is_finite() {
            n[b] += 1;
            sums[b] += if rain { v } else { v - x };
            wet[b] += usize::from(rain && v > 0.);
        }
        cells.push((t, x, b));
    }
    ensure!(cells.len() == LEN);
    let mut out = Vec::new();
    for (t, x, b) in cells {
        if !obs[t - a].is_nan() {
            continue;
        }
        let (y, p) = if n[b] == 0 {
            (x, f64::from(rain && x > 0.))
        } else if rain {
            (sums[b] / n[b] as f64, wet[b] as f64 / n[b] as f64)
        } else {
            (x + sums[b] / n[b] as f64, 0.)
        };
        put_u32(&mut out, t);
        let (delta, n) = correction.as_ref().map_or((0., 0), |v| v[t - START]);
        for z in [x, y + delta, p] {
            out.extend(z.to_le_bytes());
        }
        if correction.is_some() {
            out.push(n);
        }
    }
    Ok(out)
}
#[test]
fn local_years() {
    assert_eq!(
        (date(2019, 1, 1) - date(1980, 1, 1)).num_hours() as usize + 8,
        START
    );
    assert_eq!(
        (date(2022, 1, 1) - date(2019, 1, 1)).num_hours() as usize,
        LEN
    );
    assert!(
        !contains(START - 1)
            && contains(START)
            && contains(START + LEN - 1)
            && !contains(START + LEN)
    );
}
