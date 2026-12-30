# Expanded GHCN climate archive

On `feat/ghcn` from `936dafb9`. Assemble the retrospective station database from the [verified weather supplement](../20261230-ghcn-multivariate/package.md) and original station precipitation. Keep the existing release, evaluations and source records intact. Never use this file for benchmarking, training or grading. No evaluation predictions or withheld answers enter the build.

Preflight the 1,077 station windows from 1996–2025, using UTC interval starts since 1980 and Gregorian local dates at fixed offsets. Expect 213,529,709 hours including 186,446,404 recorded precipitation values, 8,898,006 local dates, 6,178 leap dates and 8,895,961 complete dates. Check each station against the original record bounds and sensor inventory. Do not extend endpoints. Use full dates only for daily summaries and adjacent complete dates for transitions. Require all calendar dates for monthly peaks, and all months for calendar-year completeness. Preserve station-level counts of observations, estimates and reviews. Inspect extreme rainfall before fitting and compare output to inputs after assembly. Use [O7 and D5](../20261230-ghcn-rain-o7/results.md) on actual gaps, including partial dates, without reading test keys. Retain Fullhart where defined and assess the I7 fallback for the unsupported classes.

## Result

EXECUTED-COMPLETE. The self-contained DuckDB v2.0.1 file `raw/output/climate.duckdb` contains all 1,077 stations across 50 states. The [v3 schema](../../specifications/SPEC-STATION-CLIMATE.md#expanded-ghcn-archive-station-climate-v3) includes hourly precipitation, temperature, relative humidity, dew point, wind and solar energy, daily extrema and totals, 12,924 station-month profiles, 219,708 wind sector rows, observed baselines, support counts and source receipts. Both the 421 hourly and 656 daily eligibility records have hourly output. The previous 202-station archive, masked tests, station grades and public site are unchanged.

The [inventory](artifacts/coverage.csv) gives local dates, years, model choices and rainfall coverage for every station. Preflight and the final read agree on the counts above. Of 213,529,709 hours, 185,836,119 had both air temperature and precipitation reports before additional review. Observed fields preserve those source values. Assembled fields retain accepted observations and incorporate estimates. Flags distinguish replacements, internal gaps and supplementary estimates outside individual sensor histories. No station interval was extended.

The archive spans 22,840 complete calendar years across stations, with a median of 22. Four stations have fewer than ten full years. USW00003882 has seven, USW00093245 nine, USW00093781 six and USW00094794 four. The 2,045 partial dates retain their available hours and have null daily measures. Only complete local dates contribute to daily weather statistics. All 12,924 profiles have at least four complete occurrences of their calendar month for peak calculations. July at Marysville AP (USW00093205) has zero wet days in 558 days. Its wet-day mean and wet-after-wet probability are undefined. Ten profiles have undefined wet-day skew. Preserve these nulls when reading the file.

## Rainfall

| Precipitation source | Station-hours |
|---|---:|
| Retained hourly observations | 186,444,873 |
| Estimates constrained by daily amounts | 17,030,241 |
| Estimates without a daily constraint | 10,054,595 |
| Total | 213,529,709 |

The 27,084,836 estimates cover 27,083,305 original gaps and 1,531 screened reports. The [review ledger](artifacts/extremes.csv) preserves the original values and classifies all 964 hourly reports of at least 75 mm, including 252 retained after review. The [screen](../../../research/ghcn-rs/station-climate/controls.sql) excludes 141 previously identified codes, 505 large discrepancies with daily evidence, 61 weakly supported reports and three additional Stampede Pass reports. It checks nearby dates to allow for reporting offsets and prevents suspect matching daily amounts from restoring those excluded peaks.

Independent review found 21 positive Jacksonville reports amounting to 1,054.9 mm on 19–21 June 2005 despite three zero daily observations. We repeated the screen nationally for [clusters](artifacts/clusters.csv) left after the individual exclusions. We compared the residual daily depth with surrounding GHCN-Daily totals, temperature and 36-hour ERA5 and nearby gauge sums. The SQL records thresholds and specific station exceptions. Two screened dates at USW00014918 lacked gauge data. Missing gauge evidence counts as no corroboration. These are retrospective review decisions with uncertainty. The 52 flagged dates plus one adjacent report at USW00024106 added 821 exclusions across 27 stations. After removing flagged values from both target and donor inputs and refitting, Jacksonville has zero assembled rain over those 72 hours. The original values remain in `hourly.obs_precip_mm`.

The [Rust reconstruction](../../../research/ghcn-rs/station-climate/precip.rs) uses the existing C5 calibration for outages of up to 12 hours (3,653,048 hours, including 47,397 without sufficient local support). Longer gaps use F4 with ERA5 and available gauges. Long gaps on incomplete boundary days use the unscaled forcing blend. Calibration uses the actual available record. The [summary](artifacts/summary.csv) distinguishes stations with and without aligned daily totals.

We extracted 8,830,083 qualifying daily precipitation reports. Each source needs 30 or more wet comparisons on complete three-day sequences, at least 80% agreement within the larger of 1 mm and 10%, and lower absolute error than either one-day shift. Of 2,649 station-source pairs, 2,162 passed at 1,035 stations. D5 apportioned the missing amount on 1,192,880 dates, preserving accepted hourly observations. All accepted totals balance within 1e-7 mm. On 115,630 conflicting dates we preserved the hourly observations and the unconstrained estimates. See the [allocation routes](artifacts/routes.csv). For the remaining 42 stations, the [NOAA reporting times](artifacts/clocks.csv) included 36,239 non-midnight whole-hour matches at six stations. No [reporting window](artifacts/clock-support.csv) passed the O7 alignment test, so all 42 used C5/F4 alone.

## Peak rates

Fullhart covers 1,058 stations. We used the [I7 transfer](../20261229-hourly-peaks-i7/results.md) for the remaining 11 Dsb, six Am and two Dwc stations. The [19 estimates](artifacts/i7.csv) range from 1.658 to 1.888. The station seed key is 2,000,000 plus the numeric NOAA station suffix. We verified 236 paired development files, used 64 neighbors and 256 draws, and rounded rain to 0.01 mm only for the I7 calculation. The SQL and Rust masks agreed on 2,866 eligible months and 2,765 wet months. Some stations contribute just four distinct calendar months of warm-event support. Applying a single factor across the year is an extrapolation for those seasons.

All [13 estimates above 100 mm in one hour](artifacts/estimated-extremes.csv) came from daily constraints. The highest is 247.81 mm at Del Rio International Airport on 23 August 1998. The 432.6 mm daily total left four missing hours to reconstruct. A correct daily amount cannot establish the true peak. We retained the estimates and exposed them in `estimated_rain_extremes` for sensitivity analysis. Neither the daily reconciliation nor the I7 adjustment independently validates these peaks.

## Reproduction and review

From the repository root, use the [replay script](../../../research/ghcn-rs/station-climate/replay.sh).

```sh
bash research/ghcn-rs/station-climate/replay.sh
```

With the file present, replay checks its SHA-256, runs the [read-only audit](../../../research/ghcn-rs/station-climate/check.sql) and regenerates the coverage, summary, allocation and extreme estimate tables. The database alone is sufficient for querying. It is 5,587,873,792 bytes with SHA-256 `ec5633b9f13ce8a8ed376f3a545cd2ff1ac07e9a5ec3c9b35fffac81b6d31332`. The digest identifies this local file. Physical layout can vary on rebuild.

For a fresh build use a clean package `raw/` directory and the upstream local inputs. These are the [GHCN bulk archive](../20261226-ghcn/package.md) including `us-1980-2025.duckdb`, the [corrected weather build](../20261230-ghcn-multivariate/package.md#four-station-follow-up) with its observation, grid, donor, factor and Rust caches, and the [I6 development stage](../20261229-hourly-peaks-i6/results.md) checked against the I2 file digests. The clock lookup reuses original NOAA Parquet and JSON from the O7 cache or retrieves missing source files. No masked predictions enter this build. Use the pinned code with Rust, the native DuckDB CLI, Bash and macOS sed. Counts and checks are specific to this input snapshot. The large inputs, generated binaries, intermediate precipitation Parquet and DuckDB stay out of Git.

With cached inputs, eight Rayon workers and one Polars thread, the Rust precipitation pass took 23.2 s. The I7 run took 1.67 s. Assembly of 54 batches took 102.56 s, final aggregation 22.20 s and verification before publication 13.31 s. These are stage timings and exclude acquisition, compilation and input preparation. The second read took 24.62 s and exactly reproduced the four audit tables. Formatting, strict Clippy, script syntax, 256 workspace tests (10 ignored) and nine research tests passed.

Independent numerical review by `expanded_review` found the Jacksonville episode in the initial build at `db45eff5`. After the national rescreen and rerun at `74d76ff6` the reviewer confirmed all 1,531 exclusion keys, donor handling, alignment scores, 1,308,510 daily control decisions and all 19 I7 factors. The final comparison matched all 213,529,709 hours to the weather and precipitation inputs, recomputed daily rain and monthly peaks and transitions using 290,834 complete months and 8,894,884 consecutive day pairs, and verified the checksum and 37,887 provenance entries. Clean on recheck. The extreme timing uncertainty above remains a limitation of the evidence.
