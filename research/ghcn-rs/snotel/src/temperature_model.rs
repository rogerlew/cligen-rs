//! Station temperatures in degrees Celsius. The predictor sees only the supplied panel.
use super::*;
type Pair = [f64; 2];
fn frame(path: &str) -> Result<DataFrame> {
    Ok(ParquetReader::new(File::open(path)?)
        .read_parallel(ParallelStrategy::None)
        .finish()?)
}
fn values(df: &DataFrame, k: &str) -> Result<Vec<f64>> {
    Ok(df
        .column(k)?
        .f64()?
        .iter()
        .map(|v| v.unwrap_or(f64::NAN))
        .collect())
}
fn axis(df: &DataFrame, k: &str, start: usize, n: usize) -> Result<()> {
    ensure!(
        df.height() == n
            && df
                .column(k)?
                .i32()?
                .iter()
                .eq((start..start + n).map(|v| Some(v as i32))),
        "calendar {k}"
    );
    Ok(())
}
pub(super) fn era(dir: &str, key: &str, stop: usize) -> Result<Vec<f32>> {
    let path = format!("{dir}/{key}.parquet");
    let m: Value = serde_json::from_slice(&fs::read(format!("{dir}/{key}.json"))?)?;
    ensure!(
        m["cell"] == key
            && m["units"] == "degC"
            && m["variable"] == "temperature_2m"
            && m["hours"] == stop - FIRST + 9
            && m["shift"] == 0
            && m["first_utc"] == "1996-01-01T00:00Z"
            && m["sha256"] == digest(Path::new(&path))?
    );
    let df = frame(&path)?;
    let x = df
        .column("temp")?
        .f32()?
        .into_no_null_iter()
        .collect::<Vec<_>>();
    ensure!(x.len() == stop - FIRST + 9 && x.iter().all(|v| (-100.0..65.0).contains(v)));
    Ok(x)
}
fn prism(roster: &DataFrame, validation: bool) -> Result<Vec<Vec<Pair>>> {
    let days = if validation { 10958 } else { 9498 };
    let meta: Value = serde_json::from_slice(&fs::read("prism/thermal.json")?)?;
    ensure!(
        meta["sha256"] == digest(Path::new("prism/thermal.parquet"))?
            && meta["end_utc"] == 12
            && meta["units"] == "degC"
            && meta["product"] == "AN91d"
            && meta["days"] == days
            && meta["stations"] == if validation { 622 } else { 508 }
    );
    let df = ParquetReader::new(File::open("prism/thermal.parquet")?)
        .with_columns(Some(
            ["id", "lon", "lat", "tmin", "tmax"]
                .map(String::from)
                .to_vec(),
        ))
        .finish()?;
    let mut out = vec![vec![]; roster.height()];
    let ids = df.column("id")?.str()?;
    let lon = df.column("lon")?.f64()?;
    let lat = df.column("lat")?.f64()?;
    let low = df.column("tmin")?.f64()?;
    let high = df.column("tmax")?.f64()?;
    let mut i = 0;
    for (sid, pairs) in out.iter_mut().enumerate() {
        if roster.column("utc_offset")?.i32()?.get(sid) == Some(-9) {
            continue;
        }
        let id = roster.column("id")?.str()?.get(sid);
        let x = roster.column("lon")?.f64()?.get(sid);
        let y = roster.column("lat")?.f64()?.get(sid);
        for _ in 0..days {
            ensure!(
                ids.get(i) == id && lon.get(i) == x && lat.get(i) == y,
                "PRISM site"
            );
            pairs.push([low.get(i).context("min")?, high.get(i).context("max")?]);
            i += 1;
        }
    }
    ensure!(df.height() == i);
    Ok(out)
}
struct Station {
    lat: f64,
    lon: f64,
    z: f64,
    west: usize,
    reserved: bool,
    lo: usize,
    x: Vec<f64>,
    qc: Vec<i32>,
    base: Vec<f64>,
    bounds: Vec<Pair>,
    reliable: Vec<Pair>,
}
impl Station {
    fn load(
        sid: usize,
        r: &DataFrame,
        grids: &BTreeMap<String, Vec<f32>>,
        months: &[usize],
        fill: bool,
    ) -> Result<Self> {
        let int = |k: &str| r.column(k)?.i32()?.get(sid).context("station index");
        let num = |k: &str| r.column(k)?.f64()?.get(sid).context("coordinate");
        let lo = int("lo")? as usize;
        let end = int("stop")? as usize;
        let west = (-int("utc_offset")?) as usize;
        ensure!(
            lo >= FIRST
                && end <= months.len() * 24
                && lo < end
                && (8..=9).contains(&west)
                && int("sid")? as usize == sid
        );
        let path = if fill { "observed" } else { "masked" };
        let df = frame(&format!("{path}/{sid}.parquet"))?;
        axis(&df, "t", lo, end - lo)?;
        let x = values(&df, "temp")?;
        let qc = df
            .column("qc")?
            .i32()?
            .into_no_null_iter()
            .collect::<Vec<_>>();
        ensure!(
            x.len() == qc.len()
                && x.iter().zip(&qc).all(|(v, q)| (v.is_nan() && *q == 0)
                    || ((-65.0..=60.0).contains(v) && (1..=3).contains(q)))
        );
        let daily = frame(&format!("controls/{sid}.parquet"))?;
        axis(&daily, "day", lo.div_ceil(24), end / 24 - lo.div_ceil(24))?;
        let bounds: Vec<Pair> = values(&daily, "low")?
            .into_iter()
            .zip(values(&daily, "high")?)
            .map(|(l, h)| [l, h])
            .collect();
        let ql = daily.column("ql")?.i32()?;
        let qh = daily.column("qh")?.i32()?;
        let reliable = bounds
            .iter()
            .enumerate()
            .map(|(i, &pair)| {
                if matches!(ql.get(i), Some(2 | 3)) && matches!(qh.get(i), Some(2 | 3)) {
                    pair
                } else {
                    [f64::NAN; 2]
                }
            })
            .collect();
        let key = r.column("cell")?.str()?.get(sid).context("cell")?;
        let grid = &grids[key][lo + west - FIRST..end + west - FIRST];
        let mut sums = [(0., 0usize); 288];
        let bin = |i: usize| months[(lo + i) / 24] * 24 + (lo + i) % 24;
        for (i, &v) in x
            .iter()
            .take(END - lo)
            .enumerate()
            .filter(|(_, v)| v.is_finite())
        {
            let b = &mut sums[bin(i)];
            b.0 += v - grid[i] as f64;
            b.1 += 1;
        }
        ensure!(
            sums.iter().all(|s| s.1 >= 30),
            "insufficient month-hour support {sid}"
        );
        let base = grid
            .iter()
            .enumerate()
            .map(|(i, &v)| {
                let (sum, n) = sums[bin(i)];
                v as f64 + sum / n as f64
            })
            .collect();
        Ok(Self {
            lat: num("lat")?,
            lon: num("lon")?,
            z: num("elevation_m")?,
            west,
            reserved: if months.len() * 24 > END {
                r.column("reserved_site")?
                    .bool()?
                    .get(sid)
                    .context("donor status")?
            } else {
                false
            },
            lo,
            x,
            qc,
            base,
            bounds,
            reliable,
        })
    }
    fn peers<'a>(&self, sites: &'a [Station]) -> Vec<(&'a Station, f64)> {
        let mut peers = vec![];
        for other in sites.iter().filter(|s| !s.reserved && s.west == self.west) {
            let h = ((self.lat - other.lat).to_radians() / 2.).sin().powi(2)
                + self.lat.to_radians().cos()
                    * other.lat.to_radians().cos()
                    * ((self.lon - other.lon).to_radians() / 2.).sin().powi(2);
            let km = 12742. * h.sqrt().asin();
            if (1.0..=200.).contains(&km) {
                peers.push((
                    other,
                    1. / ((km * km + 100.) * (1. + ((self.z - other.z) / 500.).powi(2))),
                ));
            }
        }
        peers.sort_by(|a, b| b.1.total_cmp(&a.1));
        peers.truncate(8);
        peers
    }
}
fn residual(t: usize, peers: &[(&Station, f64)]) -> f64 {
    let (mut total, mut weight) = (0., 0.);
    for &(p, w) in peers {
        if let Some(i) = t.checked_sub(p.lo)
            && let Some(x) = p.x.get(i)
            && x.is_finite()
        {
            total += w * (x - p.base[i]);
            weight += w;
        }
    }
    if weight > 0. {
        0.7 * total / weight
    } else {
        0.
    }
}
fn extremes(x: &[f64]) -> Pair {
    x.iter()
        .fold([f64::INFINITY, f64::NEG_INFINITY], |[a, b], &v| {
            [a.min(v), b.max(v)]
        })
}
fn support(x: &[f64]) -> Range<usize> {
    let lo = x.iter().position(|v| v.is_finite()).unwrap();
    let end = x.iter().rposition(|v| v.is_finite()).unwrap() + 1;
    lo..end
}
// A tapered anchor correction avoids carrying a weather anomaly through a long outage.
fn trajectories(s: &Station, sites: &[Station]) -> [Vec<f64>; 3] {
    let mut paths = [s.x.clone(), s.x.clone(), s.x.clone()];
    let nearby = s.peers(sites);
    let estimate = |i| [s.base[i], s.base[i] + residual(s.lo + i, &nearby)];
    let r = support(&s.x);
    let mut i = r.start + 1;
    while i < r.end {
        if s.x[i].is_finite() {
            i += 1;
            continue;
        }
        let l = i - 1;
        while !s.x[i].is_finite() {
            i += 1;
        }
        let left = estimate(l);
        let right = estimate(i);
        for (j, _) in s.x.iter().enumerate().take(i).skip(l + 1) {
            let b = (j - l) as f64 / (i - l) as f64;
            let linear = (1. - b) * s.x[l] + b * s.x[i];
            paths[0][j] = linear;
            let local = estimate(j);
            let taper = |d: usize| 6usize.saturating_sub(d) as f64 / 5.;
            for k in 0..2 {
                paths[k + 1][j] = if i - l == 2 {
                    linear
                } else {
                    local[k]
                        + (1. - b) * taper(j - l) * (s.x[l] - left[k])
                        + b * taper(i - j) * (s.x[i] - right[k])
                };
            }
        }
    }
    paths
}

