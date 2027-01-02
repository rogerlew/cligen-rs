# B3 — Rebuild GHCN v4 from the B2 snapshot

EXECUTED-COMPLETE • 2026-12-30 • feat/ghcn from 3823f2c2

Reconstruct from the verified B2 inputs, preserving the v3 alignment
veto and v4 ingestion. Compare the 1,077 stations, 213,529,709 hourly
records and every table with the B0 references. Keep historical data
read-only and unavailable during construction.

## Inputs and decisions

- The approved cleanup removed only Wombat and cligen-rs generated build
  products. Available space rose from 17,523,628 to 65,700,712 KiB.
  No pre-existing station observation, research cache or release changed.
- Use the separately pinned [B2 acceptance receipt](../20261230-cligen-build-b2/artifacts/acceptance.json)
  and frozen [B0 reference](../20261230-cligen-build-b0/artifacts/baseline.json).
  The full US GHCNh screen covers 5,543 stations and 166,575
  station-years. The UTC interval is 1980–2025 with 403,248 hours.
  Screening enforces the per-measure masks. The candidate clips the
  1996–2025 fixed-offset local window to joint station support. No
  extrapolation or acceptance of assumed zeros was introduced.
- For eligibility, decode daily PRCP presence from fixed-width Parquet,
  respecting the civil month, quality and P/I flags. Use the stricter
  station-climate rule for the 8,830,083 precipitation controls. The
  421 hourly and 656 daily candidates give 21,891 donor edges. The
  site and six-element expected-count files matched the pinned hashes.
  The full axis has 8,898,006 local dates, 8,895,961 complete dates and
  6,178 leap dates. Eligibility continues to use the actual observed,
  filled, reviewed and outside masks. A complete axis alone qualifies
  neither a month nor a year.
- Reapply the reviewed weather exclusions before fitting. Reconstruct
  the original rain alignment from screened observations and reviewed
  exclusions before allowing recovery or dry-day vetoes. Recalculate the
  revised alignment afterwards. The number of passing source alignments
  rises from 2,162 to 2,165 across 1,035 stations. Retain the 42 cutoff
  station checks. No shifted cutoff passed. The remaining unconstrained
  hours use the existing C5/F4 rules. The I7 branch uses the 118 frozen
  development donors and the regenerated temperature and rain series
  at 19 target stations. The other 1,058 use Fullhart factors.

## First reconstruction

The initial stage-by-stage [rehearsal](artifacts/rehearsal.json) denied
network access and reads from historical work packages except for the
new store and the B2 snapshot. The reference check ran separately. Every
hourly station signature and all 24 other scientific relations matched.
The 732 source digest changes included a different encoding of the
5,543-row climate-factor table. An independent two-way comparison found
no row differences. Using the original single-threaded table writer
reproduced its exact B0 digest in the isolated intake test.

The original nested rainfall check exceeded 4 GiB of spill. Splitting
the join into 17 non-overlapping station ranges checked all 427,773
blocks under the limit. We also verified all 161,220,270 wind pairs in
both directions. Only disposable B3 rehearsal files were retired to
make space for a cold run. The historical archive remains read-only.

## Offline build and repeat

