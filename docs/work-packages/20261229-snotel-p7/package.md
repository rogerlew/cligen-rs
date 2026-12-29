# SNOTEL precipitation P7

Base `1c66b42` on `feat/ghcn`. Run P7 on the frozen [development fixture](../20261229-snotel-precip/package.md) paired to [P5](../20261229-snotel-p345/package.md) and [P6](../20261229-snotel-p6/package.md). Keep reserved answers closed. No tuning or production change.

## Plan before scoring

P7 adds P5's occurrence taper to P6's daily mixture, with no elevation weighting or historical pair fit. Let w be the share of reporting peer weight on days with at least 0.254 mm and G the local-day ERA5 amount in mm. Use up to eight same-clock peers at 1–200 km with inverse squared distance weights. Multiply P6's daily blend (75% peer mean, 25% G) by min(1, 2 × (2w + min(G / 2, 1)) / 3). With no reporting peers keep G. Normalize across the full guarded outage to the same gauge budget when available. Use P5/P6 hourly timing, preserve visible controls and require exact controlled-hour equality.

Repeat the baseline calendar and mask preflight on 534 stations, 117,092 blocks, 404 ERA5 cells, 73,568,136 training hours (66,399,580 gauge values) and 3,065,316 training days (2,934,708 accepted totals). Use only visible daily readings with no new month or year fits. The station clock uses local standard time. Subtract the station offset once for the already aligned grid. Preserve leap days and station bounds.

Freeze prediction hashes before scoring. Primary outcome is V daily MAE with equal-site MAE and station wins. Include RMSE, bias, CSI at 0.254 and 2.54 mm, missed and false wet days, ≥25 mm events, gauge and direct errors, outage lengths, donor counts and E sensitivity. P7 against P6 isolates the taper including budget redistribution. P7 against P5 removes elevation and station-pair adjustments together.

## Results and decision

**Carry P7 forward for daily outage validation.** P7 matched P5 closely without the seasonal pair fits or elevation weighting. The [station comparison](artifacts/stations.csv) shows 270 lower daily MAEs, 257 higher and seven ties versus P5 (1e−8 mm tolerance). The median station difference was −0.00054 mm. A 0.0032 mm improvement in pooled MAE is too small to justify a claim of meaningful superiority. Simplicity favors P7. P6 remains useful when missing wet days carries a higher cost.

The [primary scores](artifacts/overall.csv) use 62,043 V daily observations at 534 stations. Bias is prediction minus observation. The 50,232 estimated daily labels are a separate sensitivity check.

| Daily metric | P5 | P6 | P7 |
| --- | ---: | ---: | ---: |
| MAE (mm) | 1.626 | 1.635 | 1.623 |
| Equal-site MAE (mm) | 1.631 | 1.639 | 1.627 |
| RMSE (mm) | 3.322 | 3.271 | 3.302 |
| Bias (mm) | −0.133 | −0.143 | −0.133 |
| Critical success index at 0.254 mm | 0.6084 | 0.5858 | 0.6084 |
| Misses at 0.254 mm | 3,900 | 2,702 | 3,891 |
| False alarms at 0.254 mm | 9,773 | 13,168 | 9,792 |
| Critical success index at 2.54 mm | 0.5743 | 0.5714 | 0.5740 |
| MAE on estimated daily totals (mm) | 1.038 | 1.066 | 1.037 |

### What the taper changed

P7 improved daily MAE over P6 at 358 sites, lost at 169 and tied at seven. It reduced [false wet days](artifacts/occurrence.csv) by 3,376 net, while missing 1,189 additional wet days. All 1,189 moved from P6 predictions between 0.254 and 2.54 mm to P7 predictions below 0.254 mm. There were [no reverse changes on observed wet days](artifacts/transitions.csv). Of these [additional misses](artifacts/additional-misses.csv), 971 recorded exactly 2.54 mm. Only 29 reached 10 mm, the maximum was 20.32 mm and none reached 25 mm. At the [minimum positive V amount of 2.54 mm](artifacts/resolution.csv), P7 missed 103 fewer wet days than P6 and produced 55 more false alarms. The reporting increment limits interpretation of differences in predicted drizzle.

On [1,417 days with at least 25 mm](artifacts/amounts.csv) P7 had the lowest MAE (8.96 mm) but still averaged 5.06 mm below observations. P6 had the smallest MAE on positive days below 10 mm. P7's [3-, 7- and 30-day outage MAEs](artifacts/by-task.csv) were 1.532, 1.542 and 1.650 mm. Its advantage over P6 came mostly from days with [four to eight reporting peers](artifacts/peers.csv). Normalizing across the outage can change a day with no peers even when all three methods use the same grid value for that day initially.

### Hourly interpretation

P5, P6 and P7 predictions matched exactly across 2,802,528 controlled hours, including gauge states and missingness. All 116,772 daily controls were conserved within 1e−7 mm. V gauge MAE was 8.317 mm for P7, 8.309 for P5 and 8.305 for P6. Direct hourly MAE on [87 complete days with hidden totals](artifacts/direct.csv) was 0.0528 mm for P7. The [108 controlled days wet in both records](artifacts/timing.csv) had identical peak and timing errors by design. Only Porter Canyon supplies direct hourly observations, so no network-wide hourly conclusion follows.

## Verification and replay

EXECUTED-COMPLETE on 2026-12-29. From the repository root run `bash research/ghcn-rs/snotel/p7.sh` with the P6 prerequisites. The [replay script](../../../research/ghcn-rs/snotel/paired.sh) checks the reference and ERA5 caches and uses P2 for donor counts. It runs the [Rust experiment](../../../research/ghcn-rs/snotel/src/experiment.rs) and checks [58 prediction hashes](artifacts/predictions.sha256) before the [development scorer](../../../research/ghcn-rs/snotel/p7-score.sql) opens the key. A warm replay took 5.04 seconds including 1.15 seconds of prediction on ten workers. All 15 reports reproduced. Predictions occupy 32 MiB of ignored Parquet. Replays for P0–P6 passed. Reserved answers stayed closed.

Independent reviewer `continuity_review` checked the working tree against `1c66b42`. SHA-256 prefixes are `0de4bc2d18be` for the profile, `45cda7938d7a` for the experiment, `33ff868d1a39` for the shared scorer and `19d01fd09be8` for the P7 scorer including the additional miss distribution. Independent calculations matched all 112,275 outage-day estimates within 5.69e−14 mm, verified controlled-hour parity, all 15 overall score rows, station comparisons, both occurrence cutoffs and the exact amounts on additional misses. No blockers. Formatting, Clippy with warnings denied and tests passed in SNOTEL (18 tests), the parent research crate and the workspace. No production changes.
