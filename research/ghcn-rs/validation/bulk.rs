//! Optional bulk ERA5 transport normalizer. This standalone utility reads
//! f32 little-endian grid strips. It has no file reader library dependency.
//! Inputs: 504-hour public OM chunks, rows in the exact order of points.
use std::fs;
fn main() {
    let text = fs::read_to_string("points").unwrap();
    let points: Vec<_> = text.lines().collect();
    assert_eq!(points.len(), 64);
    let overlap: Vec<f64> = fs::read_to_string("overlap")
        .unwrap()
        .lines()
        .map(|s| s.parse().unwrap())
        .collect();
    const LEN: usize = 1097 * 24;
    assert_eq!(overlap.len(), 3 * LEN);
    let chunks: Vec<_> = (904..=956)
        .map(|i| {
            let b = fs::read(format!("{i}.bin")).unwrap();
            assert_eq!(b.len(), 64 * 504 * 4);
            b
        })
        .collect();
    // 2022-01-02 00Z = Unix hour 455856, offset 240 in chunk 904.
    for (p, line) in points.iter().enumerate() {
        let fields: Vec<_> = line.split_whitespace().collect();
        assert_eq!(fields.len(), 3);
        let grid = |i: usize| (fields[i].parse::<f64>().unwrap() * 4.).round() / 4.;
        let values = (0..LEN)
            .map(|h| {
                let t = h + 240;
                let offset = (p * 504 + t % 504) * 4;
                let v = f32::from_le_bytes(chunks[t / 504][offset..offset + 4].try_into().unwrap());
                assert!(v.is_finite());
                let rounded = (v * 10.).round() as f64 / 10.;
                if p < 3 {
                    assert_eq!(rounded, overlap[p * LEN + h]);
                }
                rounded.to_string()
            })
            .collect::<Vec<_>>()
            .join(",");
        if p >= 3 {
            println!(
                r#"{{"latitude":{},"longitude":{},"location_id":{},"utc_offset_seconds":0,"hourly_units":{{"temperature_2m":"°C"}},"hourly":{{"temperature_2m":[{}]}}}}"#,
                grid(1),
                grid(2),
                (p - 3) % 24,
                values
            );
        }
    }
}
