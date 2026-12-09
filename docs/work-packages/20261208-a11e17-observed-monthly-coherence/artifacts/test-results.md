# A11E17 test results

Date: 2026-12-08

- Python 3.11.18 / NumPy 2.3.5 tests: PASS, 6 tests.
- Manifest digest:
  `56fded1eacab217baff7152efd81c3e0e1d85d2fca6db99d8f272ee917a46f54`.
- Exact-source analysis from
  `905ada1f1ea34f623ab35ec0e229b8fcf77e7beb` and independent replay: PASS;
  preflight, distribution, proxy sensitivity, and decision were byte-identical.
- Candidate-fit, fit-validation, development, 15-year half-history, regime,
  66-pair, 640-stream, 1,000-resample, metric-reconstruction, finite-output,
  SHA-256 binding, and confirmation=false gates: PASS.
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
  `cargo test`, `git diff --check`, and changed-document relative links: PASS.
- Coverage/CRAP not triggered; no production function changed.
