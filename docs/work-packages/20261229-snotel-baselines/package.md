# SNOTEL precipitation baselines

Based on `083fae6` on `feat/ghcn`. Use the [development fixture](../20261229-snotel-precip/package.md) only. Freeze predictions before starting the scorer. No reserved labels, other gauges, external grids, parameter search or production changes.

## Design before scoring

Compare P0 (uniform gauge bridge), P1 (unconstrained nearby daily amounts) and P2 (nearby timing constrained by the gauge budget). Score all 117,092 development blocks on their native support. Primary outcomes are V-label MAE in mm for cumulative states and daily amounts. Report bias, RMSE, station-weighted errors, outage duration, reset and ordinary gaps, occurrence at 0.254 mm, grade E sensitivity, and daily control agreement separately. Use complete direct days wet in both records for conditional peak magnitude and timing diagnostics. The single direct station cannot validate hourly timing elsewhere.

The fixture supplies fixed local standard hour indices since 1980, with interval-ending direct rain already moved back one hour. No clock adjustment. Expect 534 stations, 73,568,136 training hours (66,399,580 gauge, 51,678 direct, 69,783,574 temperature), and 3,065,316 days (2,934,708 daily totals). Pin leap-day and window counts before prediction. Use only visible accepted readings, including E as context. A month contributes to the local climatology only through visible daily amounts and needs at least 30 such days pooled over years. No complete-year assumption. Exclude all 2022 and later readings and all reserved sites even as neighbors.

## Methods

The [Rust implementation](../../../research/ghcn-rs/snotel/src/baseline.rs) uses the eight nearest other training stations 1–200 km away sharing the target's UTC offset. Choose stations by great-circle distance before checking daily availability. Weight accepted daily amounts, including zeros, by inverse squared distance. With no available peer, use the target's mean for that calendar month over visible training days. This happened on [3,133 of 112,275 outage days](artifacts/coverage.csv).

For each outage estimate the opening state of the first guard day from the prior midnight gauge plus that prior day's visible control. Subtract this from the visible midnight state after the last guard day. Both guard days participate in distributing that budget. Score only the core. Treat magnitudes at or below 1e−7 mm as zero and reject larger negative budgets. This is retrospective gap filling. It requires observations after the gap and the daily and cumulative products may share a sensor.

* **P0** distributes the budget equally over all days and hours. When the budget is unavailable, use the target's monthly mean.
* **P1** takes the peer estimate for each day without correcting the sum to the gauge budget.
* **P2** rescales P1's daily amounts to the budget. Spread a positive budget uniformly when all weights vanish (55 outages). Fall back to P1 when a boundary is unavailable (four outages).

When the daily amount is visible, all three methods conserve it. P1 and P2 then coincide. For hourly allocation they weight donor profiles by daily amount and inverse squared distance. Use a profile only on a wet donor day with 25 complete, nondecreasing gauge readings and positive net change. Normalize each donor's increments first. Exclude the September 30 reset crossing. Fall back to equal hourly amounts if no profile qualifies. These are proxy weights for timing.

For gauge reconstruction during outages, accumulate predicted amounts from the estimated opening state. With a missing left boundary use the closing state minus the complete estimated total and floor reconstructed states at zero. On ordinary shorter gaps interpolate between the two visible gauge readings in proportion to the modeled interval rain, or linearly if dry. Declining states can occur without negative rain. Across October 1, accumulate September 30 from its starting level, reset to zero and interpolate to the October 2 reading. No method had qualifying peer timing on the selected October cases.

## Results

All 117,092 blocks received predictions at all 5,497,128 core hours. The [scorer](../../../research/ghcn-rs/snotel/baseline-score.sql) verified 116,772 visible daily controls within 1e−7 mm for every method. It matched 4,791,272 labels per model. Primary [errors](artifacts/overall.csv) use 4,662,070 V observations. The remaining 129,202 estimated labels are reported separately. Bias means prediction minus observation.

