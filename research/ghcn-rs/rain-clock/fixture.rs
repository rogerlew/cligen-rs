use anyhow::{Result, ensure};
use polars_core::prelude::*;
use polars_io::prelude::*;
use rayon::prelude::*;
use sha2::{Digest, Sha256};
use std::fs::File;
include!("calendar.rs");

fn run(s: &csv::StringRecord) -> Result<String> {
    let id = &s[0];
    let a = s[3].parse::<i32>()?;
    let b = s[4].parse::<i32>()?;
    let n = (b - a) as usize;
    ensure!((a + s[2].parse::<i32>()?) % 24 == 0 && n.is_multiple_of(24));
    let read = |dir: &str, fields: &[&str]| -> Result<DataFrame> {
        let df = ParquetReader::new(File::open(format!("{dir}/{id}.parquet"))?)
            .read_parallel(ParallelStrategy::None)
            .with_columns(Some(fields.iter().map(|k| (*k).into()).collect()))
            .finish()?;
        ensure!(df.column("hr")?.i32()?.iter().eq((a..b).map(Some)));
        Ok(df)
    };
    // Project only the original calendar. The previous masked series supplies all values.
    let calendar = read("prior-inputs", &["hr", "gap"])?;
    let prev = read("previous", &["hr", "gap", "observed"])?;
    let old: Vec<_> = calendar.column("gap")?.i32()?.into_no_null_iter().collect();
    let mut obs: Vec<_> = prev.column("observed")?.f64()?.iter().collect();
    let phase = usize::from(Sha256::digest(format!("local-c3-v1/{id}"))[0]);
    let prior = fresh(&old, phase);
    ensure!(
        old.len() == n
            && prev
                .column("gap")?
                .i32()?
                .iter()
                .eq(prior.iter().copied().map(Some))
    );
    let mask = fresh(&old, phase + 1);
    let mut truth = vec![None; n];
    for i in 0..n {
        if old[i] != 0 || prior[i] != 0 {
            ensure!(obs[i].is_none());
        }
        if mask[i] != 0 {
            ensure!((i / 24 * 24..i / 24 * 24 + 24).all(|j| old[j] == 0 && prior[j] == 0));
            truth[i] = obs[i].take();
        }
    }
    let (mut i, mut blocks, mut whole) = (0, 0, 0);
    while i < n {
        let width = mask[i] as usize;
        if width == 0 {
            i += 1;
            continue;
        }
        ensure!(
            mask[i..i + width].iter().all(|&v| v == width as i32)
                && obs[i..i + width].iter().all(Option::is_none)
        );
        blocks += 1;
        whole += usize::from(truth[i..i + width].iter().all(Option::is_some));
        i += width;
    }
    let visible = obs.iter().flatten().count();
    let answers = truth.iter().flatten().count();
    let hr: Vec<_> = (a..b).collect();
    let mut input = df!("hr"=>hr.clone(),"observed"=>obs,"gap"=>mask)?;
    let mut key = df!("hr"=>hr,"truth"=>truth)?;
    for (folder, d) in [("inputs", &mut input), ("keys", &mut key)] {
        ParquetWriter::new(File::create(format!("{folder}/{id}.parquet"))?)
            .set_parallel(false)
            .finish(d)?;
    }
    Ok(format!(
        "{id},{},{n},{visible},{answers},{blocks},{whole}",
        &id[..3]
    ))
}
fn main() -> Result<()> {
    let rows = csv::Reader::from_path("sites.csv")?
        .records()
        .collect::<csv::Result<Vec<_>>>()?;
    ensure!(rows.len() == 349);
    println!("station,network,n,visible,answers,blocks,whole");
    let lines: Vec<_> = rows.par_iter().map(run).collect::<Result<_>>()?;
    for line in lines {
        println!("{line}");
    }
    Ok(())
}
#[test]
fn complement() {
    let mut old = [0; 24 * 21];
    old[12] = 30;
    for phase in 0..256 {
        let a = fresh(&old, phase);
        let b = fresh(&old, phase + 1);
        assert!(b[..24].iter().all(|&g| g == 0));
        for (prev, now) in a[24..].chunks_exact(48).zip(b[24..].chunks_exact(48)) {
            assert_ne!(prev.iter().any(|&g| g != 0), now.iter().any(|&g| g != 0));
        }
    }
}
