// Development-only USCRN daily diagnostic. The normalized arrays use the I2 clock.
use arrow_array::{
    Array, ArrayRef, Float64Array, Int32Array, LargeListArray, RecordBatch, StringArray,
};
use chrono::{Datelike, Days, NaiveDate};
use parquet::arrow::{ArrowWriter, arrow_reader::ParquetRecordBatchReaderBuilder};
use rayon::prelude::*;
use std::{
    fs::{self, File},
    path::Path,
    sync::Arc,
};
const N: usize = 1458;
fn date(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).unwrap()
}
#[derive(Debug, Default, Clone, Copy)]
struct Day {
    year: i32,
    month: usize,
    dom: u32,
    slots: i32,
    rain: i32,
    peak: i32,
    phase: i32,
    energy: f64,
}
impl Day {
    fn complete(self) -> bool {
        self.slots == 288
    }
    fn warm(self) -> bool {
        self.phase == 1
    }
    fn alpha(self) -> f64 {
        self.peak as f64 / self.rain as f64
    }
}
fn measure(p: &[i32], air: &[i32]) -> Day {
    assert_eq!((p.len(), air.len()), (288, 24));
    let slots = p.iter().filter(|&&x| x >= 0).count() as i32;
    if slots < 288 {
        return Day {
            slots,
            phase: -1,
            ..Day::default()
        };
    }
    let rain = p.iter().sum();
    let peak = p.windows(6).map(|w| w.iter().sum::<i32>()).max().unwrap();
    let t = p
        .chunks_exact(12)
        .zip(air)
        .filter_map(|(h, &t)| h.iter().any(|&v| v > 0).then_some(t))
        .min();
    let phase = match t {
        None => 0,
        Some(-9999) => 2,
        Some(x) if x <= 30 => 3,
        _ => 1,
    };
    // Brown and Foster (1987), unit energy in MJ/(ha mm), rate in mm/h.
    let energy = p
        .iter()
        .filter(|&&v| v > 0)
        .map(|&x| {
            let d = x as f64 / 100.;
            d * 0.29 * (1. - 0.72 * (-0.05 * 12. * d).exp())
        })
        .sum();
    assert!(peak <= rain && rain <= 48 * peak);
    Day {
        slots,
        rain,
        peak,
        phase,
        energy,
        ..Day::default()
    }
}
struct Site {
    id: String,
    days: Vec<Day>,
}
fn native(input: &Path, name: &str, hours: usize) -> (Int32Array, Int32Array) {
    let f = File::open(input.join(format!("{name}.parquet"))).unwrap();
    let mut reader = ParquetRecordBatchReaderBuilder::try_new(f)
        .unwrap()
        .build()
        .unwrap();
    let b = reader.next().unwrap().unwrap();
    assert_eq!(b.num_rows(), 1);
    assert!(reader.next().is_none());
    let prefix = |field: &str, n: usize, expected: usize| {
        let arr = b
            .column_by_name(field)
            .unwrap()
            .as_any()
            .downcast_ref::<LargeListArray>()
            .unwrap()
            .value(0);
        assert_eq!(arr.len(), expected);
        let a = arr
            .as_any()
            .downcast_ref::<Int32Array>()
            .unwrap()
            .slice(0, n);
        assert_eq!(a.null_count(), 0);
        a
    };
    let p = prefix("native", hours * 12, 61368 * 12);
    let t = prefix("temperature", hours, 61369);
    (p, t)
}
fn read(input: &Path, line: &str) -> Site {
    let (name, z) = line.split_once(' ').unwrap();
    let offset: i32 = z.parse().unwrap();
    assert!((-10..=-5).contains(&offset));
    let (p, t) = native(input, name, 35016);
    let days = (0..N)
        .map(|i| {
            let h = i * 24 + (-offset) as usize;
            let dt = date(2019, 1, 1) + Days::new(i as u64);
            let mut d = measure(&p.values()[12 * h..12 * (h + 24)], &t.values()[h..h + 24]);
            d.year = dt.year();
            d.month = dt.month0() as usize;
            d.dom = dt.day();
            d
        })
        .collect();
    Site {
        id: name.to_string(),
        days,
    }
}
fn write(path: &Path, columns: Vec<(&str, ArrayRef)>) {
    let batch = RecordBatch::try_from_iter(columns).unwrap();
    let mut w = ArrowWriter::try_new(File::create(path).unwrap(), batch.schema(), None).unwrap();
    w.write(&batch).unwrap();
    w.close().unwrap();
}
fn fixture(sites: &[Site], out: &Path) {
    let rows: Vec<_> = sites
        .iter()
        .flat_map(|s| s.days.iter().map(|d| (s.id.as_str(), d)))
        .collect();
    let int = |f: fn(&Day) -> i32| {
        Arc::new(Int32Array::from_iter_values(rows.iter().map(|(_, d)| f(d)))) as ArrayRef
    };
    write(
        &out.join("days.parquet"),
        vec![
            (
                "station",
                Arc::new(StringArray::from_iter_values(rows.iter().map(|r| r.0))),
            ),
            ("y", int(|d| d.year)),
            ("m", int(|d| d.month as i32 + 1)),
            ("dom", int(|d| d.dom as i32)),
            ("slots", int(|d| d.slots)),
            ("phase", int(|d| d.phase)),
            (
                "depth",
                Arc::new(Int32Array::from_iter(
                    rows.iter().map(|(_, d)| d.complete().then_some(d.rain)),
                )),
            ),
            (
                "peak",
                Arc::new(Int32Array::from_iter(
                    rows.iter().map(|(_, d)| d.complete().then_some(d.peak)),
                )),
            ),
            (
                "energy",
                Arc::new(Float64Array::from_iter(
                    rows.iter().map(|(_, d)| d.complete().then_some(d.energy)),
                )),
            ),
        ],
    );
}
mod gauge;
mod models;
fn main() {
    let a: Vec<_> = std::env::args().collect();
    let out = Path::new(&a[3]);
    if a[1].starts_with("forward-") {
        gauge::execute(&a[1], Path::new(&a[2]), out);
        return;
    }
    let lines = fs::read_to_string(out.join("sites")).unwrap();
    let sites: Vec<_> = lines
        .lines()
        .collect::<Vec<_>>()
        .par_iter()
        .map(|s| read(Path::new(&a[2]), s))
        .collect();
    assert_eq!(sites.len(), 118);
    match a[1].as_str() {
        "fixture" => fixture(&sites, out),
        "evaluate" => models::evaluate(&sites, out),
        _ => panic!("unknown mode"),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clocks() {
        let start = date(2019, 1, 1);
        assert_eq!(start + Days::new(424), date(2020, 2, 29));
        assert_eq!(start + Days::new(N as u64 - 1), date(2022, 12, 28));
        for offset in 5..=10 {
            assert!(N * 24 + offset <= 35016 && (N + 1) * 24 + offset > 35016);
        }
    }
    #[test]
    fn rolling() {
        let mut p = [0; 288];
        let mut t = [31; 24];
        p[0] = 10;
        p[11] = 20;
        p[16] = 30;
        p[287] = 10;
        let d = measure(&p, &t);
        assert_eq!((d.peak, d.rain), (50, 70));
        assert!(d.warm());
        t[2] = -9999;
        assert!(measure(&p, &t).warm());
        t[1] = 30;
        assert_eq!(measure(&p, &t).phase, 3);
        t[0] = -9999;
        assert_eq!(measure(&p, &t).phase, 2);
        p[200] = -1;
        assert!(!measure(&p, &t).complete());
        assert_eq!(measure(&[10; 288], &t).alpha(), 1. / 48.);
    }
}
