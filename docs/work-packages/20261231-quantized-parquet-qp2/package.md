# QP2 · Standalone hourly Parquet reader

**EXECUTED-COMPLETE** · 31 December 2026 · `feat/ghcn` from `c828f664`
· [Contract](../../specifications/SPEC-QUANTIZED-PARQUET.md)
· [Execution plan](../../exec-plans/20261231-quantized-parquet.md)

The [Rust crate](../../../crates/cligen-hourly-parquet/README.md)
provides daily column projections and UTC hourly ranges. It read all
1,729 QP1 stations. An independent reader recovered the same hourly
values, quality bytes and exact masks for 660,327 hours. The five
synthetic v1 fixtures also passed. The production exporter is QP3.

## Scope and inputs

Follow the [acceptance protocol](protocol.md). QP1 replay verified the
two B5 digests, E2 inputs, [counts](../20261231-quantized-parquet/artifacts/counts.csv),
leap dates, boundaries and selection before the QP2 scan. Include every
1996–2025 assembled hour inside each station span. Add the fixed offset
to the UTC start to obtain a local standard hour. Preserve the original
day mask when returning only part of a day. A complete month or year
requires all expected hours including leap day. Availability of original
reports is a separate per-field flag. No station extension, regrading,
new imputation or change to the frozen precision profile.

| Network | Stations | Local dates | In-span hours |
|---|---:|---:|---:|
| GHCN | 1,077 | 8,898,006 | 213,529,709 |
| SNOTEL | 652 | 4,662,470 | 111,898,266 |
| Both | 1,729 | 13,560,476 | 325,427,975 |

The [consumer](consumer/src/file.rs) verified every selected QP1 file,
read its precipitation-only daily projection, reconciled the valid hour
count and compared each station with the E2 roster and QP1 date counts.
See [population results](artifacts/population-summary.csv). On an Apple
M4, ten-worker release runs took 6.508 s and 7.074 s for this audit including the
additional four-station checks below. These timings exclude input creation,
compilation, independent SQL and JavaScript checks. Each includes validation
and uses a warm local filesystem. These measurements provide no throughput
guarantee for another machine.

## Reader behavior

- `EncodedDay::decode_into` requires a complete encoded local day. With
  default features disabled the numerical core uses only the Rust
  standard library. Field indexing and masks follow the contract.
- `StationReader::open` accepts only v1. `open_qp1` explicitly selects
  the bounded-linear research files. Both check schema, channel
  definitions, metadata and calendar. Daily reads skip the payloads.
  Hourly reads fetch dependent columns, including air for dew, and
  normalize over the full day before clipping. Quality includes original
  flags and daily controls. `verify` scans the whole station.
- Cursors share a seekable input. Each cursor copies only its selected
  column chunks for the current year under short read locks. Page checks,
  decompression and decoding run on private buffers. Footer, page and
  projected-year budgets are configurable. The Arrow adapter exposes
  projected raw year batches. Use the checked iterators for weather.
- A file can be structurally valid and still have altered values. Consumers
  must check the distribution digest at ingestion. Only the writer with
  access to source records can prove the QP1 error budgets. QP2 makes
  no new claim about hydrologic response.

## Tests and independent comparison

[Core tests](../../../crates/cligen-hourly-parquet/tests/golden.rs)
use every QP1 golden row and all 14 negative mutations. Additional cases
reject disjoint validity and positive-hour contradictions below the
closure tolerance. [File tests](../../../crates/cligen-hourly-parquet/tests/files.rs)
build small v1 files from the same vectors with Parquet v1 and v2 pages.
They cover both networks, null direction, UTC year crossover, leap day,
exact channels, clipped hours, concurrent reads, controls, footer
incompatibility, malformed codes, wrong widths and resource limits.
A damaged air page fails full verification and leaves a daily rain
projection readable. No binary weather files are required for these tests.

[DuckDB](interop.sql) exported exact payload bytes for the five synthetic
rows and [four real station histories](artifacts/cross.csv). The
[comparison](interop.cjs) used the independently written QP1 JavaScript
decoder. Rust and JavaScript agreed on every supplied binary64 value,
direction null, all nine hourly flag bytes and the exact mask. The Rust
consumer also compared projected dew and rain with the full scan by
floating-point bits. It checked 32 deterministic pseudorandom 73-hour
requests per station, clipped at the end, plus 8,179-hour chunks spanning
the entire record. These reads matched the sequential values, timestamps,
flags and controls. The independent reader included the 876 existing
Porter Canyon dew conflicts.

The original SNOTEL controls contain 47 dates with reported minimum
temperature above reported maximum. Retain both source reports.
Only assembled references must have ordered extrema. GHCN can encode
an unavailable precipitation grade as zero. Keep zero distinct from
null and reject an actual SNOTEL grade on a GHCN record.

## Replay and examples

With B5, E2 and the [QP1 prerequisites](../20261231-quantized-parquet-qp1/package.md)
available, run the [replay](replay.sh) from the repository root.

```sh
bash docs/work-packages/20261231-quantized-parquet-qp2/replay.sh
```

The replay runs QP1 in its own workspace, builds both consumer
configurations, creates synthetic files, verifies the full population
and compares receipts. To reuse verified QP1 output set `QP1_LOG` to
its successful replay log while the printed workspace still exists.
Generated weather stays under ignored `raw/` directories.

For daily use with DuckDB, place a verified v1 file at `station.parquet`.

```sql
SELECT station, date, precip_total_mm, tmin_c, tmax_c
FROM 'station.parquet'
WHERE valid_hours = 16777215
ORDER BY date;
```

For hourly weather without Rust, run the following in the same directory
with `examples` pointing to [these files](examples/). The sample reads
local standard dates in 1996–2025 and writes one JSON record per valid
hour. The Node example uses the shared QP1 reference decoder. It assumes
a verified profile and does not implement file validation.

```sh
duckdb -bail :memory: < "$examples/hourly.sql"
node "$examples/hourly.cjs" > hours.jsonl
```

## Review and disposition

Independent reviewer `qp2_review` checked the working diff from
`c828f664`, the calendar, numerical rules, gates and reconciliation.
Two core validation gaps were fixed and retested. A valid day now
requires contiguous hours, and mass support must match a positive total
even for tiny amounts. The reader also verifies exact extrema and wind
means, checks offset arithmetic and preserves conflicting raw controls.
The reviewer confirmed the fixes with no remaining blockers. We added
network-specific malformed grade and method tests on both networks.

Workspace formatting, Clippy with warnings denied, core-only tests
and both external builds passed. The initial simultaneous test and
coverage runs collided in the legacy station parity scratch directory.
Running sequentially passed 262 tests with 10 ignored. Coverage and
complexity passed all 1,028 production functions, including 72 in the
reader. Testing both page versions closed the initial coverage gap.
See the [commands](../../exec-plans/20261231-quantized-parquet.md#concrete-steps).

Proceed to QP3 with the v1 reader as the check before promotion. Keep
the research footer out of the distribution.
