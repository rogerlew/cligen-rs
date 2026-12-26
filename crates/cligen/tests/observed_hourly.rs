//! CLI, schema and standalone reader exercise for paired forcing.
use cligen::parquet_output::{
    read_cli_parquet_v1, read_cli_parquet_v2, read_cli_parquet_v3, read_stochastic_cli_parquet_v2,
};
use std::{fs, path::Path, process::Command};

#[test]
fn paired_runspec_and_schema_agree() {
    let schema = serde_json::from_str(include_str!(
        "../../../docs/specifications/runspec.schema.json"
    ))
    .unwrap();
    let validator = jsonschema::validator_for(&schema).unwrap();
    let yaml = include_str!(
        "../../../docs/work-packages/20261225-observed-hourly-contract/artifacts/inp.yaml"
    );
    let mut base: serde_json::Value = serde_yaml::from_str(yaml).unwrap();
    let check = |v: &serde_json::Value, expected: bool| {
        assert_eq!(validator.is_valid(v), expected, "{v}");
        assert_eq!(
            cligen::runspec::RunspecDocument::parse(&v.to_string())
                .and_then(|s| s.validate())
                .is_ok(),
            expected,
            "{v}"
        );
    };
    check(&base, true);
    for (path, value) in [
        ("/observed/hourly/air_temperature/unit", "fahrenheit"),
        ("/observed/hourly/method", "auto"),
        ("/generation_profile", "observed_parquet_v1"),
        ("/generation_profile", "observed_parquet_wepppy_k10_v1"),
        ("/generation_profile", "faithful_5_32_3"),
        ("/mode", "continuous"),
    ] {
        let mut bad = base.clone();
        *bad.pointer_mut(path).unwrap() = value.into();
        check(&bad, false);
    }
    base["observed"].as_object_mut().unwrap().remove("hourly");
    check(&base, false);
    base["generation_profile"] = "observed_parquet_v1".into();
    check(&base, true);
}

#[test]
fn standalone_v3_overwrite_and_version_isolation() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let files = root.join("docs/work-packages/20261225-observed-hourly-contract/artifacts");
    let tmp = std::env::temp_dir().join(format!("hourly-cli-{}", std::process::id()));
    fs::create_dir(&tmp).unwrap();
    for n in ["daily.prn.parquet", "hourly.parquet"] {
        fs::copy(files.join("inputs").join(n), tmp.join(n)).unwrap();
    }
    fs::copy(
        root.join("fixtures/mt-wilson-ca/ca046006.par"),
        tmp.join("station.par"),
    )
    .unwrap();
    let spec = tmp.join("inp.yaml");
    let yaml = fs::read_to_string(files.join("inp.yaml")).unwrap();
    let run = |action: &str, y: &str, ok: bool| {
        fs::write(&spec, y).unwrap();
        let result = Command::new(env!("CARGO_BIN_EXE_cligen"))
            .args([action, "inp.yaml"])
            .current_dir(&tmp)
            .output()
            .unwrap();
        assert_eq!(
            result.status.success(),
            ok,
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
    };
    let path = tmp.join("site.cli.parquet");
    run("validate", &yaml, true);
    assert!(!path.exists());
    run("run", &yaml, true);
    let bytes = fs::read(&path).unwrap();
    run("run", &yaml, false);
    let replace = yaml.replace("output: {", "output: {overwrite: true, ");
    run(
        "run",
        &replace.replace("utc_offset_minutes: -480", "utc_offset_minutes: 480"),
        false,
    );
    assert_eq!(bytes, fs::read(&path).unwrap());
    run("run", &replace, true);
    assert!(read_cli_parquet_v1(&path).is_err());
    assert!(read_cli_parquet_v2(&path).is_err());
    assert!(read_stochastic_cli_parquet_v2(&path).is_err());
    let v = read_cli_parquet_v3(&path).unwrap();
    assert_eq!(v.daily.rows.len(), 731);
    assert_eq!(v.hourly_air_c.len(), 731);
    let alone = tmp.join("standalone");
    fs::create_dir(&alone).unwrap();
    let copy = alone.join("site.cli.parquet");
    fs::rename(&path, &copy).unwrap();
    assert_eq!(
        v.hourly_air_c,
        read_cli_parquet_v3(&copy).unwrap().hourly_air_c
    );
    let (prefix, rest) = replace.split_once("  hourly:").unwrap();
    let daily = format!("{prefix}output:{}", rest.split_once("output:").unwrap().1)
        .replace("observed_hourly_parquet_v1", "observed_parquet_v1");
    run("run", &daily, true);
    assert!(read_cli_parquet_v3(&path).is_err());
    fs::remove_dir_all(tmp).unwrap();
}
