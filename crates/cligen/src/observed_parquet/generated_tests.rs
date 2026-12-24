use super::*;
#[test]
fn daily_tdew_binary64_endpoints() {
    let cap = 100f64.to_bits();
    for (a, b, d, expected, exceeded) in [
        (0., 10., 0., [4632188743494810321, cap], [false, false]),
        (0., 10., 5., [4634696250915688066, cap], [true, false]),
        (0., 10., 11., [cap, cap], [true, true]),
        (5., 5., 5., [cap, cap], [false, false]),
        (
            -20.,
            -5.,
            -25.,
            [4626019269880816214, 4634210075105474319],
            [false, false],
        ),
    ] {
        let (Pair::RhPct { min, max }, counts) = generated_rh(a, b, d).unwrap() else {
            panic!()
        };
        assert_eq!([min.to_bits(), max.to_bits()], expected);
        assert_eq!(counts, exceeded);
    }
    for (a, b, d) in [
        (10., 0., 5.),
        (0., 1., f64::NAN),
        (0., f64::INFINITY, 1.),
        (-237.3, 0., 0.),
        (0., 5., -240.),
    ] {
        assert!(generated_rh(a, b, d).is_err());
    }
}
