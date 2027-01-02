use anyhow::{Result, ensure};
use std::collections::BTreeMap;
pub(super) const CODES: [&str; 31] = [
    "water", "Af", "Am", "Aw", "BWh", "BWk", "BSh", "BSk", "Csa", "Csb", "Csc", "Cwa", "Cwb",
    "Cwc", "Cfa", "Cfb", "Cfc", "Dsa", "Dsb", "Dsc", "Dsd", "Dwa", "Dwb", "Dwc", "Dwd", "Dfa",
    "Dfb", "Dfc", "Dfd", "ET", "EF",
];
pub(super) type Factor = (u32, f64);
pub(super) fn factors() -> Result<BTreeMap<String, Factor>> {
    let mut result = BTreeMap::new();
    let data = include_bytes!("../../../intensity/factors.csv");
    for row in csv::Reader::from_reader(&data[..]).records() {
        let r = row?;
        let n = r[1].parse()?;
        let y = r[2].parse::<f64>()?;
        ensure!(n > 0 && y.is_finite() && y > 0. && CODES[1..].contains(&&r[0]));
        ensure!(result.insert(r[0].to_owned(), (n, y)).is_none());
    }
    ensure!(result.len() == 17 && result.values().map(|v| v.0).sum::<u32>() == 143);
    Ok(result)
}
pub(super) fn pixel(lat: f64, lon: f64) -> Result<usize> {
    ensure!(lat > -90. && lat <= 90. && (-180. ..180.).contains(&lon));
    // NOAA gives coordinates to four decimals. Resolve exact cell edges in integers.
    let x = (lon * 10000.).round() as i64 + 1800000;
    let y = 900000 - (lat * 10000.).round() as i64;
    Ok(((y * 12 / 10000) * 4320 + x * 12 / 10000) as usize)
}
