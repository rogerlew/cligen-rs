//! Reconcile Porter Canyon daily controls while retaining the direct hourly signal.
//! Local hours start at midnight. All amounts and cumulative readings are mm.
use anyhow::{Result, ensure};
use polars_core::prelude::*;
use polars_io::prelude::*;
use std::fs::File;

const DAY: usize = 24;
const EPS: f64 = 1e-7;

fn distribute(x: &mut [f64], total: f64) {
    let sum = x.iter().sum::<f64>();
    if sum > 0. {
        for v in x {
            *v *= total / sum;
        }
    } else {
        x.fill(total / x.len() as f64);
    }
}

// Same admissibility as climate/rain.rs. Apply a valid gauge profile only to
// the missing mass. Never partially apply a rejected sequence of brackets.
fn brackets(gauge: &[Option<f64>], total: f64, weights: &[f64; DAY]) -> Option<[f64; DAY]> {
    let first = gauge[0]?;
    if (gauge.get(DAY).copied().flatten()? - first - total).abs() > EPS {
        return None;
    }
    let mut shape = *weights;
    let (mut start, mut left) = (0, first);
    for (j, &v) in gauge.iter().enumerate().skip(1) {
        let Some(right) = v else { continue };
        let delta = right - left;
        if delta < -EPS || delta > (j - start) as f64 * 152.4 {
            return None;
        }
        distribute(
            &mut shape[start..j],
            if delta.abs() <= EPS { 0. } else { delta },
        );
        (start, left) = (j, right);
    }
    Some(shape)
}

fn reconcile(
    x: &mut [f64; DAY],
    target: f64,
    gauge: &[Option<f64>],
    weights: &[f64; DAY],
    era: &[f64; DAY],
) -> (i32, &'static str) {
    let mass = x.iter().sum::<f64>();
    if (mass - target).abs() <= EPS {
        return (0, "matched");
    }
    if mass > target {
        distribute(x, target);
        return (16, "scaled");
    }
    let (mut extra, route) = if weights.iter().any(|w| *w > 0.) {
        (*weights, "grid")
    } else if era.iter().any(|w| *w > 0.) {
        (*era, "era")
    } else {
        ([1.; DAY], "uniform")
    };
    let (flags, route) = if let Some(shape) = brackets(gauge, target, &extra) {
        extra = shape;
        (16 | 32, "gauge")
    } else {
        (16, route)
    };
    distribute(&mut extra, target - mass);
    for (v, add) in x.iter_mut().zip(extra) {
        *v += add;
    }
    (flags, route)
}

fn main() -> Result<()> {
    let df = ParquetReader::new(File::open("input.parquet")?).finish()?;
    let t = df.column("t")?.i32()?;
    ensure!(df.height() == 96432 && t.iter().eq((306816..403248).map(Some)));
    let doubles = |name: &str| -> Result<Vec<Option<f64>>> {
        let v = df.column(name)?.f64()?.iter().collect::<Vec<_>>();
        ensure!(
            v.iter().flatten().all(|x| x.is_finite() && *x >= 0.),
            "bad {name}"
        );
        Ok(v)
    };
    let direct = doubles("direct")?;
    let primary = doubles("p1")?;
    let gauge = doubles("gauge")?;
    let weight = doubles("weight")?;
    let era = doubles("e")?;
    let reset = df.column("reset")?.bool()?;
    let mut rain = df.column("old_mm")?.f64()?.cont_slice()?.to_vec();
    let mut method = df.column("old_method")?.i32()?.cont_slice()?.to_vec();
    let mut flag = df.column("old_flags")?.i32()?.cont_slice()?.to_vec();
    let mut route = vec!["prior"; rain.len()];
    for a in (0..rain.len()).step_by(DAY) {
        let b = a + DAY;
        let obs = &direct[a..b];
        ensure!(primary[a..b].iter().all(|p| *p == primary[a]));
        if obs.iter().all(Option::is_none) {
            continue;
        }
        let mut x = std::array::from_fn(|i| obs[i].unwrap_or_default());
        let (flags, action) = if let Some(target) = primary[a] {
            let anchors = if reset.get(a) == Some(false) {
                &gauge[a..(b + 1).min(gauge.len())]
            } else {
                &[None][..]
            };
            let values = |v: &[Option<f64>]| -> Result<[f64; DAY]> {
                ensure!(v[a..b].iter().all(Option::is_some));
                Ok(std::array::from_fn(|i| v[a + i].unwrap()))
            };
            let result = reconcile(&mut x, target, anchors, &values(&weight)?, &values(&era)?);
            ensure!((x.iter().sum::<f64>() - target).abs() <= EPS);
            result
        } else {
            ensure!(obs.iter().all(Option::is_some));
            (4, "direct")
        };
        for (i, v) in (a..b).zip(x) {
            ensure!(v.is_finite() && v >= 0.);
            rain[i] = v;
            flag[i] = flags;
            route[i] = action;
            method[i] = match direct[i] {
                Some(old) if old == v => 0,
                Some(old) if old > v => 9,
                _ if v > 0. => 10,
                None if action == "matched" || action == "scaled" => 11,
                _ => 8,
            };
        }
    }
    let mut out = df!("t"=>t.clone().into_series(),"amount"=>rain,"method"=>method,"flags"=>flag,"action"=>route)?;
    ParquetWriter::new(File::create("result.parquet")?).finish(&mut out)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scale_and_dry() {
        let mut x = [0.; DAY];
        x[..2].copy_from_slice(&[2., 6.]);
        assert_eq!(
            reconcile(&mut x, 4., &[None], &[0.; DAY], &[0.; DAY]),
            (16, "scaled")
        );
        assert_eq!(x[..2], [1., 3.]);
        reconcile(&mut x, 0., &[None], &[0.; DAY], &[0.; DAY]);
        assert_eq!(x, [0.; DAY]);
    }
    #[test]
    fn supplement_and_reject_decrease() {
        let mut g = [None; 25];
        g[0] = Some(2.);
        g[23] = Some(2.);
        g[24] = Some(6.);
        let mut x = [0.; DAY];
        x[1] = 1.;
        let w = x;
        assert_eq!(reconcile(&mut x, 4., &g, &w, &w), (48, "gauge"));
        assert_eq!((x[1], x[23]), (1., 3.));
        g[12] = Some(3.);
        assert_eq!(reconcile(&mut x, 4., &g, &w, &w), (0, "matched"));
        x = w;
        assert_eq!(reconcile(&mut x, 4., &g, &w, &w), (16, "grid"));
        assert_eq!(x[1], 4.);
    }
    #[test]
    fn dry_grid_fallbacks() {
        let z = [0.; DAY];
        let mut x = z;
        let mut e = z;
        e[4] = 1.;
        assert_eq!(reconcile(&mut x, 1., &[None], &z, &e), (16, "era"));
        assert_eq!(x, e);
        assert_eq!(reconcile(&mut x, 25., &[None], &z, &z), (16, "uniform"));
        assert_eq!(x[4], 2.);
    }
}
