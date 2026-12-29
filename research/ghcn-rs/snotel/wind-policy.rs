//! Apply the two replicated N7 cases to a completed N2/N4 fill.
//! Read only original observations, even after filling an earlier gap.
use super::*;

pub(crate) fn apply(
    site: &Site,
    peers: Peers<'_>,
    speed: &mut [Option<f64>],
    bearing: &mut [Option<f64>],
) -> Result<Vec<Option<i32>>> {
    let mut prior = vec![None; site.obs.len()];
    let (Some(s), Some(d)) = (&site.speed, &site.direction) else {
        return Ok(prior);
    };
    let stop = s.end - site.lo;
    let mut i = s.start - site.lo;
    let mut seen = Vec::with_capacity(8);
    // At eight usable vectors every later left anchor has at least seven predecessors.
    while i < stop && seen.len() < 8 {
        if site.obs[i].qs > 0 {
            if site.obs[i].wind().is_some() {
                seen.push(i);
            }
            i += 1;
            continue;
        }
        let a = i;
        while i < stop && site.obs[i].qs == 0 {
            i += 1;
        }
        let b = i;
        let Some((&left, history)) = seen.split_last() else {
            continue;
        };
        if !matches!(history.len(), 0 | 6)
            || left + 1 != a
            || b == stop
            || site.obs[b].wind().is_none()
            || site.lo + a < d.start
            || site.lo + b > d.end
            || site.obs[a..b].iter().any(|x| x.qd > 0)
        {
            continue;
        }

        let bins = (site.lo..site.lo + left).map(bin).collect::<Vec<_>>();
        let coef = fit(site, history, &bins);
        let background = |j: usize| {
            let g = site.grid[j];
            let t = site.lo + j;
            mix(
                local(g, &coef[bin(t)]),
                regional(g, t, peers, false).0,
                history.len(),
            )
        };
        let residual = |j: usize| site.obs[j].wind().unwrap().add(-1., background(j));
        let (start, end) = (residual(left), residual(b));
        for j in a..b {
            let w = bridge(j, site.obs.len(), background(j), |k| {
                if k == left {
                    Some(start)
                } else if k == b {
                    Some(end)
                } else {
                    None
                }
            });
            let (v, angle) = w.output(site.reference(j));
            ensure!((0.0..=65.).contains(&v) && (0.0..360.).contains(&angle));
            speed[j] = Some(v);
            bearing[j] = (v > 0.).then_some(angle);
            prior[j] = Some(history.len() as i32);
        }
    }
    Ok(prior)
}

#[cfg(test)]
mod tests {
    use super::*;

    const MISSING: Obs = Obs {
        s: NAN,
        d: NAN,
        qs: 0,
        qd: 0,
    };
    const CALM: Obs = Obs {
        s: 0.,
        qs: 3,
        ..MISSING
    };

    fn station(h: usize, width: usize) -> Site {
        let n = h + width + 3;
        let lo = jan(2000) + 60 * 24 - 12;
        let mut obs = vec![
            Obs {
                s: 2.,
                d: 350.,
                qs: 3,
                qd: 3
            };
            n
        ];
        obs[h + 1..=h + width].fill(MISSING);
        Site {
            sid: 0,
            lo,
            west: 8,
            lat: 45.,
            lon: -115.,
            z: 2000.,
            speed: Some(lo..lo + n),
            direction: Some(lo..lo + n),
            grid: (0..n).map(|i| Wind::polar(3., (i * 20) as f64)).collect(),
            obs,
            local: vec![],
        }
    }

    fn routes(s: &Site) -> Vec<Option<i32>> {
        let n = s.obs.len();
        let mut v = vec![Some(5.); n];
        let mut d = vec![Some(90.); n];
        let prior = apply(s, &[], &mut v, &mut d).unwrap();
        for i in 0..n {
            if prior[i].is_none() {
                assert_eq!((v[i], d[i]), (Some(5.), Some(90.)));
            }
        }
        prior
    }

    #[test]
    fn exact_levels_and_whole_gaps() {
        for h in 0..=24 {
            let mut s = station(h, 3);
            let mut expected = vec![None; s.obs.len()];
            if matches!(h, 0 | 6) {
                expected[h + 1..=h + 3].fill(Some(h as i32));
            }
            assert_eq!(routes(&s), expected);
            s.obs[h + 2] = Obs {
                d: 360.,
                qd: 3,
                ..MISSING
            };
            assert!(routes(&s).iter().all(Option::is_none));
        }
    }

    #[test]
    fn require_support_and_immediate_vectors() {
        for j in [6, 8] {
            let mut s = station(6, 1);
            s.obs[j] = Obs {
                s: 2.,
                qs: 3,
                ..MISSING
            };
            assert_eq!(routes(&s)[7], None);
            s.obs[j] = CALM;
            assert_eq!(routes(&s)[7], Some(6));
            s.direction = Some(s.lo..s.lo + 7);
            assert_eq!(routes(&s)[7], None);
            s.direction = Some(s.lo + 8..s.lo + s.obs.len());
            assert_eq!(routes(&s)[7], None);
            s.speed = None;
            assert_eq!(routes(&s)[7], None);
            s.direction = None;
            assert_eq!(routes(&s)[7], None);
        }
    }

    #[test]
    fn count_only_observed_vectors_and_leave_calm_undefined() {
        let mut s = station(8, 1);
        s.obs[0] = CALM;
        s.obs[1] = MISSING;
        s.obs[3] = Obs {
            s: 2.,
            qs: 3,
            ..MISSING
        };
        s.obs[2] = CALM;
        s.grid.fill(Wind::default());
        let mut v = vec![Some(5.); s.obs.len()];
        let mut d = vec![Some(90.); s.obs.len()];
        let h = apply(&s, &[], &mut v, &mut d).unwrap();
        assert_eq!((h[1], v[1], d[1]), (Some(0), Some(0.), None));
        assert_eq!(h[9], Some(6));
    }

    #[test]
    fn reproduce_restricted_fit_and_peer_bridge_across_leap_day() {
        let mut s = station(6, 72);
        let mut donor = station(6, 72);
        donor.sid = 1;
        donor.lat += 0.1;
        donor.obs.fill(Obs {
            s: 6.,
            d: 80.,
            qs: 3,
            qd: 3,
        });
        let donors = [donor];
        let peers = s.neighbors(&donors);
        assert_eq!(peers.len(), 1);
        let mut limited = station(6, 72);
        limited.obs[6..].fill(MISSING);
        limited.calibrate();
        let bg = |i: usize| {
            mix(
                limited.local[i],
                regional(limited.grid[i], limited.lo + i, &peers, false).0,
                6,
            )
        };
        for later in [1., 50.] {
            s.obs[80].s = later;
            s.calibrate();
            let mut v = vec![None; 81];
            let mut d = vec![None; 81];
            let h = apply(&s, &peers, &mut v, &mut d).unwrap();
            for j in 7..79 {
                let w = bridge(j, 81, bg(j), |k| s.obs[k].wind().map(|x| x.add(-1., bg(k))));
                let (speed, angle) = w.output(s.reference(j));
                assert_eq!(
                    (h[j], v[j], d[j]),
                    (Some(6), Some(speed), (speed > 0.).then_some(angle))
                );
            }
        }
    }
}
