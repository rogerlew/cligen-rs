//! H10 uses the whole H9 or H6 state. Coverage refers to the available
//! daily moisture grid, independent of station ID and geographic grouping.
pub(super) fn branch(has_prism: bool) -> usize {
    if has_prism { 9 } else { 6 }
}
#[test]
fn route_by_input() {
    assert_eq!([branch(true), branch(false)], [9, 6]);
}
