use std::path::{Path, PathBuf};
use std::process::Command;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}

const GOLDENS: [&str; 12] = [
    "new-meadows-id-seed0",
    "new-meadows-id-seed17",
    "jeogla-au-seed0",
    "jeogla-au-seed17",
    "mt-wilson-ca-observed-seed0",
    "mt-wilson-ca-observed-seed17",
    "fish-springs-ut-observed-padded-seed0",
    "fish-springs-ut-observed-padded-seed17",
    "fish-springs-ut-observed-truncated-seed0",
    "fish-springs-ut-observed-truncated-seed17",
    "new-meadows-id-single-storm-seed0",
    "new-meadows-id-single-storm-seed17",
];

#[test]
fn cligen_binary_runs_all_golden_runspecs_byte_identically() {
    let root = repo_root();
    let binary = env!("CARGO_BIN_EXE_cligen");
    let output_dir = root.join("target/runspec-goldens");
    std::fs::create_dir_all(&output_dir).unwrap();
    for case in GOLDENS {
        let inp = root
            .join("crates/cligen/tests/fixtures/runspec")
            .join(case)
            .join("inp.yaml");
        let output = output_dir.join(format!("{case}.cli"));
        let sidecar = output_dir.join(format!("{case}.cli.quality.json"));
        let _ = std::fs::remove_file(&output);
        let _ = std::fs::remove_file(&sidecar);
        let validation = Command::new(binary)
            .args(["validate", inp.to_str().unwrap()])
            .output()
            .unwrap();
        assert!(
            validation.status.success(),
            "{case}: validate failed: {}",
            String::from_utf8_lossy(&validation.stderr)
        );
        assert!(
            !output.exists(),
            "{case}: validate must not create or stat the output"
        );
        let run = Command::new(binary)
            .args(["run", inp.to_str().unwrap()])
            .output()
            .unwrap();
        assert!(
            run.status.success(),
            "{case}: run failed: {}",
            String::from_utf8_lossy(&run.stderr)
        );
        let golden = std::fs::read(
            root.join("docs/work-packages/20260709-golden-fixture-harness/artifacts/goldens")
                .join(format!("{case}.cli")),
        )
        .unwrap();
        assert_eq!(std::fs::read(&output).unwrap(), golden, "{case}");
        // SPEC-QUALITY-REPORT: the sidecar appears by default without
        // altering the `.cli` byte stream (asserted golden above).
        assert!(
            sidecar.exists(),
            "{case}: default run must emit the quality sidecar"
        );
        std::fs::remove_file(output).unwrap();
        std::fs::remove_file(sidecar).unwrap();
    }
}

#[test]
fn k10_matches_deployed_daily_bytes_including_trailer() {
    use sha2::{Digest, Sha256};
    let root = repo_root();
    let dir = root.join(format!("target/k10-replay-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let vectors = [
        (
            "new-meadows-id",
            "None",
            "cc8c7065283fc62e8f717ad57ab48320359b7577a2dfb56592ed49d2506a8cb3",
        ),
        (
            "new-meadows-id",
            "0",
            "cc8c7065283fc62e8f717ad57ab48320359b7577a2dfb56592ed49d2506a8cb3",
        ),
        (
            "new-meadows-id",
            "17",
            "4d230d710a720fbfae0f7194a8f7a82a50c366d58e94e1bb7780d3cb29cd7d8e",
        ),
        (
            "new-meadows-id",
            "12345",
            "fcb83068a49dff4daac75a1eb0b88994aac9be7749d753cb6beb3f230451b7ba",
        ),
        (
            "new-meadows-id",
            "99999",
            "497d29ddbe3aace0cc2851a611dc1545da58e7cab74b46c12a927c1703a9ee11",
        ),
        (
            "mt-wilson-ca-observed",
            "None",
            "d18bb885d68d7a6c5c362a0eb44afb3d42f658fc9820930f4eed51c1ad9b5c76",
        ),
        (
            "mt-wilson-ca-observed",
            "0",
            "d18bb885d68d7a6c5c362a0eb44afb3d42f658fc9820930f4eed51c1ad9b5c76",
        ),
        (
            "mt-wilson-ca-observed",
            "17",
            "be988431a7cee8b2792a99ae49a8c350a1052ba515928d7d1baa7b3f8bedc172",
        ),
        (
            "mt-wilson-ca-observed",
            "12345",
            "28ad31b54de5a92ee129b588d9469dcceb59f22976d59acb7685cd43800e8a11",
        ),
        (
            "mt-wilson-ca-observed",
            "99999",
            "cdc420deabd57dc4be9ae956e8843d2b691b3c92f668b45d6ba67167c20c4089",
        ),
    ];
    for (case, burn, expected) in vectors {
        let template = root.join(format!(
            "crates/cligen/tests/fixtures/runspec/{case}-seed17/inp.yaml"
        ));
        let mut yaml = std::fs::read_to_string(template)
            .unwrap()
            .replace("../../../../../../fixtures/", "../../fixtures/")
            .replace(
                &format!("../../../../../../target/runspec-goldens/{case}-seed17.cli"),
                "out.cli",
            )
            .replace("-r17 ", "custom ")
            .replace("rng:\n  burn: 17", "generation_profile: wepppy_k10_v1");
        if burn != "None" {
            yaml.push_str(&format!("rng: {{burn: {burn}}}\n"));
        }
        let path = dir.join("run.yaml");
        std::fs::write(&path, yaml).unwrap();
        let output = dir.join("out.cli");
        let _ = std::fs::remove_file(&output);
        let run = Command::new(env!("CARGO_BIN_EXE_cligen"))
            .arg("run")
            .arg(path)
            .output()
            .unwrap();
        assert!(
            run.status.success(),
            "{case} {burn}: {}",
            String::from_utf8_lossy(&run.stderr)
        );
        let text = std::fs::read_to_string(&output).unwrap();
        assert!(text
            .lines()
            .take(15)
            .any(|l| l.contains("--generation-profile wepppy-k10-v1")));
        let body = text.splitn(16, '\n').nth(15).unwrap();
        assert_eq!(
            format!("{:x}", Sha256::digest(body)),
            expected,
            "{case} {burn}"
        );
    }
    std::fs::remove_dir_all(dir).unwrap();
}
