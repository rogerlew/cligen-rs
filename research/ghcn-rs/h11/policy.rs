//! Regional policy on the locked U.S. roster. The continental flag comes
//! from station state, independent of the input grids present in this run.
pub(super) fn branches(continental: bool, prism: bool) -> [(i32, usize); 4] {
    let h10 = if prism { 9 } else { 6 };
    let h11 = if continental { 9 } else { 6 };
    [(6, 6), (9, 9), (10, h10), (11, h11)]
}

#[test]
fn only_the_continental_outage_changes_in_this_trial() {
    assert_eq!(branches(true, true)[2..], [(10, 9), (11, 9)]);
    assert_eq!(branches(true, false)[2..], [(10, 6), (11, 9)]);
    assert_eq!(branches(false, false)[2..], [(10, 6), (11, 6)]);
    assert_eq!(branches(false, true)[3], (11, 6));
}
