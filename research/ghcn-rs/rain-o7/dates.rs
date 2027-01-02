// Count wet dates and starts of wet spells within complete test blocks.
// Both days must have full original support to judge a transition.
#[derive(Default)]
struct Dates {
    wet: i32,
    estimated: i32,
    false_wet: i32,
    transitions: i32,
    starts: i32,
    predicted_starts: i32,
    false_start: i32,
}
fn wet(hours: &[f64]) -> Option<bool> {
    hours
        .iter()
        .all(|x| x.is_finite())
        .then(|| hours.iter().sum::<f64>() >= 0.1 - 1e-12)
}
impl Dates {
    fn record(&mut self, day: usize, y: &[f64], p: &[f64]) {
        let k = day * 24;
        let Some(real) = wet(&y[k..k + 24]) else {
            return;
        };
        let est = wet(&p[k..k + 24]).unwrap();
        self.wet += i32::from(real);
        self.estimated += i32::from(est);
        self.false_wet += i32::from(est && !real);
        if k == 0 {
            return;
        }
        let Some(previous) = wet(&y[k - 24..k]) else {
            return;
        };
        let start = !previous && real;
        let fitted = !wet(&p[k - 24..k]).unwrap() && est;
        self.transitions += 1;
        self.starts += i32::from(start);
        self.predicted_starts += i32::from(fitted);
        self.false_start += i32::from(fitted && !start);
    }
}
#[test]
fn leap_and_boundary() {
    // Feb 28, 29, Mar 1. A missing Feb 28 hour removes the first transition.
    let mut y = [0.; 72];
    y[0] = f64::NAN;
    y[48] = 0.1;
    let mut p = [0.; 72];
    p[24] = 0.1;
    p[48] = 0.1;
    let mut r = Dates::default();
    for d in 0..3 {
        r.record(d, &y, &p)
    }
    assert_eq!(
        (r.transitions, r.starts, r.predicted_starts, r.false_wet),
        (1, 1, 0, 1)
    );
}
