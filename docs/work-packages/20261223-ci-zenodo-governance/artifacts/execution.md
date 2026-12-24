# 6.0.0 implementation and verification

Mixed evidence. Execution began 2026-12-23 Pacific. Public CI ran on
GitHub-hosted machines. Runner inventory, access and credential details
remain outside this repository.

## Protection and PR history

- [PR #1](https://github.com/rogerlew/cligen-rs/pull/1) carried both
  scaffold commits and introduced the new branch instructions. Hosted
  [bootstrap CI](https://github.com/rogerlew/cligen-rs/actions/runs/51492349439)
  passed at 00ebf99. The [main run](https://github.com/rogerlew/cligen-rs/actions/runs/51493082673)
  passed at 3b01edf.
- Before enforcement, main was unprotected. After the bootstrap merge,
  applied classic branch protection. Replayed
  `gh api repos/rogerlew/cligen-rs/branches/main/protection`. Strict
  `cligen-required` is bound to GitHub Actions app 15368. A PR is required
  with zero approvals, resolved conversations and administrator enforcement.
  Force pushes and deletion are off. No bypass or merge strategy changes.
- [PR #2](https://github.com/rogerlew/cligen-rs/pull/2) began with the contract
  and tests. At 3829fda the missing probe caused both suites to fail,
  [cligen-required failed](https://github.com/rogerlew/cligen-rs/actions/runs/51493148914)
  and GitHub reported BLOCKED. At 9662b6b the
  [implementation passed](https://github.com/rogerlew/cligen-rs/actions/runs/51493634808).
  The final check is independent of optional self-hosted availability.

## Corrections from independent review and hosted builds

- The input reviewer identified an NTFS alias gap. Both Windows jobs in
  [the first matrix](https://github.com/rogerlew/cligen-rs/actions/runs/51493626749)
  confirmed a mapped output could alias a station input via a hard link.
  Windows now compares open file identities using same-file 1.0.6 and
  winapi-util 0.1.11. Unix keeps device and inode comparison. The guard
  runs at mapped publication preflight. The same matrix exposed premature
  normalization of a lexical alias fixture on Windows. Preserve distinct
  spellings and exercise the original rejection assertion on all targets.
- The release and metadata reviewers identified missing mode identity,
  loose Rust version checks, mutable source evidence and missing final
  sidecar hashes. Pin Rust 1.92.0, verify each candidate slot, compare
  the Git export with the archived files, manifest and notices, and retain
  separate candidate and distribution inventories. Check all twelve
  golden products with release binaries. A hosted linker check at
  ec13161 assumed a Visual Studio path. Capture rustc's actual linker
  through a small native compile instead. Independent re-review of
  fe565a2 confirmed the original release findings addressed.
- Use the actual downloaded snapshot to compare the exported file set.
  Source and automatic snapshots have separate hashes. The version DOI
  identifies the deposit. Independent review of its metadata remains
  an operator responsibility.

## Local gates

Commands ran from the workspace root. Rust 1.92.0, cargo-llvm-cov 0.8.7,
cargo-crap 0.2.2, cargo-deny 0.19.6, Python 3.12.3, jsonschema 4.25.1
and cffconvert 2.0.0 in separate validator environments.

| Command | Result |
| --- | --- |
| `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` | PASS |
| `cargo test` | PASS, 240 passed, 10 ignored, 0 failed |
| `cargo llvm-cov --workspace --lcov --output-path target/lcov.info` | PASS, 240 passed, 10 ignored |
| `cargo crap --workspace --lcov target/lcov.info --exclude 'tests/**' --fail-above` | PASS, 920 functions, none above 30 |
| `cargo test --release --locked --test runspec_cli` | PASS, twelve byte-identical [reference fixtures](../../20260709-golden-fixture-harness/artifacts/build-provenance.md) |
| `cargo deny --locked check licenses`, `cargo package --locked --list` | PASS. AU archive absent from package list. No registry upload. |
| `actionlint`, `cffconvert --validate`, `python -m unittest discover -s tools` | PASS, seven release tests including profile, build and archive rejection cases |

Ignored tests require local tap captures or full format sweeps. No new
Fortran run. The mapped example from the CLI guide produced 366 synthetic
days. PyArrow read writer 6.0.0, climate 2 and provenance 2 in the footer.
The text companion and quality report identify 6.0.0.

## Distribution review

The Rust license remains Apache-2.0. The reference and pinned math notices
are preserved. Release source includes test fixtures and their documented
lineage. The AU fixture matches the published 5,302-byte asset,
SHA-256 `47f68a07b91c06ea4a542da62af7f052ad03aa8f6241b865d99b7f8969e566d1`.
See the [distribution record](../../20260710-q2-station-db/artifacts/au-longitude-correction.md)
and [observed fixture sources](../../../../fixtures/README.md).
Literature PDFs and LFS evidence stay out of source snapshots.

The initial cargo-deny license check rejected three existing transitive
dependencies. Reviewed their distributed texts and scoped exceptions to
borrow-or-share 0.2.4 (MIT-0), foldhash 0.2.0 (Zlib) and tiny-keccak
2.0.2 (CC0-1.0). Preserve the complete vendor tree and supplemental
[MIT texts](../../../../release/licenses/README.md). Do not extend the
project's license to upstream data or dependencies.

## Dedicated runners

The operator approved private scheduling and deferred activation pending
isolation. Verified private visibility, one owner, read-only default
workflow token, readiness false and zero registered runners. A manual
dispatch admitted the protected main revision on a hosted job and skipped
self-hosted allocation. Existing machine inventory did not establish a
disposable VM provisioner on any target. No personal session, privileged
login or existing Forest or WEPPpy runner was used for builds. The first
remaining infrastructure step is a host-owner demonstration of one clean
VM and destruction on success, failure and cancellation, followed by a
fresh, dedicated one-job registration. Keep activation off until then.

## Release qualification

The operator authorized source and verified binaries for Linux x64, Windows
x64 and Apple Silicon from the final PR #2 merge. The final PR head
`fe565a2` passed [CI](https://github.com/rogerlew/cligen-rs/actions/runs/51494989227)
and [rehearsal](https://github.com/rogerlew/cligen-rs/actions/runs/51494983135).
The merged revision `92f7df115ce51232965d32b979edc354c723a3b5` passed
[main CI](https://github.com/rogerlew/cligen-rs/actions/runs/51496485771)
and a new [build workflow](https://github.com/rogerlew/cligen-rs/actions/runs/51496488448).
Only that main run supplied release candidates.

| Hosted platform | Rust 1.92.0 linker | Tests passed per build | Ignored per build | Optimized CLI |
| --- | --- | ---: | ---: | --- |
| Ubuntu 22.04 x64 | cc | 240 | 10 | 12/12 identical |
| Windows 2025 x64 | MSVC 14.52.37025 link.exe | 237 | 10 | 12/12 identical |
| macOS 26 arm64 | cc | 240 | 10 | 12/12 identical |

Each row covers a checkout with locked dependencies and an offline source
extraction with an empty Cargo home and frozen dependencies. Each also
passed the separate optimized CLI test. Executable hashes differed between
builds. The [record](../../../../release/records/v6.0.0.json) retains both
sets of hashes. The release ZIPs use the original checkout binaries.

Replayed the [checklist](../../../release-checklist.md) against all six
downloaded candidates. Compared qualification JSON byte for byte and
verified rehearsal checksums, embedded notices and file inventories.
The GitHub ZIP matched all 619 files in the tagged Git export.

## Publication and anonymous download checks

On 2026-12-24 UTC, published [v6.0.0](https://github.com/rogerlew/cligen-rs/releases/tag/v6.0.0)
at 03:12 with the offline source and its checksum. The tag resolves to
the qualified merge. The Zenodo hook accepted the release and recognized
the second event as already received. No retry or additional release.
The [public record](https://zenodo.org/records/25587163) identifies software
v6.0.0, Roger Lew, University of Idaho, Apache-2.0 and the expected repository
and tag. Both [version](https://doi.org/10.5281/zenodo.25587163) and
[concept](https://doi.org/10.5281/zenodo.25587162) resolved to that record.

The Zenodo ZIP passed its published checksum and
`python tools/check_snapshot.py` at the release commit. Its Git comment
contains the qualified SHA. The downloaded ZIP and the preflight GitHub
ZIP were byte-identical. Their SHA-256 was
`5e8e59e8e603e84a9e9a5c1d7b7e04a72f41b432e760d60533876a0769cc466a`.
The separate vendored source tarball had SHA-256
`0ac58b1bd4894cfc81b6847a622ac57e582dad518e738f944a96a43bca4cef58`.

At 03:14 UTC added the three platform ZIPs, qualification, inventory
and SHA256SUMS to the same release after finalization with the verified
record. Matched all eight anonymous downloads to local bytes and GitHub
asset digests. Verified both checksum files and the final ZIP members.
Three fresh GitHub-hosted jobs each fetched the inventory using its
independently supplied SHA-256, verified the archive, executable and
sidecar, and ran the native executable. All returned `cligen 6.0.0`
and the exact capabilities recorded in the adjacent JSON. The private
operator log retains the hosted run receipts.

The three historical data and evidence releases retain their tags and
assets. Licensing and production defaults are unchanged. The funding
statement follows [the management plan](../../../software-management.md).
Institutional award determinations and filings remain with the PI and
university. No invitations, consumer deployment or self-hosted execution.
