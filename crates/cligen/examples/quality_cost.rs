//! Diagnostic wall time for the existing public quality operations.
//! Run with cargo run --release --example quality_cost -- path/to/inp.yaml
use cligen::runspec::load_runspec_file;
use std::{hint::black_box, path::Path, time::Instant};

fn measure<T>(f: impl FnOnce() -> T) -> f64 {
    let start = Instant::now();
    drop(black_box(f()));
    start.elapsed().as_secs_f64() * 1000.
}

fn main() {
    let path = std::env::args_os().nth(1).expect("runspec");
    let run = load_runspec_file(Path::new(&path)).unwrap();
    let start = Instant::now();
    let report = run.generate_quality_report().unwrap();
    eprintln!(
        "cold generation with report {:.3} ms",
        start.elapsed().as_secs_f64() * 1000.
    );
    let mut pretty = serde_json::to_vec_pretty(&report).unwrap();
    pretty.push(b'\n');
    assert_eq!(pretty, report.to_json_bytes().unwrap());
    eprintln!("text_ms,with_report_ms,validate_ms,public_encode_ms,pretty_only_ms,compact_only_ms");
    for _ in 0..11 {
        let text = measure(|| run.generate().unwrap());
        let with = measure(|| run.generate_quality_report().unwrap());
        let validate = measure(|| report.validate().unwrap());
        let encode = measure(|| report.to_json_bytes().unwrap());
        let pretty = measure(|| serde_json::to_vec_pretty(&report).unwrap());
        let compact = measure(|| serde_json::to_vec(&report).unwrap());
        eprintln!("{text:.3},{with:.3},{validate:.3},{encode:.3},{pretty:.3},{compact:.3}");
    }
}
