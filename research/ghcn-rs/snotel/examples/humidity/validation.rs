//! Separate, never-scored moisture targets. The air driver has already masked both temperature tests.
use super::*;

fn grid_extension() -> Result<()> {
    let cells = fs::read_to_string("era/cells")?;
    let extra = fs::read_to_string("era/extra")?;
    ensure!(cells.lines().count() == 78 && extra.lines().count() == 10);
    fs::create_dir("grid")?;
    cells.par_lines().try_for_each(|line|->Result<()>{
   let cell=line.replace(' ',"_");
   let new=extra.lines().any(|v|v==line);
   let mut raw=Vec::new();
   if new{
     for year in 1996..=2021 {
       let bytes=fs::read(format!("era/dew_point_2m_year_{year}/{cell}"))?;
       ensure!(bytes.len()==4*(jan(year+1)-jan(year)));
       raw.extend(bytes);
     }
   }else{
     for v in era("history/grid",&cell,"dew_point_2m","dew",END)?{
       raw.extend((v as f32).to_le_bytes());
     }
   }
   for part in 904..=974{
     let chunk=fs::read(format!("era/dew_point_2m_chunk_{part}/{cell}"))?;
     ensure!(chunk.len()==504*4);
     let a=if part!=904{0}else if new{216}else{
       ensure!(raw.ends_with(&chunk[216*4..225*4]),"ERA5 overlap");
       225
     };
     let b=if part==974{9}else{504};
     raw.extend_from_slice(&chunk[a*4..b*4]);
   }
   let x=raw.chunks_exact(4).map(|b|f32::from_le_bytes(b.try_into().unwrap())).collect::<Vec<_>>();
   ensure!(x.len()==FULL-FIRST+9 && x.iter().all(|v|(-120.0..65.).contains(v)));
   let file=format!("grid/{cell}.parquet");
   save(&file,df!("dew"=>x)?)?;
   let meta=json!({"source":"Copernicus ERA5 via Open-Meteo","cell":cell,"variable":"dew_point_2m",
       "first_utc":"1996-01-01T00:00Z","hours":FULL-FIRST+9,"shift":0,"units":"degC",
       "raw_sha256":format!("{:x}",Sha256::digest(&raw)),"sha256":digest(&file)?});
   fs::write(format!("grid/{cell}.json"),serde_json::to_vec(&meta)?)?;
   Ok(())
 })
}

