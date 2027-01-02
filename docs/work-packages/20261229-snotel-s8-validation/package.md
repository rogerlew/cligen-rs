# SNOTEL S8 independent temperature validation

**S8 passed all five prespecified comparisons against S4.** Recommend S8 for retrospective SNOTEL temperature reconstruction with local history. It improved daily extrema and reduced large errors. S4 retained a small advantage on pooled verified hourly error. We left production archives and generation profiles unchanged.

## Design

On `feat/ghcn`, commit `a63cbea` froze the [protocol](protocol.md), [code and receipts](artifacts/freeze.sha256), masks, forecast hashes and support before the single aggregate score in `fbe730d`. The [S8 policy](../20261229-snotel-s8/package.md) comes from `8920388`. The 41 additional sites were outside the earlier 652-site panel. They passed the hourly-era screen for temperature alone. The 534 development sites remained the only possible donors. Visible pre-2022 history at each station supplied calibration.

The [inventory](artifacts/folds.csv) covers 1,783,794 hours in 32,785 gaps, including 65,921 complete local days. All methods covered every target. All 1,552,862 previous validation hours stayed masked. The v1 mask digest reproduced and the v2 targets had zero station-date overlap with v1. Earlier development and challenge labels were confined to other station-period combinations. We omitted 2019–2021 from scoring. The original station and time panels share history with prior work, even with disjoint targets.

## Verified results

Daily error averages sampled Tmin and Tmax absolute errors within station and then equally across stations. Hourly MAE pools held readings. Both use °C. Daily support counts stations with at least one complete 24-hour verified day. The [decision](artifacts/decision.csv) required a strict daily improvement and an hourly increase of at most 0.05 °C against S4 in each fold, before display rounding.

| Sites and period | Verified days / sites | S4 daily | S7 daily | S8 daily | S4 hourly | S8 hourly |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| New through 2018 | 2,010 / 18 | 0.4201 | 0.4067 | 0.4040 | 1.1034 | 1.0980 |
| New in 2022–2025 | 676 / 25 | 0.5493 | 0.5578 | 0.5482 | 0.9834 | 0.9723 |
| Development in 2022–2025 | 8,707 / 376 | 0.4171 | 0.4352 | 0.4030 | 1.0362 | 1.0452 |
| Earlier reserved through 2018 | 3,716 / 36 | 0.4470 | 0.4141 | 0.4142 | 1.0248 | 1.0266 |
| Earlier reserved in 2022–2025 | 1,845 / 86 | 0.4713 | 0.4789 | 0.4619 | 1.1039 | 1.1075 |

The narrowest margin was **0.00116 °C** on new sites in 2022–2025. S8 won at [18 of 25 sites](artifacts/wins.csv) with complete verified days. The mean difference is too small to claim a practically meaningful advantage on that subset. The folds share locations or years.

Across the [pooled verified results](artifacts/pooled.csv), S8 reduced day-weighted Tmin error from 0.374 to 0.340 °C versus S4. Tmax error barely changed at 0.441 versus 0.440 °C. Freeze-crossing errors fell from 521 to 485 on 16,954 verified days. Hourly MAE rose from 1.047 to 1.051 °C over 459,403 verified hours, while errors over 10 °C fell from 148 to 95. Pooling is descriptive and uses published six-decimal means.

## What the estimated controls contributed

Only [15,000 hours](artifacts/controls.csv) had eligible estimated controls. S8 changed 13,116 forecasts from S7. Of the [402 verified days with estimated controls](artifacts/estimated.csv), 355 were at 28 development sites in 2022–2025. On those days equal-station daily MAE was 1.233 °C for S7, 0.479 for S8 and 0.327 for S4. S8 recovered much of the loss from excluding estimates. S4 beat S8 on this subset in four folds. Evidence specific to estimated pairs at the new sites is thin. Only four verified days through 2018 and 13 in 2022–2025 qualified. The latter came from one site.

The [corrected readings](artifacts/comparison.csv) also met both criteria in every fold. Across 1,324,315 corrected hours, S8 reduced errors above 10 °C from 1,186 for S4 to 570. Relative to S7, [no hour crossed the 10 °C error threshold in either direction](artifacts/severity.csv) in any grade. The corrected-hour increase observed in development did not recur. Only 76 estimated hourly targets and one complete all-estimated day were available. Fifty-seven days mixed hourly grades.

The [outage comparison](artifacts/extrema.csv) suppresses native daily controls. S8 then inherits S7's fallback. It improved on S2 in all five verified daily comparisons, but pooled verified hourly error reached 1.198 °C. Daily controls and PRISM can incorporate station measurements. A masked-hour test cannot establish that those controls remain available in a real outage or that a site without history can be reconstructed. See [gap widths](artifacts/width.csv), [regions and controls](artifacts/daily.csv), [temperature tails](artifacts/tails.csv) and [cold, high-range days](artifacts/cold-range.csv).

## Replay and verification

With the [S7 validation caches](../20261229-snotel-temperature-validation/package.md) present, run `bash research/ghcn-rs/snotel/s8-validation.sh`. The [driver](../../../research/ghcn-rs/snotel/s8-validation.sh) verifies both freezes. It applies a [fixture patch](../../../research/ghcn-rs/snotel/s8-validation.patch) to a temporary copy of the original Rust driver to preserve the v1 replay. The patch updates input counts, reconstructs the prior mask and changes the sampling salt. The model's numerical rules are unchanged. The S8 overlay uses the same pre-2022 cutoff for both corrections. A separate development replay reproduced the original forecasts, scores and database signatures.

The 41 additional sites required 27 new Copernicus ERA5 cells via Open-Meteo and 33 contiguous U.S. sites from Oregon State University PRISM AN91d. Alaska uses no PRISM. We caught a row ordering mismatch during cache assembly and explicitly sorted by panel, station and date before prediction. All 655 PRISM site calendars passed. Acquisition used the existing public data transports. Input caches, projections and forecasts stay out of Git.

The cached validation replay took 41.65 seconds. The upstream forecast took 3.78 seconds and S8 added 2.09 seconds with four Rust workers. Peak sampled resident memory was 3,106 MiB with the 4 GiB watchdog active. The [scorer](../../../research/ghcn-rs/snotel/s8-validation-score.sql) first passed a synthetic test. Only the frozen scorer read real answers. To regenerate the descriptive summaries, run `duckdb -list < ../diagnostics.sql` from `artifacts/`. These five sets of targets are now spent.

EXECUTED-COMPLETE. Reviewer `continuity_review` independently checked `8920388..a63cbea` before scoring, including station assignment, v1 exclusions, cutoffs, guards and the unrounded decision. The reviewer then reconciled the published aggregates through `fbe730d`. No blockers. The review highlighted thin new-site support for estimated controls and the narrow new joint margin. Both limitations are recorded above. Formatting, Clippy with warnings denied and tests passed in both research crates and the workspace, including the four S8 tests, with 423 passed and 10 ignored. The temporary validation driver also passed formatting, Clippy and all 26 tests.

The reviewer also reconciled all 20 pooled rows at `1818a1f` and found the opening results sections missing from that revision. We restored the design, results and limitations in `e73652a`. The reviewer verified the fix against the aggregate evidence and closed the finding.
