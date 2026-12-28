//! Decode hourly Open-Meteo ERA5 strips in point order. Solar and rain
//! refer to the hour ending at t+1. Wind is instantaneous at hour start.
use std::{
    fs,
    io::{self, Write},
};
fn main() -> io::Result<()> {
    let points = fs::read_to_string("points")?;
    let sites: Vec<_> = points
        .lines()
        .map(|s| s.split_whitespace().next().unwrap())
        .collect();
    assert_eq!(sites.len(), 47);
    let mut out = io::BufWriter::new(io::stdout().lock());
    for field in [
        "shortwave_radiation",
        "wind_u_component_10m",
        "wind_v_component_10m",
        "precipitation",
    ] {
        let strips = [
            ("year_2019", 8760),
            ("year_2020", 8784),
            ("year_2021", 8760),
            ("chunk_904", 504),
        ]
        .map(|(name, n)| {
            let bytes = fs::read(format!("{field}/{name}.bin")).unwrap();
            assert_eq!(bytes.len(), sites.len() * 4 * n);
            (bytes, n)
        });
        for (j, id) in sites.iter().enumerate() {
            assert!(id.len() == 11 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'));
            let shift = usize::from(matches!(field, "shortwave_radiation" | "precipitation"));
            let mut vals = Vec::with_capacity(26316);
            for (k, (data, n)) in strips.iter().enumerate() {
                let lo = if k == 0 {
                    shift
                } else if k == 3 {
                    216
                } else {
                    0
                };
                let hi = if k == 3 { 228 + shift } else { *n };
                for i in (j * n + lo)..(j * n + hi) {
                    let x = f32::from_le_bytes(data[4 * i..4 * i + 4].try_into().unwrap());
                    assert!(x.is_finite());
                    vals.push(x.to_string());
                }
            }
            assert_eq!(vals.len(), 26316);
            writeln!(
                out,
                r#"{{"station":"{id}","field":"{field}","x":[{}]}}"#,
                vals.join(",")
            )?;
        }
    }
    out.flush()
}
