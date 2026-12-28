# Daily wind benchmark

Keep W5G for station gaps. Calm detection remains a documented limitation.
This comparison uses the second **development** schedule from the
[wind study](../20261228-wind-hybrid/results.md). It cannot establish
independent validation or skill at ungauged hillslopes.

## Scope

All 169 stations span the 1,096 fixed local-standard dates of 2019–2021.
Only 37,728 of 185,224 station-days supplied a complete visible wind pair
to the external method, ranging from 77 to 299 per station. Across the
panel 7,641 days have 24 newly hidden observations including 13 leap
days. For direction, seven days have an observed resultant below
0.1 m/s, seven more have a weak W5G resultant and 29 lack a complete
W5G bearing. Freeze the remaining 7,598 for both methods.

Pool by day. Report scalar speed in m/s and direction in degrees using
signed circular errors wrapped into [−180,180). A positive speed bias
means overprediction. See [case counts](artifacts/counts.csv) and
[registered protocol](package.md).

This is a system comparison. W5G has hourly ERA5 wind, nearby stations
and usable hours on partially observed days. MICE gets complete visible
daily wind pairs, station metadata and ERA5 temperature extrema, mean
dew point, precipitation and shortwave energy. The holdouts match but
the information available to the methods differs substantially. ERA5
itself may use some station observations. No tuning used external scores.

## Accuracy

All three complete MICE attempts failed the release requirements.
No MICE score is available for the full 169-station panel. The rows
for the two successful groups below are diagnostic comparisons.

| System and subset | Speed days | Bias | MAE | RMSE | Direction days | Bias | MAE | RMSE |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| [W5G, all](artifacts/native.json) | 7,641 | +0.083 | 0.512 | 0.700 | 7,598 | +2.98 | 12.47 | 22.62 |
| [W5G, dense](artifacts/dense.json) | 546 | +0.102 | 0.592 | 0.793 | 542 | +0.86 | 12.11 | 22.48 |
| [MICE, dense](artifacts/receipts/d6f3d159-621f-4199-a5c4-69b99be58c29.json) | 546 | −0.175 | 2.010 | 2.649 | 542 | +0.95 | 77.82 | 96.26 |
| [W5G, sparse](artifacts/sparse.json) | 1,485 | +0.065 | 0.514 | 0.692 | 1,476 | +3.15 | 15.13 | 28.75 |
| [MICE, sparse](artifacts/receipts/188e3356-a296-4393-b2f9-533cf5e81ca0.json) | 1,485 | −0.068 | 1.600 | 2.157 | 1,476 | −0.82 | 75.53 | 93.15 |
| W5G, both groups | 2,031 | +0.075 | 0.535 | 0.720 | 2,018 | +2.53 | 14.32 | 27.21 |
| MICE, both groups | 2,031 | −0.097 | 1.710 | 2.300 | 2,018 | −0.35 | 76.15 | 93.99 |

Two of five disjoint groups passed with the first invocation. The 11
stations with at least 280 complete visible days and the 40 with fewer
than 200 together cover only 26.6% of the eligible days. On those
matched cases W5G's MAE was 68.7% lower for speed and 81.2% lower for
bearing. The three intermediate groups failed. These results cannot
be extrapolated to all stations. A failed group does not identify any
specific station or the reason for failure.

Run `node research/ghcn-rs/wind/comparison/summary.mjs` from the project
root for the pooled values. Weight each group's bias, MAE and squared
RMSE by its field-specific day count, then take the root of pooled MSE.

## Attempts and timing

The [request, receipt and timing files](artifacts/receipts/) share a
run ID. Times in seconds use ten workers. Measure process launch through
exit and record scoring separately. Station columns give the median and
nearest-rank 95th percentile. PHIGI failed three synthetic checks and
never received a real fixture.

| MICE run | Stations | Result | Batch | Median | p95 | Scoring |
|---|---:|---|---:|---:|---:|---:|
| Full 51568501 | 169 | run_failed | 144.156 | 8.332 | 9.563 | — |
| Full 36466009 | 169 | output_invalid | 130.128 | 7.585 | 8.480 | 0.078 |
| Full fac310fa | 169 | run_failed | 127.326 | 7.428 | 8.750 | — |
| Dense d6f3d159 | 11 | ok | 9.830 | 6.726 | 6.851 | 0.332 |
| High 0748371f | 37 | run_failed | 29.198 | 7.456 | 8.068 | — |
| Middle 92e18bb4 | 39 | run_failed | 31.112 | 7.678 | 8.510 | — |
| Low d45a2ef8 | 42 | run_failed | 35.661 | 7.880 | 8.475 | — |
| Sparse 188e3356 | 40 | ok | 32.408 | 7.881 | 8.469 | 0.551 |

The successful groups took 42.238 s in separate batches plus 0.883 s
for scoring. Some attempts overlapped synthetic checks. Treat timings as
indicative. The [Rust batch](../20261228-wind-hybrid/artifacts/guard/timings.csv)
ran all five hourly candidates at all 169 stations in 1.136 s on ten
workers. Loading took 0.240 s, compute 0.143 s and Parquet writes 0.753 s.
It excludes staging and daily aggregation. One worker took 2.231 s.
The systems have different workloads and launch overhead.

## Verification

The pinned offline replay reproduced all six fixture digests and the
native aggregate byte for byte. Synthetic gate tests covered calendar
shifts, missing days, impossible values and valid handoffs. Root and
research formatting, Clippy with warnings denied and tests passed.
No changes to the generator or W5G.

Independent reviewers examined the changes against 2dd85ee.
`wind_gate_review` confirmed the native mask, clock, scoring and
synthetic checks. `wind_cohort_review` verified the disjoint partition,
25 group file digests and all 36 native metrics within 5 × 10⁻¹⁴.
The reviewer found that the offline verifier accepted malformed numeric
values. Added explicit type, range and timing checks. Ten malformed
cases then failed and valid success and failure receipts passed.
The same reviewer independently reproduced the pooled matched results
from the released groups. No open findings.
