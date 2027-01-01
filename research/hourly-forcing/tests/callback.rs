use anyhow::{Context, Result};
use hourly_forcing::Release;
use std::path::Path;

#[test]
#[ignore = "requires the QP3 weather files, exercised in QP4 replay"]
fn precipitation_volume() -> Result<()> {
    let root = std::env::var_os("QP4_DELIVERY").context("QP4_DELIVERY")?;
    let id = std::env::var("QP4_RELEASE_ID")?;
    let release = Release::open(Path::new(&root), &id)?;
    let keys = [
        "SNOTEL/911:WA:SNTL",
        "GHCN/USW00000209",
        "SNOTEL/2170:NV:SNTL",
        "GHCN/USW00093729",
    ]
    .map(String::from);
    let mut volume_m3 = [0.; 4];
    let mut next = 439710;
    release.steps(&keys, 439710..439740, |t, step| {
        assert_eq!(t, next);
        assert_eq!(step.len(), keys.len());
        for (i, h) in step.iter().enumerate() {
            assert_eq!(format!("{}/{}", h.network, h.station), keys[i]);
            assert_eq!(h.utc_hour, t);
            volume_m3[i] += h.precip_m * 10000.;
        }
        next += 1;
        Ok(())
    })?;
    assert_eq!(next, 439740);
    // Independently summed from separate site scans over one hectare.
    for (got, want) in volume_m3
        .into_iter()
        .zip([377.1515151515151, 0., 3.659827721221612, 0.])
    {
        assert!((got - want).abs() < 1e-9)
    }
    Ok(())
}
