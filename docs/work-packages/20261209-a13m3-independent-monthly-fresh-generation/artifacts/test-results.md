# A13M3 test results

Date: 2026-12-09

- Python 3.12.14 / NumPy 2.3.5 contract tests: PASS, 3 tests.
- Manifest, dependency, source, station-byte, role, and calendar checks: PASS.
- Exact-source execution from `632cca70405fb191f9e703a54fd75722a12da909`: PASS.
- Grid completeness: PASS, 20 stations by 32 burns = 640 paired rows.
- Exact monthly zero-sum tenths: PASS for every pair.
- Scientific replay: PASS; all four scientific JSON outputs byte-identical.
- Confirmation remained sealed and its target series was not accessed.
- Cargo gates: PASS at the no-production-code campaign checkpoint.
- Diff and changed-document link checks: PASS.
- Coverage/CRAP not triggered.
