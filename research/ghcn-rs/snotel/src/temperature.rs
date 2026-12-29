//! Temperature development and validation panels. Separate the answer projection from prediction.
use super::*;
use chrono::Days;
const FIRST: usize = rain_grid::START;
const END: usize = 368184;
const FULL: usize = rain_grid::VALIDATION_END;
fn save(path: String, mut data: DataFrame) -> Result<()> {
    ParquetWriter::new(File::create(path)?)
        .set_parallel(false)
        .finish(&mut data)?;
    Ok(())
}
fn celsius(f: f64) -> Option<f64> {
    f.is_finite().then_some((f - 32.) * 5. / 9.)
}
fn rank(id: &str, n: usize) -> usize {
    let bytes = Sha256::digest(format!("sntl-temp-v1/{id}/{n}"));
    u64::from_be_bytes(bytes[..8].try_into().unwrap()) as usize
}
fn jan(year: i32) -> usize {
    (NaiveDate::from_ymd_opt(year, 1, 1).unwrap() - NaiveDate::from_ymd_opt(1980, 1, 1).unwrap())
        .num_days() as usize
        * 24
}
// One multiday block per station-year, plus isolated short gaps.
// Require a complete day for deriving sampled extrema, with two visible anchors.
fn gaps(id: &str, lo: usize, x: &[Option<f64>], reserved: Option<bool>) -> Vec<Range<usize>> {
    let mut spans = vec![];
    let mut occupied = vec![false; x.len()];
    for y in 1996..=2025 {
        let take = match reserved {
            None => y <= 2021,
            Some(true) => y <= 2018 || y >= 2022,
            Some(false) => y >= 2022,
        };
        if !take {
            continue;
        }
        let first = jan(y).max(lo.next_multiple_of(24));
        let end = jan(y + 1).min(lo + x.len());
        if first >= end {
            continue;
        }
        let mut dates = (first..end)
            .step_by(24)
            .map(|d| (rank(id, d), d - lo))
            .collect::<Vec<_>>();
        dates.sort_unstable();
        let width = [72, 168, 720][rank(id, y as usize) % 3];
        for n in [width, 24, 23, 12, 5, 2, 1] {
            for &(seed, d) in &dates {
                let stop = d + n.max(24);
                if d == 0
                    || lo + stop > end
                    || stop >= x.len()
                    || occupied[d - 1..=stop].contains(&true)
                    || x[d - 1..=stop].iter().any(Option::is_none)
                {
                    continue;
                }
                let a = d + if n < 24 { (seed / 4096) % (25 - n) } else { 0 };
                spans.push(a..a + n);
                occupied[d..stop].fill(true);
                break;
            }
        }
    }
    spans.sort_by_key(|r| r.start);
    spans
}
fn project(line: &str, sites: &BTreeMap<String, Site>, validation: bool) -> Result<()> {
    let f = line.split_whitespace().collect::<Vec<_>>();
    ensure!(f.len() == 7 + usize::from(validation));
    let reserved = validation.then(|| f[7] == "1");
    let sid = f[0].parse::<i32>()?;
    let site = &sites[f[1]];
    let lo = f[2].parse::<usize>()?;
    let stop = f[3].parse::<usize>()?;
    ensure!(
        lo >= FIRST.max(site.hours.start)
            && stop <= (if validation { FULL } else { END }).min(site.hours.end)
            && lo < stop
    );
    let mut data: Vec<Signal> = (0..CHANNELS.len()).map(|_| Signal::default()).collect();
    load(site, &mut data)?;
    for (j, k) in [0, 16, 17].into_iter().enumerate() {
        data[k].apply_range(k);
        let r = if k == 0 {
            lo..stop
        } else {
            lo.div_ceil(24)..stop / 24
        };
        ensure!(
            r.filter(|&t| data[k].get(t).is_finite()).count() == f[j + 4].parse::<usize>()?,
            "screen count {} {}",
            site.id,
            k
        );
    }
    let mut x = (lo..stop)
        .map(|t| celsius(data[0].get(t)))
        .collect::<Vec<_>>();
    let mut qc = (lo..stop)
        .map(|t| {
            if x[t - lo].is_some() {
                data[0].grades[t] as i32
            } else {
                0
            }
        })
        .collect::<Vec<_>>();
    let mut truth = vec![];
    let mut times = vec![];
    let mut lengths = vec![];
    let mut grades = vec![];
    let mut starts = vec![];
    let mut stops = vec![];
    for r in gaps(&site.id, lo, &x, reserved) {
        starts.push((lo + r.start) as i32);
        stops.push((lo + r.end) as i32);
        let len = r.len() as i32;
        for i in r {
            times.push((lo + i) as i32);
            truth.push(x[i].take().context("hidden gap")?);
            grades.push(std::mem::take(&mut qc[i]));
            lengths.push(len);
        }
    }
    if validation {
        save(
            format!("targets/{sid}.parquet"),
            df!("sid"=>vec![sid;starts.len()],"a"=>starts,"b"=>stops)?,
        )?;
    } else {
        ensure!(!truth.is_empty());
    }
    let hours = (lo as i32..stop as i32).collect::<Vec<_>>();
    save(
        format!("masked/{sid}.parquet"),
        df!("t"=>hours,"temp"=>x,"qc"=>qc)?,
    )?;
    save(
        format!(
            "{}/{sid}.parquet",
            if validation { "sealed" } else { "key" }
        ),
        df!("sid"=>vec![sid;truth.len()],"t"=>times,
         "truth"=>truth,"grade"=>grades,"width"=>lengths)?,
    )?;
    let days = lo.div_ceil(24)..stop / 24;
    let daily = |k: usize| {
        days.clone()
            .map(|d| celsius(data[k].get(d)))
            .collect::<Vec<_>>()
    };
    let grade = |k: usize| {
        days.clone()
            .map(|d| {
                if data[k].get(d).is_finite() {
                    data[k].grades[d] as i32
                } else {
                    0
                }
            })
            .collect::<Vec<_>>()
    };
    save(
        format!("controls/{sid}.parquet"),
        df!("day"=>days.clone().map(|d|d as i32).collect::<Vec<_>>(),
        "low"=>daily(16),"high"=>daily(17),"ql"=>grade(16),"qh"=>grade(17))?,
    )
}
pub fn mask(validation: bool) -> Result<()> {
    let sites = roster()?;
    let text = fs::read_to_string("windows")?;
    ensure!(text.lines().count() == if validation { 652 } else { 534 });
    if validation {
        fs::create_dir("targets")?;
    }
    for dir in [
        "masked",
        "controls",
        if validation { "sealed" } else { "key" },
    ] {
        fs::create_dir(dir)?;
    }
    text.par_lines()
        .try_for_each(|line| project(line, &sites, validation))
}

