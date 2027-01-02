use super::*;

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/work-packages/20261225-observed-hourly-contract/artifacts")
}

fn example(name: &str) -> String {
    let station =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/mt-wilson-ca/ca046006.par");
    fs::read_to_string(fixtures().join(name))
        .unwrap()
        .replace("station.par", station.to_str().unwrap())
}

fn resolve(yaml: &str) -> Result<PreparedRun, RunspecError> {
    RunspecDocument::parse(yaml)?.resolve(&fixtures().join("inputs"))
}

fn vector(name: &str) -> Vec<f64> {
    fs::read(fixtures().join("inputs").join(name))
        .unwrap()
        .chunks_exact(8)
        .map(|v| f64::from_le_bytes(v.try_into().unwrap()))
        .collect()
}

#[test]
fn hourly_mappings_align_across_split_groups_and_years() {
    for name in ["inp.yaml", "frame.yaml"] {
        let run = resolve(&example(name)).unwrap();
        let Input::Mapped(d) = &run.observed else {
            panic!()
        };
        let h = run.hourly.as_ref().unwrap();
        let expected = vector("air.f64le");
        assert_eq!(expected.len(), h.air.len() * 24);
        let mut error = 0_f64;
        for (i, (v, w)) in h.air.as_flattened().iter().zip(expected).enumerate() {
            error = error.max((v - w).abs());
            assert!((v - w).abs() <= 5e-12, "slot {i}: {v} versus {w}");
        }
        eprintln!("{name}: max absolute error {error:e} degC");
        for ((x, y), day) in vector("normalized.f64le")
            .chunks_exact(24)
            .zip(&h.air)
            .zip(&d.days)
        {
            let low = x.iter().copied().reduce(f64::min).unwrap();
            let high = x.iter().copied().reduce(f64::max).unwrap();
            assert_eq!(y[x.iter().position(|&v| v == low).unwrap()], day.tmin);
            assert_eq!(y[x.iter().position(|&v| v == high).unwrap()], day.tmax);
            assert!(y.iter().all(|v| (day.tmin..=day.tmax).contains(v)));
        }
        assert_eq!(d.days.len(), 731);
        assert_eq!(d.days.iter().filter(|d| d.observed).count(), 730);
        assert!(!d.days[424].observed);
        assert_eq!(d.days[424].date.to_string(), "2020-02-29");
        assert_eq!(run.input_paths.len(), 3);
        assert!(run.generate_climate_v1().is_err());
        assert!(run.generate_climate_v2().is_err());
        assert!(fs::read_to_string(fixtures().join("preflight.txt"))
            .unwrap()
            .contains(&format!("{} {}", h.input_sha256, h.mapping.parquet)));
    }
}

#[test]
fn hourly_bad_donor_fails_during_resolution() {
    let yaml = example("inp.yaml");
    for (name, expected) in [
        ("duplicate", "row 25"),
        ("shuffled", "row 25"),
        ("gap", "row 25"),
        ("fraction", "row 1"),
        ("shift", "row 1"),
        ("null-time", "row 1"),
        ("nan", "row 9"),
        ("null", "row 5"),
        ("infinite", "row 10"),
        ("flat", "flat temperature"),
        ("partial", "17543 of 17544"),
        ("extra", "extra hourly"),
    ] {
        let error = resolve(&yaml.replace("hourly.parquet", &format!("{name}.parquet")))
            .unwrap_err()
            .to_string();
        assert!(error.contains(expected), "{name}: {error}");
    }
}

#[test]
fn hourly_requires_explicit_exclusive_authority() {
    let yaml = example("inp.yaml");
    for (from, to) in [
        ("observed_hourly_parquet_v1", "observed_parquet_v1"),
        (
            "observed_hourly_parquet_v1",
            "observed_parquet_wepppy_k10_v1",
        ),
        ("observed_hourly_parquet_v1", "stochastic_parquet_v1"),
        ("mode: observed", "mode: continuous"),
        ("  hourly:", "  prn: bad\n  hourly:"),
        (
            "timestamp_utc: start",
            "timestamp_utc: start\n    timestamp_utc: start",
        ),
        ("timestamp_utc: start", "timestamp_utc: air"),
        ("timestamp_utc: start", "timestamp_utc: Start"),
        ("column: air", "column: Air"),
        ("unit: K", "unit: F"),
        ("unit: K", "unit: K, unit: K"),
        ("-480", "-420"),
        ("-480", "-841"),
        ("bounded_smooth_v1", "auto"),
        ("hourly.parquet", "*.parquet"),
        ("hourly.parquet", "daily.prn.parquet"),
        ("source: synthetic-donor", "source: ''"),
        ("hourly.parquet", "[hourly.parquet]"),
        ("years: 2", "years: 1"),
        ("burn: 17", "burn: 100000"),
        (", parquet: site.cli.parquet", ""),
        ("  hourly:", "  hourly: null\n  more:"),
    ] {
        assert!(resolve(&yaml.replace(from, to)).is_err(), "{from} -> {to}");
    }
    let (base, rest) = yaml.split_once("  hourly:").unwrap();
    let output = rest.split_once("output:").unwrap().1;
    assert!(resolve(&format!("{base}output:{output}")).is_err());
}

