use super::*;
use crate::observed_parquet::Pair;
use chrono::NaiveDate;

fn day() -> Weather {
    Weather {
        date: NaiveDate::from_ymd_opt(2019, 1, 4).unwrap(),
        observed: true,
        precip: 0.,
        tmin: 0.,
        tmax: 9.5,
        tdew: 1.,
        solar: None,
        wind: None,
        humidity: Pair::RhPct { min: 10., max: 90. },
        storm: [0.; 3],
    }
}

const TIED: [f64; 24] = [
    6., 5., 4., 2., 1., 0., 0., 2., 4., 6., 7., 9., 10., 12., 12., 11., 10., 9., 8., 8., 7., 6.,
    6., 6.,
];

#[test]
fn isolated_day_and_extreme_inputs() {
    let air = reconstruct(&[targets(&day(), &TIED).unwrap()]).unwrap();
    let reference=include_bytes!("../../../../docs/work-packages/20261225-observed-hourly-contract/artifacts/inputs/isolated.f64le");
    for (&v, w) in air[0].iter().zip(reference.chunks_exact(8)) {
        assert!((v - f64::from_le_bytes(w.try_into().unwrap())).abs() <= 5e-12);
    }
    assert_eq!(air[0][5], 0.);
    assert!(air[0][6] > 0.);
    assert_eq!(air[0][13], 9.5);
    assert!(air[0][14] < 9.5);
    assert!(targets(&day(), &[1.; 24]).is_err());
    let mut x = TIED;
    x[1] = f64::MAX;
    x[2] = f64::MIN;
    assert!(targets(&day(), &x).is_err());
    let d = Weather {
        tmin: 3.,
        tmax: 3.,
        ..day()
    };
    let a = reconstruct(&[targets(&d, &TIED).unwrap()]).unwrap();
    assert_eq!(a, [[3.; 24]]);
}

#[test]
#[ignore = "manual 100-year synthetic time and memory probe"]
fn century_air() {
    let start = NaiveDate::from_ymd_opt(1901, 1, 1).unwrap();
    let n = (NaiveDate::from_ymd_opt(2001, 1, 1).unwrap() - start).num_days() as usize;
    let days: Vec<_> = (0..n)
        .map(|i| {
            let delta = (i % 13) as f64;
            Weather {
                date: start + chrono::Days::new(i as u64),
                tmin: delta - 5.,
                tmax: delta + 4.5,
                ..day()
            }
        })
        .collect();

    let now = std::time::Instant::now();
    let all: Vec<_> = days.iter().map(|d| targets(d, &TIED).unwrap()).collect();
    let air = reconstruct(&all).unwrap();
    eprintln!("{n} days, {} hours in {:?}", 24 * n, now.elapsed());
    for (d, x) in days.iter().zip(air) {
        assert_eq!((x[5], x[13]), (d.tmin, d.tmax));
        assert!(x.iter().all(|v| (d.tmin..=d.tmax).contains(v)));
    }
}
