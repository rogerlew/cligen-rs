//! Retrospective station-only estimates. All duration and calibration
//! features are derived from the visible mask inside the sandbox.
use super::*;

struct SpeedMap {
    modeled: Vec<f64>,
    measured: Vec<f64>,
}

impl SpeedMap {
    fn fit(obs: &[Option<Wind>], w2: &[Wind]) -> Self {
        let (mut modeled, mut measured): (Vec<_>, Vec<_>) = obs
            .iter()
            .zip(w2)
            .filter_map(|(y, x)| y.map(|w| (x.s, w.s)))
            .unzip();
        modeled.sort_unstable_by(f64::total_cmp);
        measured.sort_unstable_by(f64::total_cmp);
        Self { modeled, measured }
    }

    fn apply(&self, wind: Wind) -> Wind {
        if self.measured.len() < 720 {
            return wind;
        }
        let first = self.modeled.partition_point(|&x| x < wind.s);
        let end = self.modeled.partition_point(|&x| x <= wind.s);
        // The empirical mid-CDF is (first + end) / (2n). Invert using
        // the observed order statistic at ceil(n * CDF), with clipped ends.
        let rank = (first + end).div_ceil(2).saturating_sub(1);
        let speed = self.measured[rank];
        if speed == 0. {
            return Wind::default();
        }
        if wind.s == 0. {
            return Wind {
                s: speed,
                ..Wind::default()
            };
        }
        wind.scale(speed / wind.s)
    }
}

fn mix(base: Wind, time: Wind, gap: usize) -> Wind {
    match gap {
        1 => time,
        2..=6 => {
            let weight = 2. / (gap + 1) as f64;
            base.scale(1. - weight).plus(weight, time)
        }
        _ => base,
    }
}

fn missing_runs(site: &Site) -> Result<Vec<std::ops::Range<usize>>> {
    ensure!(
        site.obs[site.start].is_some() && site.obs[site.end - 1].is_some(),
        "missing endpoint"
    );
    let mut prev = site.start;
    let mut runs = Vec::new();
    for t in site.start + 1..site.end {
        if site.obs[t].is_some() {
            if t > prev + 1 {
                runs.push(prev + 1..t)
            }
            prev = t;
        }
    }
    Ok(runs)
}

#[derive(Default)]
struct CalmBin {
    total: usize,
    calm: usize,
}

impl CalmBin {
    fn choose(&self, w4: Wind, w5: Wind) -> Wind {
        let supported = self.total >= 50 && self.calm * 2 > self.total;
        match (w4.s < 0.5, w5.s < 0.5) {
            (true, false) => w4,
            (false, true) if !supported => w4,
            _ => w5,
        }
    }
}

fn guarded(site: &Site, w2: &[Wind], hours: &[i32], w4: &[Wind], w5: &[Wind]) -> Vec<Wind> {
    let bin = |t: usize| (w2[t].s * 2.) as usize;
    let mut bins = std::collections::BTreeMap::<usize, CalmBin>::new();
    for (t, obs) in site.obs.iter().enumerate() {
        if let Some(y) = obs {
            let b = bins.entry(bin(t)).or_default();
            b.total += 1;
            b.calm += usize::from(y.s == 0.);
        }
    }
    hours
        .iter()
        .enumerate()
        .map(|(i, &hr)| {
            bins.get(&bin((hr - START) as usize))
                .unwrap_or(&CalmBin::default())
                .choose(w4[i], w5[i])
        })
        .collect()
}

fn predict(sites: &[Site], bg: &[&[Wind]], i: usize, guard: bool) -> Result<DataFrame> {
    let site = &sites[i];
    let (list, _) = neighbors(site, sites, true);
    // W2 excludes this station on training and inference hours alike.
    let (w2, counts): (Vec<_>, Vec<_>) = (0..N).map(|t| residual(sites, &list, bg, i, t)).unzip();
    let runs = missing_runs(site)?;
    let time = temporal(site);
    let mut hours = Vec::new();
    let mut lengths = Vec::new();
    let mut donors = Vec::new();
    let mut control = Vec::new();
    let mut linear = Vec::new();
    let mut w4 = Vec::new();
    for run in runs {
        let gap = run.len();
        for t in run {
            hours.push(START + t as i32);
            lengths.push(gap as i32);
            donors.push(counts[t]);
            control.push(w2[t]);
            linear.push(time[t]);
            w4.push(mix(w2[t], time[t], gap));
        }
    }
    let map = SpeedMap::fit(&site.obs, &w2);
    let w5: Vec<_> = control
        .iter()
        .zip(&linear)
        .zip(&lengths)
        .map(|((&base, &time), &g)| mix(map.apply(base), time, g as usize))
        .collect();
    let w5g = guard.then(|| guarded(site, &w2, &hours, &w4, &w5));
    let pairs = vec![map.measured.len() as i32; hours.len()];
    let mut df = df!("hr"=>hours,"gap_hours"=>lengths,"calibration_pairs"=>pairs,"donors"=>donors)?;
    for (key, values) in [("W2", control), ("TIME", linear), ("W4", w4), ("W5", w5)] {
        add(&mut df, key, &values)?;
    }
    if let Some(v) = w5g {
        add(&mut df, "W5G", &v)?;
    }
    Ok(df)
}

