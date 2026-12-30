use anyhow::{Result, ensure};
use polars_core::prelude::*;
use polars_io::prelude::*;
use rayon::prelude::*;
use sha2::{Digest, Sha256};
use std::fs::File;
fn load(dir: &str, id: &str) -> Result<DataFrame> {
    Ok(
        ParquetReader::new(File::open(format!("prior-{dir}/{id}.parquet"))?)
            .read_parallel(ParallelStrategy::None)
            .finish()?,
    )
}
fn fresh(old: &[i32], phase: usize) -> Vec<i32> {
    let mut mask = vec![0; old.len()];
    let (mut day, mut seq) = (0, phase);
    while day + 1 < old.len() / 24 {
        let a = day * 24;
        if old[a..a + 48].iter().any(|&x| x != 0) {
            day += 1;
            continue;
        }
        let index = seq / 2;
        let k = index % 5;
        let n = [1, 6, 12, 6, 12][k];
        let start = if k < 3 {
            (index / 5 + phase) % (25 - n)
        } else {
            23 - (index / 5 + phase) % (n - 1)
        };
        if seq.is_multiple_of(2) {
            mask[a + start..a + start + n].fill(n as i32);
        }
        day += 2;
        seq += 1;
    }
    mask
}
fn run(s: &csv::StringRecord) -> Result<String> {
    let id = &s[0];
    let a = s[3].parse::<i32>()?;
    let b = s[4].parse::<i32>()?;
    let n = (b - a) as usize;
    let df = load("inputs", id)?;
    ensure!(
        (a + s[2].parse::<i32>()?) % 24 == 0
            && n.is_multiple_of(24)
            && df.column("hr")?.i32()?.iter().eq((a..b).map(Some))
    );
    let old: Vec<_> = df.column("gap")?.i32()?.into_no_null_iter().collect();
    let mut obs: Vec<_> = df.column("observed")?.f64()?.iter().collect();
    ensure!(old.len() == n && old.iter().zip(&obs).all(|(&g, x)| g == 0 || x.is_none()));
    let mut truth = vec![None; n];
    let phase = usize::from(Sha256::digest(format!("local-c3-v1/{id}"))[0]);
    let mask = fresh(&old, phase);
    for (i, &g) in mask.iter().enumerate() {
        if g != 0 {
            ensure!(old[i / 24 * 24..i / 24 * 24 + 24].iter().all(|&v| v == 0));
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
fn fresh_pairs() {
    let mut old = [0; 24 * 21];
    old[12] = 30;
    let m = fresh(&old, 0);
    assert!(m[..24].iter().all(|&v| v == 0));
    let mut counts = vec![];
    for (j, pair) in m[24..].chunks_exact(48).enumerate() {
        let width = pair.iter().filter(|&&v| v != 0).count();
        if j % 2 == 1 {
            assert_eq!(width, 0)
        } else {
            counts.push((width, pair[23] != 0 && pair[24] != 0));
        }
    }
    assert_eq!(
        counts,
        [(1, false), (6, false), (12, false), (6, true), (12, true)]
    );
}
