//! Scorer-only validation. Reconcile predictions against every missing
//! hour and every expected answer before computing a single error.
use super::*;
use crate::validation as v;
use polars_io::prelude::{ParallelStrategy, ParquetReader, SerReader};
use std::io::Cursor;

fn forecasts(
    base: &Path,
    k: usize,
    sites: &Map<Site>,
    data: &Map<Vec<f64>>,
) -> Result<Map<Forecast>> {
    let out = base.join(format!("V{k}"));
    ensure!(fs::read_to_string(out.join("scope"))? == format!("V{k}"));
    let file = fs::read_to_string(out.join("frozen.csv"))?;
    let mut rows = file.lines();
    let mut forecasts = Map::new();
    for (id, site) in sites {
        let (name, digest) = rows
            .next()
            .context("incomplete forecasts")?
            .split_once(',')
            .context("bad digest")?;
        ensure!(name == id);
        let bytes = checked(&out.join(id), digest)?;
        let f = parse_at(&bytes, &data[id], site.west, false, v::START)?;
        forecasts.insert(id.clone(), f);
    }
    ensure!(rows.next().is_none() && fs::read_dir(out)?.count() == sites.len() + 2);
    Ok(forecasts)
}

fn cases(fx: &Path, sites: &Map<Site>, mut data: Map<Vec<f64>>, score: bool) -> Result<Map<Cases>> {
    let bytes = checked(
        &fx.join("expected.parquet"),
        validation_file!("keys.sha256")
            .split_whitespace()
            .next()
            .context("key digest")?,
    )?;
    let keys = ParquetReader::new(Cursor::new(bytes))
        .read_parallel(ParallelStrategy::None)
        .finish()?;
    ensure!(keys.height() == 69687 && keys.columns().iter().all(|c| c.null_count() == 0));
    let truth = if score {
        let df =
            ParquetReader::new(fs::File::open(fx.join("private/answers.parquet"))?).finish()?;
        ensure!(df.height() == keys.height() && df.columns().iter().all(|c| c.null_count() == 0));
        ensure!(
            df.column("station")? == keys.column("station")?
                && df.column("idx")? == keys.column("idx")?
        );
        Some(df)
    } else {
        None
    };
    let mut cases = Map::new();
    for id in sites.keys() {
        let visible = data.remove(id).context("station")?;
        cases.insert(
            id.clone(),
            Cases {
                reference: visible.clone(),
                visible,
                width: vec![0; N],
            },
        );
    }
    let id = keys.column("station")?.str()?;
    let idx = keys.column("idx")?.i32()?;
    let width = keys.column("w")?.i32()?;
    for i in 0..keys.height() {
        let c = cases
            .get_mut(id.get(i).context("id")?)
            .context("extra station")?;
        let j = idx.get(i).context("hour")? as usize;
        let w = width.get(i).context("width")? as usize;
        ensure!(
            j < N
                && c.width[j] == 0
                && c.visible[j].is_nan()
                && matches!(w, 1 | 6 | 24 | 168 | 720)
        );
        c.width[j] = w;
        // A finite placeholder allows the blind pass to count eligible dates.
        let actual = if let Some(df) = &truth {
            df.column("actual")?
                .f64()?
                .get(i)
                .context("missing answer")?
        } else {
            0.
        };
        ensure!(actual.is_finite());
        c.reference[j] = actual;
    }
    Ok(cases)
}
pub(crate) fn run(fx: &Path, base: &Path, score: bool) -> Result<()> {
    let sites = v::targets()?;
    let data = v::data(&fx.join("inputs"))?;
    let predictions = v::METHODS
        .into_iter()
        .map(|k| Ok((k, forecasts(base, k, &sites, &data)?)))
        .collect::<Result<Vec<_>>>()?;
    let cases = cases(fx, &sites, data, score)?;
    if !score {
        println!("station,covered,west,visible,hidden,natural,days,fully_hidden");
    }
    for (id, s) in &sites {
        let c = &cases[id];
        let dates = days(s.west).filter(|&d| eligible(c, d)).collect::<Vec<_>>();
        let full = dates
            .iter()
            .filter(|&&d| c.visible[d..d + 24].iter().all(|x| x.is_nan()))
            .count();
        ensure!(
            !dates.is_empty(),
            "no eligible local days, stop for disposition"
        );
        if !score {
            let observed = c.visible.iter().filter(|v| v.is_finite()).count();
            let hidden = c.width.iter().filter(|&&w| w > 0).count();
            println!(
                "{id},{},{},{observed},{hidden},{},{},{full}",
                s.covered,
                s.west,
                N - observed - hidden,
                dates.len()
            );
        }
    }
    if !score {
        return Ok(());
    }
    println!("method,group_id,metric,n,bias,mae,rmse");
    for (k, values) in predictions {
        let mut metrics = Metrics::default();
        for (id, s) in &sites {
            let group = if s.covered { "covered" } else { "outside" };
            for (name, split) in [(id.as_str(), false), (group, true), ("all", true)] {
                measure(&mut metrics, name, &cases[id], &values[id], s.west, split);
                diagnostics(&mut metrics, name, &cases[id], &values[id], s.west);
            }
        }
        metrics.report(&format!("V{k}"));
    }
    Ok(())
}
