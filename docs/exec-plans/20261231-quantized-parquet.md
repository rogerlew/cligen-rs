# Portable hourly climate in Parquet

## Purpose / Big Picture

Give researchers, GIS tools and simulation engines the same historical
weather. A daily query reads numeric columns with any Parquet reader.
A Rust application can request, for example, only UTC rain and air
temperature over two winters. Keep clocks, nulls and source flags
explicit so two applications recover the same weather.

## Progress

- [x] 2026-12-31 14:56 UTC — Pinned B5 counts, calendars, input digests and [comparison protocol](../work-packages/20261231-quantized-parquet/protocol.md).
- [x] 2026-12-31 15:04 UTC — [QP0](../work-packages/20261231-quantized-parquet/package.md) completed full-record packing, independent reader checks, error audit and repeat measurements.
- [x] 2026-12-31 15:50 UTC — [QP1](../work-packages/20261231-quantized-parquet-qp1/package.md) froze precision, published decoder vectors and reproduced all receipts.
- [x] 2026-12-31 16:16 UTC — [QP2](../work-packages/20261231-quantized-parquet-qp2/package.md) verified the standalone Rust reader on both station networks.
- [x] 2026-12-31 16:58 UTC — [QP3](../work-packages/20261231-quantized-parquet-qp3/package.md) built both networks twice and verified reuse, repair and byte identity.
- [x] 2027-01-01 01:10 UTC — [QP4](../work-packages/20261231-quantized-parquet-qp4/package.md) reproduced the private release offline and verified SQL and Rust consumers.

## Surprises & Discoveries

A full array of 24 bytes compresses well even where most hours are dry.
It won on every station with the tested writer settings. The minimum
positive rain weight can redistribute enough depth to reduce a large
peak. Nearly every wet-hour change across freezing started at exactly
zero. Independent temperature and dew-point rounding creates small
physical inconsistencies. See the [effects audit](../work-packages/20261231-quantized-parquet/artifacts/effects.csv).

Even a small rounding error can make another hour tie the maximum.
Compare the complete set of peak hours on wet days. A test against
only the first maximum would miss some changes.

Some GHCN controls encode an unavailable grade as zero. Original
SNOTEL minimum and maximum reports sometimes conflict. Keep both
forms intact when reading the stored controls.

At 11,871 of 94,975 shared UTC hours the four example stations disagreed
on the local date. Keep local dates for daily controls and UTC interval
starts for simultaneous forcing.

## Decision Log

Retain Parquet. Choose fixed-width hourly arrays for the first profile.
Keep direct daily projections, independent quality flags and the
authoritative full-precision archives. Separate the packing decision
from precision acceptance. The earlier [storm shape study](20261231-daily-codec.md)
remains deferred. No stochastic timing, generator or Forest changes.

Use the QP1 `bounded-linear` profile with an exact zero in the air
scale and an hourly dew bound. Fall back to binary64 per affected
channel and date, pairing air and dew. Preserve source conflicts.

Give v1 and the QP1 experiment distinct reader entry points. Keep the
numerical core dependency-free. Project complete local years and clip
UTC hours after decoding the complete local day.

Deliver the catalog and station folder together. Pin the catalog digest
separately. Expose a typed callback with the common UTC span, in request
order. Keep unit conversions in the example application.

## Outcomes & Retrospective

QP0 reduced the matched full-precision distribution from 7.727 to 2.507 GB.
The 3.08× result includes controls and provenance. The earlier synthetic
20× comparison used a different denominator and weather subset. Application
sensitivity remains open. QP3 measured final release size.

QP1 added 18.87 MB across both networks, retaining 3.06× compression
against the exact control. Every held-out station passed. The selected
profile cost 0.058% more than the smallest development arm, inside the
predefined tolerance for preferring linear weights.

QP2 read every selected QP1 station, and a separate implementation
matched Rust on 660,327 hours including flags. QP3 used `StationReader::open`
to validate the distribution against its source.

Two independent builds with ten and seven workers matched on every
byte. The complete release including the catalog totals 2,526,860,003
bytes. A verified no-op takes about 25 s because it still hashes all
input and output files. Keep this integrity check in the private build.

QP4 reproduced every byte from a clean checkout. The Rust and DuckDB
daily summaries reconciled 325,427,975 hours. All four hourly histories
met the precision limits, and the converted depths and energies summed
back to daily totals within rounding error. This completes QP0–QP4.

## Context and Orientation

Work on `feat/ghcn` from the cligen-rs root. Read
[the contract](../specifications/SPEC-QUANTIZED-PARQUET.md), the
[B5 sources](../work-packages/20261230-cligen-build-b5/package.md) and
[E2 input partitions](../work-packages/20261231-station-explorer-e2/package.md).
QP0 uses all 1996–2025 station spans, never extends a record, and preserves
original-report availability. Use E2 to retrieve actual source reports.
The 1980–2025 acquisition window is a separate population.

