// Paired station resampling. A positive difference favors Bounds.
use std::{
    collections::BTreeMap,
    io::{self, BufRead},
};
type Row = [f64; 5]; // count, comparator absolute errors, Bounds errors, comparator EI absolute error, Bounds EI absolute error
fn index(seed: &mut u64, n: usize) -> usize {
    *seed = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    (((*seed as u128) * (n as u128)) >> 64) as usize
}
fn main() {
    let mut panels = BTreeMap::<String, Vec<Row>>::new();
    for row in io::stdin().lock().lines().skip(1) {
        let line = row.unwrap();
        let fields: Vec<_> = line.split(',').collect();
        let a = std::array::from_fn(|j| fields[5 + j].parse::<f64>().unwrap());
        panels.entry(fields[..4].join(",")).or_default().push(a);
    }
    println!(
        "pop,sample,band,model,sites,n,metric,reference,hourly,gain,lo,hi,equal_reference,equal_hourly,equal_gain,equal_lo,equal_hi,wins,ties"
    );
    for (key, rows) in panels {
        let n = rows.len();
        let total = rows.iter().map(|r| r[0]).sum::<f64>();
        for (metric, k) in [("i_mae", 1), ("ei_mae", 3)] {
            let mut seed = 20261230;
            let mut draws = vec![];
            let mut equal = vec![];
            for _ in 0..2000 {
                let (mut count, mut error, mut macro_error) = (0., 0., 0.);
                for _ in 0..n {
                    let r = rows[index(&mut seed, n)];
                    count += r[0];
                    error += r[k] - r[k + 1];
                    macro_error += (r[k] - r[k + 1]) / r[0];
                }
                draws.push(error / count);
                equal.push(macro_error / n as f64);
            }
            draws.sort_by(f64::total_cmp);
            equal.sort_by(f64::total_cmp);
            let avg = |j: usize| rows.iter().map(|r| r[j]).sum::<f64>() / total;
            let station = |j: usize| rows.iter().map(|r| r[j] / r[0]).sum::<f64>() / n as f64;
            let wins = rows
                .iter()
                .filter(|r| (r[k] - r[k + 1]) / r[0] > 1e-10)
                .count();
            let ties = rows
                .iter()
                .filter(|r| (r[k] - r[k + 1]).abs() / r[0] <= 1e-10)
                .count();
            let (a, b, c, d) = (avg(k), avg(k + 1), station(k), station(k + 1));
            println!(
                "{key},{n},{total},{metric},{a:.6},{b:.6},{:.6},{:.6},{:.6},{c:.6},{d:.6},{:.6},{:.6},{:.6},{wins},{ties}",
                a - b,
                draws[49],
                draws[1949],
                c - d,
                equal[49],
                equal[1949]
            );
        }
    }
}
