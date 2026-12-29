//! I6. The predictor receives a staged tree containing development observations
//! and test hourly sums. The scorer alone receives a reference directory.
use super::*;
use std::{fs, ops::Range};

#[derive(Clone, Copy, PartialEq)]
enum Split {
    Spatial,
    Temporal,
    External,
}
use Split::*;
const TESTS: [Split; 3] = [Spatial, Temporal, External];

impl Split {
    fn name(self) -> &'static str {
        match self {
            Spatial => "spatial",
            Temporal => "temporal",
            External => "external",
        }
    }
    fn hours(self) -> Range<usize> {
        (if self == Temporal { 35112 } else { 0 })..61368
    }
    fn shape(self) -> (usize, usize, usize, usize) {
        match self {
            Spatial => (21, 9785, 172756, 42164),
            Temporal => (119, 24490, 455056, 122848),
            External => (24, 22176, 455389, 145338),
        }
    }
}

struct Panel {
    sites: Vec<Site>,
    storms: Vec<Storm>,
    shared: Vec<bool>,
}

fn load_panel(src: &Path, split: Split) -> Result<Panel> {
    let mut meta = BTreeMap::new();
    let inventory = if split == External {
        "de.csv"
    } else {
        "us.csv"
    };
    for row in csv::Reader::from_path(src.join(inventory))?.records() {
        let r = row?;
        if &r[1] == if split == External { "DWD" } else { "USCRN" } {
            meta.insert(r[0].to_string(), r);
        }
    }
    let mut reader = csv::Reader::from_path(src.join("events.csv"))?;
    let col = reader
        .headers()?
        .iter()
        .position(|x| x == split.name())
        .context("split")?;
    let mut sites = Vec::new();
    let mut storms = Vec::new();
    let mut shared = Vec::new();
    for row in reader.records() {
        let r = row?;
        let n = r[col].parse::<usize>()?;
        if n == 0 {
            continue;
        }
        ensure!(
            &r[1]
                == if split == Temporal {
                    "by_year"
                } else {
                    split.name()
                }
        );
        let name = r[0].to_string();
        let m = meta.get(&name).context("missing site")?;
        let id = name[2..].parse::<u64>()? + if split == External { 100000 } else { 0 };
        let input = read(&src.join(split.name()).join(format!("{name}.parquet")))?;
        ensure!(input.height() == n && input.width() == 2);
        let mut last = -1;
        for i in 0..n {
            let start = input.column("start_hour")?.i32()?.get(i).context("start")?;
            let h = list(&input, "depth", i)?;
            ensure!(
                start > last
                    && split.hours().contains(&(start as usize))
                    && start as usize + h.len() <= split.hours().end
                    && (13..=231).contains(&h.len())
                    && h[..6] == [0; 6]
                    && h[h.len() - 6..] == [0; 6]
                    && h[6] > 0
                    && h[h.len() - 7] > 0
                    && h.iter().all(|v| (0..=10710).contains(v))
                    && !h[6..h.len() - 6].windows(6).any(|a| a == [0; 6])
            );
            storms.push(Storm::new(sites.len(), id, start, h));
            last = start;
        }
        shared.push(r[8].parse::<usize>()? > 0);
        sites.push(Site {
            name,
            state: m[2].into(),
            lat: m[3].parse()?,
            lon: m[4].parse()?,
            n,
        });
    }
    ensure!(
        (
            sites.len(),
            storms.len(),
            storms.iter().map(|q| q.h.len()).sum::<usize>(),
            storms.iter().map(|q| q.wet.len()).sum::<usize>()
        ) == split.shape()
    );
    ensure!(storms.windows(2).all(|p| p[0].key < p[1].key));
    Ok(Panel {
        sites,
        storms,
        shared,
    })
}

pub(super) fn predict(src: &Path, out: &Path, sites: &[Site], dev: &[Storm]) -> Result<()> {
    let obs = observations(src, sites, dev)?;
    let widths: Vec<_> = dev.iter().zip(&obs).map(|(q, x)| width(q, x)).collect();
    let eligible = vec![true; sites.len()];
    for split in TESTS {
        let panel = load_panel(src, split)?;
        if split != Temporal {
            ensure!(panel.sites.iter().all(|q| {
                sites
                    .iter()
                    .all(|d| d.state != q.state && distance(q, d) >= 150.)
            }));
        }
        let dir = out.join(split.name());
        fs::create_dir(&dir)?;
        let rows: Vec<_> = panel
            .storms
            .par_iter()
            .map(|q| {
                let ids = nearest(q, dev, &eligible);
                assert!(ids.len()==K && ids.iter().enumerate().all(|(i,&k)|
                !ids[..i].contains(&k) && q.compatible(&dev[k as usize])));
                let (samples, first) = members(q, &ids, dev, &obs, &widths);
                (Series::new("".into(), ids), samples, first)
            })
            .collect();
        let (mut donors, mut samples, mut first) = (Vec::new(), Vec::new(), Vec::new());
        for (d, s, f) in rows {
            donors.push(d);
            samples.push(s);
            first.push(f);
        }
        let keys: Vec<_> = panel.storms.iter().map(|q| q.key).collect();
        write(
            &dir.join("neighbors.parquet"),
            df!("key"=>&keys,"donors"=>donors)?,
        )?;
        write(
            &dir.join("draws.parquet"),
            df!("key"=>keys,"summaries"=>samples,"first"=>first)?,
        )?;
    }
    Ok(())
}

