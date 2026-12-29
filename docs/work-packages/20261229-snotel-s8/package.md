# S8 screening of estimated SNOTEL temperature extrema

**Advance S8 to fresh testing.** Keep S7 and S8 as research outputs. S8 recovered much of the accuracy lost by excluding agency estimates and kept the S7 safeguards. The distinction between estimated **daily controls** and the quality of **hourly measurements** matters. An estimated daily pair can help on a day with verified hourly measurements.

## Evidence

The [protocol](protocol.md), Rust implementation, scorer and forecast digests were committed in `62f95a1` before scoring on `feat/ghcn`. We used the 534 development sites through 2021. No [S7 validation](../20261229-snotel-temperature-validation/package.md) fold was reopened. The original panel reproduces the [S7 development](../20261229-snotel-temperature/package.md) inputs and predictions. The additional challenge kept all existing masks and removed another 1,774 complete days at 124 stations, 42,576 hours in total. We refitted all stations and donors with those hours missing. The challenge overrepresents estimated controls by design. It uses the same stations and is development evidence.

Mean absolute errors in °C below cover **all ordered daily pairs with at least one agency estimate**, including rejected pairs. Daily errors give equal weight to stations and to each day's sampled minimum and maximum. Each daily target requires 24 hidden verified readings. Hourly errors pool all hidden verified readings on eligible dates, including mixed grades.

| Verified targets | Support | S4 | S5 | S7 | S8 |
| --- | ---: | ---: | ---: | ---: | ---: |
| [Original days](artifacts/daily.csv) | 71 days at 16 sites | 3.465 | 3.467 | 4.806 | 4.082 |
| [Original hours](artifacts/hourly.csv) | 2,029 | 1.708 | 1.704 | 2.174 | 1.798 |
| [Challenge days](artifacts/challenge-daily.csv) | 632 days at 53 sites | 0.952 | 0.949 | 1.415 | 0.959 |
| [Challenge hours](artifacts/challenge-hourly.csv) | 17,256 | 1.361 | 1.370 | 1.569 | 1.397 |

S8 beat S7 on both measures in the [original test](artifacts/decision.csv) and [challenge](artifacts/challenge-decision.csv). Daily error fell at 13 of 16 and 47 of 53 sites respectively. On the challenge, S8 admitted [1,542 days](artifacts/challenge-routes.csv) and retained S7 on 232. [Regional results](artifacts/challenge-extrema.csv) show lower day-weighted verified Tmin and Tmax errors in both Alaska and the contiguous states. S2 and S3 coincide in Alaska.

Across **all** original verified targets the difference is small. [Station-weighted daily error](artifacts/all-days.csv) fell from 0.4019 to 0.3987 over 21,324 days. [Hourly error](artifacts/all-hours.csv) fell from 1.0534 to 1.0520 over 578,605 hours. S4 scored 0.4294 and 1.0463 respectively. S8 matched S7 on all 3,233,831 [original target hours](artifacts/routes.csv) outside ordered estimated pairs.

## Tradeoffs

S4 and S5 use estimated controls more freely and scored better than S8 on eligible verified targets. On 5,103 estimated **hourly** challenge readings, S4 had 645 errors over 10 °C and S5 had 666. S7 and S8 each had three. On 20,217 corrected challenge readings S8 reduced hourly MAE from 1.725 to 1.704, yet errors over 10 °C rose from 340 to 363. [Twenty-four new crossings](artifacts/challenge-tails.csv) occurred across eight dates at three contiguous U.S. sites, with one resolved.

The large verified errors deserve separate scrutiny. Of 139 challenge errors over 10 °C, 138 already exceeded that threshold under S7. For 120, the restored observation differed from its corrected ERA5 baseline by over 15 °C. On the [original masks](artifacts/tails.csv), 41 of 52 were similarly flagged. The flags are descriptive and available only after restoring observations. A discrepancy cannot identify which source was wrong. We kept every label in the score.

## Reconstruction and replay

On [natural gaps](artifacts/natural.csv), S8 changed 1,916 hours on partial days and 6,672 on completely missing days. The largest change was 4.61 °C. All 72,853,368 observations retained their original values and grades. The [714,165 interior fills](artifacts/reconstruction.csv) stayed between −48.56 and 42.30 °C. No extension beyond the first or last accepted hour. Of these fills, 55 were in partial boundary days excluded from the [daily table](artifacts/days.csv).

Run `bash research/ghcn-rs/snotel/s8.sh` after preparing the S7 development caches. The [replay](../../../research/ghcn-rs/snotel/s8.sh) checks both mask projections, paired forecasts, restored observations and reports. The ignored `raw/temperature.duckdb` retains the previous research schema and adds `decisions` for the 38,965 natural gap hours on eligible dates. Method 5 marks the 8,588 changed hours at 73 sites. See [SPEC-SNOTEL](../../specifications/SPEC-SNOTEL.md) for route codes.

Fresh confirmation still needs previously unscored targets and evidence on how estimated extrema were produced. AWDB controls and PRISM may reuse the hidden measurements. These tests cannot establish performance during a real sensor failure where those upstream inputs disappear.

## Verification and disposition

EXECUTED-COMPLETE. The cached replay took 45.7 seconds with four Rust workers. The initial S7 forecast took 2.08 seconds and S8 added 1.26 seconds. Peak sampled process memory was 1,982 MiB with the 4 GiB watchdog active. The S7 validation freeze still verifies. Formatting, Clippy with warnings denied and default tests passed across the research crates and workspace, 419 passed and 10 ignored. All three dedicated S8 tests passed separately.

Independent reviewer `continuity_review` checked `b329087..f28b10b` against the protocol and reconciled decisions, support, tails and aggregate errors. The reviewer found that replay initially left an existing local database unchecked. We added [row counts and order-independent signatures](artifacts/database.csv) for all six stored tables. Replay checked both the fresh build and existing file read-only. This compares logical contents, without checking view definitions or binary file layout. The reviewer verified that fix and the additional diagnostics through `c4b49fd`. No outstanding findings.
