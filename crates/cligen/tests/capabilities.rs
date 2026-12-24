use std::process::Command;

#[test]
fn published_probe_remains_pinned_to_its_release() {
    let schema: serde_json::Value = serde_json::from_str(include_str!(
        "../../../docs/specifications/executable-metadata-v2.schema.json"
    ))
    .unwrap();
    let expected: serde_json::Value =
        serde_json::from_slice(include_bytes!("../schemas/capabilities-v2.json")).unwrap();
    assert_eq!(expected, schema["properties"]["features"]["const"]);
    assert_eq!(
        env!("CARGO_PKG_VERSION"),
        schema["properties"]["package_version"]["const"]
    );
}

#[test]
fn probe_is_deterministic_and_matches_the_development_contract() {
    let schema: serde_json::Value = serde_json::from_str(include_str!(
        "../../../docs/specifications/capabilities-v3.schema.json"
    ))
    .unwrap();
    let expected = include_bytes!("../schemas/capabilities-v3.json");
    for _ in 0..2 {
        let output = Command::new(env!("CARGO_BIN_EXE_cligen"))
            .args(["capabilities", "--json"])
            .output()
            .unwrap();
        assert!(output.status.success());
        assert!(output.stderr.is_empty());
        assert_eq!(output.stdout, expected);
        let parsed: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(parsed, schema["const"]);
        assert_eq!(parsed["capabilities_version"], 3);
    }
}

#[test]
fn probe_rejects_missing_format_or_extra_arguments() {
    for args in [
        vec!["capabilities"],
        vec!["capabilities", "--json", "weather.yaml"],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_cligen"))
            .args(args)
            .output()
            .unwrap();
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
    }
}
