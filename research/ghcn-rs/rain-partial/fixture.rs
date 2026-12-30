use anyhow::{Context, Result, ensure};
use polars_core::prelude::*;
use polars_io::prelude::*;
use rayon::prelude::*;
use sha2::{Digest, Sha256};
use std::fs::File;
fn load(dir: &str, id: &str) -> Result<DataFrame> {
    Ok(
        ParquetReader::new(File::open(format!("prior/{dir}/{id}.parquet"))?)
            .read_parallel(ParallelStrategy::None)
            .finish()?,
    )
}
fn fresh(old: &[i32], phase: usize, midnight_only: bool) -> Vec<i32> {
    let mut mask = vec![0; old.len()];
    let (mut day, mut seq) = (0, phase);
    while day + 1 < old.len() / 24 {
        let a = day * 24;
        if old[a..a + 48].iter().any(|&x| x != 0) {
            day += 1;
            continue;
        }
        let k = seq % 5;
        let n = [1, 6, 12, 6, 12][k];
        let start = if k < 3 {
            (seq / 5 + phase) % (25 - n)
        } else {
            23 - (seq / 5 + phase) % (n - 1)
        };
        if !midnight_only || k >= 3 {
            mask[a + start..a + start + n].fill(n as i32);
        }
        day += 2;
        seq += 1;
    }
    mask
}
fn run(s: &csv::StringRecord) -> Result<String> {
    let id = &s[0];
    let set = s.get(s.len() - 1).context("set")?;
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
    let mask = if set == "dev" {
        let key = load("keys", id)?;
        ensure!(key.column("hr")?.i32()?.iter().eq((a..b).map(Some)));
        let y = key.column("truth")?.f64()?;
        old.iter()
            .enumerate()
            .map(|(i, &g)| {
                if matches!(g, 1 | 6 | 12) {
                    truth[i] = y.get(i);
                    g
                } else {
                    0
                }
            })
            .collect()
    } else {
        ensure!(matches!(set, "validation" | "midnight"));
        let m = fresh(&old, usize::from(Sha256::digest(id)[0]), set == "midnight");
        for (i, &g) in m.iter().enumerate() {
            if g > 0 {
                ensure!(old[i] == 0);
                truth[i] = obs[i].take();
            }
        }
        m
    };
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
        ParquetWriter::new(File::create(format!("{set}/{folder}/{id}.parquet"))?)
            .set_parallel(false)
            .finish(d)?;
    }
    Ok(format!(
        "{set},{id},{},{n},{visible},{answers},{blocks},{whole}",
        &id[..3]
    ))
}
fn main() -> Result<()> {
    println!("part,station,network,n,visible,answers,blocks,whole");
    for set in ["dev", "validation", "midnight"] {
        let rows = csv::Reader::from_path(format!("{set}/sites.csv"))?
            .records()
            .collect::<csv::Result<Vec<_>>>()?;
        ensure!(rows.len() == 349);
        let lines: Vec<_> = rows.par_iter().map(run).collect::<Result<_>>()?;
        for l in lines {
            println!("{l}");
        }
    }
    Ok(())
}
#[test]
fn leap_midnight() {
    // Feb 28 through March 2 in a leap year.
    let mask = fresh(&[0; 96], 3, false);
    assert_eq!(mask.iter().filter(|&&g| g == 6).count(), 6);
    assert!(mask[23] == 6 && mask[24] == 6 && mask[71] == 12 && mask[72] == 12);
    let mut old = [0; 96];
    old[24] = 1;
    let m = fresh(&old, 0, false);
    assert!(m[..48].iter().all(|&x| x == 0));
}
