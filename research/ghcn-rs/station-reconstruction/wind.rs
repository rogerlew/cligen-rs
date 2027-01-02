use super::*;
include!("wind_kernel.rs");
fn load(s: &Target) -> Result<Site> {
    let id = &s.id;
    let df = frame(format!("vectors/station={id}/data_0.parquet"))?;
    let hours = df.column("hr")?.i32()?;
    let mut obs = vec![None; LEN];
    for ((t, speed), d) in hours
        .iter()
        .zip(col(&df, "speed")?)
        .zip(col(&df, "bearing")?)
    {
        let hr = t.context("wind hour")? as usize;
        ensure!((s.lo..s.hi).contains(&hr) && obs[hr - FIRST].is_none());
        obs[hr - FIRST] = Some(Wind::measured(speed, d));
    }
    let df = frame(format!("grid/{}.parquet", grid::cell(s.lat, s.lon)))?;
    let grid = col(&df, "wind_u_component_10m")?
        .into_iter()
        .zip(col(&df, "wind_v_component_10m")?)
        .map(|(u, v)| Wind::from_uv(u, v))
        .collect();
    Ok(Site {
        id: id.clone(),
        lat: s.lat,
        lon: s.lon,
        start: s.lo - FIRST,
        end: s.hi - FIRST,
        target: true,
        grid,
        obs,
    })
}
fn one(sites: &[Site], bg: &[&[Wind]], i: usize) -> Result<()> {
    let site = &sites[i];
    let (list, _) = neighbors(site, sites, true);
    let w2: Vec<_> = (0..LEN)
        .map(|t| residual(sites, &list, bg, i, t).0)
        .collect();
    let time = temporal(site);
    let map = SpeedMap::fit(&site.obs, &w2);
    let bin = |t: usize| (w2[t].s * 2.) as usize;
    let mut bins = BTreeMap::<usize, CalmBin>::new();
    for (t, obs) in site.obs.iter().enumerate() {
        if let Some(y) = obs {
            let b = bins.entry(bin(t)).or_default();
            b.total += 1;
            b.calm += usize::from(y.s == 0.);
        }
    }
    let mut gap = vec![0; LEN];
    let mut start = site.start;
    while start < site.end {
        if site.obs[start].is_some() {
            start += 1;
            continue;
        }
        let mut stop = start + 1;
        while stop < site.end && site.obs[stop].is_none() {
            stop += 1;
        }
        // With no vector bracket at a span edge use the spatial branch only.
        let n = if start == site.start || stop == site.end {
            7
        } else {
            stop - start
        };
        gap[start..stop].fill(n);
        start = stop;
    }
    let mut speed = vec![];
    let mut bearing = vec![];
    let mut measured = vec![];
    let mut fallback = vec![];
    for t in site.start..site.end {
        let v = site.obs[t].unwrap_or_else(|| {
            let w4 = mix(w2[t], time[t], gap[t]);
            let w5 = mix(map.apply(w2[t]), time[t], gap[t]);
            bins.get(&bin(t))
                .unwrap_or(&CalmBin::default())
                .choose(w4, w5)
        });
        let direction = if site.obs[t].is_some() && v.s > 0. {
            Some(v.bearing())
        } else {
            v.direction()
        };
        let use_grid = v.s > 0. && direction.is_none();
        let direction = if use_grid {
            [Some(t), t.checked_sub(1), Some(t + 1)]
                .into_iter()
                .flatten()
                .filter(|j| (site.start..site.end).contains(j))
                .find(|&j| site.grid[j].s > 0.)
                .map(|j| site.grid[j].bearing())
        } else {
            direction
        };
        fallback.push(use_grid && direction.is_some());
        speed.push(v.s);
        bearing.push(direction);
        measured.push(site.obs[t].is_some());
    }
    let id = &site.id;
    write(
        &PathBuf::from(format!("wind/{id}.parquet")),
        df!("station"=>vec![id.as_str();speed.len()],
 "hr"=>((site.start+FIRST) as i32..(site.end+FIRST) as i32).collect::<Vec<_>>(),
 "vector_speed_ms"=>speed,"vector_dir_deg"=>bearing,"matched"=>measured,"era_direction"=>fallback)?,
    )
}
pub(super) fn run(targets: &[Target]) -> Result<()> {
    fs::create_dir_all("wind")?;
    let sites = targets.par_iter().map(load).collect::<Result<Vec<_>>>()?;
    let bg: Vec<_> = sites.iter().map(|s| s.grid.as_slice()).collect();
    (0..sites.len())
        .into_par_iter()
        .try_for_each(|i| one(&sites, &bg, i))
}
