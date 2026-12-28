# Scaffold verification

2026-12-28 · Evidence mode Ran for the checks below. The proposed engine,
runtime isolation gate and external benchmark remain unexecuted.

- All 16 [pinned input hashes](input.sha256) matched at the starting
  revision. The [pilot commands](../../../exec-plans/20261226-ghcn.md#concrete-steps)
  screened nine sites with ten workers in a fresh output directory.
  Repeating the command reported nine screen hits and seven mask hits.
- Root formatting, Clippy with warnings denied and tests passed.
  The [standalone release gates](../../../../research/ghcn-rs/README.md#verification)
  passed including all three tests.
- The [synthetic Rust check](receipt-check.rs) accepted two example
  objects and rejected nine malformed objects. This tests schema shape
  only. It cannot establish runner isolation, case identity, scorer
  authentication or scientific validity.

From the repository root after root `cargo test`, use the Rust libraries
compiled by that test build. These commands assume a single matching build
of each library in the default debug target directory.

```sh
set -e
p=docs/work-packages/20261228-ghcnh-imputation
mkdir -p "$p/raw"
set -- target/debug/deps/libserde_json-*.rlib target/debug/deps/libjsonschema-*.rlib
test "$#" -eq 2
rustc --edition 2024 "$p/artifacts/receipt-check.rs" -L dependency=target/debug/deps \
  --extern serde_json="$1" --extern jsonschema="$2" -o "$p/raw/receipt-check"
"$p/raw/receipt-check"
```

Independent reviewer `national_review` inspected the proposed spec, package,
dispatch and receipt schema on the `feat/ghcn` working tree based on
`b1d4048`. The first review identified two conflicting instructions.
We gave the independent scorer sole authority to issue success receipts
and provided the scorer with frozen support, outage and visibility flags.
The runner only submits private predictions or a failure code. The reviewer
verified both corrections and found no remaining scaffold blockers.
No comparator source, benchmark or reserved answer data was needed.