pub(super) fn availability(
    r: &DataFrame,
    sid: usize,
    lo: usize,
    visible: &mut [bool],
) -> Result<Range<i32>> {
    let df = read(format!("thermal/masked/{sid}.parquet"))?;
    let offset = lo - integer(r, "lo", sid)? as usize;
    let x = df.column("temp")?.f64()?;
    let reserved = r
        .column("reserved_site")?
        .bool()?
        .get(sid)
        .context("split")?;
    for (i, v) in visible.iter_mut().enumerate() {
        let t = lo + i;
        *v &= x.get(i + offset).is_some() && ((reserved && t < jan(2019)) || t >= END);
    }
    Ok(1996..2026)
}
fn hide_air(r: &DataFrame, sid: usize) -> Result<()> {
    let df = read(format!("thermal/masked/{sid}.parquet"))?;
    let mut air = df.column("temp")?.f64()?.iter().collect::<Vec<_>>();
    let mut qc = df
        .column("qc")?
        .i32()?
        .into_no_null_iter()
        .collect::<Vec<_>>();
    let lo = integer(r, "lo", sid)? as usize;
    let blocks = read(format!("blocks/{sid}.parquet"))?;
    for k in 0..blocks.height() {
        let a = integer(&blocks, "a", k)? as usize - lo;
        let b = integer(&blocks, "b", k)? as usize - lo;
        ensure!(air[a - 1..=b].iter().all(Option::is_some));
        air[a..b].fill(None);
        qc[a..b].fill(0);
    }
    let mut masked = df;
    masked.replace("temp", Column::new("temp".into(), air))?;
    masked.replace("qc", Column::new("qc".into(), qc))?;
    save(format!("joint/masked/{sid}.parquet"), masked)
}
fn predict(panel: &DataFrame, active: &[usize], joint: bool) -> Result<()> {
    let prism = daily(panel)?;
    let sites = active
        .par_iter()
        .map(|&sid| Weather::load(panel, sid, &prism[sid], false))
        .collect::<Result<Vec<_>>>()?;
    ensure!(sites.iter().filter(|s| s.donor).count() == 47);
    // Reload each target with no RH/dew file. Peers still see only the simultaneously masked panel.
    let mut blank = panel.clone();
    blank.replace(
        "rh_first",
        Column::new("rh_first".into(), vec![None::<i32>; panel.height()]),
    )?;
    fs::create_dir("pred")?;
    sites.par_iter().try_for_each(|s| -> Result<()> {
        let sid = s.sid;
        let stripped = Weather::load(&blank, sid, &prism[sid], false)?;
        let peers = stripped.neighbors(&sites);
        ensure!(peers.iter().all(|(p, _)| p.donor && p.sid != sid));
        s.predict(&sites)?;
        let path = format!("pred/{sid}.parquet");
        let mut pred = read(&path)?;
        let times = pred.column("t")?.i32()?;
        let mut review = vec![];
        let mut donors = vec![];
        for (i, tick) in times.into_no_null_iter().enumerate() {
            let t = tick as usize;
            let j = t - s.lo;
            ensure!(s.method[j] == i32::from(joint));
            let no_history = stripped.candidates(j, &peers)[6];
            ensure!(
                pred.column("r6")?.f64()?.get(i) == Some(no_history),
                "sensorless mismatch"
            );
            review.push(s.review[j]);
            donors.push(
                peers
                    .iter()
                    .filter(|(p, _)| {
                        t.checked_sub(p.lo)
                            .and_then(|k| p.rh.get(k))
                            .is_some_and(|v| *v > 0.)
                    })
                    .count() as i32,
            );
        }
        pred.with_column(Column::new("review".into(), review))?;
        pred.with_column(Column::new("donors".into(), donors))?;
        save(format!("forecasts/{sid}.parquet"), pred)
    })
}
pub(super) fn run(mode: &str) -> Result<()> {
    if mode == "validate-grid" {
        return grid_extension();
    }
    let r = read("panel.parquet")?;
    ensure!(r.height() == 693);
    let include = r.column("rh_first")?.i32()?;
    let active = (0..r.height())
        .filter(|&i| include.get(i).is_some())
        .collect::<Vec<_>>();
    ensure!(active.len() == 82);
    match mode {
        "validate-mask" => {
            for d in ["blocks", "key", "masked"] {
                fs::create_dir(d)?;
            }
            active.par_iter().try_for_each(|&sid| {
                mask(&r, sid, true)?;
                hide_air(&r, sid)
            })
        }
        "validate-observed" | "validate-joint" => {
            fs::create_dir("forecasts")?;
            predict(&r, &active, mode == "validate-joint")
        }
        _ => anyhow::bail!("unknown validation stage"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn last_utc_day_does_not_request_a_future_control() {
        assert_eq!(jan(2026), FULL);
        let (k, start) = moisture_index(FULL + 8);
        assert_eq!(k, 10958);
        assert!(start + 24 > FULL + 9);
    }

    #[test]
    fn unavailable_years_stay_out_of_scope() {
        let first = jan(2018);
        let mut x = vec![true; FULL - first];
        x[jan(2019) - first..END - first].fill(false);
        let selected = blocks("station", first, x, 1996..2026);
        assert!(selected.iter().any(|g| g.start < jan(2019)));
        assert!(selected.iter().any(|g| g.start >= jan(2025)));
        assert!(
            selected
                .iter()
                .all(|g| g.end <= jan(2019) || g.start >= END)
        );
    }
}
