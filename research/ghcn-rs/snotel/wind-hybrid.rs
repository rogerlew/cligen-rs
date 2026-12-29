//! Matched wind outages with restricted target history. Built alongside the frozen wind kernel.
use super::*;

const HISTORY: [usize; 8] = [0, 6, 24, 72, 168, 720, 2160, 8760];
const LIMIT: usize = 8760;

fn schedule(r: &DataFrame, sid: usize, group: &str) -> Result<()> {
    let src = read(format!("prior/masked/{sid}.parquet"))?;
    let lo = integer(r, "first_t", sid)? as usize;
    let n = integer(r, "stop_t", sid)? as usize - lo;
    let mut eligible = vec![false; n];
    let mut fits = vec![false; n];
    let ticks = src.column("t")?.i32()?;
    let speed = src.column("speed")?.f64()?;
    let bearing = src.column("bearing")?.f64()?;
    for (k, t) in ticks.into_no_null_iter().enumerate() {
        let j = t as usize - lo;
        eligible[j] = speed.get(k).is_some() && bearing.get(k).is_some();
        fits[j] = eligible[j] || speed.get(k) == Some(0.);
    }
    let proposed = blocks(string(r, "id", sid)?, lo, eligible, 1996..2019);
    let mut hidden = vec![false; n];
    let (mut a, mut b) = (vec![], vec![]);
    let (mut next, mut available) = (0, 0);
    for gap in proposed {
        let left = gap.start - lo - 1;
        available += fits[next..left].iter().filter(|v| **v).count();
        next = left;
        if available < LIMIT {
            continue;
        }
        next = gap.end - lo;
        hidden[gap.start - lo..next].fill(true);
        a.push(gap.start as i32);
        b.push(gap.end as i32);
    }
    let take = BooleanChunked::from_iter_values(
        "held".into(),
        ticks.into_no_null_iter().map(|t| hidden[t as usize - lo]),
    );
    let mut key = src.filter(&take)?;
    key.with_column(Column::new("sid".into(), vec![sid as i32; key.height()]))?;
    save(format!("{group}/key/{sid}.parquet"), key)?;
    save(format!("masked/{sid}.parquet"), src.filter(&!take)?)?;
    save(
        format!("blocks/{sid}.parquet"),
        df!("sid"=>vec![sid as i32;a.len()],"cohort"=>vec![group;a.len()],"a"=>a,"b"=>b)?,
    )
}

fn split(r: &DataFrame) -> Result<()> {
    for dir in ["select/key", "check/key", "blocks", "masked"] {
        fs::create_dir_all(dir)?;
    }
    for ak in [false, true] {
        let mut roster = vec![];
        for sid in 0..r.height() {
            if r.column("s_first")?.i32()?.get(sid).is_some()
                && (string(r, "state", sid)? == "AK") == ak
            {
                let id = string(r, "id", sid)?;
                roster.push((Sha256::digest(format!("sntl-hybrid-v1/{id}")), sid));
            }
        }
        ensure!(roster.len() == if ak { 12 } else { 65 });
        roster.sort_unstable();
        let split = roster.len() * 2 / 3;
        roster
            .par_iter()
            .enumerate()
            .try_for_each(|(i, &(_, sid))| {
                schedule(r, sid, if i < split { "select" } else { "check" })
            })?;
    }
    Ok(())
}

pub(super) fn run(r: &DataFrame, mode: &str) -> Result<()> {
    match mode {
        "hybrid-mask" => split(r),
        "hybrid-predict" => forecasts(r),
        _ => anyhow::bail!("unknown stage"),
    }
}

type Model = [[Wind; 4]; 48];

fn bin(t: usize) -> usize {
    let epoch = NaiveDate::from_ymd_opt(1980, 1, 1).unwrap();
    (epoch + Days::new((t / 24) as u64)).month0() as usize * 4 + t % 24 / 6
}

