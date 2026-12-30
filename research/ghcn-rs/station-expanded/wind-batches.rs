// Determine the full neighborhood before loading any time series. Each tile
// uses the original station order, including all neighbors outside the tile.
pub(super) fn run(targets: &[Target]) -> Result<()> {
    fs::create_dir_all("wind")?;
    let points: Vec<_> = targets
        .iter()
        .map(|t| Site {
            id: t.id.clone(),
            lat: t.lat,
            lon: t.lon,
            target: true,
            start: t.lo - FIRST,
            end: t.hi - FIRST,
            grid: vec![],
            obs: vec![],
        })
        .collect();
    let mut tiles = BTreeMap::<(i32, i32), Vec<usize>>::new();
    for (i, t) in targets.iter().enumerate() {
        tiles
            .entry(((t.lat / 6.).floor() as i32, (t.lon / 8.).floor() as i32))
            .or_default()
            .push(i);
    }
    let mut cache = BTreeMap::new();
    for members in tiles.values() {
        let mut required = std::collections::BTreeSet::new();
        for &i in members {
            required.insert(i);
            required.extend(neighbors(&points[i], &points, true).0.iter().map(|n| n.ix));
        }
        cache.retain(|i, _| required.contains(i));
        let missing: Vec<_> = required
            .iter()
            .filter(|i| !cache.contains_key(*i))
            .copied()
            .collect();
        let loaded = missing
            .par_iter()
            .map(|&i| Ok((i, load(&targets[i])?)))
            .collect::<Result<Vec<_>>>()?;
        cache.extend(loaded);
        let sites: Vec<_> = required.iter().map(|i| cache.remove(i).unwrap()).collect();
        let bg: Vec<_> = sites.iter().map(|s| s.grid.as_slice()).collect();
        let indices: Vec<_> = required
            .iter()
            .enumerate()
            .filter(|(_, i)| members.contains(i))
            .map(|(j, _)| j)
            .collect();
        ensure!(indices.len() == members.len());
        indices.par_iter().try_for_each(|&i| one(&sites, &bg, i))?;
        cache.extend(required.into_iter().zip(sites));
    }
    Ok(())
}
