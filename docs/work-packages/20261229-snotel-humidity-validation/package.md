# Independent validation of SNOTEL humidity

**Use R5 for gaps inside an observed humidity record. Use R6 when the station lacks humidity history and label that series as modeled.** Both passed all four tests with measured air temperature and again with simultaneous temperature outages. The existing R5 safeguard also passed. It triggered on six targets with measured air and none during simultaneous outages, so the test says little about choosing R6 specifically on flagged hours.

## Results

On `feat/ghcn`, `f7c036d` froze the [protocol](protocol.md), [inputs, masks, forecasts and scoring code](artifacts/freeze.sha256) before the single score in `fbd0ff7`. All six methods covered all 97,123 hours in [2,083 blocks](artifacts/support.csv) at 68 stations. All held RH values carried the agency's verified grade. The primary sample contains 91,109 positive readings. We report the 6,014 zeros separately and also include them in a sensitivity check.

The table gives [mean absolute error](artifacts/primary.csv) in RH percentage points, averaging within station first and weighting stations equally. Each pair gives measured air followed by simultaneous loss of air temperature. The [decision rule](artifacts/decision.csv) required a strict improvement over ERA5 (R0) and the corresponding model without nearby stations (R4 for R5 and R2 for R6) before rounding.

| Test | Sites | Positive hours | R0 | R4 | Guarded R5 | R2 | R6 |
|---|---:|---:|---:|---:|---:|---:|---:|
| Reserved sites through 2018 | 11 | 30,120 | 13.41 / 13.41 | 9.17 / 9.91 | 8.67 / 9.42 | 11.65 / 12.29 | 11.10 / 11.74 |
| Reserved sites in 2022–25 | 14 | 10,553 | 12.57 / 12.57 | 7.13 / 8.29 | 6.72 / 7.86 | 8.32 / 9.50 | 7.91 / 9.07 |
| Existing RH sites in 2022–25 | 35 | 36,554 | 15.10 / 15.10 | 10.95 / 11.88 | 10.26 / 11.26 | 11.93 / 12.86 | 11.29 / 12.26 |
| New RH sensors in 2022–25 | 18 | 13,882 | 11.41 / 11.41 | 6.92 / 8.06 | 6.79 / 7.93 | 7.42 / 8.57 | 7.29 / 8.43 |

Raw R5 differed from guarded R5 only on the earlier reserved group with measured air, scoring 8.6745 versus 8.6734. All 24 comparisons passed. Peer corrections helped least at the 18 new sensors. During simultaneous outages R6 beat R2 by 0.144 points on average there, with [eight station wins, nine losses and a tie](artifacts/wins.csv). These are descriptive comparisons. Station groups overlap over time.

### What changes under outages

- [Pooling positive hours](artifacts/pooled.csv), guarded R5 scored 8.50 with measured air and 9.49 with reconstructed air. R6 scored 9.86 and 10.81. Raw ERA5 scored 13.12 in both cases. Errors over 25 points numbered 4,433 and 5,612 for guarded R5, 5,846 and 7,294 for R6 and 11,998 for ERA5. [Air MAE](artifacts/paired-air.csv) ranged from 1.11 to 1.30 °C across groups.
- [By duration](artifacts/duration.csv), 72,228 positive hours fell in multiday blocks. Guarded R5 scored 8.93 / 9.95 there and 6.85 / 7.73 in gaps up to one day. With measured air, the later years at existing RH sites accounted for 3,007 of the 4,433 large errors. Their pooled bias was +4.03 points.
- Of [97,123 targets](artifacts/folds.csv), 88,333 had a contemporaneous peer. On the 6,057 **positive** hours without one, R6 exactly reproduced R2 (7.29 / 8.33). R5 can still use peers at the gap edges. On positive hours with peers, R6 scored 10.05 / 10.98 versus R2 at 10.59 / 11.51. Compare methods within each group because site mix differs.
- [Alaska](artifacts/diagnostics.csv) supplied 20,653 positive hours without PRISM. During air outages, regional pooled R6 error was **9.39**, slightly worse than ERA5 at **9.15**. Guarded R5 scored 7.77. The overall pass gives no guarantee of regional superiority. [Gap width by region](artifacts/width.csv) retains the detailed breakdown.

### Zeros and dew point

Including [all verified observations](artifacts/grades.csv) raised pooled guarded R5 MAE to 12.07 / 13.00 and R6 to 13.25 / 14.14. The later reserved group had 2,437 zeros in 12,990 hours. One site's entire held sample was zero in that period. Guarded R5 scored 19.10 instead of 6.69 there with measured air and hour weighting.

A supplemental [audit of visible verified RH](artifacts/visible.csv) found 94,810 of 115,469 zeros in 2022–25 in uninterrupted runs of at least 24 hours, across 16 sites. The longest ran 3,828 hours even with validation targets removed. These runs warrant review. The audit cannot establish which held zeros are invalid. Preserve source values and grades, keep zeros out of calibration and anchors, and flag derived vapor pressure where zero RH cannot yield a finite dew point.

