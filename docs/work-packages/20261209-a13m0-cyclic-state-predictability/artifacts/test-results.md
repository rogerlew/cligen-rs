# A13M0 test results

Date: 2026-12-09

- Python 3.12.14 / NumPy 2.3.5 contract tests: PASS, 5 tests.
- Manifest and predecessor identity validation: PASS.
- Calendar preflight: PASS, 1,200 candidate-fit and 240 fit-validation objects.
- Exact-source execution from `c4d2b9dec89eb3d2562910f7bf20951e8faf9bf1`: PASS.
- Scientific replay: PASS; all four scientific JSON outputs byte-identical.
- Development and confirmation target access: false.
- `cargo fmt --check`: PASS.
- `cargo clippy --all-targets -- -D warnings`: PASS.
- `cargo test`: PASS after granting local network sockets required by the
  existing station-sync tests.
- `git diff --check`: PASS.
- Coverage/CRAP not triggered; no production function changed.
