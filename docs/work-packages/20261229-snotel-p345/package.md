# SNOTEL precipitation P3–P5

Start from `9ac588f` on `feat/ghcn`. Compare to the frozen [P2 forecasts](../20261229-snotel-baselines/package.md) on exactly the same 117,092 masked development blocks. Never open the reserved key. No new holdout selection, target recycling, benchmark adapters or changes to production.

## Preregistered design

Use the [baseline preflight](../../../research/ghcn-rs/snotel/baseline-input.sql) and repeat the calendar checks on all 534 development sites before predicting. The 73,568,136 hourly and 3,065,316 daily training rows include 66,399,580 gauge and 2,934,708 daily observations. Only visible training days qualify. Verify 404 nearest ERA5 cells covering 1996–2021 on the UTC calendar, including leap days and nine tail hours. Use station standard offsets, shift grid precipitation from interval end to start once. No extrapolation or calendar-based assumption of observed completeness.

P3 uses weighted neighbor wet-day agreement to suppress drizzle before distributing the same guarded outage budget. P4 adds elevation weighting and regularized seasonal amount ratios on dates observed at both stations. P5 adds ERA5 wet-day evidence and hourly distribution. Keep control days fixed, handle water-year resets as in P2 and never fit against hidden answers. Compare V daily MAE, station-level wins, wet-day CSI at 0.254 mm, missed wet days, false alarms, large amounts, gauge states and direct timing. Report E sensitivity separately. Freeze all predictions before scoring.

## Fixed candidates

Use P2's eight nearest same-clock neighbors within 1–200 km and retain its within-day shape for P3 and P4. For masked daily controls, calculate the weighted fraction of reporting peers with at least 0.254 mm. This is an agreement score, not a calibrated probability. Multiply the daily estimate by the lesser of one and twice that score. A day without reporting peers keeps the monthly estimate. Apply the gauge constraint after weighting.

* P3 uses P2's inverse squared distance weights.
* P4 divides each weight by `1 + (elevation difference / 600 m)²`. Multiply each donor amount by the ratio of target to donor seasonal precipitation sums over co-observed days, adding 100 mm to each sum, bounded to 0.5–2. Use four meteorological seasons and require 90 paired days, otherwise retain unit ratio.
* P5 blends the P4 amount before tapering with ERA5 in a 3:1 ratio and the elevation-weighted agreement with ERA5 evidence in a 2:1 ratio. Grid evidence increases linearly from zero to one at 2 mm/day. Without donors use the grid alone. Blend normalized ERA5 and P2 hourly profiles 3:1 when both exist. Use the available profile alone or uniform allocation if neither exists.

Treat these coefficients as fixed exploratory choices. Report the joint change from each step without attributing effects to individual coefficients.

## Daily results

P5 is the development choice for daily outages. P2 remains the simpler fallback where ERA5 cannot be obtained. This experiment made no production change. The [primary results](artifacts/overall.csv) use 62,043 V daily totals at 534 sites. Estimated totals (50,232 E) remain separate. Bias is prediction minus observation.

| Daily metric | P2 | P3 | P4 | P5 |
| --- | ---: | ---: | ---: | ---: |
| MAE (mm) | 1.734 | 1.738 | 1.740 | 1.626 |
| Equal-site MAE (mm) | 1.745 | 1.749 | 1.752 | 1.631 |
| RMSE (mm) | 3.526 | 3.576 | 3.592 | 3.322 |
| Bias (mm) | −0.146 | −0.138 | −0.138 | −0.133 |
| Critical success index at 0.254 mm | 0.580 | 0.594 | 0.594 | 0.608 |
| Missed wet days | 3,175 | 4,413 | 4,463 | 3,900 |
| False wet days | 12,726 | 9,772 | 9,650 | 9,773 |
| MAE on estimated totals (mm) | 1.126 | 1.108 | 1.110 | 1.038 |

P5 reduced daily MAE by 6.2% versus P2. It improved [417 of 534 stations](artifacts/stations.csv) and all three [outage lengths](artifacts/by-task.csv). MAE was 1.534, 1.541 and 1.655 mm for 3, 7 and 30 days. The biggest gain was on the [1,495 days without reporting neighbors](artifacts/peers.csv), where MAE fell from 3.601 to 2.100 mm. On the 55,970 days with four to eight donors, MAE fell from 1.656 to 1.587 mm. P3 and P4 reduced false alarms but increased MAE. The P4 to P5 comparison supports adding grid information. A direct comparison of P2 plus ERA5 against P5 would isolate whether the other additions are worth retaining.

At the [original threshold](artifacts/occurrence.csv), P5 traded 2,953 fewer false wet days for 725 more misses than P2. The [net increase](artifacts/misses.csv) was 721 below 10 mm and four at or above 10 mm. The minimum positive V daily observation was 2.54 mm. A secondary [2.54 mm threshold check](artifacts/resolution.csv) gave P5 fewer misses (9,418 vs 9,626) and fewer false alarms (2,240 vs 2,609). That change measures how the methods allocate small predicted amounts. The primary threshold remains fixed.