[Direct dew point](artifacts/dewpoint.csv) was available for 512 hours at Porter Canyon, Nevada. Guarded R5 scored 2.11 / 1.99 °C, R6 2.62 / 2.54 °C. Each estimate uses its scenario's air and predicted RH. This one station cannot establish transfer of dew point or vapor pressure accuracy.

## What was independent

The [S8 roster](../20261229-snotel-s8-validation/package.md) contains 693 sites, 82 with RH overlapping the actual air record. Of 47 original humidity donors, 35 supplied later targets. Another 18 temperature development sites contributed new humidity records and 15 of 17 reserved RH sites supplied eligible gaps. The 11 earlier reserved sites also contributed later targets. Screening had already examined availability. We omitted 2019–21 targets due to prior pilot work. Both prior temperature validation masks stayed in place, covering 1,552,862 v1 and 1,783,794 v2 hours (3,336,656 total). Earlier development history was available for calibration.

We used the [development estimators](../20261229-snotel-humidity/package.md) unchanged. R5 combines daily-adjusted grid moisture, station calibration, nearby stations and a 12-hour endpoint bridge. Guarded R5 uses R6 on flagged air. R6 uses grid moisture and other stations. Reloading each target without any of its own moisture history reproduced every R6 estimate in both runs. Local air history was still available. The 487 development stations lacking RH cannot verify these modeled series directly.

The [mask](../../../research/ghcn-rs/snotel/examples/humidity/validation.rs) requires complete local days and visible adjacent hours in RH and air. We removed RH, dew point, source and grade together across stations. For simultaneous outages we removed air and its quality code on the same hours before fitting. We used S8 without native daily controls for all missing air, including background holes. Only 534 development sites could supply air residuals and 47 could supply moisture residuals. Month-hour fits stop at 2021. Visible endpoints on either side and concurrent peers make this a retrospective test. ERA5 and PRISM can incorporate station observations. The tests cannot establish fully independent gridded inputs or performance during actual equipment failures.

## Reproduction and checks

**Ran** with Rust 1.95.0, Polars, DuckDB 2.0.1 and four Rayon workers. Starting from the screened AWDB snapshot, precipitation roster, S7 and S8 validation caches and the development humidity archive, run from the repository root.

```sh
bash research/ghcn-rs/snotel/humidity.sh
bash docs/work-packages/20261229-snotel-humidity-validation/verify.sh
```

The second command includes [the forecast replay](../../../research/ghcn-rs/snotel/r-validation.sh). It also reruns [visible-only QC](visible.sql) and [aggregate calculations](diagnostics.sql) against the published results. The original single score used `bash "$src/temperature-guard.sh" duckdb -list < "$src/r-validation-score.sql"` in the prepared stage, with `src` set to the absolute SNOTEL research directory. Retire these target hours. Replays omit scoring.

- Reconciled 311 source files to screening. The hour index starts at 1980-01-01 local standard time. Use the AWDB epoch offset of 87,648 hours, subtract one additional hour for interval means (RHUMV) and prefer instantaneous RHUM. Convert reported DPTP from °F to °C. Keep verified, corrected or estimated inputs within the station's air support. Actual held blocks span March 2002 through December 2025.
- Reused S8 air inputs and extended ERA5 dew point via Open-Meteo to 78 cells, including 10 new historical cells. Matched the nine-hour overlap in 68 existing cells. Each cell has 262,992 UTC hours from 1996 through 2025 plus nine hours for local alignment. Matched all 9,498 earlier PRISM AN91d daily mean dew point values at each of 56 shared sites. Used all 10,958 dates at 70 continental sites, ending each daily window at noon UTC. Skip incomplete boundary windows and the 12 Alaska sites for this adjustment. Grids remain in ignored Parquet with JSON sidecars.
- Matched both prior temperature mask digests, all new masks, both forecast digests and the development archive signature. Warm validation replay took 50.39 s including compilation and checks. Each air pass took about 3.54 s and each moisture pass about 1.46 s. Peak sampled process RSS was 3,140 MiB. The separate development replay took 43.22 s.
- Passed `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` in the temporary thermal build, SNOTEL crate, GHCN research crate and root workspace. Including `cargo test --example humidity`, 452 tests passed and 10 were ignored. The final UTC boundary test uses index 10,958 for the incomplete January 2026 interval and verifies that its 24 hours are unavailable. No production code or database changed.

## Review

`continuity_review` independently checked `40938f3..f7c036d` before scoring and `f7c036d..fbd0ff7` afterward. No blockers. The reviewer reconciled all 48 primary rows and 24 decisions. We clarified the distinction between prior validation masks and development history and documented the limited evidence for the air safeguard, the new-sensor losses, zero sensitivity and the simulated nature of R6.

The same reviewer checked the supplemental analyses at `53b3258`. All 96 summary values reconciled. We corrected the narrative to include both temperature validation rounds and separated safeguard counts by air condition. We verified the latter using `SELECT count(*), countif(review)` on each set of forecast Parquet files before cleanup.
