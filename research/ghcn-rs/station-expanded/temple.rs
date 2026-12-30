// Manual instrument review, UTC hour starts. See the 34-hour evidence ledger.
// Exclude both air and its dependent RH before fitting or solving for air.
// Reported dew points agree with independent weather and remain available.
const TEMPLE: &str = "USW00093984";

fn review_temple(id: &str, lo: usize, obs: &mut Obs) -> Result<()> {
    if id == TEMPLE {
        let start = hour("2012-07-12 05:00:00", 0)?;
        let end = hour("2012-07-13 15:00:00", 0)?;
        ensure!(lo <= start && end <= lo + obs.t.len());
        for i in start - lo..end - lo {
            ensure!(obs.t[i].is_finite() && obs.rh[i].is_finite() && obs.td[i].is_finite());
            obs.t[i] = f64::NAN;
            obs.rh[i] = f64::NAN;
        }
    }
    Ok(())
}

pub(super) fn rerun_temple(sites: &[Target]) -> Result<()> {
    let site = sites.iter().find(|s| s.id == TEMPLE).context("Temple")?;
    run(site)
}

#[test]
fn temple_review_preserves_dew_and_both_edges() -> Result<()> {
    let mut obs = Obs {
        t: vec![35.; 36],
        rh: vec![48.; 36],
        td: vec![22.; 36],
    };
    let lo = hour("2012-07-12 04:00:00", 0)?;
    review_temple("USW00093985", lo, &mut obs)?;
    assert!(obs.t.iter().all(|&x| x == 35.) && obs.rh.iter().all(|&x| x == 48.));
    review_temple(TEMPLE, lo, &mut obs)?;
    for i in 0..36 {
        assert_eq!(obs.t[i].is_nan(), (1..35).contains(&i));
        assert_eq!(obs.rh[i].is_nan(), (1..35).contains(&i));
        assert_eq!(obs.td[i], 22.);
    }
    Ok(())
}