fn fit(site: &Site, indices: &[usize], bins: &[usize]) -> Model {
    let mut all = Fit::default();
    let mut part = [Fit::default(); 48];
    for &i in indices {
        let y = site.obs[i].wind().expect("visible vector");
        all.push(site.grid[i], y);
        part[bins[i]].push(site.grid[i], y);
    }
    let prior = all.solve([Wind::default(); 4], 72.);
    part.map(|b| b.solve(prior, 168.))
}

fn local(g: Wind, coef: &[Wind; 4]) -> Wind {
    g.features()
        .into_iter()
        .zip(coef)
        .fold(g, |p, (a, b)| p.add(a, *b))
}

fn mix(local: Wind, other: Wind, hours: usize) -> Wind {
    if hours == 0 {
        return other;
    }
    let w = 72. / (72. + hours as f64);
    Wind::default().add(1. - w, local).add(w, other)
}

fn hard_rules(width: usize, position: usize) -> (bool, bool) {
    (width <= 24, (position + 1).min(width - position) <= 12)
}

#[derive(Default)]
struct Rows {
    t: Vec<i32>,
    width: Vec<i32>,
    hours: Vec<i32>,
    oldest: Vec<Option<i32>>,
    donors: Vec<i32>,
    values: [Vec<f64>; 10],
}
impl Rows {
    fn save(self, sid: usize) -> Result<()> {
        let mut df = df!("sid"=>vec![sid as i32;self.t.len()],"t"=>self.t,"width"=>self.width,
                       "hours"=>self.hours,"oldest"=>self.oldest,"donors"=>self.donors)?;
        for (j, x) in self.values.into_iter().enumerate() {
            let name = format!(
                "{}{}",
                if j % 2 == 0 { "s" } else { "d" },
                [2, 4, 5, 6, 7][j / 2]
            );
            df.with_column(Column::new(name.into(), x))?;
        }
        super::save(format!("pred/{sid}.parquet"), df)
    }
}

fn predict(site: &Site, sites: &[Site]) -> Result<()> {
    ensure!(site.local.is_empty());
    let peers = site.neighbors(sites);
    ensure!(
        peers
            .iter()
            .all(|(p, _)| p.sid != site.sid && p.local.is_empty())
    );
    let valid = site
        .obs
        .iter()
        .enumerate()
        .filter_map(|(i, x)| x.wind().map(|_| i))
        .collect::<Vec<_>>();
    let bins = (site.lo..site.lo + site.obs.len())
        .map(bin)
        .collect::<Vec<_>>();
    let df = read(format!("blocks/{}.parquet", site.sid))?;
    let mut rows = Rows::default();
    for k in 0..df.height() {
        let a = integer(&df, "a", k)? as usize - site.lo;
        let b = integer(&df, "b", k)? as usize - site.lo;
        ensure!(
            a > 0
                && b < site.obs.len()
                && site.obs[a - 1].wind().is_some()
                && site.obs[b].wind().is_some()
        );
        ensure!(site.obs[a..b].iter().all(|x| x.qs == 0 && x.qd == 0));
        // The two immediate endpoints are shared by all history tiers, outside all fits.
        let stop = valid.partition_point(|&i| i < a - 1);
        ensure!(stop >= LIMIT);
        let span = a - 1..=b;
        let remote = span
            .clone()
            .map(|i| regional(site.grid[i], site.lo + i, &peers, false))
            .collect::<Vec<_>>();
        for h in HISTORY {
            let indices = &valid[stop - h..stop];
            let oldest = indices.first().map(|i| (site.lo + i) as i32);
            let coef = fit(site, indices, &bins);
            let bg = |j: usize| local(site.grid[j], &coef[bins[j]]);
            let combined = |j: usize| mix(bg(j), remote[j - (a - 1)].0, h);
            for i in a..b {
                // Restrict endpoint reads to the exact anchors even if the grid has calm hours.
                let corrected = |background: &dyn Fn(usize) -> Wind| {
                    bridge(i, site.obs.len(), background(i), |j| {
                        if j == a - 1 || j == b {
                            site.obs[j].wind().map(|y| y.add(-1., background(j)))
                        } else {
                            None
                        }
                    })
                };
                let n2 = corrected(&bg);
                let (n4, donors) = remote[i - (a - 1)];
                let (short, edge) = hard_rules(b - a, i - a);
                let candidates = [
                    n2,
                    n4,
                    if short { n2 } else { n4 },
                    if edge { n2 } else { n4 },
                    corrected(&combined),
                ];
                rows.t.push((site.lo + i) as i32);
                rows.width.push((b - a) as i32);
                rows.hours.push(h as i32);
                rows.oldest.push(oldest);
                rows.donors.push(donors);
                let reference = site.reference(i);
                for (j, w) in candidates.into_iter().enumerate() {
                    let (s, d) = w.output(reference);
                    ensure!((0.0..=65.).contains(&s) && (0.0..360.).contains(&d));
                    rows.values[2 * j].push(s);
                    rows.values[2 * j + 1].push(d);
                }
            }
        }
    }
    rows.save(site.sid)
}

