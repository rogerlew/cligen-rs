# SNOTEL hourly temperature and daily extremes

Development on `feat/ghcn` from `577dbd0`. Use the 534 nonreserved sites and the screened observation windows through 2021. Keep later years and other stations out of model development. Work only within the first and last accepted TOBS. Verify the source against station screening, including leap dates and local clocks.

## Plan before scoring

Construct disjoint deterministic 1, 2, 5, 12 and 23 hour gaps and 1, 3, 7 and 30 day outages, covering multiple seasons. Select by availability, never temperature. Hide every selected hour from predictors, station calibration and peers at once. Keep labels separate. Report V primary, corrected and estimated grades separately. Check that daily NRCS extrema agree with the intended local day using entirely visible hours.

Compare a linear bridge, ERA5 with local month/hour bias correction, a peer residual model, PRISM daily adjustment and an optional native daily control. Distinguish outage reconstruction without any local daily evidence from cases where both daily controls survive. Score hourly MAE, bias, RMSE, fully hidden daily minimum and maximum MAE and freeze-thaw classification by gap length and geography. Audit rare cold and warm errors. Keep observed samples unchanged. Freeze forecast digests before scoring. Reconstruct natural gaps on the development panel with the preferred configuration. No independent validation or production change in this package.

### Candidates

S0 linearly bridges visible endpoints. S1 corrects instantaneous ERA5 by the station's visible monthly mean residual for each local hour. S2 adds 70% of the distance and elevation weighted mean of simultaneous peer residuals, with up to eight same-clock stations 1–200 km away. Both taper endpoint departures over five hours and use linear interpolation for isolated hours.

S3 moves S2 halfway toward monthly bias-adjusted PRISM extrema on complete noon-UTC intervals, changing only missing samples on completely missing local days. Alaska keeps S2. S4 and S5 add native daily evidence to S2 and S3 respectively. For complete local outages, adjust the extrema of the estimated hourly profile 85% toward the local daily pair corrected for sampling differences. With partial days, clip predictions to the raw daily range only if visible hours agree within 1 °C. Skip absent or inverted pairs, inverted calibrated targets and months with fewer than 30 paired full days. Never overwrite a visible hour.

S0–S3 represent no surviving station extrema. S4–S5 test additional information for the same gaps, wherever it exists. The native pair can itself be derived from station temperatures. PRISM can also contain information from target stations. Compare hourly and fully hidden daily errors within grade. Use both verified and corrected results for choosing a provisional fill policy.

## Development results

**Use S7 provisionally for the local research archive.** S4 gave the lowest verified hourly MAE. S5 improved the extrema. Two follow-up experiments addressed poor daily controls and extreme gap fills after seeing development evidence. S7 favors a more conservative response to suspect inputs. The station and time tests for temperature have not been run.

The [hourly test](artifacts/hourly.csv) covers 3,237,123 hidden hours. All six initial candidates and both exploratory variants used the same masks. The primary grade has 578,605 verified hours at 168 stations and 21,324 [fully hidden verified days](artifacts/extrema.csv). Corrected readings account for 2,658,198 hours at 471 stations and 98,304 complete days. Station counts overlap. Only 320 hourly estimates and nine complete estimated days were available.

Mean absolute errors in °C follow. Daily extrema use only full days with 24 hidden readings of one grade. The table counts verified days where models disagree with observations on whether the minimum was ≤0 °C and the maximum >0 °C.

| Method | Verified hourly | Corrected hourly | Verified minimum | Verified maximum | Crossing errors |
| --- | ---: | ---: | ---: | ---: | ---: |
| S0 linear | 4.420 | 4.937 | 3.535 | 8.184 | 7,210 |
| S1 local ERA5 | 1.658 | 1.790 | 1.617 | 1.546 | 2,663 |
| S2 peers | 1.322 | 1.353 | 1.330 | 1.225 | 2,233 |
| S3 PRISM | 1.180 | 1.208 | 0.980 | 0.832 | 1,544 |
| S4 peers and station controls | 1.046 | 1.099 | 0.352 | 0.449 | 641 |
| S5 PRISM and station controls | 1.052 | 1.107 | 0.314 | 0.438 | 609 |
| S6 guarded controls | 1.053 | 1.098 | 0.317 | 0.440 | 609 |
| S7 disagreement fallback | 1.053 | 1.098 | 0.317 | 0.438 | 609 |

S3 is the strongest tested whole-station outage proxy overall. Alaska uses S2 in that experiment. The S4–S7 scores reflect the additional information in daily controls, which may come from the same instrument. Only 84 complete verified days lacked ordered native controls, including two in Alaska. On the other 82 days S3 had higher hourly MAE than S2 (1.60 versus 1.48 °C). These data cannot establish an advantage on real instrument outages. PRISM may also contain target observations. See [hourly errors by width](artifacts/width.csv) and [daily performance by region, control availability and duration](artifacts/daily.csv). The sampling design overrepresents longer stress tests relative to typical short gaps.

