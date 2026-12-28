//! Apply frozen development methods to the independent station split.
use super::*;
use crate::validation as v;

fn route(k: usize, covered: bool) -> usize {
    match (k, covered) {
        (14, false) => 13,
        (8, false) => 7,
        _ => k,
    }
}
pub(crate) fn predict(dir: &Path, out: &Path, k: usize) -> Result<()> {
    let sites = v::targets()?;
    let mut x = v::data(dir)?;
    let axis = Axis::at(v::START);
    let edges = graph_from(
        &sites,
        validation_file!("terrain.csv"),
        validation_file!("edges.csv"),
    )?;
    let mut grid = if k == 2 {
        Map::new()
    } else {
        unpack_grid(&v::table(dir, "era")?, false, 445)?
    };
    let ids: BTreeSet<_> = edges.values().flatten().map(|d| &d.id).collect();
    ensure!(ids.len() == 381 && ids.iter().all(|id| !sites.contains_key(*id)));
    let mut data = Map::new();
    for id in ids {
        let x = x.remove(id).context("donor series")?;
        let era = if k == 2 {
            Vec::new()
        } else {
            grid.remove(id)
                .context("donor grid")?
                .into_iter()
                .map(|a| a[0])
                .collect()
        };
        let fit = Fit::new(&x, &era, &axis);
        data.insert(id.clone(), Donor { x, era, fit });
    }
    let era = grid
        .into_iter()
        .map(|(id, g)| {
            (
                id,
                Series {
                    temp: g.into_iter().map(|a| a[0]).collect(),
                    rain: Vec::new(),
                },
            )
        })
        .collect();
    let grid = if matches!(k, 8 | 14) {
        unpack_grid(&v::table(dir, "prism")?, true, 48)?
    } else {
        Map::new()
    };
    let f = Inputs {
        axis,
        network: Some(Network { edges, data }),
        era,
        grid,
    };
    let stage = out.with_extension("building");
    ensure!(!out.exists());
    fs::create_dir(&stage)?;
    let manifest = sites
        .iter()
        .collect::<Vec<_>>()
        .par_iter()
        .map(|&(id, site)| -> Result<_> {
            let bytes = f
                .predict(id, site, &x[id], route(k, site.covered))
                .with_context(|| id.clone())?;
            fs::write(stage.join(id), &bytes)?;
            Ok(format!("{id},{}\n", hash(&bytes)))
        })
        .collect::<Result<Vec<_>>>()?;
    fs::write(stage.join("frozen.csv"), manifest.concat())?;
    fs::write(stage.join("scope"), format!("V{k}"))?;
    fs::rename(stage, out)?;
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn later_axis_and_routes() {
        let a = Axis::at(v::START);
        assert_eq!(a.bin[788 * 24], 32);
        assert_eq!(a.bin[789 * 24], 56);
        assert_eq!(
            [
                route(14, true),
                route(14, false),
                route(8, true),
                route(8, false)
            ],
            [14, 13, 8, 7]
        );
        assert_eq!([label(0), label(4), label(N - 1)], [0, 1, 1096]);
    }
}