fn forecasts(r: &DataFrame) -> Result<()> {
    fs::create_dir("pred")?;
    let ids = r
        .column("s_first")?
        .i32()?
        .iter()
        .enumerate()
        .filter_map(|(i, s)| s.map(|_| i))
        .collect::<Vec<_>>();
    let sites = ids
        .par_iter()
        .map(|&sid| Site::load(r, sid, false))
        .collect::<Result<Vec<_>>>()?;
    ensure!(sites.len() == 77);
    sites.par_iter().try_for_each(|s| predict(s, &sites))
}

#[cfg(test)]
mod experiment_tests {
    use super::*;
    #[test]
    fn switch_boundary() {
        for j in 0..24 {
            assert_eq!(hard_rules(24, j), (true, true));
        }
        assert_eq!(hard_rules(72, 11), (false, true));
        assert_eq!(hard_rules(72, 12), (false, false));
        assert_eq!(hard_rules(72, 59), (false, false));
        assert_eq!(hard_rules(72, 60), (false, true));
    }
    #[test]
    fn north_crossing() {
        let a = Wind::polar(1., 359.);
        let b = Wind::polar(3., 1.);
        assert_eq!(mix(a, b, 0).s, 3.);
        let w = mix(a, b, 72);
        assert_eq!(w.s, 2.);
        assert!(w.dir() < 1.);
    }
    #[test]
    fn calendar_bins() {
        assert_eq!(bin(jan(2000) + 59 * 24 + 23), 7);
        assert_eq!(bin(jan(2000) + 60 * 24), 8);
        assert_eq!(bin(jan(2019) - 1), 47);
        assert_eq!(bin(jan(2019)), 0);
    }
}

#[test]
fn restricted_fit_matches_frozen_regression() {
    let lo = jan(2000) + 59 * 24 - 48;
    let mut site = Site {
        sid: 0,
        lo,
        west: 8,
        lat: 0.,
        lon: 0.,
        z: 0.,
        speed: Some(lo..lo + 144),
        direction: Some(lo..lo + 144),
        grid: (0..144)
            .map(|i| Wind::polar((i % 11) as f64, i as f64 * 7.))
            .collect(),
        obs: (0..144)
            .map(|i| {
                if (22..94).contains(&i) {
                    Obs {
                        s: (i % 9) as f64,
                        d: i as f64 * 3.,
                        qs: 3,
                        qd: 3,
                    }
                } else {
                    Obs {
                        s: NAN,
                        d: NAN,
                        qs: 0,
                        qd: 0,
                    }
                }
            })
            .collect(),
        local: vec![],
    };
    site.calibrate();
    let bins = (lo..lo + 144).map(bin).collect::<Vec<_>>();
    let model = fit(&site, &(22..94).collect::<Vec<_>>(), &bins);
    for (i, g) in site.grid.iter().enumerate() {
        let predicted = local(*g, &model[bins[i]]);
        let control = site.local[i];
        assert_eq!(
            (predicted.s, predicted.u, predicted.v),
            (control.s, control.u, control.v)
        );
    }
}
