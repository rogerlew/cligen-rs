# I1 · What hourly rainfall can identify

Protocol on `feat/ghcn` from `dee7c90`, 2026-12-29.
Implement [I1](../20261229-event-reconstruction/artifacts/experiments.md#i1-establish-what-an-hourly-record-can-identify)
in the standalone Rust research workspace. Test how shape and alignment
affect peak recovery when the complete hourly depth sequence is fixed.
Synthetic liquid rain only. No station data, calibration, Forest simulation,
CLIGEN generation or change to a public file format.

## Frozen design

* Use the half-open UTC interval from 2020-02-28 00:00 through the start
  of 2020-03-01. Every full case has 2,880 accepted one-minute intervals,
  48 fixed hourly sums and two days each with 289 cumulative readings
  from minute 0 to 1,440 inclusive in steps of five. All dates use the
  same zero offset to isolate clock phase. No climatological eligibility
  or annual inference. Handle missingness in separate fail-closed controls.
* Start at 23:00 on February 28 plus each phase from 0 to 59 minutes.
  Shift a fixed 20 mm template, retaining all dry padding. Sweep pulse
  widths 5, 10, 15, 20, 30, 45, 60, 90, 120 and 180 minutes. Shapes are
  uniform, symmetric triangular, early and late triangular (apex at 20%
  and 80%), and a decaying exponential spanning four time constants.
  Also pair two equal uniform pulses of the specified width with dry
  gaps of 5, 15, 30, 60, 120 and 300 minutes. All six pairs are single
  events under a six-hour dry separation rule. Total 110 templates,
  6,600 shifts. Add the three architectural examples and a six-hour
  steady case separately. Exclude these four from all sweep summaries.
* Use integral depth units of 1/360,000 mm. Round the analytic cumulative
  depth at minute boundaries, then difference. The prescribed uniform
  pulses divide exactly on this grid. Accumulate before converting units.
  Reconstruct five-minute depths from daily cumulative Parquet on read-back.
  Compare each increment to the corresponding five minutes of truth and
  every hour to the exported hourly input. Preserve every zero.
* Find rolling 30- and 60-minute maxima on the one-minute grid and
  separately on five-minute starts. Use the earliest start on ties.
  H60 is the maximum fixed hourly depth. Tabulate peak rate, concentration,
  alignment and their product by phase and template. Fail if a shifted
  template changes rolling depth or relative peak timing on the minute
  grid. Verify concentration and alignment each lie in [1,2].
* Group sweep cases by **all 48 exact hourly totals**. Report distinct
  rolling peak depths, timing ambiguity and ranges within groups.
  Count both groups and cases. These are design counts, with no inference
  about natural frequencies. Check analytic limits with constructed
  witnesses. Reject truncated, unknown and trace support in controls.
  Test six dry hours, midnight and leap-day export, exact hourly volume
  and a damaged cumulative record.
* Require one-worker and parallel output parity, a replay with pinned
  hashes, root and research Cargo checks and independent review.

## Replay

Status `EXECUTED-COMPLETE` · Evidence mode **Ran**.
[Results and interpretation](results.md).

From the repository root, use a new destination or omit the argument
to create one in this package's ignored `raw/` directory.

```bash
bash research/ghcn-rs/intensity/i1/replay.sh
```

Requires Cargo with the standalone research lockfile, DuckDB CLI 2.0.1
and `shasum`. The script takes the local national DuckDB binary if
available. No national database or NOAA data are needed. Rust 1.95,
Polars and Rayon produced the recorded run. Rust generates the trajectories,
writes Parquet and computes all individual metrics from the read-back.
[DuckDB](../../../research/ghcn-rs/intensity/i1/report.sql) groups the
exact vectors and summarizes the sweep. One-worker and parallel runs
each verify [the four hashes](artifacts/outputs.sha256) and every CSV.
Digests bind the recorded toolchain. A future serializer change needs
a value-level comparison before replacing any digest.

The internal fixture joins by `id`. IDs 0–6599 belong to the sweep,
6600–6603 to the controls. IDs encode generation order and must never
be predictors. Each Parquet file has a JSON sidecar. Depth quantities
use ticks. Rates use ticks per hour. Starts are zero-based minute offsets
from the beginning of the entire fixture.

| File | Fields |
|---|---|
| `hourly.parquet` | `fixed` holds all 48 clock-hour depths, including zeros. |
| `reference.parquet` | `minutes` holds all 2,880 one-minute depths. |
| `cumulative.parquet` | `daily` concatenates two 289-element cumulative arrays, each starting at zero. Difference inside each date, then concatenate increments before finding rolling maxima. |
| `scores.parquet` | Shape, single-pulse width, gap and phase. `h60` is the fixed depth. `upper_rate` is the adjacent-pair limit. `p30` and `p60` are depths, `t30` and `t60` earliest maximizing starts. `starts30` and `starts60` include ties. Suffix `_5` means a window starting on a five-minute boundary. |

The cumulative fixture checks interval arithmetic across a daily reset.
It is internal research data, separate from a Forest climate file.
The missing-hour, trace, truncated and six-hour separation controls
are Rust tests. They do not enter the complete sweep. Two supplemental
checks construct the limiting hourly allocations on a refined grid and
intersect all maximizing start sets to remove dependence on tie-breaking.

## Verification

The cached replay took 7.41 s including tests, release build, both runs,
read-back, scoring and comparisons. The Rust generation and read-back
steps took 0.536 s with ten Rayon workers and 0.601 s with one. Both
workspaces passed formatting, Clippy with warnings denied and tests.
The four synthetic tests include brute-force windows and deliberate
corruption of a cumulative series that preserves hourly sums.

Independent reviewer `storm_clock_review` checked the working changes
at base `dee7c90`. Independent DuckDB calculations reproduced all
6,604 volume checks, the minute-grid and cumulative five-minute peaks,
phase invariance and hourly group counts. The reviewer recomputed
maximizing starts directly and verified the refined-grid constructions.
No open findings.
