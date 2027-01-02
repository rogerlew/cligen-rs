# I6 · Independent transfer of I3 storm reconstruction

Base `ebbdc6e` on `feat/ghcn`. Evaluate event reconstruction only under
the [I2 freeze](../20261229-hourly-peaks-i2/artifacts/evaluation.md).
The primary contrast is [I3 multiple pulses](../20261229-hourly-peaks-i3/package.md)
against uniform hourly rain. Preserve the single-width diagnostic.
No selection, refitting, added predictors or post-test switching.
Station parameter and WEPP-Forest benefits require separate tests.
Do not read GHCNh confirmation records.

## Preflight from hourly inputs and the I2 station inventory

| Test | Sites | Events | Padded hours | Wet hours | Largest hourly depth (mm) |
|---|---:|---:|---:|---:|---:|
| Held U.S. regions | 21 | 9,785 | 172,756 | 42,164 | 107.10 |
| Later U.S. years | 119 | 24,490 | 455,056 | 122,848 | 101.30 |
| External DWD | 24 | 22,176 | 455,389 | 145,338 | 52.60 |

Use the [I2 inventory and masks](../20261229-hourly-peaks-i2/package.md)
unchanged. Calendar hours start at 2019-01-01 00:00 UTC and end at
61,368 exclusive, including both leap days. Later U.S. testing starts at
35,112 after the embargo. Also score the 24,199 later events from the
116 gauges in both periods. Retain every event including weak rain.

## Lock before scoring

Use only the 31,818 I2 development storms for donors. The development
state folds estimated transfer during research. Here train on the
whole earlier development set. All spatial test sites belong to the
seven excluded states and are at least 150 km from every training
site. Germany is also geographically separate. Temporal testing permits
prior records at the same station by design. Apply the unchanged I3
seven-day exclusion on both sides of every padded event in all panels.
No system IDs exist. The embargo cannot guarantee independent storms.

Use I3's unmodified fourteen features, 64 neighbors, width and rank
mapping, integer allocation, counter and 256 draws. For German station
IDs use 100,000 plus the numeric ID in place of WBAN to avoid stream
collisions. Hour offsets distinguish U.S. events. Uniform is fully
determined by the frozen hourly inputs. Verify every trajectory, save
both stochastic summary vectors and the complete first members, and
pin ordered neighbor and prediction hashes. Require the same bytes
with one worker. A separate process must verify the frozen code,
receipts and forecast hashes before opening any reserved references.

## Scoring

Recompute native rolling depths, all maximizing starts and wet duration.
Check the I2 per-event summaries and exact aggregation to five-minute
and hourly rain. German native one-minute and matched five-minute
verification reuse the same five-minute predictions. Report measured
peak differences separately. Reuse I3 metrics and the strict development
threshold of 28 mm/h. Keep the I2 paired resampling algorithm, anchored
to UTC hour zero. Sample all blocks intersecting each test interval,
including partial boundary blocks. Use the same bootstrap streams on
both German grids. For the common U.S. subset resample only those sites.

Assess each panel separately. Require ≥5% equal-site CRPS gain over
uniform, positive lower 95% limit for seven-day paired gain, no pooled
reversal, no increase in equal-site tail Brier or absolute observed-tail
bias and at most one percentage point additional absolute error from
90% coverage. Missing tail support is inconclusive. Show pooled
statistics, fourteen-day intervals, each U.S. state and omission
sensitivity, and weak, heavy and boundary-straddling peak diagnostics.
The latter depend on observed outcomes and cannot define a model switch.
Use the primary held-state result for the decision. Other panels measure
transfer separately. No claims about a 30-year normal or global skill.

## Replay and provenance

From repository root, with the [I2 fixture](../20261229-hourly-peaks-i2/package.md#replay)
present, run `bash research/ghcn-rs/intensity/i6/replay.sh`. An optional
argument sets a fresh output directory. `I2_FIXTURE` overrides the fixture
root. Use the locked Rust research crate, Bash, shasum and DuckDB CLI
2.0.1. See [I2 attribution](../20261229-hourly-peaks-i2/package.md#source-rules-and-attribution)
for NOAA NCEI and Deutscher Wetterdienst CDC, © 2024, [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).
This experiment derives hourly analogs, simulated profiles and aggregate
scores from those filtered measurements.

The initial prediction step ran before scoring. [Forecast hashes](artifacts/forecasts.sha256)
pin both stochastic outputs and all selected donor indices. Uniform is
deterministic from the hourly fixture and frozen implementation.
[Code and inputs](artifacts/freeze.sha256) bind that receipt, I2 hashes,
the I3 threshold, work package, dependencies, scoring code and scripts.
The predictor stages only 400 Parquet files, comprising development
inputs and references plus 164 hourly test inputs. The separate scoring
script verifies these and both prediction trees, then checks the 164
reserved reference hashes before scoring. To stop after the lock checks
use `bash research/ghcn-rs/intensity/i6/score.sh RUN --check-only`.

Raw inputs, forecasts, per-event scores and logs remain ignored.
Replay regenerates and compares all five aggregate reports and the hashes
of the score tables and interval files. The three original forecast
directories use split names. `common` is the recurring-site temporal
subset and `matched` is Germany scored on the five-minute grid. Both
derive from existing predictions. See [results](results.md).
