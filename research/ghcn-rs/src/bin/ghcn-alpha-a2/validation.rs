//! A7 additions to the A6 transfer study. No test observations are read here.
use super::*;
use std::fmt::Write;

pub(crate) fn factors() -> Result<()> {
    let grid = std::fs::read("kg.bin")?;
    ensure!(grid.len() == 4320 * 2160);
    let published = crate::climate::factors()?;
    let mut rows = String::from("station,class,factor\n");
    for row in csv::Reader::from_path("sites.csv")?.records() {
        let r = row?;
        let class = crate::climate::CODES
            [grid[crate::climate::pixel(r[3].parse()?, r[4].parse()?)?] as usize];
        let f = published
            .get(class)
            .map(|p| p.1.to_string())
            .unwrap_or_default();
        writeln!(rows, "{},{class},{f}", &r[0])?;
    }
    std::fs::write("factors.csv", rows)?;
    Ok(())
}
pub(super) fn illustrative(id: &str, month: usize) -> bool {
    matches!(id, "US03047" | "US03055" | "US63831" | "US04237") && month.is_multiple_of(3)
}
pub(super) fn scenario(
    site: usize,
    id: &str,
    month: usize,
    knots: &Knots,
    model: &str,
    models: &depth::Models,
    cal: &[Calibration; 4],
) -> String {
    let mut text = String::new();
    let probs: [f64; 512] = std::array::from_fn(|j| (j as f64 + 0.5) / 512.);
    for mm in [5, 10, 25, 50, 75, 100, 125, 150] {
        let d = 100 * mm;
        let (lo, hi, t) = curve::bracket(d);
        let (a, b) = (&knots[lo], &knots[hi]);
        let base = curve::summarize(a, b, a, b, t, center(models, knots, d), probs);
        let q = at_probs((site, 0, month as i32 + 1, 0), d, cal, base, probs)[5].q;
        assert!(q.windows(2).all(|w| w[0] <= w[1] + f64::EPSILON) && q[0] >= LOW && q[511] <= 1.);
        writeln!(
            text,
            "{model}|{id}|{}|{mm}|{}",
            month + 1,
            q.map(|v| format!("{v:.7}")).join(",")
        )
        .unwrap();
    }
    text
}
pub(super) fn support(
    id: &str,
    m: usize,
    local: &[(&Local, f64)],
    queries: &[(Key, i32)],
) -> String {
    let mut text = String::new();
    let counts = KNOTS.map(|k| {
        local
            .iter()
            .filter(|(l, _)| weight(l.depth, k) > 0.)
            .count()
    });
    let gauge = local.iter().filter(|(l, _)| l.cumulative.is_some()).count();
    let sparse = local.iter().filter(|(l, _)| l.sparse).count();
    let mut days = [0; 3];
    for &(_, d) in queries {
        let (a, b, _) = curve::bracket(d);
        days[usize::from(counts[a] > 0) + usize::from(counts[b] > 0)] += 1;
    }
    writeln!(
        text,
        "{id},{},{},{gauge},{sparse},{},{},{},{},{}",
        m + 1,
        local.len(),
        counts.iter().filter(|&&n| n == 0).count(),
        days[0],
        days[1],
        days[2],
        counts.map(|n| n.to_string()).join(",")
    )
    .unwrap();
    text
}
