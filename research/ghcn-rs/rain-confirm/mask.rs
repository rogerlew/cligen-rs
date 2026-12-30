fn mode(hr: usize, phase: u32) -> i32 {
    let d = date(hr);
    let k = (d.year() as u32 * 12 + d.month0() + phase) % 5;
    if k == 0 {
        return 30;
    }
    if k == 4 || !(d.day0() + phase).is_multiple_of(3) {
        return 0;
    }
    let n = [1, 6, 12][k as usize - 1];
    let start = (hr / 24 / 3 + phase as usize) % (25 - n);
    if (start..start + n).contains(&(hr % 24)) {
        n as i32
    } else {
        0
    }
}
#[test]
fn blocks() {
    assert_eq!(date(368184).year(), 2022);
    let leap = NaiveDate::from_ymd_opt(2000, 2, 29).unwrap();
    let first = (leap - NaiveDate::from_ymd_opt(1980, 1, 1).unwrap()).num_days() as usize * 24;
    let mut counts = [0; 31];
    for phase in 0..120 {
        let g: Vec<_> = (first..first + 24)
            .map(|hr| mode(hr, phase))
            .filter(|&g| g != 0)
            .collect();
        let n = g.first().copied().unwrap_or(0) as usize;
        assert_eq!(g.len(), n.min(24));
        counts[n] += 1;
    }
    for n in [0, 1, 6, 12, 30] {
        assert!(counts[n] > 0);
    }
}
