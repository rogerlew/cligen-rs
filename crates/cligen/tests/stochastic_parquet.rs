//! A4a-STOCH continuous forcing, standalone conformance and publication.
use cligen::{
    par::ParFile,
    parquet_output::{read_cli_parquet_v1, read_cli_parquet_v2, read_stochastic_cli_parquet_v2},
    provenance::sha256_hex,
    runspec::{PreparedRun, RunspecDocument},
    station::StationDocumentV1,
};
use serde_json::Value;
use std::{
    fs,
    path::{Path, PathBuf},
};

const ORIGINAL: &str = include_str!(
    "../../../docs/work-packages/20261224-a4a-stochastic-parquet/artifacts/continuous.yaml"
);
const K10: &str =
    include_str!("../../../docs/work-packages/20261224-a4a-stochastic-parquet/artifacts/k10.yaml");
const PAR: &[u8] = include_bytes!("../../../fixtures/new-meadows-id/id106388.par");

struct Fixture(PathBuf);
impl Fixture {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("a4a-{name}-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        fs::write(dir.join("station.par"), PAR).unwrap();
        Self(dir)
    }
    fn run(&self, yaml: &str) -> PreparedRun {
        RunspecDocument::parse(yaml)
            .unwrap()
            .resolve(&self.0)
            .unwrap()
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn continuous_only_and_mandatory_parquet() {
    let schema = serde_json::from_str(include_str!(
        "../../../docs/specifications/runspec.schema.json"
    ))
    .unwrap();
    let validator = jsonschema::validator_for(&schema).unwrap();
    let check = |yaml: &str, valid: bool| {
        let v: Value = serde_yaml::from_str(yaml).unwrap();
        assert_eq!(validator.is_valid(&v), valid, "schema {yaml}");
        assert_eq!(
            RunspecDocument::parse(yaml)
                .and_then(|s| s.validate())
                .is_ok(),
            valid,
            "runspec {yaml}"
        );
    };
    for yaml in [ORIGINAL, K10] {
        check(yaml, true);
        check(&yaml.replace(", parquet: weather.cli.parquet", ""), false);
        check(&yaml.replace("weather.cli.parquet", "weather.tmp"), false);
        check(
            &yaml.replace("mode: continuous", "mode: observed\nobserved: {prn: x.prn}"),
            false,
        );
        check(&format!("{yaml}observed: {{prn: x.prn}}"), false);
        for mode in ["design_storm", "single_storm"] {
            check(
                &yaml.replace("mode: continuous", &format!("mode: {mode}")),
                false,
            );
        }
    }
    check(&K10.replace("burn: 17", "burn: 99999"), true);
    check(&K10.replace("burn: 17", "burn: 100000"), false);
}

fn schema(name: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/specifications")
        .join(format!("{name}.schema.json"));
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

#[test]
fn standalone_profiles_and_envelopes() {
    let mut registry = jsonschema::Registry::new();
    for name in ["provenance-v1", "quality-report-s2-m3", "provenance-v5"] {
        let s = schema(name);
        registry = registry.add(s["$id"].as_str().unwrap(), s.clone()).unwrap();
    }
    let validator = jsonschema::draft202012::options()
        .with_registry(&registry.prepare().unwrap())
        .build(&schema("quality-report-s6-m3"))
        .unwrap();
    for (spec, profile, base, days, cold, wet) in [
        (
            ORIGINAL,
            "stochastic_parquet_v1",
            "faithful_5_32_3",
            11322,
            9784,
            2411,
        ),
        (
            K10,
            "stochastic_parquet_wepppy_k10_v1",
            "wepppy_k10_v1",
            1461,
            1252,
            299,
        ),
    ] {
        let dir = Fixture::new(profile);
        let run = dir.run(spec);
        let legacy = dir.run(&spec.replace(profile, base));
        assert!(legacy.generate_stochastic_climate_v2().is_err());
        assert!(run.generate_climate_v1().is_err());
        assert!(run.generate_climate_v2().is_err());
        let expected = legacy.generate_climate_v1().unwrap();
        let result = run.generate_stochastic_climate_v2().unwrap();
        assert_eq!(result.process, expected.process);
        assert_eq!(
            result.legacy_cli.replace(
                &format!(" --generation-profile {}", profile.replace('_', "-")),
                if spec == K10 {
                    " --generation-profile wepppy-k10-v1"
                } else {
                    ""
                }
            ),
            expected.legacy_cli
        );
        let p = &result.provenance;
        assert_eq!(p.diagnostics.generated_days, days);
        assert_eq!(p.diagnostics.saturated_at_tmin, cold);
        assert_eq!(p.diagnostics.typed_wet_days, wet);
        assert_eq!(
            p.effective_runspec_sha256,
            sha256_hex(&serde_json::to_vec(&p.effective_runspec).unwrap())
        );
        assert_eq!(result.rows.len(), expected.rows.len());
        for (row, mut control) in result.rows.iter().zip(expected.rows) {
            control.run_id = p.effective_runspec_sha256.clone();
            control.generation_profile = profile.into();
            assert_eq!(row.fields, control);
            assert!(!row.source_observed);
        }
        run.generate_and_write().unwrap();
        let mut q: Value =
            serde_json::from_slice(&fs::read(run.quality_sidecar_path()).unwrap()).unwrap();
        validator.validate(&q).unwrap();
        assert_eq!(
            q["identity"]["provenance"],
            serde_json::to_value(p).unwrap()
        );
        q["identity"]["provenance"]["generation"]["rng_scheme"] =
            serde_json::json!(if spec == K10 {
                "cligen_randn_5_32_3"
            } else {
                "cligen_randn_wepppy_k10_v1"
            });
        assert!(!validator.is_valid(&q));
        let copy = dir.0.join("copy");
        fs::create_dir(&copy).unwrap();
        let path = copy.join("only.cli.parquet");
        fs::copy(run.parquet_path.as_ref().unwrap(), &path).unwrap();
        for file in [
            run.quality_sidecar_path(),
            run.provenance_sidecar_path(),
            run.output_path,
            run.parquet_path.unwrap(),
            dir.0.join("station.par"),
        ] {
            fs::remove_file(file).unwrap();
        }
        let read = read_stochastic_cli_parquet_v2(&path).unwrap();
        assert_eq!(read.header, result.header);
        assert_eq!(read.rows, result.rows);
        assert_eq!(read.provenance.diagnostics, p.diagnostics);
        assert!(read_cli_parquet_v1(&path).is_err());
        assert!(read_cli_parquet_v2(&path).is_err());
        let bytes = fs::read(&path).unwrap();
        for needle in [
            "\"provenance_schema_version\":5",
            "\"observed_days\":0",
            "\"station_observed_years\":",
            "\"text_wet_days\":",
            "\"saturated_at_tmin\":",
            "\"climate_header_sha256\":\"",
            "\"effective_runspec_sha256\":\"",
            "\"method\":\"melodist_h4_v1",
            "\"rng_scheme\":\"cligen_randn",
            "\"generation_profile\":\"stochastic",
            "\"observed_years\":",
        ] {
            let mut bad = bytes.clone();
            let i = bad
                .windows(needle.len())
                .position(|w| w == needle.as_bytes())
                .unwrap()
                + needle.trim_end_matches(['5', '0']).len();
            bad[i] = if bad[i] == b'9' { b'8' } else { b'9' };
            fs::write(&path, bad).unwrap();
            assert!(read_stochastic_cli_parquet_v2(&path).is_err(), "{needle}");
        }
    }
}

#[test]
fn document_qc_off_custom_echo_and_staging() {
    let dir = Fixture::new("document");
    let doc = StationDocumentV1::from_legacy_par(&ParFile::parse(PAR).unwrap()).unwrap();
    fs::write(dir.0.join("station.json"), doc.to_json_bytes().unwrap()).unwrap();
    let spec = K10
        .replace("par: station.par", "document: station.json")
        .replace("years: 4", "years: 1, interpolation: linear")
        .replace("burn: 17", "burn: 99999")
        .replace(
            "quality: true",
            "quality: false, command_echo: mine, overwrite: true",
        );
    let yaml = format!("{spec}qc_filter: off\n");
    let run = dir.run(&yaml);
    let parquet = run.parquet_path.as_ref().unwrap();
    fs::write(parquet, "old").unwrap();
    let stage = dir.0.join(".weather.cli.parquet.cligen-stage");
    fs::write(&stage, "reserved").unwrap();
    assert!(run.generate_and_write().is_err());
    assert_eq!(fs::read(parquet).unwrap(), b"old");
    assert!(!run.output_path.exists());
    fs::remove_file(stage).unwrap();
    run.generate_and_write().unwrap();
    let read = read_stochastic_cli_parquet_v2(parquet).unwrap();
    assert_eq!(read.header.burn, 99999);
    assert_eq!(read.header.interpolation, 1);
    assert_eq!(
        read.header.command_echo,
        "mine --generation-profile stochastic-parquet-wepppy-k10-v1 --qc-filter off"
    );
    assert!(!run.quality_sidecar_path().exists());
    let before = fs::read(parquet).unwrap();
    run.generate_and_write().unwrap();
    assert_eq!(fs::read(parquet).unwrap(), before);
    let alias = dir.run(&yaml.replace("cli: weather.cli,", "cli: station.json,"));
    assert!(alias.generate_and_write().is_err());
    assert_eq!(
        fs::read(dir.0.join("station.json")).unwrap(),
        doc.to_json_bytes().unwrap()
    );
    let mut changed = dir.run(&yaml);
    changed.generation_profile = dir
        .run(&yaml.replace("stochastic_parquet_wepppy_k10_v1", "wepppy_k10_v1"))
        .generation_profile;
    assert!(changed.generate_and_write().is_err());
}