pub(super) fn run(dir: &Path, out: &Path, guard: bool) -> Result<()> {
    let wall = Instant::now();
    let sites = load(dir, true)?;
    ensure!(
        sites.iter().all(|s| s.target),
        "hybrid requires station history"
    );
    let bg = sites.iter().map(|s| s.grid.as_slice()).collect::<Vec<_>>();
    let load_s = wall.elapsed().as_secs_f64();
    let stage = out.with_extension("building");
    fs::create_dir(&stage)?;
    // Measure distinct wall-clock phases. Nested Parquet tasks can overlap
    // work on the same Rayon pool, making per-worker duration sums misleading.
    let start = Instant::now();
    let predictions = (0..sites.len())
        .into_par_iter()
        .map(|i| predict(&sites, &bg, i, guard))
        .collect::<Result<Vec<_>>>()?;
    let compute_s = start.elapsed().as_secs_f64();
    let start = Instant::now();
    predictions
        .into_par_iter()
        .enumerate()
        .try_for_each(|(i, df)| write(&stage.join(format!("{}.parquet", sites[i].id)), df))?;
    fs::rename(stage, out)?;
    let write_s = start.elapsed().as_secs_f64();
    println!(
        "{},{load_s},{compute_s},{write_s},{}",
        rayon::current_num_threads(),
        wall.elapsed().as_secs_f64()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn guard_requires_support_and_majority() {
        let calm = Wind::default();
        let moving = Wind::measured(0.5, 90.);
        for (total, hits, expected) in [(49, 49, 0.5), (50, 25, 0.5), (50, 26, 0.)] {
            let bin = CalmBin { total, calm: hits };
            assert_eq!(bin.choose(moving, calm).s, expected);
            assert_eq!(bin.choose(calm, moving).s, 0.);
        }
    }
    #[test]
    fn map_handles_ties_tails_and_calms() {
        let mut map = SpeedMap {
            modeled: vec![1.; 720],
            measured: (0..720).map(|x| x as f64 / 100.).collect(),
        };
        let east = Wind::measured(1., 90.);
        assert_eq!(map.apply(east).s, 3.59);
        assert_eq!(map.apply(east).direction(), Some(90.));
        assert_eq!(map.apply(east.scale(2.)).s, 7.19);
        assert_eq!(map.apply(east.scale(0.5)).direction(), None);
        map.measured.pop();
        map.modeled.pop();
        assert_eq!(map.apply(east).s, 1.);
    }
    #[test]
    fn map_uses_only_visible_pairs() {
        let west = Wind::measured(5., 270.);
        let fit = SpeedMap::fit(&[Some(west), None], &[west.scale(0.5), west.scale(10.)]);
        assert_eq!(fit.measured, vec![5.]);
        assert_eq!(fit.modeled, vec![2.5]);
    }
    #[test]
    fn taper_crosses_north_and_expires() {
        let a = Wind::measured(3., 359.);
        let b = Wind::measured(3., 1.);
        assert_eq!(mix(a, b, 1).u, b.u);
        assert!(mix(a, b, 3).u.abs() < 1e-10);
        assert!((mix(a, b, 6).u - (5. * a.u + 2. * b.u) / 7.).abs() < 1e-12);
        assert_eq!(mix(a, b, 7).u, a.u);
    }
    #[test]
    fn actual_runs_are_contiguous_and_bracketed() {
        let mut s = Site {
            id: "fixture".into(),
            lat: 0.,
            lon: 0.,
            start: 1,
            end: 8,
            target: true,
            tpi: 0.,
            sx: [0.; 72],
            grid: vec![],
            obs: vec![None; 9],
        };
        for i in [1, 5, 7] {
            s.obs[i] = Some(Wind::default())
        }
        assert_eq!(missing_runs(&s).unwrap(), vec![2..5, 6..7]);
        s.obs[7] = None;
        assert!(missing_runs(&s).is_err());
    }
}
