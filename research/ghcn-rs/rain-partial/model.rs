// F0/F4 use the same station and donor inputs as the previous screen.
include!("shared.rs");
const K: usize = 24;
#[derive(Clone, Copy)]
struct Sample {
    force: [f64; 6],
    edges: [f64; 2],
    rest: [f64; 2],
    block: [f64; 12],
    mass: f64,
    index: usize,
}
fn transform(x: f64) -> f64 {
    (x * 2.).ln_1p()
}
fn outside(x: &[f64], a: usize, b: usize) -> f64 {
    if a >= b {
        return 0.;
    }
    let (mut seen, mut total) = (0, 0.);
    for &v in &x[a..b] {
        if v.is_finite() {
            seen += 1;
            total += v;
        }
    }
    if seen * 4 < (b - a) * 3 {
        return f64::NAN;
    }
    transform(total * (b - a) as f64 / seen as f64)
}
fn sample(obs: &[f64], era: &[f64], blend: &[f64], i: usize, n: usize) -> Sample {
    let end = i + n;
    let first = i / 24 * 24;
    let last = end.div_ceil(24) * 24;
    let at = |x: &[f64], k| x.get(k).copied().unwrap_or(f64::NAN);
    let l = i.wrapping_sub(1);
    let b = &blend[i..end];
    let mut block = [0.; 12];
    block[..n].copy_from_slice(&obs[i..end]);
    Sample {
        force: [
            transform(sum(&era[i..end])),
            transform(sum(b)),
            transform(peak(b)),
            transform(at(blend, l)),
            transform(at(blend, end)),
            transform(peak(&era[i..end])),
        ],
        edges: [transform(at(obs, l)), transform(at(obs, end))],
        rest: [
            outside(obs, first, i.saturating_sub(1)),
            outside(obs, end + 1, last),
        ],
        block,
        mass: sum(b),
        index: i,
    }
}
fn dist<const N: usize>(a: [f64; N], b: [f64; N]) -> f64 {
    let mut s = 0.;
    for (x, y) in a.into_iter().zip(b) {
        if x.is_finite() {
            s += (x - y) * (x - y);
        }
    }
    s
}
fn library(obs: &[f64], era: &[f64], blend: &[f64], start: usize, n: usize) -> Vec<Sample> {
    let mut train = Vec::new();
    for i in (start..obs.len()).step_by(24) {
        if i == 0 || i + n >= obs.len() {
            continue;
        }
        let a = (i / 24 * 24).min(i - 1);
        let b = ((i + n).div_ceil(24) * 24).max(i + n + 1);
        if obs[a..b].iter().all(|v| v.is_finite()) {
            train.push(sample(obs, era, blend, i, n));
        }
    }
    train
}
fn analog(q: &Sample, train: &[Sample], forcing: &[f64]) -> [Vec<f64>; 3] {
    let n = forcing.len();
    let mut ranks: [Vec<(f64, usize)>; 3] =
        std::array::from_fn(|_| Vec::with_capacity(train.len()));
    for (i, s) in train.iter().enumerate() {
        let d = dist(q.force, s.force);
        let adjacent = d + 2. * dist(q.edges, s.edges);
        let context = adjacent + dist(q.rest, s.rest);
        for (r, v) in ranks.iter_mut().zip([d, adjacent, context]) {
            r.push((v, i));
        }
    }
    ranks.map(|mut r| {
        r.select_nth_unstable_by(K - 1, |a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        let mut path = vec![0.; n];
        let mut expected = 0.;
        let mut mass = 0.;
        let mut weight = 0.;
        for &(distance, k) in &r[..K] {
            let s = &train[k];
            // No training window can include a masked target.
            debug_assert_ne!(q.index, s.index);
            let w = 1. / (0.35 + distance);
            weight += w;
            mass += w * s.mass;
            expected += w * sum(&s.block);
            for (v, &x) in path.iter_mut().zip(&s.block) {
                *v += w * x;
            }
        }
        // Shrink the amount ratio for light rain and bound tail extrapolation.
        let ratio = ((q.mass + 1.) / (mass / weight + 1.)).clamp(0.5, 2.);
        let amount = expected / weight * ratio;
        for (v, &x) in path.iter_mut().zip(forcing) {
            let mean = *v / weight * ratio;
            let pred = if q.mass > 0. {
                0.5 * (mean + x / q.mass * amount)
            } else {
                mean
            };
            *v = if pred < 0.05 { 0. } else { pred };
        }
        path
    })
}
fn correction(obs: &[f64], era: &[f64], i: usize, n: usize) -> Vec<f64> {
    let residual = |k: usize| {
        obs.get(k)
            .filter(|v| v.is_finite())
            .map_or(0., |x| x - era[k])
    };
    let left = residual(i.wrapping_sub(1));
    let right = residual(i + n);
    (0..n)
        .map(|h| {
            let x = era[i + h]
                + left * 0.5_f64.powi((h + 1) as i32)
                + right * 0.5_f64.powi((n - h) as i32);
            x.max(0.)
        })
        .collect()
}
fn run(s: &csv::StringRecord, pool: &Pool) -> Result<String> {
    let id = &s[0];
    let lo = s[3].parse::<usize>()?;
    let hi = s[4].parse::<usize>()?;
    let x = frame(&format!("inputs/{id}.parquet"))?;
    let grid = frame(&format!("grid/{id}.parquet"))?;
    for d in [&x, &grid] {
        ensure!(
            d.column("hr")?
                .i32()?
                .iter()
                .eq((lo as i32..hi as i32).map(Some))
        );
    }
    let obs: Vec<_> = x
        .column("observed")?
        .f64()?
        .iter()
        .map(|x| x.unwrap_or(f64::NAN))
        .collect();
    let era: Vec<_> = grid
        .column("precipitation")?
        .f64()?
        .into_no_null_iter()
        .collect();
    let mask: Vec<_> = x.column("gap")?.i32()?.into_no_null_iter().collect();
    ensure!(
        mask.len() == hi - lo
            && era.len() == obs.len()
            && era.iter().all(|v| v.is_finite() && *v >= 0.)
    );
    let blend: Vec<_> = pool
        .weather(id, lo, &era)
        .iter()
        .map(|w| {
            if w.gauge.n > 0 {
                (w.era + w.gauge.mm) / 2.
            } else {
                w.era
            }
        })
        .collect();
    let f4 = shape(&obs, &blend, calibrate(&obs, &blend), None);
    let mut paths: [Vec<f64>; 7] = std::array::from_fn(|_| obs.clone());
    let mut libraries = BTreeMap::new();
    let (mut i, mut sparse, mut blocks) = (0, 0, 0);
    while i < obs.len() {
        let n = mask[i] as usize;
        if n == 0 {
            i += 1;
            continue;
        }
        ensure!(
            matches!(n, 1 | 6 | 12)
                && obs[i..i + n].iter().all(|x| x.is_nan())
                && mask[i..i + n].iter().all(|&v| v == n as i32)
        );
        let train = libraries
            .entry((i % 24, n))
            .or_insert_with(|| library(&obs, &era, &blend, i % 24, n));
        let p = if train.len() >= K {
            analog(&sample(&obs, &era, &blend, i, n), train, &blend[i..i + n])
        } else {
            sparse += 1;
            std::array::from_fn(|_| era[i..i + n].to_vec())
        };
        let edge = correction(&obs, &era, i, n);
        for h in 0..n {
            let j = i + h;
            for (path, v) in paths.iter_mut().zip([
                era[j],
                f4[j],
                p[0][h],
                p[1][h],
                p[2][h],
                edge[h],
                0.5 * (era[j] + p[2][h]),
            ]) {
                ensure!(v.is_finite() && v >= 0.);
                path[j] = v;
            }
        }
        blocks += 1;
        i += n;
    }
    let mut df = df!("hr"=>(lo as i32..hi as i32).collect::<Vec<_>>())?;
    for (k, p) in ["F0", "F4", "C0", "C1", "C2", "C3", "C4"].iter().zip(paths) {
        df.with_column(Column::new((*k).into(), p))?;
    }
    write(&format!("out/{id}.parquet"), df)?;
    Ok(format!("{id},{blocks},{sparse}"))
}
fn main() -> Result<()> {
    let pool = Pool::load()?;
    let sites = csv::Reader::from_path("sites.csv")?
        .records()
        .collect::<csv::Result<Vec<_>>>()?;
    ensure!(sites.len() == 349);
    let results: Vec<_> = sites
        .par_iter()
        .map(|s| run(s, &pool))
        .collect::<Result<_>>()?;
    println!("station,blocks,sparse");
    for r in results {
        println!("{r}");
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn neighbors() {
        let x = [0., 2., f64::NAN, 4.];
        assert_eq!(correction(&x, &[0.; 4], 2, 1), [3.]);
        assert_eq!(correction(&x, &[0.; 4], 0, 1), [1.]);
    }
    #[test]
    fn midnight() {
        let mut x = [1.; 96];
        x[21..27].fill(f64::NAN);
        let p = [1.; 96];
        let q = sample(&x, &p, &p, 21, 6);
        assert_eq!(q.rest, [transform(20.), transform(20.)]);
        assert_eq!(library(&x, &p, &p, 21, 6).len(), 1);
    }
}