P5 still [underestimated the 1,417 days with at least 25 mm](artifacts/amounts.csv) by 4.96 mm on average, compared with 5.88 mm for P2. MAE there fell from 9.85 to 8.98 mm. On positive days below 10 mm MAE rose slightly from 2.397 to 2.423 mm.

## Hourly limits

All 116,772 visible daily controls were conserved to 1e−7 mm. P5 reduced MAE across 4,591,388 V gauge states from 8.506 to 8.309 mm. [Gauge tails](artifacts/gauge-tail.csv) and [control classes](artifacts/by-control.csv) remain distinct from direct hourly rain.

At Porter Canyon, the only station with direct PRCP, the 8,639 V hours gave P5 a slightly lower hourly MAE (0.1655 vs 0.1688 mm) and a higher RMSE (0.801 vs 0.665 mm). The extra [squared error](artifacts/direct-errors.csv) came mainly from the 108 complete days wet in both sources. On those days, [peak hourly amount MAE](artifacts/timing.csv) fell from 2.351 to 1.636 mm while the error in the precipitation-weighted center rose from 3.55 to 3.68 hours. With a qualifying peer shape (27 days) center error improved from 4.12 to 3.16 hours. Without one (81 days) it rose from 3.36 to 3.85 hours. The `has_shape` flag always denotes a usable **peer** shape. On the [87 complete days with hidden daily totals](artifacts/direct.csv), hourly MAE fell from 0.0600 to 0.0527 mm.

These development diagnostics do not establish hourly transfer to other stations. Peak errors include discrepancies with visible daily totals, and the center is not the peak hour. The ERA5 product may include information from assimilated observations. The reserved station and time answers remain closed.

A post-score check grouped the 8,639 direct labels by local day, including the partial day. Sum squared hourly error within day, then subtract P2's sum from P5's. Of 360 days, 98 got worse and 53 improved (tolerance 1e−8 mm²). The three largest increases totaled 1,661.47 mm², 97% of the **net change** of 1,719.79 mm². This is not a share of total error. Retain these days in every score.

## Replay and verification

EXECUTED-COMPLETE on 2026-12-29. From the repository root run `bash research/ghcn-rs/snotel/experiments.sh`. Use the same prerequisites as the baseline plus Node and npm for a cold grid build. The [transport](../../../research/ghcn-rs/snotel/experiment-grid.sh) reuses the repository's Open-Meteo reader workflow and downloads missing [Copernicus ERA5](https://doi.org/10.24381/cds.adbb2d47) precipitation. The initial run retrieved 1996–2018 and reused existing 2019–2021 end stamps and the January 2022 boundary. The [packer](../../../research/ghcn-rs/snotel/src/rain_grid.rs) retained 92,086,548 UTC intervals in 404 Parquet files with JSON receipts. All 10,630,452 overlapping values matched the pilot grid, including tail intervals. A second pack reproduced the [receipt digest](artifacts/grid.sha256). The digest covers source end-stamp hashes, cell metadata and Parquet hashes. The initial transport copies and temporary training exports were removed after verification.

The [replay](../../../research/ghcn-rs/snotel/experiments.sh) checks P2 hashes, calendar, cohort, [grid roster](../../../research/ghcn-rs/snotel/experiment-input.sql) and cache. The [predictor](../../../research/ghcn-rs/snotel/src/experiment.rs) uses the [baseline](../../../research/ghcn-rs/snotel/src/baseline.rs) for masked inputs and gauge constraints. Verify all [58 prediction files](artifacts/predictions.sha256) before joining the development key in the [scorer](../../../research/ghcn-rs/snotel/experiment-score.sql). The [shared metrics](../../../research/ghcn-rs/snotel/precip-metrics.sql) keep the original definitions. A warm run on ten workers took 4.48 seconds including 1.25 for preflight and export, 1.07 for P3–P5 and 1.51 for scoring. All 13 reports reproduced. The P0–P2 replay passed unchanged and P2 rows matched in all eight shared reports.

Independent reviewer `continuity_review` checked the working tree against `9ac588f`. Reviewed SHA-256 prefixes were `f764b88c0f5a` for the shared predictor, `41b6a887b824` for experiments, `37ae7624ef5c` for grid packing, `75029d795080` for scoring and `375e02b30a7c` for shared metrics. Independent calculations reproduced 112,275 outage-day forecasts per candidate within 1.3e−13 mm, sampled 82,608 P5 hourly values across both offsets, and verified the aggregate scores, station comparisons and timing. The reviewer flagged the interpretation of peer shape availability and concentration of hourly errors. Both are documented above. No blocking findings. Formatting, Clippy with warnings denied and tests passed for the SNOTEL crate (16 tests), parent research crate and workspace.