## Plan of Work

**QP1 · Precision and fixtures.** The [frozen protocol](../work-packages/20261231-quantized-parquet-qp1/protocol.md)
specified the split, four arms, precision limits and selection rule.
QP2 inherits the [decoder examples](../work-packages/20261231-quantized-parquet-qp1/fixtures/)
and the profile in the contract. Keep the research footer distinct
from the distribution.

**QP2 · Decoder.** The [crate](../../crates/cligen-hourly-parquet/README.md)
implements the checked core, projected reads and independent cursors.
The [external consumer](../work-packages/20261231-quantized-parquet-qp2/consumer/)
and [portable example](../work-packages/20261231-quantized-parquet-qp2/examples/)
exercise the two build configurations and independent interpretation.

**QP3 · Producer.** The [hourly adapter](../../research/cligen-build/hourly/README.md)
uses B5 and E2 as read-only inputs. Keep its own restartable station
store and atomic pointer separate from reconstruction. Compare cold
builds, no-op behavior and targeted repair with the [QP3 replay](../work-packages/20261231-quantized-parquet-qp3/replay.sh).

**QP4 · Consumers.** The [external Rust application](../../research/hourly-forcing/README.md)
and [SQL examples](../work-packages/20261231-quantized-parquet-qp4/daily.sql)
exercise a relocated delivery. Replay compares it with the private QP3
release and checks [UTC alignment](../work-packages/20261231-quantized-parquet-qp4/utc.sql).
Public distribution and hydrologic response studies remain separate.

## Concrete Steps

From the repository root with B5 and E2 available, use the pinned
DuckDB CLI, jq, shasum, Node.js and Rust toolchain.

```sh
w=docs/work-packages/20261231-quantized-parquet
m=research/quantized-parquet/Cargo.toml
cargo fmt --manifest-path "$m" --check
cargo clippy --locked --release --manifest-path "$m" --all-targets -- -D warnings
cargo test --locked --release --manifest-path "$m"
bash "$w/replay.sh"
bash "${w}-qp2/replay.sh" # includes QP1 replay
bash "${w}-qp3/replay.sh"
bash "${w}-qp4/replay.sh"
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo llvm-cov --workspace --lcov --output-path target/lcov.info
cargo crap --workspace --lcov target/lcov.info --exclude 'tests/**' --fail-above
```

Expect all deterministic receipts to match. QP0 retains four layouts and
timing tables. QP1 retains four development arms and one confirmation arm
in a separate workspace. QP2 verifies both subsets through the reader.
QP3 regenerates the intake and writes two private stores for comparison.
QP4 requires the original QP3 distribution and cached Cargo dependencies.
Run the workspace tests and coverage sequentially because some legacy
fixtures share output paths. For each successor
add exact commands and thresholds to a new package before execution.

## Validation and Acceptance

Follow [repository gates](../../AGENTS.md) including independent review,
calendar preflight and production coverage gates for future crate code.
Require a real measurement of file size, decoding, flags and physical
errors before approving a precision profile. A packed archive can
preserve weather timing and still change a simulated outcome.

## Idempotence and Recovery

Inputs are read-only. Each replay creates a new workspace below the
package's ignored `raw/` directory. Allow 18 GiB free per replay plus
the existing archives. Retain logs on failure. Correct the mismatch,
rerun in a fresh workspace and reclaim only the verified scratch output.
Never replace the source databases or E2 files with QP0 files.

## Artifacts and Notes

Commit the protocol, code and small [audit tables](../work-packages/20261231-quantized-parquet/artifacts/).
Keep station histories and large benchmark outputs local. Timing results
are machine-dependent.

## Interfaces and Dependencies

QP0 uses Rust Arrow/Parquet, Rayon, SHA-256 and DuckDB CLI. The
decoder depends on the published [schema](../specifications/SPEC-QUANTIZED-PARQUET.md)
and standard Parquet metadata. Application adapters own downstream
conventions such as snow phase, units and storm segmentation.

Revision 2026-12-31 — Established the QP0–QP4 sequence and recorded the
full-population packing decision and open precision issues.

Revision 2026-12-31 — Recorded the QP1 decision, fixtures and replay.

Revision 2026-12-31 — Verified the QP2 reader and documented the QP3
handoff and sequential validation commands.

Revision 2026-12-31 — Recorded local v1 publication and the QP3 replay.
QP4 will use the release catalog and distribution reader directly.

Revision 2027-01-01 UTC — Closed QP4 with the committed offline replay,
consumer examples and five matching receipts.
