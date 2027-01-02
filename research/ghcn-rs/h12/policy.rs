//! The router sees only the station's masked moisture anchors. One pass
//! per station. Missing anchors at either window edge cannot be bracketed.
pub(super) fn short_gaps(anchors: &[f64]) -> Vec<bool> {
    const LIMIT: usize = 6;
    let mut short = vec![false; anchors.len()];
    let mut next = None;
    for (i, x) in anchors.iter().enumerate() {
        if x.is_finite() {
            if let Some(start) = next
                && i - start <= LIMIT
            {
                short[start..i].fill(true);
            }
            next = Some(i + 1);
        }
    }
    short
}

pub(super) fn branches(continental: bool, prism: bool, short: bool) -> [(i32, usize); 5] {
    let h10 = if prism { 9 } else { 6 };
    let h11 = if continental { 9 } else { 6 };
    let h12 = if prism || short { 9 } else { 6 };
    [(6, 6), (9, 9), (10, h10), (11, h11), (12, h12)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn complete_runs_only() {
        let mut x = [f64::NAN; 22];
        for i in [1, 2, 4, 11, 19] {
            x[i] = 0.0;
        }
        let short = short_gaps(&x);
        for (i, &choice) in short.iter().enumerate() {
            assert_eq!(choice, i == 3 || (5..11).contains(&i));
        }
        assert!(!short_gaps(&[f64::NAN; 5]).into_iter().any(|v| v));
    }

    #[test]
    fn adjacent_natural_gap_can_change_route() {
        let mut x = [f64::NAN; 9];
        x[0] = 8.;
        x[7] = 3.;
        x[8] = 4.;
        assert!(short_gaps(&x)[1]);
        x[7] = f64::NAN;
        assert!(!short_gaps(&x)[1]);
    }

    #[test]
    fn route_is_independent_of_geography_given_the_same_inputs() {
        for continental in [true, false] {
            assert_eq!(branches(continental, true, false)[4], (12, 9));
            assert_eq!(branches(continental, false, false)[4], (12, 6));
            assert_eq!(branches(continental, false, true)[4], (12, 9));
        }
    }
}
