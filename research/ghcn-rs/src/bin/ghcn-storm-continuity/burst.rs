//! Clock sensitivity of I3 queries, with an unchanged development library.
use super::*;

const RATE: f64 = 50. * SCALE as f64; // ticks per mm/h of half-hour intensity

// Offset k represents clock hours starting k five-minute bins past UTC.
// The first and last partial intervals contain only dry margin. The six
// padding slots for I3 are structural, never new weather observations.
pub(super) fn shift(q: &Storm, obs: &[i32], k: usize) -> Result<(Storm, Vec<i32>)> {
    ensure!(k < 12 && obs.len() == 12 * q.h.len());
    let first = obs.iter().position(|&v| v > 0).context("empty storm")?;
    let last = obs.iter().rposition(|&v| v > 0).unwrap();
    ensure!(first >= 72 && last + 72 < obs.len());
    let a = k + 12 * ((first - k) / 12);
    let b = k + 12 * ((last - k) / 12 + 1);
    let mut bins = vec![0; b - a + 144];
    bins[72..72 + b - a].copy_from_slice(&obs[a..b]);
    let h: Vec<i32> = bins.chunks_exact(12).map(|x| x.iter().sum()).collect();
    ensure!(h.iter().sum::<i32>() == q.h.iter().sum::<i32>());
    let mut shifted = Storm::new(q.site, q.key >> 32, q.span.start, h);
    // Keep the original embargo. Features and wet-hour maps use h, not span.
    shifted.span = q.span.clone();
    ensure!(shifted.key == q.key);
    if k == 0 {
        ensure!(bins == obs && shifted.h == q.h);
    }
    Ok((shifted, bins))
}
fn boundary(q: &Storm) -> Option<usize> {
    let h = q.max();
    let p = q.h.iter().position(|&x| x == h).unwrap();
    let left = p - usize::from(q.h[p - 1] >= q.h[p + 1]);
    (q.h[left].min(q.h[left + 1]) > 0).then_some((left + 1) * 12)
}
fn crossing(x: &[i32], b: usize) -> i32 {
    x[b - 5..b + 5]
        .windows(6)
        .map(|w| w.iter().sum())
        .max()
        .unwrap()
}
#[derive(Clone, Copy)]
struct Member {
    s: [i32; 4],
    burst: bool,
    crossing: i32,
}
struct Library {
    storms: Vec<Storm>,
    obs: Vec<Vec<i32>>,
    eligible: Vec<Vec<bool>>,
}
impl Library {
    fn members(&self, q: &Storm, ids: &[i32]) -> Result<Vec<Member>> {
        ensure!(ids.len() == K);
        let b = boundary(q);
        let mut bins = vec![0; q.h.len() * 12];
        ids.iter()
            .map(|&id| {
                let i = id as usize;
                let d = self.storms.get(i).context("bad donor")?;
                ensure!(self.eligible[q.site][d.site] && q.compatible(d));
                multi_only(q, d, &self.obs[i], &mut bins);
                ensure!(valid(q, &bins));
                Ok(Member {
                    s: summary(&bins),
                    burst: b.is_some_and(|b| label(&bins, b, q.max() * SCALE) == 0),
                    crossing: b.map_or(0, |b| crossing(&bins, b)),
                })
            })
            .collect()
    }
}

fn quantile(x: &[i32], p: usize) -> i32 {
    x[(x.len() * p).div_ceil(100) - 1]
}
// Exact discrete empirical CRPS on sorted support, including the diagonal.
fn crps(x: &[i32], y: i32) -> f64 {
    let n = x.len() as i64;
    let sum: i64 = x
        .iter()
        .enumerate()
        .map(|(i, &v)| n * i64::from((v - y).abs()) - (2 * i as i64 + 1 - n) * i64::from(v))
        .sum();
    sum as f64 / (n * n) as f64 / RATE
}
struct Row {
    key: u64,
    k: i32,
    truth: &'static str,
    h: i32,
    y: i32,
    cross: Option<i32>,
    median: i32,
    top: i32,
    loss: f64,
    fixed: i32,
    n: i32,
    mid: Option<i32>,
    high: Option<i32>,
    max: Option<i32>,
    donors: i32,
    reaching: i32,
    best: Option<i32>,
    best_cross: Option<i32>,
    oracle: i32,
    oracle_loss: f64,
    matched: i32,
}
fn inspect(lib: &Library, i: usize, original: &[i32], frozen: &[i32], k: usize) -> Result<Row> {
    let (q, obs) = shift(&lib.storms[i], &lib.obs[i], k)?;
    let b = boundary(&q);
    let truth = b.map_or("isolated", |b| {
        ["burst", "separated", "connected"][label(&obs, b, q.max())]
    });
    let y = summary(&obs)[0] * SCALE;
    ensure!(y == summary(&lib.obs[i])[0] * SCALE);
    let ids = nearest(&q, &lib.storms, &lib.eligible[q.site]);
    let members = lib.members(&q, &ids)?;
    let mut all = Vec::with_capacity(N);
    let mut burst = Vec::new();
    let mut matched = Vec::new();
    for j in 0..N {
        let m = members[draw(q.key, j)];
        if k == 0 {
            ensure!(m.s == frozen[8 * j + 4..8 * j + 8]);
        }
        all.push(m.s[0]);
        if m.burst {
            burst.push(m.s[0]);
        }
        if m.burst == (truth == "burst") {
            matched.push(m.s[0]);
        }
    }
    all.sort_unstable();
    burst.sort_unstable();
    matched.sort_unstable();
    let subset = if matched.is_empty() { &all } else { &matched };
    let fixed = if k == 0 {
        ensure!(ids == original);
        quantile(&all, 50)
    } else {
        let m = lib.members(&q, original)?;
        let mut a: [i32; N] = std::array::from_fn(|j| m[draw(q.key, j)].s[0]);
        a.sort_unstable();
        quantile(&a, 50)
    };
    let candidates = members.iter().filter(|m| m.burst);
    Ok(Row {
        key: q.key,
        k: k as i32 * 5,
        truth,
        h: q.max(),
        y,
        cross: b.map(|b| crossing(&obs, b) * SCALE),
        median: quantile(&all, 50),
        top: all[N - 1],
        loss: crps(&all, y),
        fixed,
        n: burst.len() as i32,
        mid: (!burst.is_empty()).then(|| quantile(&burst, 50)),
        high: (!burst.is_empty()).then(|| quantile(&burst, 95)),
        max: burst.last().copied(),
        donors: candidates.clone().count() as i32,
        reaching: candidates.clone().filter(|m| m.s[0] >= y).count() as i32,
        best: candidates.clone().map(|m| m.s[0]).max(),
        best_cross: candidates.map(|m| m.crossing).max(),
        oracle: quantile(subset, 50),
        oracle_loss: crps(subset, y),
        matched: matched.len() as i32,
    })
}

