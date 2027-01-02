# QP1 · Hourly precision and exact overrides

**EXECUTED-COMPLETE** · 31 December 2026 · `feat/ghcn` from `26544c49`
· [Contract](../../specifications/SPEC-QUANTIZED-PARQUET.md)
· [Execution plan](../../exec-plans/20261231-quantized-parquet.md)

**Use `bounded-linear` for the standalone decoder.** Anchor air temperature
at zero, constrain dew point by decoded air and distribute precipitation
and solar energy using linear weights. Store original binary64 values for
a channel and date when quantization changes a protected property or
exceeds its error limit. Air and dew switch together. The exceptions cost
little enough to preserve every wet hour and every tied daily peak.

## Inputs and decision rule

The [protocol](protocol.md) and [digest](artifacts/protocol.sha256)
preceded testing. Repeat [QP0](../20261231-quantized-parquet/package.md)
on the same 1,077 GHCN and 652 SNOTEL station histories. Verify the B5
database hashes, [native counts](../20261231-quantized-parquet/artifacts/counts.csv),
calendar, boundaries, schemas and E2 station-year digests before scoring.
Use only 1996–2025 hours inside the actual station span. Fixed-offset
local standard dates include 9,446 leap dates and 2,122 partial dates.
A complete period needs every expected hour. Keep original report
availability distinct from the six continuous assembled fields and
optional direction. No extra filters or changes to either archive.

Split by station using the first SHA-256 byte of the E2 key modulo five.
Reserve remainder zero. Write and read back full Parquet files with
one row group per station-year and Zstd level 3. Require all numerical,
support, clock and quality checks to pass. Among candidates within
0.5% of the smallest total file size, prefer the bounded dew formula,
then linear weights. This preference and the error limits are engineering
choices. QP0 had already examined the whole population. The reserved
stations test the storage decision on known archives. Hydrologic
response and transfer to new datasets remain untested.

## Development and confirmation

Development covered 1,389 stations, 10,839,747 dates and 260,135,066
hours. Both dew approaches use the zero-preserving air scale. Depression
encodes the difference from air with an extra daily scale. Root encodes
square roots of rain and solar weights and squares them on decode.

| Dew bound or depression | Weights | File bytes | Dates with any exact channel |
|---|---|---:|---:|
| Bounded | Square root | 2,021,746,388 | 107,413 |
| **Bounded** | **Linear** | **2,022,913,454** | **136,438** |
| Depression | Square root | 2,095,616,695 | 114,058 |
| Depression | Linear | 2,096,772,549 | 143,088 |

All four passed after overrides. The [size rule](select.sql) excluded
both depression arms. Linear cost 1,167,066 extra bytes (0.058%) over
square root. Square root reduced all-hour rain MAE from 0.000212 to
0.000192 mm and needed fewer rain overrides. Linear reduced solar MAE
from 1,309 to 1,120 J/m² and uses one direct normalization. See
[development costs](artifacts/development.csv) and [errors](artifacts/dev_errors.csv).

We recorded the [choice](artifacts/choice.txt) and [selection hashes](artifacts/selection.sha256)
before running only the winner on the 222 GHCN and 118 SNOTEL reserved
stations. All 65,292,909 confirmation hours passed, including 6,150,959
wet hours. Overrides covered 31,763 of 2,720,729 confirmation dates.

## Full population

The combined results cover 37,837 station-years, 13,560,476 dates and
325,427,975 hours. Sizes include controls, quality, metadata and all
row groups. The denominator is QP0's matched full-precision Parquet.

| Network | Exact bytes | QP0 fixed bytes | QP1 bytes | Exact / QP1 |
|---|---:|---:|---:|---:|
| GHCN | 2,896,588,900 | 1,517,023,550 | 1,530,373,239 | 1.89× |
| SNOTEL | 4,830,209,162 | 989,774,657 | 995,290,148 | 4.85× |
| Both | 7,726,798,062 | 2,506,798,207 | 2,525,663,387 | 3.06× |

The [total increase](artifacts/comparison.csv) over QP0 was 18,865,180
bytes (0.75%). The [exact column](artifacts/costs.csv) accounts for
8,971,009 compressed bytes from 32,617,929 payload bytes. Other columns
and metadata also changed. Of 168,201 dates (1.24%) with an override,
166,320 included rain, 760 air and dew, 424 speed and 745 solar.
The counts overlap. An exact override preserves assembled values,
including estimates. It has no effect on observation status.