// Align each complete 24-hour interval in the product clock. The PRISM
// label is the date of the closing noon UTC. AWDB uses local calendar days.
fn adjust(s: &Station, seed: &[f64], pairs: &[Pair], native: bool, months: &[usize]) -> Vec<f64> {
    let mut out = seed.to_vec();
    if pairs.is_empty() {
        return out;
    }
    let offset = if native { 0 } else { 12 - s.west };
    let span = support(&s.x);
    let start = (s.lo + span.start - offset).div_ceil(24) * 24 + offset;
    let end = s.lo + span.end;
    let mut fit = [([0.; 2], 0usize); 12];
    let windows = (start..end)
        .step_by(24)
        .take_while(|a| a + 24 <= end)
        .filter_map(|a| {
            let j = if native {
                a / 24 - s.lo.div_ceil(24)
            } else {
                a / 24 + 1 - FIRST / 24
            };
            let [l, h] = pairs[j];
            (l <= h).then_some((a - s.lo, months[a / 24], [l, h]))
        });
    for (i, m, pair) in windows.clone() {
        if months.len() * 24 > END && s.lo + i + 24 > END {
            continue;
        }
        let x = &s.x[i..i + 24];
        if x.iter().all(|v| v.is_finite()) {
            let sampled = extremes(x);
            for k in 0..2 {
                fit[m].0[k] += sampled[k] - pair[k];
            }
            fit[m].1 += 1;
        }
    }
    for (i, m, pair) in windows {
        let x = &s.x[i..i + 24];
        let (sum, n) = fit[m];
        if n < 30 || x.iter().all(|v| v.is_finite()) {
            continue;
        }
        let [low, high] = std::array::from_fn(|k| pair[k] + sum[k] / n as f64);
        if low > high {
            continue;
        }
        let [a, b] = extremes(&seed[i..i + 24]);
        let whole = x.iter().all(|v| v.is_nan());
        if native && x.iter().any(|&v| v < pair[0] - 1. || v > pair[1] + 1.) {
            continue;
        }
        for (j, v) in x.iter().enumerate() {
            if v.is_finite() {
                continue;
            }
            let t = i + j;
            let y = seed[t];
            let day = (s.lo + t) / 24 * 24;
            if native && !whole {
                out[t] = y.clamp(pair[0], pair[1]);
            } else if native
                || (day >= s.lo + span.start
                    && day + 24 <= end
                    && s.x[day - s.lo..day - s.lo + 24].iter().all(|v| v.is_nan()))
            {
                let q = if b > a { (y - a) / (b - a) } else { 0.5 };
                let weight = if native { 0.85 } else { 0.5 };
                out[t] = y + weight * (low + q * (high - low) - y);
            }
        }
    }
    out
}
// Exploratory S6. Decline the entire daily adjustment on a gross
// disagreement so a single suspect extremum cannot distort the profile.
fn guarded(s: &Station, grid: &[f64], months: &[usize]) -> Vec<f64> {
    let mut out = adjust(s, grid, &s.reliable, true, months);
    let r = support(&s.x);
    let mut i = r.start;
    while i < r.end {
        let end = (i + 24 - (s.lo + i) % 24).min(r.end);
        if (i..end).any(|j| (out[j] - grid[j]).abs() > 10.) {
            out[i..end].copy_from_slice(&grid[i..end]);
        }
        for v in &mut out[i..end] {
            *v = v.clamp(-65., 60.);
        }
        i = end;
    }
    out
}
// An extreme endpoint can overwhelm the hourly bridge. Fall back to
// contemporary, non-target evidence only on the affected missing hours.
fn screen_bridge(s: &Station, sites: &[Station], safe: &[f64]) -> Vec<f64> {
    let near = s.peers(sites);
    let mut out = safe.to_vec();
    for (i, v) in out.iter_mut().enumerate() {
        if s.x[i].is_nan() && (*v - s.base[i]).abs() > 15. {
            let nearby = residual(s.lo + i, &near);
            *v = (s.base[i] + if nearby.abs() <= 8. { nearby } else { 0. }).clamp(-65., 60.);
        }
    }
    out
}
fn predict(
    sid: usize,
    sites: &[Station],
    prism: &[Pair],
    months: &[usize],
    fill: bool,
) -> Result<()> {
    let s = &sites[sid];
    let [linear, local, peer] = trajectories(s, sites);
    let grid = adjust(s, &peer, prism, false, months);
    let native = adjust(s, &peer, &s.bounds, true, months);

    let r = support(&s.x);
    let safe = guarded(s, &grid, months);
    let screened = screen_bridge(s, sites, &safe);
    if months.len() * 24 > END {
        // No surviving station extrema: S6 with an empty native panel
        // is the bounded S3 trajectory. Apply the same S7 fallback.
        let bounded = grid.iter().map(|x| x.clamp(-65., 60.)).collect::<Vec<_>>();
        let outage = screen_bridge(s, sites, &bounded);
        let ticks = r.clone().filter(|&i| s.x[i].is_nan()).collect::<Vec<_>>();
        let hours = ticks.iter().map(|&i| (s.lo + i) as i32).collect::<Vec<_>>();
        let paths = [peer, grid, native, safe, screened, outage];
        for p in &paths {
            ensure!(
                r.clone()
                    .all(|i| p[i].is_finite() && (!s.x[i].is_finite() || p[i] == s.x[i])),
                "invalid series {sid}"
            );
        }
        let [s2, s3, s4, s6, s7, off] =
            paths.map(|p| ticks.iter().map(|&i| p[i]).collect::<Vec<_>>());
        return save(
            format!("pred/{sid}.parquet"),
            df!("sid"=>vec![sid as i32;ticks.len()],"t"=>hours,
            "s2"=>s2,"s3"=>s3,"s4"=>s4,"s6"=>s6,"s7"=>s7,"outage"=>off)?,
        );
    }
    let combined = adjust(s, &grid, &s.bounds, true, months);
    let paths = [linear, local, peer, grid, native, combined, safe, screened];
    for path in &paths {
        ensure!(
            r.clone()
                .all(|i| path[i].is_finite() && (!s.x[i].is_finite() || path[i] == s.x[i])),
            "invalid trajectory {sid}"
        );
    }
    let ticks = r.clone().filter(|&i| s.x[i].is_nan()).collect::<Vec<_>>();
    let hours = ticks.iter().map(|&i| (s.lo + i) as i32).collect::<Vec<_>>();
    if fill {
        let obs = r
            .clone()
            .map(|i| s.x[i].is_finite().then_some(s.x[i]))
            .collect::<Vec<_>>();
        let temp = paths[7][r.clone()].to_vec();
        let review = r
            .clone()
            .map(|i| (paths[6][i] - s.base[i]).abs() > 15.)
            .collect::<Vec<_>>();
        let source = r
            .clone()
            .map(|i| {
                if s.x[i].is_finite() {
                    0i32
                } else if paths[7][i] != paths[6][i] {
                    4
                } else if paths[6][i] != paths[3][i].clamp(-65., 60.) {
                    3
                } else if paths[3][i] != paths[2][i] {
                    2
                } else {
                    1
                }
            })
            .collect::<Vec<_>>();
        let t = (s.lo + r.start..s.lo + r.end)
            .map(|h| h as i32)
            .collect::<Vec<_>>();
        return save(
            format!("filled/{sid}.parquet"),
            df!("sid"=>vec![sid as i32;t.len()],"t"=>t,"observed"=>obs,
            "qc"=>s.qc[r].to_vec(),"temp"=>temp,"method"=>source,"review"=>review)?,
        );
    }
    let [s0, s1, s2, s3, s4, s5, s6, s7] =
        paths.map(|p| ticks.iter().map(|&i| p[i]).collect::<Vec<_>>());
    save(
        format!("pred/{sid}.parquet"),
        df!("sid"=>vec![sid as i32;ticks.len()],"t"=>hours,
        "s0"=>s0,"s1"=>s1,"s2"=>s2,"s3"=>s3,"s4"=>s4,"s5"=>s5,"s6"=>s6,"s7"=>s7)?,
    )
}
pub fn run(fill: bool, validation: bool) -> Result<()> {
    let r = frame("stations.parquet")?;
    ensure!(!(validation && fill) && r.height() == if validation { 652 } else { 534 });
    let stop = if validation { FULL } else { END };
    let months = (0..stop / 24)
        .map(|d| {
            (NaiveDate::from_ymd_opt(1980, 1, 1).unwrap() + Days::new(d as u64)).month0() as usize
        })
        .collect::<Vec<_>>();
    let keys = r
        .column("cell")?
        .str()?
        .iter()
        .flatten()
        .collect::<BTreeSet<_>>();
    ensure!(keys.len() == if validation { 479 } else { 404 });
    let grids = keys
        .par_iter()
        .map(|&k| Ok((k.to_owned(), era("grid", k, stop)?)))
        .collect::<Result<BTreeMap<_, _>>>()?;
    let sites = (0..r.height())
        .into_par_iter()
        .map(|sid| Station::load(sid, &r, &grids, &months, fill))
        .collect::<Result<Vec<_>>>()?;
    drop(grids);
    if validation {
        ensure!(sites.iter().filter(|s| s.reserved).count() == 118);
    }
    let pairs = prism(&r, validation)?;
    fs::create_dir(if fill { "filled" } else { "pred" })?;
    (0..r.height())
        .into_par_iter()
        .try_for_each(|sid| predict(sid, &sites, &pairs[sid], &months, fill))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clip_support_and_bridge() {
        let s = Station {
            lat: 45.,
            lon: -120.,
            z: 1500.,
            lo: FIRST,
            west: 8,
            reserved: false,
            x: vec![f64::NAN, 2., f64::NAN, 6., f64::NAN],
            qc: vec![],
            base: vec![1.; 5],
            bounds: vec![],
            reliable: vec![],
        };
        assert_eq!(support(&s.x), 1..4);
        for p in trajectories(&s, &[]) {
            assert_eq!(p[2], 4.);
            assert!(p[0].is_nan() && p[4].is_nan());
        }
    }
    #[test]
    fn extreme_bracket_does_not_replace_observations() {
        let s = Station {
            lat: 45.,
            lon: -120.,
            z: 1500.,
            lo: FIRST,
            west: 8,
            reserved: false,
            x: vec![58., f64::NAN, 52.],
            qc: vec![],
            base: vec![18.; 3],
            bounds: vec![],
            reliable: vec![],
        };
        assert_eq!(
            screen_bridge(&s, &[], &[58., 55., 52.]),
            vec![58., 18., 52.]
        );
    }
    #[test]
    fn reject_entire_suspect_day() {
        let mut s = Station {
            lat: 45.,
            lon: -120.,
            z: 1500.,
            lo: FIRST,
            west: 8,
            reserved: false,
            x: vec![0.; 24 * 50],
            qc: vec![],
            base: vec![],
            bounds: vec![],
            reliable: vec![[0., 0.]; 50],
        };
        let i = 24 * 40;
        s.x[i..i + 24].fill(f64::NAN);
        let mut grid = vec![0.; s.x.len()];
        grid[i + 1] = 1.;
        s.reliable[40] = [1., 20.];
        assert_eq!(guarded(&s, &grid, &[0; DAYS]), grid);
        s.reliable[40] = [1., 2.];
        assert_eq!(guarded(&s, &grid, &[0; DAYS])[i], 0.85);
    }
    #[test]
    fn noon_utc_adjustment_on_partial_station_calendar() {
        let mut s = Station {
            lat: 45.,
            lon: -120.,
            z: 1500.,
            lo: FIRST + 1,
            west: 8,
            reserved: false,
            x: vec![0.; 24 * 50],
            qc: vec![],
            base: vec![],
            bounds: vec![],
            reliable: vec![],
        };
        let mut grid = vec![[0., 0.]; 51];
        let t = 24 * 40 - 1;
        s.x[t..t + 24].fill(f64::NAN);
        grid[40] = [2., 2.];
        grid[41] = [6., 6.];
        let path = adjust(&s, &vec![0.; s.x.len()], &grid, false, &[0; DAYS]);
        assert_eq!(&path[t..t + 4], &[1.; 4]);
        assert_eq!(&path[t + 4..t + 24], &[3.; 20]);
        assert_eq!(path[t + 24], 0.);
    }
}