pub(super) fn run(root: &Path, out: &Path, sites: &[Site], events: Vec<Event>) -> Result<()> {
    let eligible = sites
        .iter()
        .map(|s| {
            sites
                .iter()
                .map(|d| {
                    sites
                        .iter()
                        .filter(|g| g.state == s.state)
                        .all(|g| fit::distance(g, d) >= 150.)
                })
                .collect()
        })
        .collect();
    let (storms, obs) = events.into_iter().map(|e| (e.storm, e.bins)).unzip();
    let lib = Library {
        storms,
        obs,
        eligible,
    };
    let neighbors = read(&root.join("neighbors.parquet"))?;
    let draws = read(&root.join("draws.parquet"))?;
    let mut jobs = vec![];
    for (i, q) in lib.storms.iter().enumerate() {
        if q.max() <= 1000 || boundary(q).is_none() {
            continue;
        }
        for df in [&neighbors, &draws] {
            ensure!(df.column("key")?.u64()?.get(i) == Some(q.key));
        }
        let frozen = list(&draws, "summaries", i)?;
        ensure!(frozen.len() == N * 8);
        jobs.push((i, list(&neighbors, "donors", i)?, frozen));
    }
    ensure!(jobs.len() == 2761);
    let rows = (0..jobs.len() * 12)
        .into_par_iter()
        .map(|j| {
            let (i, ids, frozen) = &jobs[j / 12];
            inspect(&lib, *i, ids, frozen, j % 12)
        })
        .collect::<Result<Vec<_>>>()?;
    macro_rules! col {
        ($name:ident) => {
            rows.iter().map(|r| r.$name).collect::<Vec<_>>()
        };
    }
    let mut df = df!(
        "key" => col!(key), "minutes" => col!(k), "truth" => col!(truth),
        "h100" => col!(h), "y" => col!(y), "observed_cross" => col!(cross),
        "mid" => col!(median), "top" => col!(top), "crps" => col!(loss),
        "fixed_mid" => col!(fixed), "bursts" => col!(n), "burst_mid" => col!(mid),
        "burst95" => col!(high), "burst_max" => col!(max), "burst_donors" => col!(donors),
        "reaching" => col!(reaching), "best_donor" => col!(best),
        "best_cross" => col!(best_cross), "matched" => col!(matched),
        "oracle_mid" => col!(oracle), "oracle_crps" => col!(oracle_loss)
    )?;
    ParquetWriter::new(File::create_new(out.join("clock.parquet"))?)
        .set_parallel(false)
        .finish(&mut df)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clock_wraps_the_wet_core() {
        let mut x = vec![0; 168];
        x[72] = 50;
        x[83] = 1200;
        x[84] = 900;
        x[95] = 10;
        let q = Storm::new(0, 1, 43, x.chunks(12).map(|v| v.iter().sum()).collect());
        for k in 0..12 {
            let (s, y) = shift(&q, &x, k).unwrap();
            assert_eq!(s.span, q.span);
            assert_eq!(summary(&y)[0], 2100);
            assert_eq!(s.max(), if k == 0 { 1250 } else { 2100 });
            assert_eq!(s.h.len(), if k == 0 { 14 } else { 15 });
        }
        assert_eq!(crossing(&x, 84), 2100);
        assert!(shift(&q, &x, 12).is_err());
    }
    #[test]
    fn finite_sample() {
        let x = [0, 36000];
        assert_eq!(quantile(&x, 50), 0);
        assert_eq!(quantile(&x, 95), 36000);
        assert_eq!(crps(&x, 36000), 0.25);
    }
}
