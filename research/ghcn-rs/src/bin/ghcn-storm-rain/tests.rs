use super::*;
fn storm(start: i32, depth: &[i32]) -> Storm {
    let mut h = vec![0; 6];
    h.extend_from_slice(depth);
    h.extend([0; 6]);
    Storm::new(0, 12345, start, h)
}

#[test]
fn buffer_applies_to_every_gauge_and_boundaries() {
    let site = |code: &str, lat: f64| Site {
        name: "test".into(),
        state: code.into(),
        lat,
        lon: 0.,
        n: 1,
    };
    let sites = [
        site("A", 40.),
        site("A", 48.),
        site("B", 49.),
        site("C", 44.),
    ];
    assert_eq!(eligibility(&sites)[0], [false, false, false, true]);
    let a = storm(0, &[10]);
    assert!(a.compatible(&storm(181, &[10])));
    assert!(!storm(180, &[10]).compatible(&a));
}
#[test]
fn peak_mapping_and_single_flanks() {
    let q = storm(0, &[10, 0, 30, 30, 0, 10]);
    let d = storm(1000, &[1]);
    for i in 0..4 {
        assert_eq!(q.donor_hour(i, &d), 6);
    }
    assert_eq!(d.donor_hour(0, &q), 8);
    assert_eq!(
        (0..4).map(|i| q.donor_hour(i, &q)).collect::<Vec<_>>(),
        q.wet
    );
}
#[test]
fn boundary_pulse_and_uniform() {
    // The midpoint of these hours is midnight UTC entering 2020-02-29.
    let leap = (365 + 31 + 28) * 24;
    let q = storm(leap - 7, &[1000, 1000]);
    let mut obs = vec![0; 168];
    obs[83] = 1000;
    obs[84] = 1000;
    let mut one = vec![0; 168];
    let mut many = one.clone();
    reconstruct(&q, &q, &obs, width(&q, &obs), &mut one, &mut many);
    assert_eq!(one, many);
    assert_eq!(summary(&many), [2000 * SCALE, 2000 * SCALE, 395, 10]);
    assert_eq!(summary(&uniform(&q)), [500 * SCALE, 1000 * SCALE, 360, 120]);
    assert!(valid(&q, &one));
    one[10] = 1;
    assert!(!valid(&q, &one));
}
#[test]
fn allocations_and_minute_scan() {
    let q = storm(0, &[1, 8960, 0, 200, 7]);
    let d = storm(1000, &[13, 45, 8000]);
    let mut obs = vec![0; d.h.len() * 12];
    for (k, &h) in d.h.iter().enumerate() {
        for j in 0..h {
            obs[k * 12 + (mix(j as u64) % 12) as usize] += 1;
        }
    }
    let mut single = uniform(&q);
    let mut multi = single.clone();
    for b in 1..=12 {
        reconstruct(&q, &d, &obs, b, &mut single, &mut multi);
        for v in [&single, &multi] {
            assert!(valid(&q, v));
            let minute: Vec<_> = v.iter().flat_map(|x| [*x; 5]).collect();
            let [a, c, t, w] = summary(v);
            let sums: Vec<i32> = minute.windows(30).map(|x| x.iter().sum()).collect();
            assert_eq!(sums.iter().max(), Some(&(5 * a)));
            assert_eq!(sums.iter().position(|&x| x == 5 * a), Some(t as usize));
            assert_eq!(
                minute.windows(60).map(|x| x.iter().sum::<i32>()).max(),
                Some(5 * c)
            );
            assert_eq!(minute.iter().filter(|&&x| x > 0).count(), w as usize);
        }
    }
}
#[test]
fn crps_pairwise() {
    for xs in [vec![1, 1, 5, 10, 30], vec![100; N]] {
        let n = xs.len() as f64;
        let y = 4i32;
        let ae = xs.iter().map(|x| (x - y).abs()).sum::<i32>() as f64 / n;
        let pair = xs
            .iter()
            .flat_map(|x| xs.iter().map(move |y| (x - y).abs()))
            .sum::<i32>();
        assert!((score::crps(&xs, y) - (ae - 0.5 * f64::from(pair) / n.powi(2))).abs() < 1e-12);
    }
}
#[test]
fn resampling_multiplicity() {
    let sums = score::combine(&[2, 1, 5], &[[2., 1., 1., 1.], [8., 8., 8., 4.], [0.; 4]]);
    assert_eq!(sums, [[6., 4., 4.], [12., 10., 10.]]);
}
#[test]
fn distinct_member_streams() {
    let s = storm(0, &[1]);
    let mut ids = [false; K];
    for i in 0..N {
        ids[draw(s.key, i)] = true;
    }
    assert!(ids.iter().filter(|&&x| x).count() > 55);
    assert_ne!(
        (0..N).map(|i| draw(s.key, i)).collect::<Vec<_>>(),
        (0..N).map(|i| draw(s.key + 1, i)).collect::<Vec<_>>()
    );
}
