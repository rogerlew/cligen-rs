# A11E16 test results

Date: 2026-12-08

- Python 3.11.18 / NumPy 2.3.5 tests: PASS, 5 tests.
- Manifest digest:
  `2c75068579b9fa04bd8980ee47061d850a45c82cee4c82cc73401555522a1c20`.
- Exact-source analysis from
  `72d1e4e218d01c413ee24c1d90d53b4b039ae6f1` and independent replay: PASS;
  preflight, loading fit, evidence, and decision were byte-identical.
- Candidate-fit role/calendar firewall, 1,200-object and six-regime counts,
  half-sample stability calculation, loading MAE, complete 640-row grid, four
  cohorts, finite outputs, zero-sum tenths, SHA-256 bindings, and
  confirmation=false: PASS.
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
  `cargo test`, `git diff --check`, and changed-document relative links: PASS.
- Coverage/CRAP not triggered; no production function changed.