| Primary metric | P0 | P1 | P2 |
| --- | ---: | ---: | ---: |
| Daily MAE, 62,043 days (mm) | 3.331 | 2.060 | 1.734 |
| Daily MAE, equal station weight (mm) | 3.286 | 2.093 | 1.745 |
| Daily RMSE (mm) | 6.421 | 4.446 | 3.526 |
| Daily bias (mm) | −0.463 | −0.049 | −0.146 |
| Daily critical success index | 0.440 | 0.565 | 0.580 |
| Gauge state MAE, 4,591,388 readings (mm) | 11.608 | 12.338 | 8.506 |
| Direct MAE, 8,639 hourly amounts (mm) | 0.1686 | 0.1801 | 0.1688 |

**Carry P2 forward as the daily outage baseline.** It reduced daily MAE by 48% versus P0 and 16% versus P1. It beat P0 at [521 of 534 stations](artifacts/stations.csv) and P1 at 470. P2 daily MAE was [1.624, 1.639 and 1.767 mm](artifacts/by-task.csv) for 3-, 7- and 30-day outages. P1 had the smallest absolute aggregate bias.

Two problems remain. At the 0.254 mm threshold P2 produced [12,726 false wet days and missed 3,175](artifacts/occurrence.csv). On [1,417 days with at least 25 mm](artifacts/amounts.csv) P2 averaged 31.89 mm against 37.77 mm observed. These amount bins condition on observations and describe where the errors occur. Do not apply their mean biases as prediction corrections.

Gauge state errors include large changes even in accepted data. For October, [3,736 errors above 100 mm](artifacts/gauge-tail.csv) accounted for 70% of absolute error. Across short gaps 8,098 pairs of endpoints declined. Keep state interpolation distinct from rainfall, retain the tails, and report [wet and dry controls](artifacts/by-control.csv) separately.

**Hourly skill remains unresolved.** At Porter Canyon, [108 complete days](artifacts/direct.csv) had rain in both records. Only 27 had a usable donor profile. Across those 108 days, [mean absolute error in the rain-weighted center of the day](artifacts/timing.csv) rose from 3.24 to 3.55 hours with peer timing. Peak hourly amount MAE fell from 2.48 to 2.35 mm. The center metric does not measure the hour of the peak. Magnitude errors include any disagreement with the daily control. Another 77 complete controlled days disagreed on occurrence. Keep these results diagnostic and obtain independent hourly evidence at more sites.

## Replay and review

EXECUTED-COMPLETE, 2026-12-29. From the repository root run `bash research/ghcn-rs/snotel/baselines.sh` with the frozen fixture or its upstream cache, the locked Rust crate and DuckDB CLI 2.0.1. The [preflight](../../../research/ghcn-rs/snotel/baseline-input.sql) verifies the split counts above, 530 station-days and 12,720 hours on February 29, 2020, and the 1996–2021 bounds. Rust verifies each site and time index. A ten-worker warm replay of all three methods took 3.94 seconds including 1.15 seconds for preflight and export, 1.01 for prediction and 1.29 for scoring. Sequential column traversal cut prediction time from 26.69 seconds to 1.02 in the initial trial with identical output.

`raw/pred/*.parquet` holds 67 MiB of ignored predictions. Columns `g0–g2` are masked gauge states and `p0–p2` are interval amounts for P0–P2. `donors` and `timed` count usable daily and shape peers. `bounded` marks an available outage budget and `flat` flags positive budgets with zero total peer weight. The [script](../../../research/ghcn-rs/snotel/baselines.sh) verifies [58 file hashes](artifacts/predictions.sha256) before opening the development key and compares all ten reports byte for byte. Hashes include serialization details, so toolchain changes may require a separate numerical comparison. No reserved answers were opened.

Independent reviewer `continuity_review` checked the changes against `083fae6` (final SHA-256 prefixes `2436ec1dca8f` for the predictor, `32682402b873` for preflight and `33365c3f5924` for scoring). The reviewer reproduced all 112,275 outage-day estimates within 1e−12 mm and identified near-zero subtraction noise. The symmetric zero tolerance and regression tests corrected two spurious fallback flags. Re-review verified the fix, 58 file hashes, all 15 aggregate rows, six occurrence tables, station comparisons and direct-day diagnostics. No outstanding blocker. Formatting, Clippy with warnings denied and tests passed for the SNOTEL crate (13 tests), parent research crate and workspace.
