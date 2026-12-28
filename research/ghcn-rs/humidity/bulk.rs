// Normalize externally decoded ERA5 dew_point_2m. Keep the same tenth-degree
// resolution as the nearest-cell Open-Meteo archive API.
use std::fs;
fn main() {
    let ids = fs::read_to_string("points").unwrap();
    let strips = [
        ("year_2019", 8760, 8, 8760),
        ("year_2020", 8784, 0, 8784),
        ("year_2021", 8760, 0, 8760),
        ("chunk_904", 504, 216, 224),
    ];
    assert_eq!(ids.lines().count(), 319);
    assert_eq!((341888 + 26304 - 8 + 87648) - 904 * 504, 216);
    let data = strips.map(|(name, width, lo, hi)| {
        let bytes = fs::read(format!("{name}.bin")).unwrap();
        assert_eq!(bytes.len(), 319 * width * 4);
        (bytes, width, lo, hi)
    });
    for (row, line) in ids.lines().enumerate() {
        let id = line.split_whitespace().next().unwrap();
        assert!(id.len() == 11 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'));
        let mut x = Vec::new();
        for (b, w, a, z) in &data {
            for i in a + row * w..z + row * w {
                let v = f32::from_le_bytes(b[i * 4..i * 4 + 4].try_into().unwrap());
                assert!((-100.0..=65.0).contains(&v));
                x.push(((v * 10.).round() as i32).to_string());
            }
        }
        assert_eq!(x.len(), 26304);
        println!(r#"{{"station":"{id}","tenths":[{}]}}"#, x.join(","));
    }
}
