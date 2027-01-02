use cligen_hourly_parquet::*;
use serde_json::{from_str, from_value, Value};

const GOOD: &str =
    include_str!("../../../docs/work-packages/20261231-quantized-parquet-qp1/fixtures/golden.json");
const BAD: &str = include_str!(
    "../../../docs/work-packages/20261231-quantized-parquet-qp1/fixtures/negative.json"
);
fn bytes(v: &Value) -> Vec<u8> {
    v.as_str()
        .unwrap()
        .as_bytes()
        .chunks_exact(2)
        .map(|x| u8::from_str_radix(std::str::from_utf8(x).unwrap(), 16).unwrap())
        .collect()
}
fn day<'a>(r: &Value, exact: &'a [u8]) -> EncodedDay<'a> {
    EncodedDay {
        masks: from_value(r["masks"].clone()).unwrap(),
        stats: from_value(r["stats"].clone()).unwrap(),
        totals: from_value(r["totals"].clone()).unwrap(),
        codes: std::array::from_fn(|i| bytes(&r["q8"][i]).try_into().unwrap()),
        exact,
    }
}
#[test]
fn golden() {
    let mut out = Samples::default();
    for r in from_str::<Vec<Value>>(GOOD).unwrap() {
        let exact = bytes(&r["exact_hours"]);
        day(&r, &exact).decode_into(&mut out).unwrap();
        for f in Field::ALL {
            for h in 0..24 {
                let expected = r["decoded"][f as usize][h].as_f64();
                let got = out.get(f, h);
                assert_eq!(got.is_none(), expected.is_none());
                if let Some(x) = expected {
                    assert!((got.unwrap() - x).abs() <= 1e-9)
                }
            }
        }
        assert_eq!(out.get(Field::Air, 24), None);
    }
}
#[test]
fn malformed() {
    let rows: Vec<Value> = from_str(GOOD).unwrap();
    for (id, op, i, n, reason) in
        from_str::<Vec<(String, String, usize, i32, String)>>(BAD).unwrap()
    {
        let r = rows.iter().find(|v| v["id"] == id).unwrap();
        let mut exact = bytes(&r["exact_hours"]);
        let mut d = day(r, &[]);
        match op.as_str() {
            "mask" => d.masks[i] = n as u32,
            "byte" => d.codes[i / 24][i % 24] = n as u8,
            "stat" => d.stats[i] = n as f32,
            "total" => d.totals[i] = n as f64,
            "exact" => exact[i] = n as u8,
            "truncate" => exact.truncate(exact.len() - n as usize),
            "infinity" => exact[1..9].copy_from_slice(&f64::INFINITY.to_le_bytes()),
            _ => panic!(),
        }
        d.exact = &exact;
        assert_eq!(
            d.decode_into(&mut Samples::default()).unwrap_err().detail,
            reason
        );
    }
}
#[test]
fn span_and_exact_support() {
    let mut d = EncodedDay {
        masks: [5, 0, 0, 0],
        ..Default::default()
    };
    let mut out = Samples::default();
    assert!(d.decode_into(&mut out).is_err());
    let mut bytes = [0; 193];
    bytes[0] = 8;
    d.masks[0] = 1;
    d.exact = &bytes;
    d.totals[0] = 1e-10;
    assert!(d.decode_into(&mut out).is_err());
    let mut wet = bytes;
    wet[1..9].copy_from_slice(&1e-10f64.to_le_bytes());
    d.exact = &wet;
    d.totals[0] = 0.;
    d.masks[1] = 1;
    assert!(d.decode_into(&mut out).is_err());
}
