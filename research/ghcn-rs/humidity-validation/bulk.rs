//! Decode the annual f32 strips extracted from the public Open-Meteo ERA5 archive.
//! Temperature and Td at hour start, rain accumulated over the following hour.
use std::{
    fs,
    io::{self, Write},
};
fn main() {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for (field, n, shift) in [
        ("temperature_2m", 413, 8),
        ("dew_point_2m", 413, 8),
        ("precipitation", 64, 9),
    ] {
        let points = fs::read_to_string(format!("{field}/points")).unwrap();
        assert_eq!(points.lines().count(), n);
        let years = [(2015, 8760), (2016, 8784), (2017, 8760), (2018, 8760)].map(|(year, len)| {
            let bytes = fs::read(format!("{field}/year_{year}.bin")).unwrap();
            assert_eq!(bytes.len(), 4 * n * len);
            let lo = if year == 2015 { shift } else { 0 };
            let hi = if year == 2018 { shift } else { len };
            (bytes, len, lo, hi)
        });
        for (i, row) in points.lines().enumerate() {
            let id = row.split_whitespace().next().unwrap();
            assert!(id.len() == 11 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'));
            let mut x = Vec::with_capacity(26304);
            for (b, len, lo, hi) in &years {
                for j in i * len + lo..i * len + hi {
                    let v = f32::from_le_bytes(b[4 * j..4 * j + 4].try_into().unwrap());
                    if field == "precipitation" {
                        assert!((0.0..=1000.0).contains(&v), "{id} {v}");
                    } else {
                        assert!((-100.0..=65.0).contains(&v));
                    }
                    x.push(((v * 10.).round() as i32).to_string());
                }
            }
            assert_eq!(x.len(), 26304);
            writeln!(
                out,
                r#"{{"station":"{id}","field":"{field}","tenths":[{}]}}"#,
                x.join(",")
            )
            .unwrap();
        }
    }
    out.flush().unwrap();
}
