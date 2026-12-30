# B4 — SNOTEL v3 from the portable snapshot

EXECUTED-COMPLETE • private candidate, publication on hold • 2026-12-30 • feat/ghcn from 86932154

Reconstruct 652 stations without a previous database or precipitation
fixture. Keep the B0 references outside construction. Require exact
hourly signatures and Porter Canyon actions. Compare all 27 relations.

## Inputs and calendar

The [B2 snapshot](../20261230-cligen-build-b2/artifacts/acceptance.json)
is the only source of station data. Verify every payload and the calendar
probes before invoking the station kernels. The check covers 215,316
payloads across the two networks. The AWDB probe covers 8,783 recorded
slots on the 8,784-hour leap-year axis. Counts of readings and counts of
slots are distinct. The [screen](../../../research/ghcn-rs/snotel/screen-input.sql)
uses fixed-offset station dates, with 403,248 local hours in the
1980–2025 search interval. Check both 2020-02-29 and 2025-12-31.

Rejoin the two request queues to the receipt inventory. Prefer complete
jobs, retain partial returns and distinguish absent sensors from missing
requests. There are 934 sites, 27,820 jobs, 11,812 returns, 800 partials
and 1,624,209,080 readings. The identities of the sorted roster and
request list must match the original source digests.

Regenerate the precipitation selection from `screening.duckdb` in the
attempt. Use only the original panel and deterministic reservation rule.
The old precipitation fixture, holdout labels and validation predictions
are unavailable. The 145 strict and 643 hourly-era sites overlap at 136,
giving 652 unique sites. The [panel hashes](../20261230-snotel-climate/artifacts/panel.sha256)
and [count checks](../20261230-snotel-climate/artifacts/counts.csv)
match. Cross-check the accepted counts from gap intersections against
each of the 7,172 station and measure projections. The initial panel has
111,898,267 slots. Trim the first hour of `1005:CO:SNTL` to 01:00 local
on October 1, 2000, its first accepted temperature. No other endpoint
moves. Keep partial boundary days. Count complete days and months from
hours in support, retaining observation, fill, review and outside masks.

## Execution

