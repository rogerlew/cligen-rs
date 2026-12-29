use crate::storm::*;
#[test]
fn examples_and_sustained() {
    let all = cases();
    let ex = &all[SWEEP..];
    let mut first = vec![0; HOURS];
    first[23..25].fill(10 * MM);
    for (t, (p30, p60)) in ex.iter().zip([(5, 10), (10, 10), (20, 20)]) {
        let x = t.series();
        assert_eq!(hourly(&x), first);
        assert_eq!(rolling(&x, 30, 1).depth, p30 * MM);
        assert_eq!(rolling(&x, 60, 1).depth, p60 * MM);
        assert_eq!(limits(&first), (10 * MM, 40 * MM));
    }
    let sustained = ex[3].series();
    assert_eq!(
        rolling(&sustained, 30, 1),
        Peak {
            depth: TOTAL / 12,
            start: START
        }
    );
    assert_eq!(rolling(&sustained, 60, 1).depth, TOTAL / 6);
    let one = all
        .iter()
        .find(|t| t.name == "uniform" && t.width == 60 && t.phase == 0)
        .unwrap()
        .series();
    assert_eq!(hourly(&one)[23], TOTAL);
    assert_eq!(limits(&hourly(&one)), (TOTAL, 2 * TOTAL));
}
#[test]
fn missing_trace_and_dry_margins() {
    let mut x = vec![Some(0); 24 * 60];
    assert_eq!(support(&x, false), Support::Dry);
    x[360] = Some(1);
    x[720] = Some(1);
    assert_eq!(support(&x, false), Support::Complete);
    assert_eq!(support(&x, true), Support::Trace);
    assert_eq!(support(&x[1..], false), Support::Left);
    assert_eq!(support(&x[..1080], false), Support::Right);
    assert_eq!(support(&x[..1081], false), Support::Complete);
    x[480..540].fill(None);
    assert_eq!(support(&x, false), Support::Missing);
    x[480..540].fill(Some(0));
    x[720] = Some(0);
    x[721] = Some(1);
    assert_eq!(support(&x, false), Support::Multiple);
}
#[test]
fn midnight_and_damage() {
    use chrono::{Duration, NaiveDate};
    let start = NaiveDate::from_ymd_opt(2020, 2, 28)
        .unwrap()
        .and_hms_opt(0, 0, 0)
        .unwrap();
    let x = cases()[SWEEP + 2].series();
    let h = hourly(&x);
    let mut y = cumulative(&x);
    assert_eq!(y[288], 10 * MM);
    assert_eq!(y[289], 0);
    assert_eq!(y[291], 10 * MM);
    let leap = start + Duration::minutes(1440);
    assert_eq!(leap.to_string(), "2020-02-29 00:00:00");
    assert_eq!(
        (start + Duration::minutes(x.len() as i64)).to_string(),
        "2020-03-01 00:00:00"
    );
    check_export(&x, &h, &y).unwrap();
    y[290] += 1; // preserve hourly totals while corrupting a pair of increments
    assert!(check_export(&x, &h, &y).is_err());
    y[290] -= 1;
    y[289] = 1;
    assert!(check_export(&x, &h, &y).is_err());
    assert!(check_export(&x, &h, &y[..577]).is_err());
}
#[test]
fn brute_force_windows() {
    for t in cases().iter().step_by(101) {
        let x = t.series();
        for width in [30, 60] {
            for stride in [1, 5] {
                let p = rolling(&x, width, stride);
                let values: Vec<i32> = x
                    .windows(width)
                    .step_by(stride)
                    .map(|w| w.iter().sum())
                    .collect();
                assert_eq!(p.depth, *values.iter().max().unwrap());
                assert_eq!(
                    p.start,
                    values.iter().position(|v| *v == p.depth).unwrap() * stride
                );
            }
        }
    }
}
