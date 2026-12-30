//! Apply the frozen P8/P7 kernels to natural outages. Local labels are interval starts.
use super::*;

// Use gauge timing only if all gauge brackets agree with the control and
// none decreases. Missing interior increments inherit the model shape.
fn constrain(site: &Site, t: usize, reset: bool, rain: &mut [f64]) -> bool {
    if reset {
        return false;
    }
    let Some(total) = budget(site.gauge(t), site.gauge(t + DAY)) else {
        return false;
    };
    if total == 0. || (rain.iter().sum::<f64>() - total).abs() > 1e-7 {
        return false;
    }
    let mut prior = 0;
    let mut out = [0.; DAY];
    for j in 1..=DAY {
        let Some(next) = site.gauge(t + j) else {
            continue;
        };
        let Some(mm) = budget(site.gauge(t + prior), Some(next)) else {
            return false;
        };
        if mm > (j - prior) as f64 * 152.4 {
            return false;
        }
        out[prior..j].copy_from_slice(&rain[prior..j]);
        normalize(&mut out[prior..j], mm);
        prior = j;
    }
    rain.copy_from_slice(&out);
    true
}
fn direct(x: &mut [f64], obs: &[Option<f64>], total: f64) -> bool {
    let fixed = obs.iter().flatten().sum::<f64>();
    let mut weights = x
        .iter()
        .zip(obs)
        .filter_map(|(v, o)| o.is_none().then_some(*v))
        .collect::<Vec<_>>();
    let conflict = fixed > total + 1e-7 || (weights.is_empty() && (total - fixed).abs() > 1e-7);
    if !weights.is_empty() {
        normalize(&mut weights, (total - fixed).max(0.));
    }
    let mut iter = weights.into_iter();
    for (v, o) in x.iter_mut().zip(obs) {
        *v = o.unwrap_or_else(|| iter.next().unwrap());
    }
    conflict
}
fn station(p: &Panel, m: &Experiment, sid: usize) -> Result<()> {
    let site = &p.sites[sid];
    let df = frame(&format!("../precip/{sid}.parquet"))?;
    ensure!(df.height() == site.span.len());
    let obs = df.column("direct")?.f64()?.iter().collect::<Vec<_>>();
    let mut rain = vec![];
    let mut methods = vec![];
    let mut flags = vec![];
    let mut donors = vec![];
    let mut a = site.span.start / DAY * DAY;
    let end = site.span.end.div_ceil(DAY) * DAY;
    while a < end {
        let missing = site.daily(a).is_none();
        let mut b = a + DAY;
        // Split missing daily totals at available midnight anchors and resets.
        while missing
            && b < end
            && site.daily(b).is_none()
            && site.gauge(b).is_none()
            && !p.resets[b / DAY - 1]
            && b < rain_grid::VALIDATION_END - DAY
            && a > rain_grid::START
        {
            b += DAY;
        }
        let bound = if missing && !p.resets[b / DAY - 1] {
            budget(site.gauge(a), site.gauge(b)).filter(|v| *v <= 254. * ((b - a) / DAY) as f64)
        } else {
            None
        };
        let profiles = (a..b)
            .step_by(DAY)
            .map(|t| profile(&p.sites, &p.peers[sid], t, 0., p.resets[t / DAY]))
            .collect::<Vec<_>>();
        let (paths, fallback) = m.predict(p, sid, a, &profiles, bound);
        let mut path = paths.into_iter().nth(1).context("rain method")?;
        ensure!(path.len() == b - a);
        for (i, values) in path.chunks_mut(DAY).enumerate() {
            let t = a + i * DAY;
            let timed = constrain(site, t, p.resets[t / DAY], values);
            let first = site.span.start.saturating_sub(t);
            let stop = DAY.min(site.span.end - t);
            let x = &mut values[first..stop];
            let idx = t + first - site.span.start;
            let observed = &obs[idx..idx + x.len()];
            let mut flag =
                i32::from(timed) + 2 * i32::from(bound.is_some()) + 4 * i32::from(missing);
            let expected = x.iter().sum::<f64>();
            if observed.iter().any(Option::is_some) && direct(x, observed, expected) {
                flag |= 8;
            }
            if let Some(mm) = site.daily(t) {
                ensure!(flag & 8 != 0 || (x.iter().sum::<f64>() - mm).abs() <= 1e-7);
            }
            for (v, o) in x.iter().zip(observed) {
                ensure!(v.is_finite() && *v >= 0. && o.is_none_or(|y| y == *v));
                methods.push(if o.is_some() {
                    0
                } else if fallback {
                    7
                } else {
                    8
                });
                flags.push(flag);
                donors.push(profiles[i].donors);
                rain.push(*v);
            }
        }
        a = b;
    }
    ensure!(rain.len() == site.span.len());
    let times = site.span.clone().map(|t| t as i32).collect::<Vec<_>>();
    let mut out = df!("sid"=>vec![sid as i32;rain.len()],"t"=>times,"precip_mm"=>rain,"rain_method"=>methods,
        "rain_flags"=>flags,"rain_donors"=>donors,"direct"=>obs,"gauge"=>df.column("gauge")?.as_materialized_series().clone(),
        "qg"=>df.column("qg")?.as_materialized_series().clone(),"qp"=>df.column("qp")?.as_materialized_series().clone())?;
    ParquetWriter::new(File::create(format!("filled/{sid}.parquet"))?)
        .set_parallel(false)
        .finish(&mut out)?;
    Ok(())
}
pub fn run() -> Result<()> {
    let (months, resets) = calendar(rain_grid::VALIDATION_END);
    let sites = sites(&months, true)?;
    ensure!(sites.len() == 652);
    let allowed = vec![false; sites.len()];
    let peers = (0..sites.len())
        .map(|i| peers(&sites, i, &allowed))
        .collect();
    let panel = Panel {
        sites,
        months,
        resets,
        peers,
    };
    let model = Experiment::new(&panel, Suite::Validation)?;
    fs::create_dir("filled")?;
    (0..panel.sites.len())
        .into_par_iter()
        .try_for_each(|sid| station(&panel, &model, sid))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fixed_reports_win() {
        let mut day = [1., 2., 3.];
        assert!(!direct(&mut day, &[Some(4.), None, None], 9.));
        assert_eq!(day, [4., 2., 3.]);
        assert!(direct(&mut day, &[Some(4.), None, None], 2.));
        assert_eq!(day, [4., 0., 0.]);
    }
    #[test]
    fn reset_and_decrease() {
        let mut s = Site {
            lat: 0.,
            lon: 0.,
            offset: -8,
            span: 0..25,
            gauge: vec![0.; 25],
            daily: vec![],
            normal: [0.; 12],
        };
        s.gauge[24] = 24.;
        let mut rain = [1.; 24];
        assert!(!constrain(&s, 0, true, &mut rain));
        s.gauge[1] = 1.;
        assert!(!constrain(&s, 0, false, &mut rain));
        assert_eq!(rain, [1.; 24]);
        s.gauge[1] = 0.;
        assert!(constrain(&s, 0, false, &mut rain));
        assert_eq!(rain[23], 24.);
    }
}
