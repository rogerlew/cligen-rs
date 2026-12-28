use serde_json::json;
fn main() {
    let schema = serde_json::from_str(
        &std::fs::read_to_string("docs/specifications/ghcnh-comparison-v1.schema.json").unwrap(),
    )
    .unwrap();
    let v = jsonschema::validator_for(&schema).unwrap();
    let failure = json!({"version":1,"request_sha256":"0".repeat(64),"method":"MICE","status":"input_invalid"});
    let metrics = json!({"mae":0.7,"bias":-0.2,"rmse":1.0});
    let ok = json!({"version":1,"request_sha256":"1".repeat(64),"method":"PHIGI","status":"ok","sites":1,"days":2,"tmin_c":metrics,"tmax_c":metrics,"precip_mm":metrics,"elapsed_ms":2});
    assert!(v.is_valid(&ok));
    assert!(v.is_valid(&failure));
    let mut bad = vec![];
    for (key, val) in [
        ("extra", json!("test")),
        ("method", json!("unknown")),
        ("days", json!(0)),
        ("request_sha256", json!("0")),
        ("status", json!("run_failed")),
    ] {
        let mut x = ok.clone();
        x[key] = val;
        bad.push(x);
    }
    let mut x = ok.clone();
    x["tmin_c"]["code"] = json!("test");
    bad.push(x);
    let mut x = ok.clone();
    x["precip_mm"]["rmse"] = json!(-1);
    bad.push(x);
    let mut x = failure.clone();
    x["status"] = json!("ok");
    bad.push(x);
    let mut x = failure.clone();
    x["logs"] = json!("test");
    bad.push(x);
    for x in &bad {
        assert!(!v.is_valid(x));
    }
    println!(
        "2 valid examples accepted, {} invalid examples rejected",
        bad.len()
    );
}
