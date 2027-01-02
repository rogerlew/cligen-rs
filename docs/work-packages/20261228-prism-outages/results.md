# Partial PRISM outages in hourly station reconstruction

**Keep PRISM where it is available. The abrupt air-temperature switch
needs work before adoption.** On the 48 continental stations, partial
PRISM improved overall hourly and daily errors over running without
PRISM. At the exact hour the air model changed, however, error in
the predicted hourly temperature change rose by 0.256 °C on average.
Both coverage loss and recovery contributed.

## What changed at the switches

The [plan](package.md), [inputs and code](artifacts/implementation.sha256)
and [forecasts](artifacts/forecasts.sha256) were frozen at `c58610c`.
A repeating 32-day schedule withheld all three PRISM channels for
one-, two- and seven-day stretches. Missing grid values were removed
before calibration and fitting. T14 requires the two PRISM labels
intersecting a local standard day. If either is absent, T13 supplies
that day. H13 changes moisture inputs at 12Z. The air and moisture
models therefore switch at different hours.

For each switch we compared consecutive hidden reports of the same
variable. The error is the absolute difference between the predicted
and observed signed hourly changes. We averaged within station and
then across stations. Each control uses exactly the same pairs.

| Variable at its own switch | Sites | Pairs | Intact PRISM | No PRISM | Partial PRISM | Partial minus none, 95% interval |
|---|---:|---:|---:|---:|---:|---:|
| Air (°C) | 44 | 299 | 0.857 | 0.816 | 1.072 | +0.256 [0.140, 0.376] |
| RH (percentage points) | 46 | 312 | 4.892 | 5.309 | 5.378 | +0.069 [−0.286, 0.409] |

The [primary results](artifacts/primary.csv) show higher temperature change error
at 34 of 44 stations. On loss of coverage, error rose from 0.785 to
1.029 °C over 158 pairs. On return it rose from 0.838 to 1.117 °C
over 141 pairs. The pooled 95th percentile of absolute temperature
changes was 2.21 °C observed, 1.89 °C without PRISM, and 2.50 °C with
partial coverage.

A [post-score diagnostic](artifacts/disagreement.csv) compared the
two predicted changes without reading observations. The air models
agreed exactly on the T13 side. Their difference on the covered side
therefore carried directly into the predicted change. That difference
reached at least 1 °C in 80 of 299 pairs and 2 °C in 11. This measures
model disagreement. It does not use observed temperatures.

The RH interval spans zero. The upper tail still merits attention.
At moisture switches the observed 95th percentile was 10.45 points
versus 13.04 for H13 and 10.10 for H11 under partial coverage. H11
also reduced RH change MAE to 4.822 points. Td change MAE was 0.844 °C
for H13 and 0.778 °C for H11. Both sides of each moisture switch used
T13, so these comparisons hold the air forecast fixed. At air switches,
RH change MAE fell from 5.596 without grids to 5.376 with partial
coverage and Td change MAE rose from 0.782 to 0.817 °C.

## Accuracy over the full window

All columns use the same hidden reports, equal station weights and
the same air routing for both partial variants. Daily extrema include
visible temperatures. We score only affected days with complete
reference support. Errors are in °C for air and Td and percentage
points for RH.

| Mean absolute error | Cases | Intact | No PRISM | Partial H13 | Partial H11 |
|---|---:|---:|---:|---:|---:|
| Hourly air | 39,922 | 0.929 | 1.009 | 0.969 | 0.969 |
| Hourly RH | 39,922 | 5.378 | 5.722 | 5.562 | 5.548 |
| Hourly Td | 39,908 | 1.028 | 1.092 | 1.063 | 1.079 |
| Daily minimum air | 2,981 | 0.365 | 0.451 | 0.399 | 0.399 |
| Daily maximum air | 2,981 | 0.221 | 0.373 | 0.287 | 0.287 |
| Daily mean RH | 2,976 | 1.317 | 1.548 | 1.421 | 1.421 |
| Daily mean Td | 2,969 | 0.241 | 0.307 | 0.265 | 0.272 |

Partial coverage improved daily maximum temperature at 46 sites and
daily minimum at 36 relative to T13 throughout. The benefit came from
23,420 hidden hours with both grids available. Temperature MAE there
was 0.925 °C versus 0.995 °C without PRISM. The remaining 16,502
temperature hours matched T13. See [all breakdowns](artifacts/summary.csv)
and [station scores](artifacts/scores.csv).

## Interpretation and next test

This tests separate 1999–2001 dates. Only one of 48 stations was new
to the humidity studies. Spatial dependence and shared donors limit
the interpretation of the paired station bootstrap. Published grids
may incorporate withheld reports. Scheduled outages do not reproduce
all real grid failures or estimate their frequency. The results apply
to retrospective reconstruction. Retire the scored windows.

For a separate trial, test a short taper on the covered side of the
air switch. Start near T13 at the boundary and return to T14 over
several hours, using only estimates for missing reports. Check hourly
changes and both daily extrema before adopting the taper. Keep H11
as a moisture continuity control and H13 as the joint candidate.
This experiment changed no production defaults.

## Verification and runtime

At ten workers, median [partial prediction time](artifacts/timing.csv)
was 2.384 seconds for air and 2.437 seconds for the six humidity
methods together. Single-worker times were 8.695 and 9.626 seconds.
These wall times exclude downloads, staging, builds and scoring.

Independent reviewer `humidity_review` verified all 23 protocol hashes,
the visibility check, switch calendar, 214,485 routing checks, both
primary intervals and all 136 summary rows against 6,056 station rows.
The reviewer also checked the separate disagreement calculation and
counts. Public station summaries do not contain the individual changes.
A separate local sort and interpolation at rank 0.95 × (n − 1)
reproduced all 144 switch percentiles. No unresolved findings.

Root and research formatting and Clippy gates passed. The root suite
passed 256 tests with 10 ignored, the research suite passed 62 and
the generated trial passed release Clippy and 22 tests. The
[offline replay](../../../research/ghcn-rs/README.md#partial-prism-outage-validation)
restaged masked observations with cached weather and rebuilt the two
Rust predictors. Forecast bytes matched across worker counts. Routes,
the answer digest, score tables and the separate diagnostic all
reproduced byte for byte.
