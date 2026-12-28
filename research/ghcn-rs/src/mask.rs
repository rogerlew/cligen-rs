use super::*;
use crate::rng::{Pcg, seed};
use std::io::BufWriter;

struct Row {
    key: String,
    start: usize,
    values: Vec<Option<f64>>,
}
impl Row {
    fn stop(&self) -> usize {
        self.start + self.values.len()
    }
}

fn choose(id: &str, rows: &[Row]) -> Vec<(usize, usize)> {
    let first = rows.iter().map(|r| r.start).min().unwrap();
    let last = rows.iter().map(Row::stop).max().unwrap();
    let span = last - first;
    let mut rng = Pcg::new(id);
    let mut blocks = vec![];
    let mut used = vec![false; span];
    for (size, repeats) in [(720, 1), (168, 3), (24, 9), (6, 12), (1, 24)] {
        if span <= size {
            continue;
        }
        for _ in 0..((span / 8766).max(1) * repeats / 4).max(1) {
            // Generate the full vector even when the first draw succeeds.
            let candidates: [usize; 100] = std::array::from_fn(|_| rng.index(span - size + 1));
            for i in candidates {
                let (a, b) = (first + i, first + i + size);
                if used[i.saturating_sub(1)..(i + size + 1).min(span)].contains(&true)
                    || rows
                        .iter()
                        .any(|r| (a..b).contains(&r.start) || (a..b).contains(&(r.stop() - 1)))
                {
                    continue;
                }
                if rows.iter().any(|r| {
                    a >= r.start
                        && b <= r.stop()
                        && r.values[a - r.start..b - r.start]
                            .iter()
                            .all(Option::is_some)
                }) {
                    used[i..i + size].fill(true);
                    blocks.push((a, b));
                    break;
                }
            }
        }
    }
    blocks.sort_unstable();
    blocks
}

pub fn build(base: &Path, masks: &Path, id: &str) -> Result<()> {
    let src = base.join(id).join("panels.parquet");
    if !src.exists() {
        return Ok(());
    }
    let role = role(id);
    let parent = masks.join(role);
    let out = parent.join(id);
    if out.join("complete").exists() {
        return Ok(());
    }
    let tmp = parent.join(format!(".{id}.tmp"));
    fs::create_dir_all(&tmp)?;
    let df = ParquetReader::new(File::open(src)?)
        .read_parallel(ParallelStrategy::None)
        .finish()?;
    let mut rows = Vec::new();
    for j in 0..df.height() {
        let key = df
            .column("element")?
            .str()?
            .get(j)
            .context("missing variable")?
            .to_owned();
        let start = df.column("a")?.i32()?.get(j).context("missing start")? as usize;
        let v = df
            .column("vals")?
            .list()?
            .get_as_series(j)
            .context("missing array")?;
        let values = v.f64()?.iter().collect::<Vec<_>>();
        ensure!(
            !values.is_empty()
                && start + values.len() <= HOURS
                && values[0].is_some()
                && values.last().unwrap().is_some(),
            "unsupported endpoints"
        );
        rows.push(Row { key, start, values });
    }
    ensure!(!rows.is_empty(), "empty panel");
    let blocks = choose(id, &rows);
    let mut log = BufWriter::new(File::create(tmp.join("blocks.csv"))?);
    for &(a, b) in &blocks {
        writeln!(log, "{id},{a},{},{role}", b - a)?;
    }
    log.flush()?;
    let (mut keys, mut times, mut truth) = (Vec::new(), Vec::new(), Vec::new());
    let mut masked = Vec::new();
    for row in &mut rows {
        for &(a, b) in &blocks {
            for t in a.max(row.start)..b.min(row.stop()) {
                if let Some(x) = row.values[t - row.start].take() {
                    keys.push(row.key.clone());
                    times.push(t as i32);
                    truth.push(x);
                }
            }
        }
        ensure!(
            row.values[0].is_some() && row.values.last().unwrap().is_some(),
            "masked a boundary"
        );
        masked.push(Series::new("".into(), &row.values));
    }
    write(
        &tmp.join("answers.parquet"),
        df!("element"=>keys,"t"=>times,"actual"=>truth)?,
    )?;
    write(
        &tmp.join("inputs.parquet"),
        df!("element"=>rows.iter().map(|r|r.key.as_str()).collect::<Vec<_>>(),
        "a"=>rows.iter().map(|r|r.start as i32).collect::<Vec<_>>(),"vals"=>masked)?,
    )?;
    fs::write(tmp.join("complete"), MANIFEST)?;
    fs::rename(tmp, out)?;
    Ok(())
}

#[test]
fn protect_disjoint_support() {
    let rows = [
        Row {
            key: "a".into(),
            start: 0,
            values: vec![Some(0.); 9000],
        },
        Row {
            key: "b".into(),
            start: 80,
            values: vec![Some(1.); 8910],
        },
    ];
    let blocks = choose("A", &rows);
    assert!(!blocks.is_empty());
    for (a, b) in blocks {
        for i in [0, 80, 8989, 8999] {
            assert!(!(a..b).contains(&i));
        }
    }
}
pub fn role(id: &str) -> &'static str {
    if PILOTS.contains(&id) || !seed("hour-test:", id).is_multiple_of(5) {
        "dev"
    } else {
        "test"
    }
}