#[test]
fn hourly_rejects_directory_and_output_hardlinks_before_install() {
    let tmp = std::env::temp_dir().join(format!("hourly-input-{}", std::process::id()));
    fs::create_dir(&tmp).unwrap();
    let yaml = example("inp.yaml");
    let load = |s: &str| RunspecDocument::parse(s)?.resolve(&tmp);
    let donor = tmp.join("hourly.parquet");
    let daily = tmp.join("daily.prn.parquet");
    fs::copy(fixtures().join("inputs/daily.prn.parquet"), &daily).unwrap();
    fs::create_dir(&donor).unwrap();
    assert!(load(&yaml).is_err());
    fs::remove_dir(&donor).unwrap();
    fs::copy(fixtures().join("inputs/hourly.parquet"), &donor).unwrap();
    let output = tmp.join("site.cli");
    for path in [&donor, &daily] {
        let before = fs::read(path).unwrap();
        fs::hard_link(path, &output).unwrap();
        let e = load(&yaml.replace("output: {", "output: {overwrite: true, "))
            .unwrap()
            .generate_and_write()
            .unwrap_err();
        assert!(e.to_string().contains("alias"), "{e}");
        assert_eq!(before, fs::read(path).unwrap());
        assert!(load(&yaml).unwrap().generate_and_write().is_err());
        fs::remove_file(&output).unwrap();
    }
    assert_eq!(fs::read_dir(&tmp).unwrap().count(), 2);
    fs::remove_dir_all(tmp).unwrap();
}

#[test]
fn missing_mapped_names_keep_role_context() {
    let yaml = example("inp.yaml");
    for (from, to, role) in [
        ("tdew_c: dew", "tdew_c: unknown", "TdewC"),
        ("column: air", "column: unknown", "air_temperature"),
    ] {
        let error = resolve(&yaml.replace(from, to)).unwrap_err().to_string();
        assert!(error.contains(role) && error.contains("unknown"), "{error}");
    }
}

#[test]
fn hourly_generation_preserves_daily_storm_draws_and_conditioning() {
    let yaml = example("inp.yaml");
    let (base, rest) = yaml.split_once("  hourly:").unwrap();
    let output = rest.split_once("output:").unwrap().1;
    let control = format!("{base}output:{output}")
        .replace("observed_hourly_parquet_v1", "observed_parquet_v1");
    for qc in ["faithful", "off"] {
        let daily = resolve(&format!("{control}qc_filter: {qc}\n")).unwrap();
        assert!(daily.generate_climate_v3().is_err());
        let original = daily.generate_output().unwrap();
        for variation in [
            yaml.clone(),
            yaml.replace("synthetic-donor", "another-source"),
            example("frame.yaml"),
        ] {
            let pair = resolve(&format!("{variation}qc_filter: {qc}\n")).unwrap();
            let generated = pair.generate_output().unwrap();
            assert_eq!(original.final_seeds, generated.final_seeds);
            assert_eq!(original.process, generated.process);
            assert_eq!(original.rows, generated.rows);
            let typed = pair.generate_climate_v3().unwrap();
            assert_eq!(typed.hourly_air_c.len(), 731);
            assert_eq!(typed.daily.legacy_cli, pair.generate().unwrap());
        }
    }
}

#[test]
fn hourly_rejects_altered_arrays_even_with_recomputed_digest() {
    let pair = resolve(&example("inp.yaml")).unwrap();
    let mut v = pair.generate_climate_v3().unwrap();
    let path = std::env::temp_dir().join(format!(
        "cligen-hourly-bad-{}.cli.parquet",
        std::process::id()
    ));
    let original = v.hourly_air_c[0];
    let expected = v.daily.provenance.clone();
    for i in 0..7 {
        v.hourly_air_c[0] = original;
        v.daily.provenance = expected.clone();
        let p = &mut v.daily.provenance;
        match i {
            0 => v.hourly_air_c[0][5] += 0.1,
            1 => v.hourly_air_c[0][0] = v.hourly_air_c[0][1],
            2 => v.hourly_air_c[0][1] = f64::NAN,
            3 => v.hourly_air_c[0][5] = 100.,
            4 => p.diagnostics.masked_days = 0,
            5 => p.provenance_schema_version = 2,
            _ => p.diagnostics.climate_header_sha256.clear(),
        }
        if i > 0 {
            p.diagnostics.hourly_air_sha256 = Some(hourly_digest(&v.hourly_air_c));
        }
        parquet_output::write_climate(
            File::create_new(&path).unwrap(),
            &v.daily,
            Some(&v.hourly_air_c),
        )
        .unwrap();
        assert!(
            parquet_output::read_cli_parquet_v3(&path).is_err(),
            "alteration {i}"
        );
        fs::remove_file(&path).unwrap();
    }
}
