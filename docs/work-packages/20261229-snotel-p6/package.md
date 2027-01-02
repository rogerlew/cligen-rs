# SNOTEL precipitation P6

Base `7b429b1` on `feat/ghcn`. Use the frozen [development fixture](../20261229-snotel-precip/package.md), [P2](../20261229-snotel-baselines/package.md) and [P5](../20261229-snotel-p345/package.md). Keep the reserved answers closed. No parameter search or production changes.

## Plan before scoring

Use P2's eight nearest same-clock peers at 1–200 km. Blend their inverse-distance-squared daily mean with the station's ERA5 total in a 3:1 ratio, using ERA5 alone if there are no reporting peers. Omit wet-day tapering, elevation weighting and seasonal station-pair ratios. Rescale to the same available gauge budget over the gap and guard days as P2. Retain P5's hourly profile, visible daily controls and reset handling. Predictions outside complete station outages must match P5 exactly.

Pin all 534 sites, 117,092 blocks and 404 ERA5 cells. Use the baseline mask and leap-day checks on 73,568,136 training hours and 3,065,316 training days, including 66,399,580 accepted gauge and 2,934,708 daily values. No new monthly or annual fits. UTC grid intervals already start at the beginning of the accumulation hour. Convert local standard time by subtracting station offset once. Do not extrapolate beyond station support.

Freeze hashes before scoring. Primary comparison is V daily MAE with equal-site and station win checks. Compare RMSE, bias, wet-day critical success index at 0.254 mm, 2.54 mm sensitivity, ≥25 mm events, outage lengths, peer availability, E sensitivity, cumulative state and direct hourly rain. This tests removal of the extra components jointly.

## Results and decision

Keep P5 as the leading daily candidate. P6 improved on P2 at [420 of 534 sites](artifacts/stations.csv). Against P5 it won at 216 sites, lost at 311 and tied at seven within 1e−8 mm. Its overall daily MAE penalty was small (0.009 mm), and it achieved the lowest RMSE. The joint removal of tapering and station-pair adjustments cannot tell us which component matters. The next useful comparison would keep the P5 taper on P6's unadjusted neighbors.

[Daily errors](artifacts/overall.csv) use 62,043 V labels. Bias is prediction minus observation. Keep the 50,232 estimated labels separate.

| Metric | P2 | P5 | P6 |
| --- | ---: | ---: | ---: |
| MAE (mm) | 1.734 | 1.626 | 1.635 |
| Equal-site MAE (mm) | 1.745 | 1.631 | 1.639 |
| RMSE (mm) | 3.526 | 3.322 | 3.271 |
| Bias (mm) | −0.146 | −0.133 | −0.143 |
| Critical success index at 0.254 mm | 0.580 | 0.608 | 0.586 |
| Missed wet days at 0.254 mm | 3,175 | 3,900 | 2,702 |
| False wet days at 0.254 mm | 12,726 | 9,773 | 13,168 |
| MAE on estimated totals (mm) | 1.126 | 1.038 | 1.066 |

P6 reduced [misses](artifacts/misses.csv) by 1,198 relative to P5, including 32 fewer misses on days with at least 10 mm. It also produced 3,395 more [false alarms](artifacts/occurrence.csv). On observed dry days, P6 changed 3,409 P5 dry predictions to wet at 0.254 mm. Of these, [3,408 were below 2.54 mm](artifacts/transitions.csv). Fourteen went the other way. With the threshold raised to the [smallest positive V daily total](artifacts/resolution.csv) of 2.54 mm, P6 had 62 fewer false alarms and 115 more misses than P5. The critical success indices narrowed to 0.571 for P6 and 0.574 for P5. The observations cannot resolve how much of the predicted light precipitation actually fell.

* On [1,417 days with ≥25 mm](artifacts/amounts.csv), P6 averaged 32.26 mm against 37.77 mm observed. Its MAE was 9.12 mm versus 8.98 for P5. On positive days under 10 mm, P6 improved MAE from 2.42 to 2.30 mm.
* For [3-, 7- and 30-day outages](artifacts/by-task.csv), P6 daily MAE was 1.528, 1.551 and 1.665 mm. It beat P5 on three-day MAE and on RMSE at all three lengths.
* P6 had slightly lower MAE with [zero to three reporting peers](artifacts/peers.csv) and slightly higher MAE with four to eight. Both grid methods use ERA5 alone before normalization on days without peers. They can still differ after distributing the common budget across the surrounding days.
* The [scorer](../../../research/ghcn-rs/snotel/p6-score.sql) verified exact P5/P6 equality on 2,802,528 hours with visible daily controls, including gauge states and nulls. Across 4,591,388 V gauge states the MAEs were 8.309 and 8.305 mm respectively. At Porter Canyon, [87 complete direct days with hidden controls](artifacts/direct.csv) gave P6 hourly MAE of 0.0533 mm versus P5's 0.0527. The [108 controlled wet days](artifacts/timing.csv) have identical timing by construction. A single station cannot establish transfer of hourly skill.

## Replay

Run `bash research/ghcn-rs/snotel/p6.sh` from the repository root with the P3–P5 prerequisites. A cold run rebuilds missing dependencies. The [script](../../../research/ghcn-rs/snotel/p6.sh) verifies reference hashes, runs the masked preflight and [predictor](../../../research/ghcn-rs/snotel/src/experiment.rs), checks [58 prediction hashes](artifacts/predictions.sha256) and only then opens the development key for scoring. The 32 MiB of local Parquet predictions stay in ignored `raw/pred`. A warm replay took 3.97 seconds, including 1.19 for preflight and export, 0.97 for prediction on ten workers and 1.32 for scoring. No production model changed or reserved answers were opened.

## Verification

EXECUTED-COMPLETE on 2026-12-29. Independent reviewer `continuity_review` checked the working tree against `7b429b1` (SHA-256 prefixes `95147767c08c` for the shared baseline driver, `9892ad68ce85` for the experiment, `b312dc759711` for the P6 scorer and `5f966f39e85a` for shared experiment reports). Independent calculations matched all 112,275 outage-day forecasts within 8.6e−14 mm including 3,133 days with no reporting peer. The reviewer verified controlled-hour parity, hashes, aggregate scores, station wins and both occurrence cutoffs. No blockers or leakage found.

Two P6 replays matched all 14 reports. The original P0–P2 and P3–P5 replays also passed with the shared code. Formatting, Clippy with warnings denied and tests passed for SNOTEL (17 tests), the parent research crate and the workspace.