pub fn grid() -> Result<()> {
    let keys = fs::read_to_string("era/cells")?
        .lines()
        .map(|s| s.replace(' ', "_"))
        .collect::<BTreeSet<_>>();
    ensure!(keys.len() == 404);
    fs::create_dir_all("grid")?;
    keys.par_iter().try_for_each(|key|->Result<()>{
       let mut raw=vec![];
       for y in 1996..=2021{
           let bytes=fs::read(format!("era/temperature_2m_year_{y}/{key}"))?;
           ensure!(bytes.len()==4*(jan(y+1)-jan(y)));
           raw.extend(bytes);
       }
       let tail=fs::read(format!("era/temperature_2m_chunk_904/{key}"))?;
       ensure!(tail.len()==504*4);
       // Instantaneous temperature at 00 through 08 UTC, no end-stamp shift.
       raw.extend(&tail[216*4..225*4]);
       let x=raw.chunks_exact(4).map(|b|f32::from_le_bytes(b.try_into().unwrap())).collect::<Vec<_>>();
       ensure!(x.len()==END-FIRST+9&&x.iter().all(|v|(-100.0..65.0).contains(v)));
       let path=format!("grid/{key}.parquet");
       save(format!("{path}.tmp"),df!("temp"=>x)?)?;
       fs::rename(format!("{path}.tmp"),&path)?;
       let meta=json!({"source":"Copernicus ERA5 via Open-Meteo","variable":"temperature_2m","cell":key,
         "units":"degC","first_utc":"1996-01-01T00:00Z","hours":END-FIRST+9,"shift":0,
         "raw_sha256":format!("{:x}",Sha256::digest(&raw)),"sha256":digest(Path::new(&path))?});
       fs::write(format!("grid/{key}.json"),serde_json::to_vec(&meta)?)?;
       Ok(())
    })
}

#[path = "temperature_model.rs"]
pub(crate) mod model;

