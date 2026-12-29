//! DWD selection from archive names and station histories only.
use std::{
    fs,
    io::{BufWriter, Write},
};
fn spans(id: &str, suffix: &str, start: usize) -> Vec<Vec<String>> {
    let raw = fs::read(format!("info/{id}.{suffix}")).unwrap();
    String::from_utf8_lossy(&raw)
        .lines()
        .skip(1)
        .map(|l| {
            l.split(';')
                .map(|s| s.trim().to_string())
                .collect::<Vec<_>>()
        })
        .filter(|r| r.len() > start + 1 && r[0].parse::<u32>().ok() == id.parse().ok())
        .filter(|r| {
            r[start].as_str() <= "20251231"
                && (r[start + 1].is_empty() || r[start + 1].as_str() >= "20190101")
        })
        .collect()
}
fn covers(row: &[String], i: usize) -> bool {
    !row[i].is_empty()
        && row[i].as_str() <= "20190101"
        && (row[i + 1].is_empty() || row[i + 1].as_str() >= "20251231")
}
fn main() {
    let mut eligible = vec![];
    let mut audit = BufWriter::new(fs::File::create("metadata.csv").unwrap());
    writeln!(audit, "id,stable_location,stable_h3,utc_rs").unwrap();
    for id in fs::read_to_string("candidates").unwrap().lines() {
        let g = spans(id, "geo", 4);
        let eq = spans(id, "eq", 6);
        let p = spans(id, "par", 1);
        let location = g.len() == 1 && covers(&g[0], 4);
        let gauge = eq.len() == 1 && covers(&eq[0], 6) && eq[0][8].starts_with("rain[e]H3");
        let utc = p
            .iter()
            .any(|r| r[4] == "RS_01" && covers(r, 1) && r.iter().any(|s| s.contains("UTC")));
        writeln!(audit, "{id},{location},{gauge},{utc}").unwrap();
        if location && gauge && utc {
            eligible.push((
                id.to_owned(),
                g[0][2].parse::<f64>().unwrap(),
                g[0][3].parse::<f64>().unwrap(),
            ));
        }
    }
    eprintln!("{} stable candidates", eligible.len());
    let mut chosen = vec![eligible.remove(0)];
    while chosen.len() < 24 {
        let mut best = (-1., 0);
        for (i, (_, y, x)) in eligible.iter().enumerate() {
            let nearest = chosen
                .iter()
                .map(|(_, a, b)| (y - a).powi(2) + (0.63 * (x - b)).powi(2))
                .fold(f64::INFINITY, f64::min);
            if nearest > best.0 {
                best = (nearest, i);
            }
        }
        chosen.push(eligible.remove(best.1));
    }
    chosen.sort_by(|a, b| a.0.cmp(&b.0));
    for (id, y, x) in chosen {
        println!("{id} {y} {x}");
    }
}
