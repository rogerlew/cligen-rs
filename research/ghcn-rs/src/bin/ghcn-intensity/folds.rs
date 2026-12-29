//! Estimate published class coefficients from concentration alone.
use anyhow::{Result, ensure};
use std::collections::BTreeMap;

#[derive(Clone)]
pub struct Row<'a> {
    pub id: &'a str,
    pub class: &'a str,
    pub tile: (i32, i32),
    pub x: [f64; 3],
    pub y: f64,
}
pub struct Estimate {
    pub baseline: f64,
    pub prediction: f64,
    pub train: usize,
    pub classes: usize,
}
// Positive ridge penalty makes the standardized system positive definite.
fn solve(mut a: [[f64; 4]; 3]) -> [f64; 3] {
    for i in 0..3 {
        let divisor = a[i][i];
        for v in &mut a[i] {
            *v /= divisor;
        }
        let pivot = a[i];
        for (j, row) in a.iter_mut().enumerate() {
            if i != j {
                let c = row[i];
                for (v, p) in row.iter_mut().zip(pivot) {
                    *v -= c * p;
                }
            }
        }
    }
    a.map(|r| r[3])
}
pub fn predict(rows: &[Row<'_>], test: &Row<'_>, by_class: bool) -> Result<Estimate> {
    let train: Vec<_> = rows
        .iter()
        .filter(|r| {
            if by_class {
                r.class != test.class
            } else {
                r.tile != test.tile
            }
        })
        .collect();
    let mut counts = BTreeMap::new();
    for row in &train {
        ensure!(row.id != test.id);
        *counts.entry(row.class).or_insert(0usize) += 1;
    }
    ensure!(counts.len() >= 2);
    let weight = |r: &Row| {
        if by_class {
            1. / (counts[r.class] * counts.len()) as f64
        } else {
            1. / train.len() as f64
        }
    };
    let mean = |f: &dyn Fn(&Row) -> f64| train.iter().map(|r| weight(r) * f(r)).sum::<f64>();
    let baseline = mean(&|r| r.y);
    let mu = [0, 1, 2].map(|i| mean(&|r| r.x[i]));
    let sd = [0, 1, 2].map(|i| mean(&|r| (r.x[i] - mu[i]).powi(2)).sqrt());
    let z = |r: &Row, i: usize| {
        if sd[i] < 1e-12 {
            0.
        } else {
            (r.x[i] - mu[i]) / sd[i]
        }
    };
    let system = [0, 1, 2].map(|i| {
        [0, 1, 2, 3].map(|j| {
            if j == 3 {
                mean(&|r| z(r, i) * (r.y - baseline))
            } else {
                mean(&|r| z(r, i) * z(r, j)) + if i == j { 0.1 } else { 0. }
            }
        })
    });
    let beta = solve(system);
    let prediction = baseline + (0..3).map(|j| beta[j] * z(test, j)).sum::<f64>();
    ensure!(prediction.is_finite());
    Ok(Estimate {
        baseline,
        prediction,
        train: train.len(),
        classes: counts.len(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn changing_held_labels_never_changes_estimate() {
        let mut rows: Vec<_> = ["A", "A", "B", "B", "C"]
            .into_iter()
            .enumerate()
            .map(|(i, class)| Row {
                id: ["1", "2", "3", "4", "5"][i],
                class,
                tile: (i as i32 % 2, 0),
                x: [i as f64, 0., 1.],
                y: if class == "B" { 1.5 } else { 2. },
            })
            .collect();
        let before = predict(&rows, &rows[0], true).unwrap();
        assert_eq!(before.baseline, 1.75);
        rows[0].y = 30.;
        rows[1].y = 20.;
        assert_eq!(
            predict(&rows, &rows[0], true).unwrap().prediction,
            before.prediction
        );
        let by_tile = predict(&rows, &rows[0], false).unwrap();
        assert_eq!(by_tile.train, 2);
        rows[2].y = -3.;
        rows[4].y = 9.;
        assert_eq!(
            predict(&rows, &rows[0], false).unwrap().prediction,
            by_tile.prediction
        );
    }
    #[test]
    fn known_ridge_system() {
        let x = solve([[2., 1., 0., 5.], [1., 2., 0., 4.], [0., 0., 0.1, 0.]]);
        assert_eq!(x, [2., 1., 0.]);
    }
}
