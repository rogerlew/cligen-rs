//! Backward simulation conditional on observed states and earlier filtered evidence.
use super::*;

fn uniforms(id: &str, member: usize, hour: usize) -> [f64; 2] {
    let mut h = Sha256::new();
    h.update(b"storm-v1");
    h.update(id);
    h.update((member as u32).to_le_bytes());
    h.update((hour as u32).to_le_bytes());
    let bytes = h.finalize();
    [0, 8].map(|i| {
        let word = u64::from_le_bytes(bytes[i..i + 8].try_into().unwrap());
        (word >> 11) as f64 / ((1u64 << 53) as f64)
    })
}

// The two levels of backoff have exactly the weights in the fitted wet mean.
fn amount(mut u: f64, joint: &[f64], group: &[f64], all: &[f64]) -> f64 {
    for pool in [joint, group] {
        let n = pool.len() as f64;
        let index = u * (n + 8.);
        if index < n {
            return pool[index as usize];
        }
        u = ((index - n) / 8.).min(1. - f64::EPSILON);
    }
    all[(u * all.len() as f64) as usize]
}

pub(super) fn simulate(
    id: &str,
    target: &[f64],
    weather: &[Weather],
    reverse: &[[f64; 2]],
) -> Result<Vec<u8>> {
    let mut all = Vec::new();
    let mut groups: [Vec<f64>; 5] = Default::default();
    let mut joint: [[Vec<f64>; 6]; 5] = Default::default();
    for (&v, w) in target.iter().zip(weather) {
        if v.is_finite() && v > 0. {
            let (a, b) = w.bins();
            all.push(v);
            groups[a].push(v);
            joint[a][b].push(v);
        }
    }
    ensure!(!all.is_empty() && id.len() == 11);
    let mut next = [false; MEMBERS];
    let mut rows = Vec::new();
    for (i, &y) in target.iter().enumerate().rev() {
        if y.is_finite() {
            next.fill(y > 0.);
            continue;
        }
        let w = &weather[i];
        let (a, b) = w.bins();
        let mut values = [0.; MEMBERS];
        for (j, wet) in next.iter_mut().enumerate() {
            let [u, v] = uniforms(id, j, FIRST + i);
            *wet = u < reverse[i][usize::from(*wet)];
            if *wet {
                values[j] = amount(v, &joint[a][b], &groups[a], &all);
            }
        }
        rows.push((i, values));
    }
    let mut out = Vec::with_capacity(rows.len() * (4 + 17 * MEMBERS));
    for (i, values) in rows.into_iter().rev() {
        out.extend(((FIRST + i) as u32).to_le_bytes());
        for mm in values {
            Forecast {
                n: weather[i].gauge.n,
                ..Forecast::observed(mm)
            }
            .write(&mut out);
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hierarchical_draws_reproduce_the_shrinkage_mean() {
        let mean = (1..20001)
            .map(|i| amount((i as f64 - 0.5) / 20000., &[7., 8.], &[1., 2.], &[2., 4.]))
            .sum::<f64>()
            / 20000.;
        let fitted = (15. + 8. * (3. + 8. * 3.) / 10.) / 10.;
        assert!((mean - fitted).abs() < 1e-12);
        assert_eq!(amount(0.75, &[], &[], &[2., 4.]), 4.);
    }

    #[test]
    fn backward_paths_respect_right_endpoints_and_order() {
        let y = [f64::NAN, f64::NAN, 3., f64::NAN, 0.];
        let weather = std::array::from_fn::<_, 5, _>(|_| Weather {
            era: 0.,
            gauge: Forecast::default(),
        });
        let bytes = simulate("USW00004136", &y, &weather, &[[0., 1.]; 5]).unwrap();
        let rows: Vec<_> = bytes.chunks_exact(4 + 17 * MEMBERS).collect();
        assert_eq!(rows.len(), 3);
        for (row, t) in rows.into_iter().zip([0, 1, 3]) {
            assert_eq!(int(row), FIRST + t);
            for triple in row[4..].chunks_exact(17) {
                assert_eq!(num(triple), if t == 3 { 0. } else { 3. });
            }
        }
    }
}