### Data checks and exploratory safeguards

- On [497,546 complete verified days](artifacts/alignment.csv) with a verified ordered pair, hourly samples averaged 0.322 °C above the native minimum and 0.549 °C below the maximum. The corresponding differences on 2,283,620 corrected days were +0.378 and −0.754 °C. Same-day alignment outperformed either one-day shift for both grades. [33 inverted pairs](artifacts/controls.csv) were ineligible.
- S6 drops estimated daily pairs from calibration and application. It rejects an entire day's native adjustment if any adjusted hour differs from S3 by more than 10 °C, then bounds estimates to the screen range of −65 to 60 °C. Hourly estimates still participate as accepted observations. Compared with S5, estimated-grade absolute errors above 5 °C fell from 81 to two. Verified cold-hour MAE at ≤−20 °C rose from 1.884 to 2.198 °C.
- S6 produced 246 natural fills over 45 °C. On 92 of the 93 affected dates the station itself reported a value over 45 °C. S7 marks disagreement exceeding 15 °C from locally bias-corrected ERA5 on any hour. For flagged estimates only, replace the estimate with that baseline plus the S2 peer correction when its magnitude is ≤8 °C. Otherwise use the baseline alone. This also affects cold conditions, including possible inversions. S7 trades [warm-tail accuracy](artifacts/tails.csv) for caution. Verified MAE at ≥30 °C rose from 1.588 to 1.732 °C versus S6. There was little change in overall hourly error.
- After restoring development labels we refit and filled 714,165 internal missing hours, preserving 72,853,368 readings. We excluded 603 hours beyond the first or last TOBS at five sites. The [archive](artifacts/reconstruction.csv) keeps 26,441 flagged measurements unchanged. The final fallback changed 1,986 estimates at 93 sites. Filled values range from −48.56 to 42.30 °C. Flags measure disagreement, not proven faults. Raw accepted extremes remain in daily extrema. Review flagged dates before operational use.
- The [daily table](artifacts/days.csv) includes 3,065,288 complete days, of which 97,746 include reconstructed hours. Another 55 imputed hours fall in partial edge days. Reporting by grade uses 3 for V, 2 for C and 1 for E. A mixed-grade day in the score reports has grade 0.

## Replay

From the repository root, with the [screened source](../20261229-snotel-screen/package.md) and [v1 cohort](../20261229-snotel-precip/package.md) available, run

```sh
bash research/ghcn-rs/snotel/temperature.sh
```

The [database contract](../../specifications/SPEC-SNOTEL.md#temperature-development-v1) covers `raw/temperature.duckdb`, a local 631 MiB DuckDB. The script stages a fresh build and retains an existing publication. The 534 sites span portions of 1996–2021. Rust and Polars extract screened NRCS observations. We used Copernicus ERA5 from Open-Meteo and Oregon State University PRISM Climate Group AN91d daily extrema for the 508 continental sites. PRISM and ERA5 use separate Parquet caches with JSON receipts. All station data, keys and caches remain outside Git.

The mask ranks candidate dates by SHA-256 per station and year, attempts one of 72, 168 or 720 hours, then one of each shorter duration. A short gap requires a fully observed local day before masking. Adjacent days protect visible anchors. All sites are masked simultaneously. The prediction command receives neither gap widths nor answers. The script verifies the panel, grid, mask, predictions, restored fills and reports before publishing. An independent signature per station checks the stored values against the restored source.

The initial all-at-once PRISM join created severe memory pressure and was stopped. The replacement pairs the two files one batch at a time, checks every key and packs the verified series. A four-worker replay with warm caches took 29.5 seconds including projection, scoring, reconstruction and database checks. Prediction took 2.08 seconds and filling took 2.93 seconds. Peak sampled resident memory in the replay was 1,979 MiB. The launcher samples each numerical process at 0.2 second intervals and stops it above 4 GiB. This is a monitor rather than an operating-system memory limit.

## Independent review and disposition

EXECUTED-COMPLETE, 2026-12-29. Reviewer `continuity_review` reviewed the numerical changes in `af7ce28` against `577dbd0`, the staged inputs and the aggregate results. The review found the reversed provider coordinate mapping in the intermediate batch reader. We corrected the column order, verified all 508 site histories, added digest and date-order checks, and the reviewer confirmed the mapping and digest fix. We added the corrected-grade clock check, a whole-day disagreement regression test, and review counts in the daily output. The reviewer verified masking, support boundaries, ERA5 placement, grade and control handling, S6 and S7 behavior and the aggregate reconciliation. No blocking findings remain.

The complete cached replay matched all hashes and reports. Formatting, Clippy with warnings denied and default tests passed in both research crates and the main workspace. There were 419 passing tests and 10 ignored tests. No production switch or external comparison.
