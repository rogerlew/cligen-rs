# B2 — Portable GHCN and SNOTEL inputs

**EXECUTED-COMPLETE** · 2026-12-30 · `feat/ghcn` from `8cf96e91`

[Build contract](../../specifications/SPEC-CLIGEN-BUILD.md) ·
[Execution plan](../../exec-plans/20261230-cligen-build.md) ·
[Reproduction commands](../../../research/cligen-build/README.md#b2-portable-intake)

## Decision

Use `raw/portable/snapshot.json` and its sibling `inventory/` and `data/`
directories for B3 and B4. The [acceptance receipt](artifacts/acceptance.json)
pins the ID separately. The [manifest](artifacts/manifest.json) lists all
22 groups with their B0 identities, interpretation and inventory digests.
The payloads and large partition indexes stay local and ignored by Git.

Two exports yielded byte-identical manifests. Three full verifications
with networking disabled agreed on 215,316 payloads and 103,998,710,879
bytes (96.86 GiB). The final export took 164.553 seconds on this Mac.
Verification took 61.057 seconds and a further check against the separate
receipt took 56.539 seconds. These times include no station reconstruction.

## Boundary and identity

The Rust [migration](../../../research/cligen-build/src/portable/migrate.rs)
maps the [B0 inventory](../20261230-cligen-build-b0/package.md) to
`data/<group>/`. It checks sorted historical paths, sizes and digests
against the pinned input and decision groups before using the index.
Of 215,278 entries, six were empty `.json.zst.new` transfer placeholders.
One daily DuckDB became 44 Parquet files. The request reconciliation
added one file. Each inventory lists sorted relative paths, SHA-256 and
bytes. The ID hashes the typed manifest content in compact JSON.
Timings, local paths and copy method stay outside the ID.

- Retain all 166,575 GHCN hourly station-years, the full donor pool,
  metadata, USCRN records, clocks, cutoff evidence and sensor decisions.
- Keep both AWDB queues and the roster. Check job identity and elements
  against every returned pair. Of 27,820 requests, 11,812 have Parquet
  and JSON, including 800 partial responses. The remaining 16,008 have
  no response in the retained pack. `snotel.catalog/no-response.json`
  records their keys. This makes no claim about why a file was absent.
- Keep PRISM and ERA5 source series with their receipts, units, offsets
  and accumulation conventions. Use the frozen terrain samples. The DEM
  reserve, computed weather databases and prior climate releases stay
  outside the snapshot. Preserve the climate grid, Fullhart table and
  118 paired I7 development donors plus inventory. Exclude evaluation
  series. Derived predictors belong to the network builds.
- Historical provenance strings in retained receipts are opaque. Readers
  resolve only relative inventory names. This is a local research copy.
  Review provider terms before distributing any data externally.

## Daily control parity

The [daily exporter](../../../research/cligen-build/src/portable/daily.rs)
opened the pinned US GHCN-Daily 3.35-upd-2026122518 archive read-only.
It wrote station metadata, source metadata and 42 monthly partitions
in Zstandard-compressed Parquet. It compared each partition and metadata
table in both directions with `EXCEPT ALL`, preserving duplicate rows.
All 41,265,925 monthly lines from January 1980 through December 2025
retained 269 characters, including 8,055,574 precipitation lines and the
measurement, quality and source flags. The station table has 78,513 rows.

The [control query](../../../research/cligen-build/src/portable/daily.sql)
uses the original civil month length and inclusive station bounds. A
digest-checked file of 1,077 target windows was used only for migration
testing. Compare station, date, flag, source and tenths of a millimetre
in both directions. All 8,830,083 records matched, including 962,364
traces and 6,111 February 29 controls. A synthetic leap-month test
checks flagged exclusions and invalid end-of-month cells. Verification
after export checks the accepted bytes without the original database.

## Calendar and relocation gates

The [calendar fixture](../../../research/cligen-build/src/portable/calendar.sql)
pins 2024 counts and observation/quality masks before screening. Both
axes have 8,784 slots with 24 leap-day hours. The GHCN UTC station
USW00003047 has 105,408 unique reports in 8,784 hours and temperature
in 8,781 hours. Its 12 daily PRCP month lines retain their flag digest.
For 1067:CA:SNTL, the local AWDB `TOBS::99` epoch-hour axis maps by
the roster offset of −8 hours to 2024-01-01 08:00 through 2025-01-01
07:00 UTC inclusive. There are 8,783 populated hours. These are presence
checks. Month and year eligibility remain subject to the downstream
observed masks and screening rules.

The [relocation test](../../../research/cligen-build/relocation.sh)
copied nine real payloads to a second root. macOS sandbox rules denied
network and historical input access to both readers and access to the
first root from the second. One and four threads produced identical IDs,
counts and masks. Removing one ERA5 JSON in the disposable copy reported
exactly its name and required digest. Restoration reproduced the same
result. See the [test receipt](artifacts/relocation.json).

## Operations and review

APFS clones give unchanged files independent paths and copy-on-write
storage on the same volume. They do not protect against volume loss.
After verifying both exports we removed only the duplicate B2 rehearsal
and disposable relocation copies. The retained export leaves about
16.8 GiB free. Keep all original data. B0 estimates 56 GiB free for B3
or 62 GiB for B4 alone. Use a sufficiently large build volume before
national execution. B5 still needs to demonstrate clean rebuilds.

Rust 1.95.0, the locked build crate and DuckDB 2.0.1 `8d78114e90` passed
format, Clippy with warnings denied and tests at the root (256 passed,
10 ignored) and in the offline crate (15 passed, including six B2 tests).
A forced insufficient-space check refused physical copying before any
payload was written. Physical copies were tested with paired files.
The national exports used APFS. No generator, grade or model changed.

Independent reviewer `b2_review` inspected the B2 diff against `8cf96e91`
and receipts. The first review found a temporary filename collision
between physical copies of paired files and unsafe reuse of staging
trees. Append the suffix to the full filename, require fresh staging,
reject linked and unindexed payloads, guard source overlap and bound
DuckDB workers. Regression tests passed. Re-review found no remaining
blockers. The separate pinned verification completed after that review.
