# QP3 · Private hourly Parquet distribution

**EXECUTED-COMPLETE** · 31 December 2026 · `feat/ghcn` from `757d4159`
· [Contract](../../specifications/SPEC-QUANTIZED-PARQUET.md)
· [Plan](../../exec-plans/20261231-quantized-parquet.md)
· [Build and access instructions](../../../research/cligen-build/hourly/README.md)

The [release receipt](artifacts/release.json) identifies a private v1
distribution containing 1,729 independently readable station files and
one catalog. It occupies **2,526,860,003 bytes**, including 1,190,658
catalog bytes. Relative to the matched full-precision QP0 Parquet files,
the distribution saves 67.30% (3.06×). B5 and E2 remain authoritative.

Resolve `raw/distribution/current.json` in this package. Open its
`catalog` path relative to `raw/distribution/`. The station paths inside
the catalog are relative to the catalog's directory. Keep the files in
the release read-only. This publication is local and untracked.

## Inputs, checks and size

The [protocol](protocol.md) preceded the run. The [preflight](../../../research/cligen-build/hourly/preflight.sh)
verified the B5 DuckDB hashes and reproduced Q0 station metadata byte for
byte. Native [counts](../20261231-quantized-parquet/artifacts/counts.csv),
[axis](../20261231-station-explorer-refresh/artifacts/axis.csv),
schema, leap and boundary checks passed. E2 supplies lossless local
year partitions and daily controls, verified through the pinned catalog,
station manifests and individual payload hashes.

The fixed station offset converts each UTC interval start to one local
standard hour. Retain every hour inside the actual 1996–2025 span,
including 9,446 leap dates and 2,122 partial dates. A complete local
month or year needs every expected hour. Source availability, quality
and reconstructed status remain independent of validity.

| Network | Stations | Dates | Hours | Parquet bytes | Dates with overrides |
|---|---:|---:|---:|---:|---:|
| GHCN | 1,077 | 8,898,006 | 213,529,709 | 1,530,376,470 | 51,590 |
| SNOTEL | 652 | 4,662,470 | 111,898,266 | 995,292,875 | 116,611 |
| Total | 1,729 | 13,560,476 | 325,427,975 | 2,525,669,345 | 168,201 |

[Measured sizes](artifacts/comparison.csv) include all station metadata,
quality flags, reference scalars, controls and overrides. The files cost
5,958 bytes more than QP1. The full-precision control totals 7,726,798,062
bytes before any discovery catalog. The store used 2,484,944 KiB on disk
including receipts and filesystem allocation. File hard links avoid a
second copy of each committed station in the store.

## Validation and recovery

The Rust adapter uses the shared QP1 bounded-linear encoder. Every new
station is flushed and reopened with the QP2 v1 reader. Check metadata,
UTC span, local dates and hours, all daily columns, masks, flags, grades,
controls and error limits against E2 before promotion. Preserve daily
mass closure, exact values, original dew conflicts, air temperature sign,
positive timing and tied rain peaks. Retain the separate QP1 research
profile. No generator, hydrologic response or imputation changes.

Two fresh stores with ten and seven workers yielded the same catalog
and station files. The [independent audit](audit.cjs) compared all
file bytes, recomputed hashes, checked B5-derived identities and dates
and confirmed hard links. The [state check](state.cjs) compared paths,
sizes, inode numbers, modes, link counts and modification times before
and after both the no-op and verification. All 8,655 entries matched.

[Fixture tests](../../../research/cligen-build/hourly/src/tests.rs)
used Bowie Municipal Airport and Porter Canyon. A simulated interruption
left one valid object and one uncommitted work file. Restart reused only
the verified station. A test-only station name change produced one new
key, one new file and a new catalog. The neighbor retained its timestamp
and digest. Separate mutations exercised corrupt objects, a missing
publication link, invalid source digest, malformed current pointer,
rollback preservation, lock contention and rejection of a foreign store.
The production command accepts only the pinned B5 pair and E2 release.

## Performance

[Measurements](artifacts/performance.csv) on the [recorded toolchain](artifacts/toolchain.txt)
include hashing inputs and outputs. The clock starts inside the adapter
and excludes compilation and the one-time SQL preflight. Cold denotes
an empty object store. Filesystem caches were not cleared. Some runs
overlapped test workloads, so these are operational timings.

| Action | Workers | Elapsed | Peak RSS MiB |
|---|---:|---:|---:|
| Plan against empty store | 10 | 23.18 s | 89 |
| First build | 10 | 54.24 s | 1,294 |
| Independent build | 7 | 61.47 s | 1,260 |
| Verified reuse | 10 | 24.57 s | 101 |
| Full decode and source verification | 10 | 46.73 s | 1,276 |

The repeat build hashed the pinned sources and reused all 1,729 objects.
The memory scheduler uses an estimate per worker. The measured ten-worker
peak includes shared memory and remains below the default 2 GiB budget.

## Replay and review

From the repository root with the recorded local inputs available,
run `bash docs/work-packages/20261231-quantized-parquet-qp3/replay.sh`.
The [script](replay.sh) uses fresh ignored stores, checks deterministic
receipts and leaves run-specific results in the printed workspace.
The acceptance run executed these stages individually. The release
receipt is specific to this encoder, reader and locked dependencies.
Reassess the receipt after implementation changes.

Independent reviewer `qp3_review` reviewed the working diff from
`757d4159` and reconciled all station keys, date and hour counts. The
review led to an ownership marker, rollback pointer validation, per-write
reserve checks, additional dependency manifest hashes and early disposal
of unused monthly diagnostics. Peak plan RSS fell from 915,111,936 to
93,323,264 bytes. Follow-up review verified the fixes, every catalog
entry and 15 sampled file hashes. No blockers remain.

Workspace formatting, Clippy with warnings denied and tests passed
(262 passed, 10 ignored). Both standalone Rust workspaces passed
formatting, release Clippy and tests, including the local fixture run.
No production functions in `crates/` changed. Only code, documentation
and small receipts belong in Git. QP4 covers external consumer exercises
and fresh-checkout reproduction. Public release remains a separate decision.
