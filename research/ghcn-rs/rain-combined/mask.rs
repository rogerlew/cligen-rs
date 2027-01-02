// One start per six days with fixed calendar geometry, independent of station weather.
fn schedule(len: usize, phase: usize) -> Vec<i32> {
    let mut gaps = vec![0; len];
    for (seq, d) in (phase % 6..len / 24 - 1).step_by(6).enumerate() {
        let k = (phase / 6 + seq) % 6;
        let n = [1, 6, 12, 6, 12, 24][k];
        let shift = phase + seq / 6;
        let start = d * 24
            + if k == 3 || k == 4 {
                23 - shift % (n - 1)
            } else {
                shift % (25 - n)
            };
        gaps[start..start + n].fill(n as i32);
    }
    gaps
}
#[test]
fn cycle() {
    for phase in 0..256 {
        let m = schedule(37 * 24, phase);
        let mut counts = [0; 6];
        let mut i = 0;
        while i < m.len() {
            let n = m[i] as usize;
            if n == 0 {
                i += 1;
                continue;
            }
            assert!(m[i..i + n].iter().all(|&g| g == n as i32));
            let pos = match (n, i % 24 + n > 24) {
                (1, false) => 0,
                (6, false) => 1,
                (12, false) => 2,
                (6, true) => 3,
                (12, true) => 4,
                (24, false) => 5,
                _ => unreachable!(),
            };
            counts[pos] += 1;
            i += n;
        }
        assert_eq!(counts, [1; 6]);
    }
}
