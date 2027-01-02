//! Consumer-side units and alignment. One callback per complete UTC step.
use anyhow::{Context, Result, ensure};
use cligen_hourly_parquet::{Channels, Hour, Quality, StationReader};
use serde::Serialize;
use std::ops::Range;

#[derive(Debug, Serialize)]
pub struct Forcing<'a> {
    pub release: &'a str,
    pub network: &'a str,
    pub station: &'a str,
    pub utc_hour: i64,
    pub local_day: i32,
    pub local_hour: u8,
    pub valid_hours: u32,
    pub air_k: f64,
    pub dew_k: f64,
    pub rh_fraction: f64,
    pub precip_m: f64,
    pub solar_w_m2: f64,
    pub wind_ms: f64,
    pub wind_from_deg: Option<f64>,
    pub east_ms: Option<f64>,
    pub north_ms: Option<f64>,
    pub raw_mask: u8,
    pub fill_mask: u8,
    pub outside_mask: u8,
    pub review_mask: u8,
    pub exact_mask: u8,
    pub grades_lo: u8,
    pub grades_hi: u8,
    pub rain_ingest: u8,
    pub rain_control: u8,
    pub rain_method: u8,
    pub timing_review: Option<bool>,
    pub pulse_rejected: Option<bool>,
    pub porter_action: Option<String>,
}
fn components(speed: f64, from: Option<f64>) -> (Option<f64>, Option<f64>) {
    let Some(deg) = from else { return (None, None) };
    let (sin, cos) = deg.to_radians().sin_cos();
    (Some(-speed * sin), Some(-speed * cos))
}
fn convert<'a>(release: &'a str, reader: &'a StationReader, h: Hour) -> Result<Forcing<'a>> {
    let site = &reader.metadata().station;
    let a = h.flags.context("missing provenance")?;
    let c = h.controls.context("missing controls")?;
    let wind_ms = h.wind_ms.context("wind")?;
    let (east_ms, north_ms) = components(wind_ms, h.wind_deg);
    Ok(Forcing {
        release,
        network: &site.network,
        station: &site.station,
        utc_hour: h.utc_hour,
        local_day: h.date,
        local_hour: h.local_hour,
        valid_hours: h.valid_hours,
        air_k: h.temp_c.context("air")? + 273.15,
        dew_k: h.dew_c.context("dew")? + 273.15,
        rh_fraction: h.rh_pct.context("humidity")? / 100.,
        precip_m: h.precip_mm.context("depth")? / 1000.,
        solar_w_m2: h.solar_j_m2.context("energy")? / 3600.,
        wind_ms,
        wind_from_deg: h.wind_deg,
        east_ms,
        north_ms,
        raw_mask: a.raw_mask,
        fill_mask: a.fill_mask,
        outside_mask: a.outside_mask,
        review_mask: a.review_mask,
        exact_mask: h.exact_mask,
        grades_lo: a.grades_lo,
        grades_hi: a.grades_hi,
        rain_ingest: a.rain_ingest,
        rain_control: a.rain_control,
        rain_method: a.rain_method,
        timing_review: c.timing_review,
        pulse_rejected: c.pulse_rejected,
        porter_action: c.porter_action.clone(),
    })
}
fn overlap(mut request: Range<i64>, spans: impl Iterator<Item = Range<i64>>) -> Result<Range<i64>> {
    ensure!(request.start < request.end, "invalid UTC request");
    for span in spans {
        request.start = request.start.max(span.start);
        request.end = request.end.min(span.end);
    }
    ensure!(request.start < request.end, "no shared UTC intervals");
    Ok(request)
}
pub fn steps(
    release: &str,
    sites: &[StationReader],
    request: Range<i64>,
    mut advance: impl FnMut(i64, &[Forcing<'_>]) -> Result<()>,
) -> Result<()> {
    ensure!(!sites.is_empty(), "empty site set");
    let range = overlap(
        request,
        sites.iter().map(|r| {
            let s = &r.metadata().station;
            s.first_utc_hour..s.end_utc_hour
        }),
    )?;
    let mut streams: Vec<_> = sites
        .iter()
        .map(|s| s.hours(range.clone(), Channels::ALL, Quality::Include))
        .collect();
    let mut step = Vec::with_capacity(sites.len());
    for t in range {
        step.clear();
        for (site, stream) in sites.iter().zip(&mut streams) {
            let hour = stream.next().context("truncated site")??;
            ensure!(hour.utc_hour == t, "unexpected UTC key");
            step.push(convert(release, site, hour)?);
        }
        advance(t, &step)?;
    }
    for mut stream in streams {
        ensure!(stream.next().is_none(), "extra interval")
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn limits() {
        assert_eq!(overlap(-10..50, [0..20, 5..30].into_iter()).unwrap(), 5..20);
        assert_eq!(overlap(6..9, [0..20, 5..30].into_iter()).unwrap(), 6..9);
        assert!(overlap(0..10, [0..5, 5..10].into_iter()).is_err());
        assert!(overlap(1..1, std::iter::once(0..4)).is_err());
    }
    #[test]
    fn wind() {
        for (deg, x, y) in [
            (0., 0., -1.),
            (90., -1., 0.),
            (180., 0., 1.),
            (270., 1., 0.),
        ] {
            let (east, north) = components(1., Some(deg));
            assert!((east.unwrap() - x).abs() < 1e-12 && (north.unwrap() - y).abs() < 1e-12);
        }
        assert_eq!(components(0., None), (None, None));
        assert_eq!(components(0., Some(90.)), (Some(0.), Some(0.)));
    }
}
