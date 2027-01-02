//! Independent hand-assigned codes and Node-calculated reference outputs.
use super::*;
use chrono::{DateTime, NaiveDate};

const GOLDEN: &str = include_str!(
    "../../../../docs/work-packages/20261231-quantized-parquet-qp1/fixtures/golden.json"
);
const NEGATIVE: &str = include_str!(
    "../../../../docs/work-packages/20261231-quantized-parquet-qp1/fixtures/negative.json"
);

fn bytes(v: &Value) -> Vec<u8> {
    v.as_str()
        .unwrap()
        .as_bytes()
        .chunks_exact(2)
        .map(|a| u8::from_str_radix(std::str::from_utf8(a).unwrap(), 16).unwrap())
        .collect()
}
fn stored(r: &Value) -> Row {
    Row {
        q: std::array::from_fn(|i| bytes(&r["q8"][i]).try_into().unwrap()),
        scale: 0.,
        exact: bytes(&r["exact_hours"]),
    }
}
fn source(r: &Value) -> Day {
    let mut d = Day::default();
    let masks: [u32; 4] = serde_json::from_value(r["masks"].clone()).unwrap();
    d.masks[0] = masks[0];
    d.masks[3] = masks[3];
    for (k, col) in d.x.iter_mut().enumerate() {
        for (h, x) in col.iter_mut().enumerate() {
            *x = r["input"][k][h].as_f64().unwrap_or(0.);
        }
    }
    d.encode();
    assert_eq!(d.masks, masks);
    assert_eq!(
        d.stats,
        serde_json::from_value::<[f32; 8]>(r["stats"].clone()).unwrap()
    );
    for (i, v) in d.totals.iter().enumerate() {
        assert!((v - r["totals"][i].as_f64().unwrap()).abs() < 1e-10);
    }
    d
}
#[test]
fn independently_coded_days() -> Result<()> {
    let p = Profile::parse("bounded-linear")?;
    for r in serde_json::from_str::<Vec<Value>>(GOLDEN)? {
        let d = source(&r);
        let epoch = NaiveDate::parse_from_str(r["date"].as_str().unwrap(), "%F")?
            .and_hms_opt(0, 0, 0)
            .unwrap()
            .and_utc()
            .timestamp();
        let offset = r["offset"].as_i64().unwrap();
        let first = epoch + (i64::from(d.masks[0].trailing_zeros()) - offset) * 3600;
        assert_eq!(
            first,
            DateTime::parse_from_rfc3339(r["first_utc"].as_str().unwrap())?.timestamp()
        );
        let row = Row::encode(&d, p, &mut Before::default());
        let gold = stored(&r);
        assert_eq!(row.q, gold.q, "{}", r["id"]);
        assert_eq!(row.exact, gold.exact, "{}", r["id"]);
        let x = gold.decode(d.stats, d.totals, d.masks, p)?;
        Audit::default().check(&d, &gold, &x)?;
        for (k, col) in x.iter().enumerate() {
            for (h, v) in col.iter().enumerate() {
                let value = &r["decoded"][k][h];
                if d.masks[if k == 6 { 3 } else { 0 }] >> h & 1 == 0 {
                    assert!(value.is_null());
                } else {
                    assert!((v - value.as_f64().unwrap()).abs() <= 1e-9);
                }
            }
        }
    }
    Ok(())
}
#[test]
fn malformed_rows() -> Result<()> {
    let p = Profile::parse("bounded-linear")?;
    let rows = serde_json::from_str::<Vec<Value>>(GOLDEN)?;
    for (id, op, i, n, expected) in
        serde_json::from_str::<Vec<(String, String, usize, i32, String)>>(NEGATIVE)?
    {
        let r = rows.iter().find(|r| r["id"] == id).unwrap();
        let mut d = source(r);
        let mut row = stored(r);
        match op.as_str() {
            "mask" => d.masks[i] = n as u32,
            "byte" => row.q[i / 24][i % 24] = n as u8,
            "stat" => d.stats[i] = n as f32,
            "total" => d.totals[i] = n as f64,
            "truncate" => row.exact.truncate(row.exact.len() - n as usize),
            "exact" => row.exact[i] = n as u8,
            "infinity" => row.exact[1..9].copy_from_slice(&f64::INFINITY.to_le_bytes()),
            _ => panic!("bad fixture"),
        }
        let err = row.decode(d.stats, d.totals, d.masks, p).unwrap_err();
        assert_eq!(err.to_string(), expected, "{id} {op} {i}");
    }
    Ok(())
}
