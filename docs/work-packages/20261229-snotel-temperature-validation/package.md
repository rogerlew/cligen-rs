# SNOTEL S7 independent validation

Use the [frozen protocol](protocol.md). Work on `feat/ghcn` from `84f6f89`. Keep raw data, keys and predictions in the ignored local cache.

## Decision

**Hold S7 at research status.** It met the verified hourly tolerance in all three folds. It reduced the primary daily error at held-out stations through 2018, but increased it in both 2022–2025 tests. No model, archive or release was changed in response to the scores.

Commit `2594f16` fixed the [protocol](protocol.md), [code and data digests](artifacts/freeze.sha256) before the only aggregate evaluation. The [decision table](artifacts/decision.csv) uses unrounded comparisons. The primary grade is V. Daily error is the mean of Tmin and Tmax absolute errors within each station, averaged equally across stations. Each day requires 24 hidden observations of one grade. Hourly MAE pools hidden hours. All temperature errors are °C.

| Holdout | Verified hours | Full V days | Daily S4 → S7 | Hourly S4 → S7 | Daily wins / ties / losses |
| --- | ---: | ---: | ---: | ---: | ---: |
| Reserved sites through 2018 | 106,544 | 3,947 | 0.435 → 0.409 | 1.024 → 1.031 | 30 / 0 / 5 |
| Later years at development sites | 227,603 | 8,388 | 0.414 → 0.437 | 1.031 → 1.051 | 256 / 1 / 126 |
| Reserved sites in later years | 53,201 | 1,982 | 0.487 → 0.527 | 1.069 → 1.100 | 54 / 0 / 28 |

A majority of [stations improved](artifacts/wins.csv) in all three comparisons. The losses were larger than the gains on average in both later folds. [Day-weighted extrema](artifacts/extrema.csv) show the same direction. In the joint fold, minimum error rose from 0.415 to 0.457 and maximum error rose from 0.539 to 0.596. Freeze-crossing errors on verified days changed from 117 to 111, 247 to 252 and 95 to 96 in table order.

Agency-corrected readings account for 1,165,490 of 1,552,862 [hidden hours](artifacts/hourly.csv). They met both criteria in all three tests. Mean station daily errors improved by 0.046, 0.019 and 0.019 °C. These results do not supersede the verified criterion. There were 24 estimated hourly readings, no all-estimated held days and 46 mixed-grade days. Grades of hourly observations and of daily controls are separate.

## Investigating the misses

The clearest difference occurs on verified hourly dates with an **estimated daily minimum or maximum**. S4 can use those controls. S7 excludes them during calibration and application. In the two later tests, estimated controls accounted for 380 of 10,370 complete V days. Removing this subgroup from the day-weighted calculation reverses the direction of the losses. The following [diagnostic](artifacts/control-extrema.csv) uses day weights and rounded [group reports](artifacts/daily.csv). It cannot decompose the equal-station criterion exactly.

| 2022–2025 | Daily control | Days | S4 | S7 |
| --- | --- | ---: | ---: | ---: |
| Time | Verified or corrected | 8,094 | 0.4134 | 0.3950 |
| Time | Estimated | 276 | 0.3151 | 1.2242 |
| Joint | Verified or corrected | 1,874 | 0.4879 | 0.4792 |
| Joint | Estimated | 104 | 0.2541 | 1.3773 |

The remaining 22 days had an absent or inverted pair. Estimated controls could be derived from the same hourly station data. A small error relative to those data cannot establish that a control is safe during a genuine sensor failure. S4 and S7 also differ in PRISM use and other safeguards. This association motivates development work on control reliability. It does not isolate a causal effect.

- The final S7 disagreement rule changed just [four verified and 48 corrected hours](artifacts/controls.csv) relative to S6. On those verified hours MAE rose from 3.06 to 11.24 °C. S6 also missed both later daily criteria. Removing that one rule would not fix the result. The safety of retaining suspect observations in the original archive is a separate question.
- With native daily controls disabled, S7 reduced equal-station daily error versus S2 from 1.242 to 0.860, 1.161 to 0.873 and 1.160 to 0.874. Hourly MAE fell in each fold. The [Alaska subset](artifacts/regional-extrema.csv) had essentially identical day-weighted extrema performance without PRISM. The continental gains may reflect target observations in PRISM. These are simulated outages, with retrospective context and a station history.
- On [freezing nights with at least 15 °C daily range](artifacts/cold-range.csv), S7 lowered Tmin error versus S4 in each fold. This diagnostic cannot identify inversions. [Cold and warm tails](artifacts/tails.csv) have limited support, including just 34 verified warm hours in the joint fold. The [gap-width results](artifacts/width.csv) separate Alaska and continental cases.

## Coverage, replay and review

The [mask inventory](artifacts/support.csv) spans 28,279 gaps. Reserved sites contributed 10,938 gaps at 118 stations through 2018 and 3,185 at the same 118 stations in 2022–2025. The time test covered 14,156 gaps at 527 other stations. Seven development sites ended before that period. The folds share stations or years. They are not three independent replications.

All methods covered all 1,552,862 target hours and 57,461 full hidden days. Masks preserved endpoints, actual support and local clocks. Calibration used only visible data before 2022. Reserved sites could supply their own history and never served as donors. We reused development caches and extended Copernicus ERA5 via Open-Meteo to 479 cells and Oregon State University PRISM AN91d to 622 sites. All overlapping temperatures agreed. No extrapolation to unsampled record boundaries.

Run `bash research/ghcn-rs/snotel/thermal-validation.sh` from the repository root with the [development caches](../20261229-snotel-temperature/package.md). The [replay](../../../research/ghcn-rs/snotel/thermal-validation.sh) verifies the public checksums and forecast hashes without scoring. Only the [frozen scorer](../../../research/ghcn-rs/snotel/thermal-validation-score.sql) opened the real key. The [additional diagnostics](diagnostics.sql) read only published aggregates from the artifacts directory. The three v1 temperature folds are now spent.

The four-worker cached prediction took 2.74 seconds. The full replay took 20.5 seconds, and scoring took 1.25 seconds separately. The initial prediction process sampled 2,946 MiB peak resident memory. The 4 GiB watchdog remained enabled. Both the validation forecasts and the original development run reproduced their pinned results.

EXECUTED-COMPLETE. Independent reviewer `continuity_review` checked the split, model, calibration limits, donor exclusion, grid alignment and scorer against `84f6f89`, then checked the aggregates for `2594f16` without opening keys. We verified the development grid digest before extension and added exact decision comparisons before scoring. The reviewer reconciled all hourly, daily and paired summaries, counts and decisions. No blockers remain. Formatting, Clippy with warnings denied and default tests passed in the research crates and workspace, with 419 passing and 10 ignored.