// Rejoin development labels only after scoring. Preserve natural gaps and source flags.
pub fn restore() -> Result<()> {
    fs::create_dir("observed")?;
    (0..534usize)
        .into_par_iter()
        .try_for_each(|sid| -> Result<()> {
            let input =
                ParquetReader::new(File::open(format!("masked/{sid}.parquet"))?).finish()?;
            let labels = ParquetReader::new(File::open(format!("key/{sid}.parquet"))?).finish()?;
            let times = input
                .column("t")?
                .i32()?
                .into_no_null_iter()
                .collect::<Vec<_>>();
            let mut x = input.column("temp")?.f64()?.iter().collect::<Vec<_>>();
            let mut qc = input
                .column("qc")?
                .i32()?
                .into_no_null_iter()
                .collect::<Vec<_>>();
            let truth = labels.column("truth")?.f64()?;
            let grade = labels.column("grade")?.i32()?;
            let ids = labels.column("sid")?.i32()?;
            for (j, t) in labels.column("t")?.i32()?.iter().enumerate() {
                let t = t.context("label time")?;
                let i = usize::try_from(t - times[0])?;
                ensure!(
                    ids.get(j) == Some(sid as i32)
                        && times.get(i) == Some(&t)
                        && x[i].is_none()
                        && qc[i] == 0
                );
                x[i] = Some(truth.get(j).context("truth")?);
                qc[i] = grade.get(j).context("grade")?;
            }
            save(
                format!("observed/{sid}.parquet"),
                df!("t"=>times,"temp"=>x,"qc"=>qc)?,
            )
        })
}

// ERA5 temperature is instantaneous. Keep development UTC 00..08 as
// a seam check and append chunk 904 from 09 UTC onward exactly once.
pub fn validation_grid() -> Result<()> {
    let cells = |file| -> Result<BTreeSet<String>> {
        Ok(fs::read_to_string(file)?
            .lines()
            .map(|s| s.replace(' ', "_"))
            .collect())
    };
    let keys = cells("era/cells")?;
    let extra = cells("era/extra")?;
    ensure!(keys.len() == 479 && extra.len() == 75 && extra.is_subset(&keys));
    fs::create_dir_all("grid")?;
    keys.par_iter().try_for_each(|key| -> Result<()> {
        let mut x=if extra.contains(key){
            let mut v=Vec::with_capacity(FULL-FIRST+9);
            for y in 1996..=2021{
                let raw=fs::read(format!("era/temperature_2m_year_{y}/{key}"))?;
                ensure!(raw.len()==4*(jan(y+1)-jan(y)));
                v.extend(raw.chunks_exact(4).map(|b|f32::from_le_bytes(b.try_into().unwrap())));
            }
            v
        }else{model::era("history",key,END)?};
        for part in 904..=974{
            let bytes=fs::read(format!("era/temperature_2m_chunk_{part}/{key}"))?;
            ensure!(bytes.len()==504*4);
            let chunk=bytes.chunks_exact(4).map(|b|f32::from_le_bytes(b.try_into().unwrap())).collect::<Vec<_>>();
            let start=if part!=904{0}else if extra.contains(key){216}else{
                ensure!(x.ends_with(&chunk[216..225]),"ERA5 seam {key}");
                225
            };
            x.extend_from_slice(&chunk[start..if part==974{9}else{504}]);
        }
        ensure!(x.len()==FULL-FIRST+9&&x.iter().all(|v|(-100.0..65.0).contains(v)));
        let path=format!("grid/{key}.parquet");
        let mut hash=Sha256::new();
        for v in &x {hash.update(v.to_le_bytes());}
        save(format!("{path}.tmp"),df!("temp"=>x)?)?;
        fs::rename(format!("{path}.tmp"),&path)?;
        let meta=json!({"source":"Copernicus ERA5 via Open-Meteo","variable":"temperature_2m","cell":key,
         "units":"degC","first_utc":"1996-01-01T00:00Z","hours":FULL-FIRST+9,"shift":0,
         "raw_sha256":format!("{:x}",hash.finalize()),"sha256":digest(Path::new(&path))?});
        fs::write(format!("grid/{key}.json"),serde_json::to_vec(&meta)?)?;
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn thermal_masks_are_interior_and_independent_of_magnitude() {
        let first = jan(2020) + 5;
        let x = vec![Some(-20.); jan(2021) - first];
        let a = gaps("station", first, &x, None);
        assert_eq!(a, gaps("station", first, &vec![Some(10.); x.len()], None));
        assert_eq!(a.len(), 7);
        assert!(a.iter().all(|r| r.start > 0
            && r.end < x.len()
            && (r.len() < 24 || (first + r.start).is_multiple_of(24))));
        assert!(a.windows(2).all(|pair| pair[0].end < pair[1].start));
        assert_eq!(jan(2021) - jan(2020), 366 * 24);
    }
}
