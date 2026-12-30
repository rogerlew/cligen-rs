// Fixed local days. No station daily controls or hidden totals enter this model.
include!("shared.rs");

fn sum(x: &[f64]) -> f64 {
    x.iter().sum()
}
fn peak(x: &[f64]) -> f64 {
    x.iter().copied().fold(0., f64::max)
}
#[derive(Debug, Clone, Copy)]
struct Adjustment {
    cut: f64,
    scale: f64,
    power: f64,
}
fn calibrate(obs: &[f64], forcing: &[f64]) -> Adjustment {
    let mut days = vec![];
    let (mut wet, mut depth, mut peaks) = (0, 0., 0.);
    for (y, p) in obs.chunks_exact(24).zip(forcing.chunks_exact(24)) {
        if !y.iter().all(|x| x.is_finite()) {
            continue;
        }
        let amount = sum(y);
        wet += usize::from(amount > 0.);
        depth += amount;
        peaks += peak(y);
        days.push((sum(p), p));
    }
    let neutral = Adjustment {
        cut: 0.,
        scale: 1.,
        power: 1.,
    };
    if days.len() < 90 || wet < 20 {
        return neutral;
    }
    days.sort_by(|a, b| b.0.total_cmp(&a.0));
    // Keep all tied hourly-grid amounts at the boundary.
    let cut = days[wet - 1].0;
    days.retain(|(v, _)| *v > 0. && *v >= cut);
    let model: f64 = days.iter().map(|(v, _)| v).sum();
    if model == 0. {
        return neutral;
    }
    let scale = ((depth + 100.) / (model + 100.)).clamp(0.5, 2.);
    let ratio = |exp: f64| {
        days.iter()
            .map(|(v, p)| {
                let top = peak(p);
                v / p
                    .iter()
                    .filter(|&&x| x > 0.)
                    .map(|x| (x / top).powf(exp))
                    .sum::<f64>()
            })
            .sum::<f64>()
            / model
    };
    let (mut lo, mut hi) = (1., 4.);
    // A single station-level concentration parameter preserves each day's mass.
    for _ in 0..12 {
        let mid = (lo + hi) / 2.;
        if ratio(mid) < peaks / depth {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    Adjustment {
        cut,
        scale,
        power: lo,
    }
}
fn shape(obs: &[f64], forcing: &[f64], adj: Adjustment, timing: Option<&[f64]>) -> Vec<f64> {
    let mut out = obs.to_vec();
    for (d, y) in out.chunks_exact_mut(24).enumerate() {
        let r = d * 24..d * 24 + 24;
        let p = &forcing[r.clone()];
        let mass = sum(p);
        let mut w = [0.; 24];
        if mass > 0. && mass >= adj.cut {
            let t = timing.map(|x| &x[r]).filter(|x| sum(x) > 0.).unwrap_or(p);
            for (v, base) in w.iter_mut().zip(t) {
                *v = base.powf(adj.power);
            }
            let factor = mass * adj.scale / sum(&w);
            for v in &mut w {
                *v *= factor;
            }
        }
        for (v, x) in y.iter_mut().zip(w) {
            if !v.is_finite() {
                *v = x;
            }
        }
    }
    out
}
fn copy_visible(y: &[f64], x: &[f64]) -> Vec<f64> {
    y.iter()
        .zip(x)
        .map(|(&obs, &f)| if obs.is_finite() { obs } else { f })
        .collect()
}
fn run(s: &csv::StringRecord, pool: &Pool) -> Result<String> {
    let id = &s[0];
    let a = s[3].parse::<usize>()?;
    let b = s[4].parse::<usize>()?;
    let input = frame(&format!("inputs/{id}.parquet"))?;
    let obs: Vec<_> = input
        .column("observed")?
        .f64()?
        .iter()
        .map(|x| x.unwrap_or(f64::NAN))
        .collect();
    ensure!(
        input
            .column("hr")?
            .i32()?
            .iter()
            .eq((a as i32..b as i32).map(Some))
    );
    let era = if Path::new("dev_grid").exists() {
        let g = frame(&format!("dev_grid/{id}.parquet"))?;
        ensure!(
            g.column("hr")?
                .i32()?
                .iter()
                .eq((a as i32..b as i32).map(Some))
        );
        g.column("precipitation")?
            .f64()?
            .into_no_null_iter()
            .collect()
    } else {
        grid(id, &format!("{}_{}", &s[7], &s[8]), a, b)?
    };
    ensure!(era.len() == obs.len() && era.iter().all(|x| x.is_finite() && *x >= 0.));
    let weather = pool.weather(id, a, &era);
    let blend: Vec<_> = weather
        .iter()
        .map(|w| {
            if w.gauge.n > 0 {
                (w.era + w.gauge.mm) / 2.
            } else {
                w.era
            }
        })
        .collect();
    let enough = |wet: bool| {
        obs.windows(2)
            .any(|p| p[0].is_finite() && p[1].is_finite() && (p[1] > 0.) == wet)
    };
    let fit = enough(true) && enough(false);
    let f0 = copy_visible(&obs, &era);
    let f1 = if fit {
        draw(id, a, obs.clone(), &weather).with_context(|| id.to_owned())?
    } else {
        vec![f64::NAN; obs.len()]
    };
    let f2 = copy_visible(&obs, &blend);
    let adj = calibrate(&obs, &blend);
    let mass = Adjustment { power: 1., ..adj };
    let f3 = shape(&obs, &blend, mass, None);
    let f4 = shape(&obs, &blend, adj, None);
    let f5 = if fit {
        shape(&obs, &blend, mass, Some(&f1))
    } else {
        f1.clone()
    };
    let f6 = shape(&obs, &era, calibrate(&obs, &era), None);
    let mut df = df!("hr"=>(a as i32..b as i32).collect::<Vec<_>>())?;
    for (j, y) in [f0, f1, f2, f3, f4, f5, f6].into_iter().enumerate() {
        if fit || !matches!(j, 1 | 5) {
            ensure!(
                y.iter()
                    .zip(&obs)
                    .all(|(&v, &x)| v.is_finite() && v >= 0. && (!x.is_finite() || x == v))
            );
            df.with_column(Column::new(format!("F{j}").into(), y))?;
        }
    }
    write(&format!("out/{id}.parquet"), df)?;
    Ok(format!(
        "{id},{fit},{},{},{}",
        adj.cut, adj.scale, adj.power
    ))
}
use std::path::Path;
fn main() -> Result<()> {
    let pool = Pool::load()?;
    let rows = csv::Reader::from_path("sites.csv")?
        .records()
        .collect::<csv::Result<Vec<_>>>()?;
    ensure!(rows.len() == 1077);
    let result: Vec<_> = rows
        .par_iter()
        .map(|s| run(s, &pool))
        .collect::<Result<_>>()?;
    println!("station,fit,cut,scale,power");
    for row in result {
        println!("{row}");
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cutoff_and_balance() {
        let adj = Adjustment {
            cut: 1.,
            scale: 1.25,
            power: 2.,
        };
        let obs = [f64::NAN; 48];
        let mut p = [0.; 48];
        p[7] = 1.;
        p[8] = 2.;
        p[31] = 0.5;
        let y = shape(&obs, &p, adj, None);
        assert_eq!(y[7], 0.75);
        assert_eq!(sum(&y), 3.75);
        let mut kept = obs;
        kept[8] = 13.;
        assert_eq!(shape(&kept, &p, adj, None)[8], 13.);
    }
    #[test]
    fn trained_only_with_complete_reports() {
        let mut obs = vec![1.; 24 * 100];
        for d in 0..11 {
            obs[d * 24] = f64::NAN;
        }
        let a = calibrate(&obs, &vec![0.1; obs.len()]);
        assert_eq!((a.cut, a.scale, a.power), (0., 1., 1.));
        assert_eq!(chunk(368184), ("chunk_904".to_string(), 216, 504));
    }
}
