//! Read raw nearest ERA5 cells. Temperature and dew point are instantaneous.
//! Energy flux and precipitation refer to the interval ending one hour later.
use std::{
    fs,
    io::{self, Write},
};
fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let points = fs::read_to_string("points")?;
    assert_eq!(points.lines().count(), 169);
    for line in points.lines() {
        let id = line.split_whitespace().next().unwrap();
        assert!(id.len() == 11 && id.bytes().all(|b| b.is_ascii_alphanumeric()));
        for field in [
            "temperature_2m",
            "dew_point_2m",
            "precipitation",
            "shortwave_radiation",
        ] {
            let shift = usize::from(matches!(field, "precipitation" | "shortwave_radiation"));
            let mut values = Vec::with_capacity(26316);
            for (name, n) in [
                ("year_2019", 8760),
                ("year_2020", 8784),
                ("year_2021", 8760),
                ("chunk_904", 504),
            ] {
                let bytes = fs::read(format!("{field}/{name}_{id}"))?;
                assert_eq!(bytes.len(), n * 4);
                let lo = match name {
                    "year_2019" => shift,
                    "chunk_904" => 216,
                    _ => 0,
                };
                let hi = if name == "chunk_904" { 228 + shift } else { n };
                for b in bytes[4 * lo..4 * hi].chunks_exact(4) {
                    let v = f32::from_le_bytes(b.try_into().unwrap());
                    assert!(v.is_finite());
                    values.push(v.to_string());
                }
            }
            assert_eq!(values.len(), 26316);
            writeln!(
                out,
                r#"{{"station":"{id}","field":"{field}","x":[{}]}}"#,
                values.join(",")
            )?;
        }
    }
    out.flush()
}