Follow the [operator guide](../../../research/cligen-build/README.md#b4-snotel-v3-candidate).
The [B4 specification](../../specifications/SPEC-CLIGEN-BUILD.md#b4-snotel-v3-candidate-adapter)
and [living plan](../../exec-plans/20261230-cligen-build.md) govern
recovery and publication. The macOS sandbox permits writes only in the
private attempt, denies network access and permits station data reads
only from B2 and declared parent payloads. Use the existing Rust and SQL
implementations, one Polars thread per worker and ten Rayon workers.
The recorded run uses DuckDB 2.0.1 (8d78114e90). Each DuckDB invocation
during construction is limited to 4 GiB of spill.

- Project unmasked data, fit temperature and apply S8 over S7. Check
  all 1,037,087 paired estimates. Build the support panel and constraints
  including the isolated 254 mm pulse at `719:OR:SNTL`. Protect October
  gauge resets. Use P8 with P7 fallback, including Alaska.
- Preserve L3/L5 interval-start solar, the N2/N4 hybrid wind rule and
  R5/R6 paired humidity reconstruction. Verify all 479 ERA5 cells per
  family and the PRISM predictor receipts. Check the original light,
  wind and zero-humidity diagnostics.
- Assemble fresh station batches, regenerate I7 from 118 development
  donors, and apply the 139 Dsb factors. The other 513 stations keep
  Fullhart. Regenerate Porter Canyon from the pinned job digests,
  ERA5 cell `518_250`, PRISM and the original clock. Validate direct
  rainfall, the daily water balance and the unchanged scope, including
  all other stations. The temporary predecessor files are private to
  assembly. A retry starts from the verified station series.

## Reduction experiment

[Two parallel rehearsals](artifacts/rehearsal.json) showed different
numbers of changed floating-point values against the original v3 file.
For example, 425 and 404 daily values differed. The historical SNOTEL
publication script began extracting the national SQL at `CREATE TABLE
daily`. That skipped the `SET threads=1` immediately above it, so DuckDB
could merge partial sums in different orders. This affects means,
standard deviations and skewness as well as sums.

The new kit restores the serial setting at that boundary. Hourly assembly
and the upstream models remain parallel. Two independent calculations
from the frozen v3 hourly rows matched by two-way `EXCEPT ALL` on all
six affected summaries. The separate comparison preserves the original
[B0 evidence](../20261230-cligen-build-b0/artifacts/baseline.json).
It applies no floating-point tolerance and copies no reference values into
the build. The rehearsal stores were temporary.

The first independent serial replay used a national peak calculation
for every station. The candidate differed only in six Porter Canyon
monthly peak rows and five dependent monthly-change rows. The original
Porter upgrade groups the corrected station separately. Reproduce that
query scope for all 12 months using only the support calculated from
the final reference hours. This changes the order in which DuckDB joins
the monthly maxima before averaging. It requires no exception for a
specific month and leaves the candidate untouched.

## Measured build

The [empty-store run](artifacts/build.json) completed all nine stages
in 410.939 seconds. This includes the B2 verification and payload hashes.
It excludes preparing the tools and independently comparing B0. Other
work, including the earlier parallel rehearsal, overlapped the run.
The slowest stage was assembly at 203.818 seconds. The 17,920,309,493
payload bytes include an 8,011,132,928-byte standalone DuckDB.
The candidate and its stage receipts stay in `raw/candidate`. Obtain
the relative database path from `candidate.path` in the build report.

The [repeat build and verification](artifacts/reuse.json) took 139.910
and 127.098 seconds. Both rehashed the full snapshot and all nine
receipts and returned the same file hash. No stage reran. These timings
overlap independent verification. Warm-run speed is limited by reading
the full snapshot and retained payloads.

## Tests and review

- The root formatting, Clippy and test gates passed. There were 256
  passing and ten ignored tests. No production `crates/` code changed.
- The build crate passed formatting, offline locked Clippy with warnings
  denied and 20 tests plus the opt-in portable intake test. Checks include
  mismatched kits, independent stores, corruption, denied reads, parent
  selection, partial B3 recovery and the original B1 fixtures.
- Kit preparation passed 99 kernel tests, including bound weather
  programs, screening, Porter and I7. All adapter scripts passed syntax
  checks. The four comparator tests cover the original signatures, an
  altered hourly count, an extra relation and a failed Porter action.
  A separate substitution test rejected an incorrect replay digest.
- The shared scheduler reused all 15 accepted GHCN receipts and preserved
  the B3 database hash. The compatibility check requires matching keys,
  parent payloads and original receipts. A missing parent requires a
  fresh key for its dependent stages.

Independent reviewer `b4_review` reviewed the changes from `86932154`
through the final B4 tree and evidence. The initial B3 compatibility
path failed on a surviving child after parent loss. The runner now
recomputes the legacy key before considering reuse. Review also found
that verification could use stale files or accept an extra relation.
Both checks now enforce the ordered table inventory and the replay audit
rehashes the candidate, reference, summary database, scripts and signature
files. The reviewer rechecked these fixes, stage keys, the station-only
Porter calculation, controls, strict result and exact replay. No blocking
findings remain for the private candidate.

## Comparison and disposition

The [strict B0 comparison](artifacts/comparison.json) matched 21 of 27
relations. All 652 station signatures were byte-identical, including
111,898,266 hourly records and their masks. All 4,018 Porter Canyon
daily actions matched. The 4,016 primary controls include 997 previously
conflicting totals. Zero conflicts remain.

The [independent recalculation](artifacts/reductions.json) matched every
row of the six summaries. Two-way `EXCEPT ALL` confirmed the result.
No key, null position, non-floating value or structural difference was
found. The table below counts rows with at least one different floating
value compared with the historical publication. The last column compares
the candidate with the independent serial calculation.

| Relation | Rows | Differ from historical | Differ from replay |
|---|---:|---:|---:|
| daily | 4,662,470 | 377 | 0 |
| daily_controls | 4,662,470 | 377 | 0 |
| monthly | 7,824 | 2,907 | 0 |
| monthly_change | 7,824 | 2,415 | 0 |
| observed_monthly | 7,824 | 2,845 | 0 |
| wind_sectors | 133,008 | 119,465 | 0 |

The largest absolute difference from historical values was
1.99 × 10⁻¹³ percentage points for August monthly mean maximum RH at
`320:ID:SNTL`. One monthly MX.5P differed, by 8.88 × 10⁻¹⁶ mm/h at
`800:OR:SNTL` in November. The strict result remains false. B5 must
address this evidence before promotion. No reference or public mapping
changed.

Retained the verified kit, private candidate and all nine stage objects.
Removed only this package's disposable rehearsals, superseded kits and
scratch databases. The volume had 72.7 GiB available afterwards.
