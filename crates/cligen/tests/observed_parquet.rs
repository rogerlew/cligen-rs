//! A3 offline YAML, source, generator and standalone Arrow conformance.
use cligen::{
    observed_parquet::Pair,
    parquet_output::{read_cli_parquet_v1, read_cli_parquet_v2},
    runspec::{load_runspec_file, PreparedRun, RunspecDocument},
};
use std::path::{Path, PathBuf};
use std::{fs, process::Command};

struct Fixture(PathBuf);
impl Fixture {
    fn new(name: &str) -> Self {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let source = root.join("docs/work-packages/20261223-a3-observed-parquet/artifacts");
        let path = std::env::temp_dir().join(format!("a3-{name}-{}", std::process::id()));
        fs::create_dir(&path).unwrap();
        fs::copy(
            root.join("fixtures/mt-wilson-ca/ca046006.par"),
            path.join("station.par"),
        )
        .unwrap();
        for f in fs::read_dir(source.join("inputs"))
            .unwrap()
            .chain(fs::read_dir(source).unwrap())
        {
            let f = f.unwrap();
            if matches!(
                f.path().extension().and_then(|s| s.to_str()),
                Some("yaml" | "parquet")
            ) {
                fs::copy(f.path(), path.join(f.file_name())).unwrap();
            }
        }
        Self(path)
    }
    fn yaml(&self, name: &str) -> String {
        fs::read_to_string(self.0.join(format!("{name}.yaml"))).unwrap()
    }
    fn resolve(&self, yaml: &str) -> PreparedRun {
        RunspecDocument::parse(yaml)
            .unwrap()
            .resolve(&self.0)
            .unwrap()
    }
    fn no_artifacts(&self) {
        for entry in fs::read_dir(&self.0).unwrap() {
            let name = entry.unwrap().file_name();
            let name = name.to_str().unwrap();
            assert!(!name.contains(".cli") && !name.starts_with('.'), "{name}");
        }
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn runspec_schema_and_semantic_validation_agree() {
    let dir = Fixture::new("schema");
    let schema = serde_json::from_str(include_str!(
        "../../../docs/specifications/runspec.schema.json"
    ))
    .unwrap();
    let validator = jsonschema::validator_for(&schema).unwrap();
    let check = |yaml: &str, expected: bool| {
        let value: serde_json::Value = serde_yaml::from_str(yaml).unwrap();
        assert_eq!(validator.is_valid(&value), expected, "schema: {yaml}");
        assert_eq!(
            RunspecDocument::parse(yaml)
                .and_then(|s| s.validate())
                .is_ok(),
            expected,
            "resolver: {yaml}"
        );
    };
    for name in ["site", "gridmet", "daymet", "prism", "prism-vpd", "vp"] {
        check(&dir.yaml(name), true)
    }
    let yaml = dir.yaml("site");
    let mapped = yaml.replace("observed_parquet_v1", "observed_parquet_wepppy_k10_v1");
    check(&mapped, true);
    check(
        &format!("{mapped}rng: {{burn: 99999}}\nqc_filter: off"),
        true,
    );
    check(&format!("{mapped}rng: {{burn: 100000}}"), false);
    check(
        &mapped.replace("observed_parquet_wepppy_k10_v1", "wepppy_k10_v1"),
        false,
    );
    check(&mapped.replace(", parquet: site.cli.parquet", ""), false);
    for (from, to) in [
        ("mode: observed", "mode: continuous"),
        ("observed_parquet_v1", "faithful_5_32_3"),
        ("generation_profile: observed_parquet_v1\n", ""),
        (", parquet: site.cli.parquet", ""),
        ("site.prn.parquet", "[site.prn.parquet]"),
        ("site.prn.parquet", "'*.parquet'"),
        ("site.prn.parquet", "a.prn"),
        ("site.prn.parquet", "site.prn.parquet\n  prn: a"),
        (
            "site.prn.parquet",
            "site.prn.parquet\n  wind: extra.parquet",
        ),
        ("location: station", "location: [39, -120, 2057]"),
        ("location: station", "location: {station: null}"),
        (
            "location: station",
            "location: {latitude_deg: 91, longitude_deg: 60, elevation_m: 40}",
        ),
        ("site-42", "''"),
        ("site-42", "42"),
        ("gregorian_v1", "masked_gregorian_v1"),
        ("    wind_velocity_m_s: speed\n", ""),
        ("    rhmin_pct: humidity_low\n", ""),
        (
            "rhmax_pct: humidity_high",
            "rhmax_pct: humidity_high\n    vp_pa: x",
        ),
        ("tmin_c: low", "tmin_c: {column: low, unit: celsius}"),
        ("date: day", "date: {column: day, unit: date}"),
        ("date: day", "date: 0"),
        ("date: day", "date: day\n    strange: more"),
        ("date: day", "date: day\n    source_observed: extra"),
        ("melodist_h4_v1", "daily_tdew_v1"),
    ] {
        check(&yaml.replace(from, to), false)
    }
    for edit in [
        "precip_mm: low",
        "precip_mm: low\n    precip_mm: rain_and_snow",
        "precip_mm: low\n    !precip_mm null: rain_and_snow",
    ] {
        assert!(
            RunspecDocument::parse(&yaml.replace("precip_mm: rain_and_snow", edit))
                .and_then(|s| s.validate())
                .is_err()
        );
    }
    dir.no_artifacts();
}

#[test]
fn calendar_masks_and_bad_sources_fail_before_publication() {
    let dir = Fixture::new("fail");
    let yaml = dir.yaml("vp");
    for bad in [
        "duplicate",
        "gap",
        "raw-leap",
        "nonmidnight",
        "mask-null",
        "mask-int",
        "nan",
        "dry-null",
        "underflow",
        "inexact",
        "missing",
    ] {
        let error = RunspecDocument::parse(&yaml.replace("vp.parquet", &format!("{bad}.parquet")))
            .unwrap()
            .resolve(&dir.0)
            .unwrap_err()
            .to_string();
        assert!(error.contains(&format!("{bad}.parquet")), "{error}");
        if bad == "dry-null" {
            assert!(
                error.contains("pressure") && error.contains("2020-02-29") && error.contains("60"),
                "{error}"
            );
        }
    }
    for bad in [
        dir.yaml("prism-vpd")
            .replace("prism-vpd.prn.parquet", "prism.prn.parquet"),
        dir.yaml("site").replace("years: 1", "years: 2"),
        dir.yaml("site").replace("2020", "2019"),
        dir.yaml("site").replace("speed", "missing"),
        format!("{yaml}\nrng: {{burn: 2147483647}}"),
    ] {
        assert!(RunspecDocument::parse(&bad)
            .and_then(|s| s.resolve(&dir.0))
            .is_err());
    }
    let run = dir.resolve(
        &yaml
            .replace("vp.parquet", "overflow.parquet")
            .replace("output: {", "output: {quality: false, "),
    );
    assert!(run.generate_and_write().is_err());
    dir.no_artifacts();
}

#[test]
fn masked_sub_prn_storm_and_quality_survive_standalone_readback() {
    let dir = Fixture::new("trace");
    let run = dir.resolve(&dir.yaml("vp"));
    assert!(run.generate_climate_v1().is_err());
    assert_eq!((run.begin_year, run.years), (Some(2020), Some(1)));
    let generated = run.generate_climate_v2().unwrap();
    assert_eq!(run.generate().unwrap(), generated.legacy_cli);
    let diag = &generated.provenance.diagnostics;
    assert_eq!((diag.typed_wet_days, diag.text_wet_days), (1, 0));
    assert_eq!((diag.observed_days, diag.masked_days), (365, 1));
    assert!(!generated.rows[59].source_observed);
    assert_eq!(generated.rows[0].fields.precip_mm, 0.02);
    assert!(generated.rows[0].fields.duration_h > 0.);
    assert_eq!(generated.header.latitude_deg, 39.13545);
    let Pair::RhPct { min, max } = generated.rows[0].humidity else {
        panic!()
    };
    assert!((min - 40.6551747950).abs() < 5e-11 && (max - 81.8330605565).abs() < 5e-11);
    let output = Command::new(env!("CARGO_BIN_EXE_cligen"))
        .arg("run")
        .arg(dir.0.join("vp.yaml"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: serde_json::Value =
        serde_json::from_slice(&fs::read(run.quality_sidecar_path()).unwrap()).unwrap();
    assert_eq!(report["quality_report_schema_version"], 3);
    assert_eq!(report["metrics_version"], 3);
    assert_eq!(
        report["identity"]["provenance"],
        serde_json::to_value(&generated.provenance).unwrap()
    );
    assert_eq!(report["par_convergence"]["observed_passthrough"], true);
    assert_eq!(report["process"]["qc_filter"], "faithful");
    let out = dir.0.join("alone");
    fs::create_dir(&out).unwrap();
    let path = out.join("v2.cli.parquet");
    fs::rename(run.parquet_path.unwrap(), &path).unwrap();
    assert!(read_cli_parquet_v1(&path).is_err());
    let climate = read_cli_parquet_v2(&path).unwrap();
    assert_eq!(generated.header, climate.header);
    assert_eq!(generated.rows, climate.rows);
    assert_eq!(climate.provenance.artifact.content_sha256, None);
    assert!(
        RunspecDocument::parse(&dir.yaml("vp").replace("vp.parquet", "alone/v2.cli.parquet"))
            .unwrap()
            .resolve(&dir.0)
            .unwrap_err()
            .to_string()
            .contains("CLIGEN climate")
    );
}

#[test]
fn direct_snappy_frames_have_equal_weather_and_distinct_lineage() {
    let dir = Fixture::new("snappy");
    let run = |yaml: &str| dir.resolve(yaml).generate_climate_v2().unwrap();
    let site = dir.yaml("site");
    let original = run(&site);
    assert!(original
        .header
        .command_echo
        .contains("--observed-parquet=site.prn.parquet"));
    for yaml in [
        dir.yaml("gridmet"),
        site.replace("site-42", "a new producer"),
        site.replace("site.prn.parquet", "masked.parquet")
            .replace("gregorian_v1", "masked_gregorian_v1")
            .replace("date: day", "date: day\n    source_observed: measured"),
    ] {
        let mut other = run(&yaml);
        assert_ne!(
            original.provenance.effective_runspec_sha256,
            other.provenance.effective_runspec_sha256
        );
        assert_eq!(other.process, original.process);
        for (i, (a, b)) in original.rows.iter().zip(&mut other.rows).enumerate() {
            b.fields.run_id.clone_from(&a.fields.run_id);
            assert_eq!(a.fields, b.fields, "day {}", i + 1);
            assert_eq!(a.humidity, b.humidity);
            assert_eq!(
                b.source_observed,
                i != 365 || !yaml.contains("masked.parquet")
            );
        }
    }
    let td = run(&dir.yaml("daymet"));
    assert_eq!(td.rows[0].fields.tdew_c, 0.);
    let vp = run(&dir
        .yaml("daymet")
        .replace("daily_tdew_v1", "daily_vp_v1")
        .replace("tdew_c: \"tdew(degc)\"", "vp_pa: \"vp(Pa)\""));
    assert_ne!(vp.rows[0].humidity, td.rows[0].humidity);
    let prism = run(&dir.yaml("prism-vpd"));
    assert_eq!(
        prism.rows[0].fields.solar_langley_day,
        8.368 * (1_000_000. / 41840.)
    );
    assert_eq!(
        prism.rows[0].humidity,
        Pair::VpdPa {
            min: 150.,
            max: 400.
        }
    );
}

#[test]
fn collisions_preserve_existing_inputs_and_requested_outputs() {
    let dir = Fixture::new("paths");
    let spec = dir.yaml("site").replace(
        "output: {",
        "output: {overwrite: true, quality: false, command_echo: custom, ",
    );
    for collision in [
        "station.par",
        "site.prn.parquet",
        "site.yaml",
        "missing/file",
    ] {
        fs::write(
            dir.0.join("site.yaml"),
            spec.replace("cli: site.cli,", &format!("cli: {collision},")),
        )
        .unwrap();
        assert!(load_runspec_file(&dir.0.join("site.yaml"))
            .unwrap()
            .generate_and_write()
            .is_err());
    }
    let run = dir.resolve(&spec);
    let stage = dir.0.join(".site.cli.cligen-stage");
    fs::write(&stage, b"reserved").unwrap();
    assert!(run.generate_and_write().is_err());
    assert_eq!(fs::read(&stage).unwrap(), b"reserved");
    fs::remove_file(&stage).unwrap();
    fs::hard_link(dir.0.join("station.par"), &run.output_path).unwrap();
    assert!(run.generate_and_write().is_err());
    fs::remove_file(&run.output_path).unwrap();
    dir.no_artifacts();
    run.generate_and_write().unwrap();
    let cli = fs::read_to_string(&run.output_path).unwrap();
    assert!(cli.contains("custom --generation-profile observed-parquet-v1"));
    assert!(!run.quality_sidecar_path().exists());
    assert!(dir
        .resolve(&dir.yaml("gridmet").replace("gridmet.cli", "site.cli"))
        .generate_and_write()
        .is_err());
    run.generate_and_write().unwrap();
    assert_eq!(cli, fs::read_to_string(&run.output_path).unwrap());
}

#[test]
fn bad_donor_and_burn_are_rejected_before_rng() {
    let dir = Fixture::new("donor");
    let yaml = dir.yaml("site");
    let path = dir.0.join("station.par");
    let donor = fs::read_to_string(&path).unwrap();
    fs::write(&path, donor.replace("YEARS= 40", "YEARS= -1")).unwrap();
    assert!(RunspecDocument::parse(&yaml)
        .unwrap()
        .resolve(&dir.0)
        .unwrap_err()
        .to_string()
        .contains("donor"));
    assert!(
        RunspecDocument::parse(&format!("{yaml}\nrng: {{burn: 100000}}"))
            .unwrap()
            .validate()
            .is_err()
    );
    dir.no_artifacts();
}

#[test]
fn readback_rejects_altered_header_and_saturation_counts() {
    let dir = Fixture::new("tamper");
    let run = dir.resolve(&dir.yaml("site"));
    run.generate_and_write().unwrap();
    let path = run.parquet_path.unwrap();
    let source = fs::read(&path).unwrap();
    for (field, to) in [
        ("\"saturated_at_tmin\":0", b'1'),
        ("\"observed_years\":40", b'1'),
        ("\"provenance_schema_version\":2", b'3'),
    ] {
        let mut modified = source.clone();
        let offset = modified
            .windows(field.len())
            .position(|window| window == field.as_bytes())
            .unwrap();
        modified[offset + field.len() - 1] = to;
        fs::write(&path, modified).unwrap();
        assert!(read_cli_parquet_v2(&path).is_err(), "{field}");
    }
}

#[test]
fn k10_mapped_readback_and_draws() {
    let dir = Fixture::new("k10");
    for name in ["site", "vp"] {
        for n in [0, 17] {
            let yaml = format!("{}rng: {{burn: {n}}}\n", dir.yaml(name));
            let old = dir.resolve(&yaml).generate_climate_v2().unwrap();
            let spec = yaml
                .replace("observed_parquet_v1", "observed_parquet_wepppy_k10_v1")
                .replace(
                    "output: {",
                    "output: {overwrite: true, command_echo: custom, ",
                );
            let path = dir.0.join("test.yaml");
            fs::write(&path, &spec).unwrap();
            let run = dir.resolve(&spec);
            let k = run.generate_climate_v2().unwrap();
            assert_ne!(
                old.provenance.effective_runspec_sha256,
                k.provenance.effective_runspec_sha256
            );
            let mut draws = old.process.randn_draws;
            draws[9] += n;
            assert_eq!(k.process.randn_draws, draws);
            assert_eq!(k.rows.len(), 366);
            // First timepk result from the controlled fork for the same donor.
            let first = k.rows.iter().find(|r| r.fields.precip_mm > 0.0).unwrap();
            let bits = if n == 0 { 1033743336 } else { 1026584216 };
            assert_eq!(
                first.fields.time_to_peak_fraction,
                f64::from(f32::from_bits(bits))
            );
            let mut changed = 0;
            for (a, b) in old.rows.iter().zip(&k.rows) {
                let mut row = a.clone();
                row.fields.run_id.clone_from(&b.fields.run_id);
                row.fields.generation_profile = "observed_parquet_wepppy_k10_v1".into();
                if row.fields.time_to_peak_fraction != b.fields.time_to_peak_fraction {
                    changed += 1;
                }
                row.fields.time_to_peak_fraction = b.fields.time_to_peak_fraction;
                assert_eq!(&row, b);
            }
            assert_eq!(changed > 0, n > 0);
            assert_eq!(k.rows[59].source_observed, name == "site");
            for _ in 0..2 {
                assert!(Command::new(env!("CARGO_BIN_EXE_cligen"))
                    .arg("run")
                    .arg(&path)
                    .status()
                    .unwrap()
                    .success());
                let read = read_cli_parquet_v2(&dir.0.join(format!("{name}.cli.parquet"))).unwrap();
                assert_eq!(read.rows, k.rows);
                assert_eq!(read.provenance.provenance_schema_version, 4);
                assert!(read
                    .header
                    .command_echo
                    .ends_with("--generation-profile observed-parquet-wepppy-k10-v1"));
                let report: serde_json::Value = serde_json::from_slice(
                    &fs::read(dir.0.join(format!("{name}.cli.quality.json"))).unwrap(),
                )
                .unwrap();
                assert_eq!(report["quality_report_schema_version"], 5);
                assert_eq!(
                    report["identity"]["provenance"]["generation"]["rng_scheme"],
                    "cligen_randn_wepppy_k10_v1"
                );
            }
        }
    }
}

#[test]
fn k10_legacy_profile_owns_version_scheme_and_marker() {
    use cligen::{provenance::RngSchemeV1, quality::QualityReport};
    let dir = Fixture::new("legacy-k10");
    for (n, qc) in [(0, "faithful"), (17, "off")] {
        let yaml=format!("cligen_runspec: 1\nstation: {{par: station.par}}\nmode: continuous\nsimulation: {{begin_year: 1, years: 2}}\nrng: {{burn: {n}}}\nqc_filter: {qc}\noutput: {{cli: climate.cli, parquet: climate.cli.parquet, overwrite: true, command_echo: 'custom --generation-profile fast-batch-v0'}}\n");
        let old = dir.resolve(&yaml).generate_climate_v1().unwrap();
        let spec = format!("{yaml}generation_profile: wepppy_k10_v1\n");
        let run = dir.resolve(&spec);
        run.generate_and_write().unwrap();
        let read = read_cli_parquet_v1(&dir.0.join("climate.cli.parquet")).unwrap();
        assert!(read
            .rows
            .iter()
            .all(|r| r.generation_profile == "wepppy_k10_v1"));
        let p = read.provenance;
        assert_ne!(
            p.effective_runspec_sha256,
            old.provenance.effective_runspec_sha256
        );
        assert_eq!(p.provenance_schema_version, 3);
        assert_eq!(p.generation.rng_scheme, RngSchemeV1::WepppyK10V1);
        assert_eq!(p.generation.burn_per_stream, n);
        if n == 0 {
            assert_eq!(
                old.legacy_cli.lines().skip(15).collect::<Vec<_>>(),
                fs::read_to_string(dir.0.join("climate.cli"))
                    .unwrap()
                    .lines()
                    .skip(15)
                    .collect::<Vec<_>>()
            );
        }
        let mut bad = p.clone();
        bad.provenance_schema_version = 1;
        assert!(bad.validate().is_err());
        bad = p.clone();
        bad.generation.rng_scheme = RngSchemeV1::CligenRandn5323;
        assert!(bad.validate().is_err());
        bad = p;
        bad.effective_runspec.output.command_echo = "custom".into();
        bad.effective_runspec_sha256 = bad.effective_runspec.sha256().unwrap();
        assert!(bad.validate().is_err());
        let mut report =
            QualityReport::parse_json(&fs::read(run.quality_sidecar_path()).unwrap()).unwrap();
        assert_eq!(report.quality_report_schema_version, 4);
        report.quality_report_schema_version = 2;
        assert!(report.validate().is_err());
        report.quality_report_schema_version = 4;
        report.null_run_only_surfaces();
        report.validate().unwrap();
    }
}

#[test]
fn unsupported_k10_combinations_fail_cli_and_schema() {
    let dir = Fixture::new("reject-k10");
    let schema = serde_json::from_str(include_str!(
        "../../../docs/specifications/runspec.schema.json"
    ))
    .unwrap();
    let validator = jsonschema::validator_for(&schema).unwrap();
    let storm = include_str!("fixtures/runspec/new-meadows-id-single-storm-seed17/inp.yaml")
        .replace(
            "../../../../../../fixtures/new-meadows-id/id106388.par",
            "station.par",
        );
    let prn="cligen_runspec: 1\nstation: {par: station.par}\nmode: observed\nobserved: {prn: ws.prn}\noutput: {cli: out.cli}\n";
    for yaml in [
        format!("{storm}generation_profile: wepppy_k10_v1\n"),
        format!("{prn}generation_profile: wepppy_k10_v2\n"),
        format!("{prn}generation_profile: observed_parquet_wepppy_k10_v1\n"),
        format!("{prn}generation_profile: wepppy_k10_v1\nrng: {{burn: 2147483648}}"),
        dir.yaml("site")
            .replace("observed_parquet_v1", "wepppy_k10_v1"),
    ] {
        let val: serde_json::Value = serde_yaml::from_str(&yaml).unwrap();
        assert!(!validator.is_valid(&val), "{yaml}");
        assert!(RunspecDocument::parse(&yaml)
            .and_then(|d| d.validate())
            .is_err());
        let path = dir.0.join("reject.yaml");
        fs::write(&path, yaml).unwrap();
        let output = Command::new(env!("CARGO_BIN_EXE_cligen"))
            .arg("validate")
            .arg(path)
            .output()
            .unwrap();
        assert!(!output.status.success());
    }
    dir.no_artifacts();
}

#[test]
fn k10_one_day_prn_eof_preserves_nullable_quality_groups() {
    let dir = Fixture::new("short-k10");
    let line = include_str!("../../../fixtures/mt-wilson-ca/ws.prn")
        .lines()
        .next()
        .unwrap();
    fs::write(dir.0.join("short.prn"), format!("{line}\n")).unwrap();
    let yaml="cligen_runspec: 1\nstation: {par: station.par}\nmode: observed\nobserved: {prn: short.prn}\ngeneration_profile: wepppy_k10_v1\noutput: {cli: short.cli}\n";
    let run = dir.resolve(yaml);
    run.generate_and_write().unwrap();
    let report =
        cligen::quality::QualityReport::parse_json(&fs::read(run.quality_sidecar_path()).unwrap())
            .unwrap();
    assert_eq!(report.identity.content.days, 1);
    assert!(
        report.interannual.is_none()
            && report.par_convergence.is_none()
            && report.covariation.is_none()
    );
}