// Native observations are in hundredths of a millimeter. Store depths
// in the same units as the serialized I3 forecast summaries.
fn minute(x: &[i32]) -> score::Observation {
    let sums = |n| x.windows(n).map(|w| w.iter().sum::<i32>());
    let a = sums(30).max().unwrap();
    let b = sums(60).max().unwrap();
    let ties: Vec<_> = sums(30)
        .enumerate()
        .filter_map(|(i, v)| (v == a).then_some(i as i32))
        .collect();
    score::Observation {
        values: [
            a * SCALE,
            b * SCALE,
            ties[0],
            x.iter().filter(|&&v| v > 0).count() as i32,
        ],
        ties,
    }
}

fn measured(
    df: &DataFrame,
    i: usize,
    q: &Storm,
    external: bool,
) -> Result<(score::Observation, Option<score::Observation>)> {
    let field = |name: &str| df.column(name)?.i32()?.get(i).context("missing value");
    let x = list(df, "native", i)?;
    let five = list(df, "five", i)?;
    let bin = if external { 5 } else { 1 };
    ensure!(
        field("start_hour")? == q.span.start
            && x.len() == q.h.len() * 12 * bin
            && x.iter().all(|v| (0..=10710).contains(v))
            && x.chunks_exact(bin)
                .map(|v| v.iter().sum::<i32>())
                .eq(five.iter().copied())
            && five
                .chunks_exact(12)
                .map(|v| v.iter().sum::<i32>())
                .eq(q.h.iter().copied())
    );
    let coarse = score::Observation::five(&five);
    ensure!(
        field("p30_five")? * SCALE == coarse.values[0]
            && field("p60_five")? * SCALE == coarse.values[1]
    );
    let (native, other) = if external {
        let v = minute(&x);
        ensure!(v.values[0] >= coarse.values[0] && v.values[1] >= coarse.values[1]);
        (v, Some(coarse))
    } else {
        (coarse, None)
    };
    ensure!(
        field("p30")? * SCALE == native.values[0]
            && field("p60")? * SCALE == native.values[1]
            && field("first30_min")? == native.values[2]
            && Some(&field("last30_min")?) == native.ties.last()
    );
    Ok((native, other))
}

fn common(out: &Path, p: Panel, rows: &[score::Row]) -> Result<()> {
    let mut selected = Vec::new();
    let mut storms = Vec::new();
    let mut sites = Vec::new();
    let mut remap = vec![0; p.sites.len()];
    for (id, s) in p.sites.into_iter().enumerate() {
        if p.shared[id] {
            remap[id] = sites.len();
            sites.push(s);
        }
    }
    for (mut q, row) in p.storms.into_iter().zip(rows) {
        if p.shared[q.site] {
            q.site = remap[q.site];
            storms.push(q);
            selected.push(*row);
        }
    }
    ensure!(sites.len() == 116 && storms.len() == 24199);
    let dir = out.join("common");
    fs::create_dir(&dir)?;
    score::publish(
        &dir,
        &sites,
        &storms,
        &selected,
        score::NAMES,
        Temporal.hours(),
    )
}

pub(super) fn verify(src: &Path, out: &Path) -> Result<()> {
    let root = std::env::var("I6_REFERENCES")?;
    for split in TESTS {
        let panel = load_panel(src, split)?;
        let dir = out.join(split.name());
        let df = read(&dir.join("draws.parquet"))?;
        ensure!(df.height() == panel.storms.len());
        let mut truth = Vec::new();
        for s in &panel.sites {
            let data = read(
                &Path::new(&root)
                    .join(split.name())
                    .join(format!("{}.parquet", s.name)),
            )?;
            ensure!(data.height() == s.n);
            for i in 0..s.n {
                truth.push(measured(
                    &data,
                    i,
                    &panel.storms[truth.len()],
                    split == External,
                )?);
            }
        }
        for coarse in [false, true] {
            if coarse && split != External {
                continue;
            }
            let rows = panel
                .storms
                .par_iter()
                .enumerate()
                .map(|(i, q)| {
                    ensure!(df.column("key")?.u64()?.get(i) == Some(q.key));
                    let obs = if coarse {
                        truth[i].1.as_ref().context("missing five")?
                    } else {
                        &truth[i].0
                    };
                    score::evaluate(
                        q,
                        obs,
                        &list(&df, "summaries", i)?,
                        &list(&df, "first", i)?,
                        None,
                    )
                })
                .collect::<Result<Vec<_>>>()?;
            let dest = if coarse {
                out.join("matched")
            } else {
                dir.clone()
            };
            if coarse {
                fs::create_dir(&dest)?;
            }
            score::publish(
                &dest,
                &panel.sites,
                &panel.storms,
                &rows,
                score::NAMES,
                split.hours(),
            )?;
            if split == Temporal {
                common(out, panel, &rows)?;
                break;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_ties_cross_hour_and_five_minute_loss() {
        let mut x = vec![0; 180];
        for i in [41, 70, 101, 130] {
            x[i] = 10;
        }
        let y = minute(&x);
        assert_eq!(y.ties, vec![41, 101]);
        assert_eq!(y.values, [20 * SCALE, 20 * SCALE, 41, 4]);
        let bins = x
            .chunks_exact(5)
            .map(|v| v.iter().sum())
            .collect::<Vec<i32>>();
        assert_eq!(score::Observation::five(&bins).values[0], 10 * SCALE);
    }

    #[test]
    fn constant_bins_match_at_each_resolution() {
        let bins: Vec<i32> = (0..72).map(|i| 5 * ((17 * i + 1) % 13)).collect();
        let x = bins.iter().flat_map(|v| [v / 5; 5]).collect::<Vec<_>>();
        let a = minute(&x);
        let b = score::Observation::five(&bins);
        assert_eq!(a.values, b.values);
        assert_eq!(
            a.ties
                .into_iter()
                .filter(|i| i % 5 == 0)
                .collect::<Vec<_>>(),
            b.ties
        );
    }
}
