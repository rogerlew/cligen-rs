//! Standalone WeatherBench 2 Zarr v2 transport. Link the installed BSD c-blosc.
use std::{
    env,
    ffi::{c_int, c_void},
    fs,
    io::{self, Read, Write},
};
#[link(name = "blosc")]
unsafe extern "C" {
    fn blosc_cbuffer_validate(src: *const c_void, len: usize, size: *mut usize) -> c_int;
    fn blosc_decompress_ctx(
        src: *const c_void,
        dst: *mut c_void,
        capacity: usize,
        threads: c_int,
    ) -> c_int;
}
fn decode(data: &[u8], len: usize) -> Vec<u8> {
    let mut size = 0;
    let mut out = vec![0u8; len];
    // SAFETY: validate the complete input slice and expected size before
    // passing non-overlapping buffers of the specified lengths to Blosc.
    unsafe {
        assert_eq!(
            blosc_cbuffer_validate(data.as_ptr().cast(), data.len(), &mut size),
            0
        );
        assert_eq!(size, len);
        assert_eq!(
            blosc_decompress_ctx(data.as_ptr().cast(), out.as_mut_ptr().cast(), len, 1),
            len as i32
        );
    }
    out
}
fn axis(file: &str, len: usize) -> Vec<i64> {
    decode(&fs::read(file).unwrap(), len * 8)
        .chunks_exact(8)
        .map(|b| i64::from_le_bytes(b.try_into().unwrap()))
        .collect()
}
fn check() {
    let time = axis("time3", 23386);
    for (i, x) in time.iter().enumerate() {
        assert_eq!(*x, (i + 3 * 23386) as i64 * 6);
    }
    assert_eq!(
        axis("level", 13),
        [
            50, 100, 150, 200, 250, 300, 400, 500, 600, 700, 850, 925, 1000
        ]
    );
    for (i, x) in axis("longitude", 240).into_iter().enumerate() {
        assert!(
            (f64::from_bits(x as u64) - 1.5 * i as f64).abs() < 1e-5,
            "longitude {i}: {}",
            f64::from_bits(x as u64)
        );
    }
    for (i, x) in axis("latitude", 121).into_iter().enumerate() {
        assert!(
            (f64::from_bits(x as u64) - (1.5 * i as f64 - 90.)).abs() < 1e-5,
            "latitude {i}: {}",
            f64::from_bits(x as u64)
        );
    }
}
fn main() {
    let mode = env::args().nth(1).unwrap();
    if mode == "check" {
        check();
        return;
    }
    let levels: &[usize] = if mode == "surface" {
        &[0]
    } else {
        assert_eq!(mode, "profile");
        &[7, 9, 10]
    };
    let stride = if mode == "surface" { 1 } else { 13 };
    let pts = fs::read_to_string("points").unwrap();
    let cells: Vec<_> = pts
        .lines()
        .map(|row| {
            let p: Vec<_> = row.split_whitespace().collect();
            let x = (p[2].parse::<f64>().unwrap().rem_euclid(360.) / 1.5).round() as usize % 240;
            let y = ((90. + p[1].parse::<f64>().unwrap()) / 1.5).round() as usize;
            assert!(y < 121);
            x * 121 + y
        })
        .collect();
    assert_eq!(cells.len(), 118);
    let mut raw = Vec::new();
    io::stdin().take(13000000).read_to_end(&mut raw).unwrap();
    let data = decode(&raw, 8 * stride * 240 * 121 * 4);
    let mut out = Vec::new();
    for t in 0..8 {
        for cell in &cells {
            for level in levels {
                let start = 4 * ((t * stride + level) * 240 * 121 + cell);
                out.extend_from_slice(&data[start..start + 4]);
            }
        }
    }
    io::stdout().write_all(&out).unwrap();
}