Follow the [operator guide](../../../research/cligen-build/README.md#b3-ghcn-v4-candidate)
and [B3 contract](../../specifications/SPEC-CLIGEN-BUILD.md#b3-ghcn-v4-candidate-adapter).
The [execution plan](../../exec-plans/20261230-cligen-build.md) tracks
SNOTEL, joint verification and incremental builds.

The [cold build](artifacts/build.json) ran all 15 stages from an empty
object store in 1,099.963 seconds on macOS. This includes snapshot
verification and excludes kit preparation and the independent comparison.
Some verification of the rehearsal overlapped this build. The stage
payloads occupy 24,030,760,563 bytes including the candidate. Thermal
reconstruction was the longest stage at 287.906 seconds.

The adapter uses the original kernels, DuckDB 2.0.1 (8d78114e90) and
a locked kit of 130 files. Each stage reads the accepted snapshot,
the kit and its verified parents under sandbox-exec. Only its private
attempt is writable. Previous weather, v3 and v4 archives are outside
the sandbox. The historical commands for preparing tools now allow the
caller to redirect scratch. The audit opens the historical v4 and
weather databases read-only after assembly.

The [repeat and verification](artifacts/reuse.json) completed in 145.726
and 147.825 seconds respectively while the comparative audit ran. Each
verified the same snapshot, kit, ordered stage keys, payloads and DuckDB
digest. All 15 stages were reused. No scientific kernel ran again.
Verification still reads the full input inventory and the stage payloads.
A warm run is sensitive to storage bandwidth.

## Calendar and test evidence

Before reconstruction, `cligen-snapshot` checked the B2 identity and
calendar probes. For the leap-year GHCNh sample, 105,408 reports mapped
to 8,784 UTC hours, including 24 on February 29. Temperature was observed
for 8,781 hours. The pinned screen and roster checks verify observed
counts and bounds before model fitting. The independent station signatures
include each first and last hour, an unbroken UTC axis across local year
boundaries, the hourly row digest and per-variable mask totals.

- Root formatting and Clippy with warnings denied passed. The workspace
  suite passed 256 tests with ten ignored. No `crates/` functions changed.
- The offline, locked build crate passed formatting, Clippy and 18 tests.
  The separately run `portable_intake` integration test also passed.
  Coverage includes private writes, denied historical reads and rejection
  of same-length payload corruption.
- The two affected GHCN binaries and the eligibility example passed
  formatting, release Clippy and 14 tests. The weather and rain binders
  passed another 24 tests during kit preparation.
- All B3 shell scripts passed Bash parsing. Node parsed the independent
  comparator. On disposable copies the comparator rejected a changed
  `sources` column type and located a one-hour count change at USW00000209.

## Independent comparison

The [strict B0 result](artifacts/comparison.json) differs in `sources`
and `identity`. All 25 scientific relations match, including every
hourly station signature and mask count. The historical signature CSV
and regenerated signatures are byte-identical. All 39,965 source keys
and assignments survive. The 711 changed hashes comprise 708 wind
partitions, the weather database and the two scratch-path edits.
The new sorted source digests yield a different `inputs_sha256`.
The candidate records its own identity. It cannot stand in for the
historical file in an exact provenance check.

The independent typed comparison used `EXCEPT ALL` in both directions.
All 161,220,270 wind pairs across 935 partitions and all six weather
data tables matched, including 213,529,709 hourly and 8,898,006 daily
rows. File layout can change on a fresh reconstruction, so the number
of changed hashes may vary between runs. The list of allowed source
types and the scientific checks stay fixed.

The candidate passed the Temple and subsequent sensor checks. The
13 audited extreme hours matched the historical report, including
11 revised depths below 100 mm. The independent Pensacola check
preserved 144.3 mm at 2014-04-30 02:00 UTC.

The [lineage check](artifacts/lineage.json) passed. Bash interrupted
a pipe write during the first hash pass. The verifier now writes a
private checklist with a validated header and row count before hashing.
We retained the completed table, vector and weather comparisons and
reran the entire digest and control phase. All 1,420 file checks and
both prior binder hashes passed. The ingestion and daily-control
reports matched byte for byte, including the 277,211 dry dates and
the 5,417 end-stamped and 409 validator storm dates. The full digest
ledger stays in `raw/independent/provenance.csv`. Its checksum is in
the comparison report.

## Independent review and disposition

`b3_review` reviewed the changes from `3823f2c2` through the final B3
tree. Review caught stale parent keys, path and output collisions,
sandbox access issues, an overbroad storm-path substitution and gaps in
the metadata, binder and report checks. We bound parent payload hashes,
isolated tool preparation and stage writes, corrected file staging and
the substitution, and pinned the allowed edits and report digests.
The reviewer independently recomputed the receipt keys, compared
parent digests and inspected the completed checks, including the
resumed hash pass. All blocking findings were resolved.

Retain the private candidate and verified stage cache under `raw/build`.
The relative candidate path is in the build receipt. After matching
the hourly signatures and checking the rehearsal SHA-256 we removed
only the duplicate 5,575,290,880-byte rehearsal database. The volume
had 39.5 GiB free after cleanup. B4 has a separate 62 GiB budget.
B5 must resolve publication with the reconstructed provenance before
any replacement. No historical release, input snapshot or pre-existing
scientific cache was retired.
