//! Fold-local ridge softmax. Additional terms have no intercept.
use super::*;

pub(super) fn distance(a: &Site, b: &Site) -> f64 {
    let hav = |d: f64| (0.5 * d.to_radians()).sin().powi(2);
    12742.
        * (hav(a.lat - b.lat)
            + a.lat.to_radians().cos() * b.lat.to_radians().cos() * hav(a.lon - b.lon))
        .sqrt()
        .asin()
}

fn softmax(mut z: Triple) -> Triple {
    let max = z.into_iter().fold(f64::NEG_INFINITY, f64::max);
    z = z.map(|v| (v - max).exp());
    let sum = z.iter().sum::<f64>();
    z.map(|v| v / sum)
}
fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

// The categorical covariance has spectral norm <= 1/2. Factor the
// corresponding upper bound on the Hessian once per fit.
fn factor<const D: usize>(x: &[[f64; D]], train: &[usize], ridge: [f64; D]) -> [[f64; D]; D] {
    let mut l = [[0.; D]; D];
    for &i in train {
        for (j, row) in l.iter_mut().enumerate() {
            for (v, w) in row[..=j].iter_mut().zip(x[i]) {
                *v += x[i][j] * w;
            }
        }
    }
    for j in 0..D {
        for k in 0..=j {
            let v = 0.5 * l[j][k] / train.len() as f64 - dot(&l[j][..k], &l[k][..k]);
            l[j][k] = if k == j {
                (v + ridge[j]).sqrt()
            } else {
                v / l[k][k]
            };
        }
    }
    l
}
pub(super) fn solve<const D: usize>(l: &[[f64; D]; D], mut g: [f64; D]) -> [f64; D] {
    for j in 0..D {
        g[j] = (g[j] - dot(&l[j][..j], &g[..j])) / l[j][j];
    }
    for j in (0..D).rev() {
        g[j] /= l[j][j];
        for k in 0..j {
            g[k] -= g[j] * l[j][k];
        }
    }
    g
}
fn fit<const D: usize>(
    rows: &[Case],
    train: &[usize],
    group: usize,
    base: &[Triple],
) -> Result<Vec<Triple>> {
    let mut x = vec![[0.; D]; rows.len()];
    let mut ridge = [0.02; D];
    if group == 0 {
        ridge[D - 1] = 0.;
        for row in &mut x {
            row[D - 1] = 1.;
        }
    }
    assert_eq!(D, GROUPS[group].len() + usize::from(group == 0));
    for (j, k) in GROUPS[group].clone().enumerate() {
        let values: Vec<_> = train.iter().filter_map(|&i| rows[i].x[k]).collect();
        let n = values.len() as f64;
        if n < 2. {
            continue;
        }
        let mean = values.iter().sum::<f64>() / n;
        let sd = (values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / n).sqrt();
        if sd < 1e-10 {
            continue;
        }
        for (row, a) in rows.iter().zip(&mut x) {
            if let Some(v) = row.x[k] {
                a[j] = ((v - mean) / sd).clamp(-4., 4.);
            }
        }
    }
    let l = factor(&x, train, ridge);
    let mut beta = [[0.; D]; 3];
    let logits =
        |b: &[[f64; D]; 3], i: usize| std::array::from_fn(|c| base[i][c] + dot(&b[c], &x[i]));
    for _ in 0..500 {
        let mut gradient = [[0.; D]; 3];
        for &i in train {
            let mut e = softmax(logits(&beta, i));
            e[rows[i].label] -= 1.;
            for (g, err) in gradient.iter_mut().zip(e) {
                for (v, w) in g.iter_mut().zip(x[i]) {
                    *v += err * w;
                }
            }
        }
        let mut max_grad = 0f64;
        for (g, b) in gradient.iter_mut().zip(&mut beta) {
            for j in 0..D {
                g[j] = g[j] / train.len() as f64 + ridge[j] * b[j];
                max_grad = max_grad.max(g[j].abs());
            }
            for (v, d) in b.iter_mut().zip(solve(&l, *g)) {
                *v -= d;
            }
        }
        if max_grad < 1e-8 {
            return Ok((0..rows.len()).map(|i| logits(&beta, i)).collect());
        }
    }
    anyhow::bail!("C{group} did not converge")
}
pub(super) struct Fold<'a> {
    state: &'a str,
    block: i32,
    pub(super) test: Vec<usize>,
    pub(super) train: Vec<usize>,
    lo: i32,
    hi: i32,
}
pub(super) fn folds<'a>(sites: &'a [Site], rows: &[Case]) -> Vec<Fold<'a>> {
    let mut keys = BTreeMap::new();
    for (i, row) in rows.iter().enumerate() {
        keys.entry((sites[row.site].state.as_str(), (row.start + 6) / (24 * 180)))
            .or_insert_with(Vec::new)
            .push(i);
    }
    keys.into_iter()
        .map(|((state, block), test)| {
            let lo = test.iter().map(|&i| rows[i].start).min().unwrap() - 168;
            let hi = test.iter().map(|&i| rows[i].end).max().unwrap() + 168;
            let ok: Vec<_> = sites
                .iter()
                .map(|s| {
                    s.state != state
                        && sites
                            .iter()
                            .filter(|q| q.state == state)
                            .all(|q| distance(q, s) >= 150.)
                })
                .collect();
            let train = rows
                .iter()
                .enumerate()
                .filter(|(_, r)| ok[r.site] && (r.end <= lo || r.start >= hi))
                .map(|(i, _)| i)
                .collect();
            Fold {
                state,
                block,
                test,
                train,
                lo,
                hi,
            }
        })
        .collect()
}
pub(super) fn predict(sites: &[Site], rows: &[Case], out: &Path) -> Result<Vec<[Triple; 6]>> {
    let jobs = folds(sites, rows);
    let mut csv = csv::Writer::from_path(out.join("folds.csv"))?;
    csv.write_record([
        "state",
        "block",
        "test",
        "train",
        "exclude_from",
        "exclude_until",
    ])?;
    for f in &jobs {
        csv.serialize((f.state, f.block, f.test.len(), f.train.len(), f.lo, f.hi))?;
    }
    csv.flush()?;
    let scores = jobs
        .par_iter()
        .map(|f| -> Result<Vec<_>> {
            let train = &f.train;
            let base = fit::<12>(rows, train, 0, &vec![[0.; 3]; rows.len()])?;
            let extra = [
                fit::<6>(rows, train, 1, &base)?,
                fit::<6>(rows, train, 2, &base)?,
                fit::<6>(rows, train, 3, &base)?,
                fit::<12>(rows, train, 4, &base)?,
                fit::<18>(rows, train, 5, &base)?,
            ];
            Ok(f.test
                .iter()
                .map(|&i| {
                    let mut p = [softmax(base[i]); 6];
                    for (j, model) in extra.iter().enumerate() {
                        p[j + 1] = softmax(model[i]);
                    }
                    (i, p)
                })
                .collect())
        })
        .collect::<Result<Vec<_>>>()?;
    let mut result = vec![None; rows.len()];
    for (i, p) in scores.into_iter().flatten() {
        ensure!(result[i].replace(p).is_none());
    }
    result
        .into_iter()
        .map(|p| p.context("unscored pair"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn neighbors_and_concurrent_storms_are_embargoed() {
        let sites = [("A", 0.), ("A", 20.), ("B", 20.1), ("B", 40.)].map(|(s, lat)| Site {
            id: s.into(),
            state: s.into(),
            lat,
            lon: 0.,
        });
        let rows =
            [(0, 500), (2, 20), (3, 319), (3, 320), (3, 680), (3, 681)].map(|(site, start)| Case {
                key: 0,
                site,
                start,
                end: start + 13,
                x: [None; 29],
                label: 0,
            });
        assert_eq!(folds(&sites, &rows)[0].train, [2, 5]);
    }
    #[test]
    fn offset_and_hidden_label() {
        let mut rows: Vec<_> = (0..10)
            .map(|i| Case {
                key: 0,
                site: 0,
                start: 0,
                end: 0,
                x: [Some(i as f64); 29],
                label: i % 3,
            })
            .collect();
        rows[9].x = [None; 29];
        let train: Vec<_> = (0..9).collect();
        let base = vec![[1., 0., -1.]; 10];
        let a = fit::<6>(&rows, &train, 1, &base).unwrap();
        rows[9].label = 2;
        assert_eq!(a[9], base[9]);
        assert_eq!(a, fit::<6>(&rows, &train, 1, &base).unwrap());
    }
}
