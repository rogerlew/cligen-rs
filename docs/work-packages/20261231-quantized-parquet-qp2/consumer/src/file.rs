use super::*;
use rayon::prelude::*;
use std::{
    fs::File,
    io::{BufWriter, Write},
    path::{Path, PathBuf},
    time::Instant,
};
pub fn run() {
    let start = Instant::now();
    let mut files = Vec::new();
    for dir in std::env::args_os().skip(1) {
        for e in std::fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            if p.extension().is_some_and(|s| s == "parquet") {
                files.push(p)
            }
        }
    }
    files.sort();
    let results: Vec<_> = files
        .par_iter()
        .map(|p| verify(p).unwrap_or_else(|e| panic!("{} {e}", p.display())))
        .collect();
    println!("network,station,dates,hours");
    for line in results {
        println!("{line}")
    }
    eprintln!(
        "{} files, {} workers, {:.3} seconds",
        files.len(),
        rayon::current_num_threads(),
        start.elapsed().as_secs_f64()
    );
}
fn verify(p: &PathBuf) -> Result<String> {
    let r = StationReader::open_qp1(File::open(p).unwrap(), Limits::default())?;
    let st = &r.metadata().station;
    let hours = r.verify()?;
    let mut n = 0;
    let mut days = 0;
    for d in r.days(i32::MIN..i32::MAX, Channels::PRECIP) {
        let d = d?;
        assert!(d.precip_total_mm.is_some() && d.solar_mj_m2.is_none());
        n += u64::from(d.valid_hours.count_ones());
        days += 1;
    }
    assert_eq!(n, hours);
    if matches!(
        st.station.as_str(),
        "2170:NV:SNTL" | "911:WA:SNTL" | "USW00000209" | "USW00093729"
    ) {
        interop(&r)?;
    }
    Ok(format!("{},{},{days},{hours}", st.network, st.station))
}
fn interop(r: &StationReader) -> Result<()> {
    let st = &r.metadata().station;
    let mut f = BufWriter::new(
        File::create(Path::new(&format!("{}.bin", st.station.replace(':', "-")))).unwrap(),
    );
    let range = st.first_utc_hour..st.end_utc_hour;
    let mut partial = r.hours(
        range.clone(),
        Channels::DEW | Channels::PRECIP,
        Quality::Skip,
    );
    let mut n = 0;
    for h in r.hours(range.clone(), Channels::ALL, Quality::Include) {
        let h = h?;
        assert_eq!(h.utc_hour, range.start + n);
        n += 1;
        let projection = partial.next().unwrap()?;
        assert_eq!(
            projection.dew_c.map(f64::to_bits),
            h.dew_c.map(f64::to_bits)
        );
        assert_eq!(
            projection.precip_mm.map(f64::to_bits),
            h.precip_mm.map(f64::to_bits)
        );
        assert!(projection.temp_c.is_none() && projection.flags.is_none());
        for v in [
            h.temp_c,
            h.rh_pct,
            h.dew_c,
            h.precip_mm,
            h.wind_ms,
            h.solar_j_m2,
            h.wind_deg,
        ] {
            f.write_all(&v.unwrap_or(f64::NAN).to_le_bytes()).unwrap()
        }
        let a = h.flags.unwrap();
        f.write_all(&[
            a.raw_mask,
            a.fill_mask,
            a.outside_mask,
            a.review_mask,
            a.grades_lo,
            a.grades_hi,
            a.rain_ingest,
            a.rain_control,
            a.rain_method,
            h.exact_mask,
        ])
        .unwrap();
    }
    assert!(partial.next().is_none());
    assert_eq!(range.start + n, range.end);
    f.flush().unwrap();
    seeks(r)?;
    Ok(())
}

fn bits(h: &Hour) -> [Option<u64>; 7] {
    [
        h.temp_c,
        h.rh_pct,
        h.dew_c,
        h.precip_mm,
        h.wind_ms,
        h.solar_j_m2,
        h.wind_deg,
    ]
    .map(|v| v.map(f64::to_bits))
}
fn seeks(r: &StationReader) -> Result<()> {
    let st = &r.metadata().station;
    let range = st.first_utc_hour..st.end_utc_hour;
    let read = |q| {
        r.hours(q, Channels::ALL, Quality::Include)
            .collect::<Result<Vec<_>>>()
    };
    let all = read(range.clone())?;
    let mut seed = 41u64;
    let starts: Vec<_> = (0..32)
        .map(|_| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            seed as usize % all.len()
        })
        .collect();
    starts.par_iter().try_for_each(|&start| -> Result<()> {
        let end = (start + 73).min(all.len());
        let found = read(range.start + start as i64..range.start + end as i64)?;
        assert_eq!(found, all[start..end]);
        for (a, b) in found.iter().zip(&all[start..end]) {
            assert_eq!(bits(a), bits(b))
        }
        Ok(())
    })?;
    let mut i = 0;
    while i < all.len() {
        let end = (i + 8179).min(all.len());
        let block = read(range.start + i as i64..range.start + end as i64)?;
        assert_eq!(block, all[i..end]);
        for (a, b) in block.iter().zip(&all[i..end]) {
            assert_eq!(bits(a), bits(b))
        }
        i = end;
    }
    Ok(())
}