| Hourly quantity | Mean absolute error | Maximum absolute error | Limit |
|---|---:|---:|---:|
| Air (°C) | 0.009243 | 0.099951 | 0.10 |
| Dew (°C) | 0.004997 | 0.099991 | 0.10 |
| RH (percentage points) | 0.095895 | 0.196078 | 0.20 |
| Rain (mm) | 0.000212 | 0.050000 | 0.05 |
| Solar (J/m²) | 1,121.92 | 17,996.83 | 18,000 |
| Speed (m/s) | 0.004102 | 0.099927 | 0.10 |
| Direction (circular degrees) | 0.347459 | 0.703125 | 0.704 |

[Errors](artifacts/errors.csv) include every valid hour for each field,
including 290,644,831 supplied bearings. On the 32,154,752 wet hours
alone, rain MAE was **0.002143 mm**. [Invariant checks](artifacts/invariants.csv)
show the following effects.

- Before overrides the worst hourly rain error was 3.986 mm. The maximum
  set would have changed on 115,471 wet dates. Of these, 71,980 unique
  peaks became ties and 43,491 existing ties expanded. No tie collapsed
  to a single maximum. After overrides every peak set matched, including
  918,551 tied dates. Positive rain, solar and speed hours all matched.
- Maximum daily closure errors were 1.14 × 10⁻¹³ mm and 8.53 × 10⁻¹⁴ MJ/m².
  Both were below the 10⁻⁹ limits.
- Air retained the correct sign at every hour, including 2,932,324
  exact zeros. The largest error among 18,112,466 hours within 1 °C
  of freezing was 0.099733 °C or less.
- All 876 source hours with dew above air occurred on 409 development
  dates at Porter Canyon (`2170:NV:SNTL`). The exact path preserved
  those pairs verbatim. No new conflicts appeared in either split.

## Conformance, review and replay

The [Rust experiment](../../../research/quantized-parquet/src/precision/)
uses `qp1-research` files. QP2 will implement the portable reader.
The [independent generator](fixtures/generate.cjs) supplies five
[golden rows](fixtures/golden.json) with explicit codes, bytes and
expected values. They exercise freezing, saturation, traces, ties,
source conflicts, calm, north, missing direction, partial dates, leap
day and a UTC year boundary. The 14 [negative cases](fixtures/negative.json)
specify row ID, operation, zero-based index, value and expected failure.
Byte operations index the seven 24-byte arrays in field order.
The [Rust tests](../../../research/quantized-parquet/src/precision/fixtures.rs)
verify encoded bytes, decoded values and rejection reasons.

The [DuckDB projection](interop.sql) and [independent Node reader](interop.cjs)
checked [four complete station histories](artifacts/interop.csv) against
B5, covering 660,327 hours including all Porter Canyon conflicts.
Independent reviewer `qp1_review` checked the working diff over `26544c49`,
station splits, 5,896 files, selection and aggregates. A separate B5
check covered ten station-years and 81,234 hours, including 119 source
conflicts. The review prompted a zero-reference speed guard and rejection
fixture, wet-hour error reporting and explicit treatment of ties before
overrides. The reviewer verified the guard, golden regeneration and
codec rules. We clarified the final peak guarantee in the contract.
No blocking findings remain.

With the local B5 and E2 inputs, QP0 receipts, Rust, jq, shasum,
DuckDB 2.0.1 and Node.js 26.0.0 available, run from the repository root.

```sh
bash docs/work-packages/20261231-quantized-parquet-qp1/replay.sh
```

The [replay](replay.sh) creates a fresh ignored workspace. It verifies
selection before confirmation, [scores the result](score.sql) and
compares every deterministic receipt. Clean replay printed `QP1 receipts match`.
On Apple M4 with ten Rust workers the four-arm development run took
46.948 s and confirmation took 5.218 s. Replay took 41.868 s and 4.693 s
for the same two stages. These timings exclude preflight, compilation,
SQL aggregation and independent reader checks.

Root formatting, Clippy with warnings denied and tests passed (256
passed, 10 ignored). The standalone research crate passed formatting,
release Clippy and three tests. No production crate changed. Keep
generated weather and build outputs local. The [plan](../../exec-plans/20261231-quantized-parquet.md)
lists the complete verification commands.
