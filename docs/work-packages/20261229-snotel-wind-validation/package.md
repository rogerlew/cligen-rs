# Independent validation of SNOTEL wind

**N2 and N4 passed all four independent comparisons with ERA5.** Use N2 for retrospective gaps with local wind history. Use N4 for explicitly modeled estimates where the target lacks wind history. Retain source-quality warnings and avoid using these estimates for extremes. Neither the model nor the development archive changed.

## What passed

The [protocol](protocol.md) and [forecast receipts](artifacts/freeze.sha256) were frozen at `2ab0e2f` on `feat/ghcn` from `1dc15c5`. The single score in `c75d8fc` required both speed MAE and horizontal vector RMSE to improve on N0 (ERA5) in each test separately. We calculated errors within station first and weighted each station equally. Entries are **speed MAE / vector RMSE**, in m/s. [Primary scores](artifacts/primary.csv) and [unrounded decisions with reported deltas](artifacts/decision.csv) are available.

| Test | Sites | Verified hours | N0 | N1, regression | N2, regression and endpoints | N4, no local wind history |
|---|---:|---:|---:|---:|---:|---:|
| Reserved sites through 2018 | 22 | 67,514 | 1.699 / 2.850 | 0.641 / 1.363 | 0.593 / 1.293 | 1.483 / 2.605 |
| Reserved sites in 2022–25 | 24 | 29,420 | 1.777 / 3.133 | 0.727 / 1.625 | 0.665 / 1.532 | 1.567 / 2.879 |
| Original wind sites in 2022–25 | 66 | 91,439 | 1.730 / 2.860 | 0.776 / 1.496 | 0.690 / 1.387 | 1.501 / 2.599 |
| New speed sensors in 2022–25 | 14 | 13,375 | 1.245 / 2.366 | 1.245 / 2.366 | 1.063 / 2.159 | 0.996 / 2.052 |

N2 also improved both metrics over N1 in each group. At the 66 original stations N2 beat N0 on both metrics at 65 sites, N4 at 48, with three N4 ties. [Station comparisons](artifacts/wins.csv) count the same reserved site in two periods when eligible. These tests establish an average improvement and do not establish that every site benefits.

### New sensors

The 14 new speed sites had no pre-2022 data for calibration, so N1 reproduced ERA5 exactly. N2 still used observed wind around each gap. N4 did better overall here. Looking at [gap widths](artifacts/width.csv) after scoring explains the difference.

| Duration | Verified hours | N2 pooled speed MAE | N4 pooled speed MAE |
|---|---:|---:|---:|
| Through 24 hours | 2,503 | 0.696 | 0.954 |
| Multiday | 10,872 | 1.408 | 1.083 |

These are hour-weighted means of the published width strata for `new_sensor`. The N2 endpoint correction reaches only 12 hours inward. Without calibration, the middle of a long gap uses ERA5. N4 could use peers for 13,374 of 13,375 hours. This suggests testing a separate strategy for long gaps at new sensors. We did not fit a duration switch on these answers.

## Pooled results and limitations

Across [201,748 verified pairs](artifacts/pooled.csv) at 105 distinct stations, N2 reduced speed MAE from 1.652 to 0.689 m/s and vector RMSE from 3.325 to 2.078 m/s. N4 scored 1.419 and 3.114 m/s. Signed speed bias was +0.010 for N2 and +0.710 m/s for N4. Absolute speed errors above 5 m/s numbered 6,858 for ERA5, 1,165 for N2 and 5,637 for N4.

- [Regional and duration summaries](artifacts/diagnostics.csv) show that in Alaska N4 only reduced speed MAE from 1.943 to 1.876 m/s. N2 scored 0.728. On the 16,583 verified hours without a peer, N4 equaled ERA5. On 185,165 hours with peers, N4 improved MAE from 1.673 to 1.418.
- Mean circular error was 48.2° for N2 on 181,596 of 183,179 moving hours. N4 scored 69.4° on 182,108 issued bearings, effectively level with ERA5. The angle metric requires positive observed and predicted speeds. N2 predicted 3,217 calms against 18,569 observed and misclassified 18,518 hours.
- On the [9,278 direction-only hours](artifacts/direction.csv), the circular endpoint bridge improved station-average angular error in each group with support, but still missed by 52.7–71.0°. These sites have no speed truth. The `new_sensor` label in this secondary table simply identifies nonreserved direction-only sites.
- [Strong winds](artifacts/bands.csv) at or above 8 m/s account for just 1,811 hours at 21 stations, none in the new-speed group. They averaged 16.09 m/s. N2 estimated 7.01, N4 2.79 and ERA5 3.10. N4 did worse than ERA5 on this subset. Even after removing 335 flagged strong-wind targets, average underestimation was 4.70 m/s for N2 and 8.07 for N4. The test evaluates hourly means.

### Quality checks

Co-stamped maxima were available for 201,734 pairs, leaving 14 without one. On the 155 [reported means exceeding those maxima](artifacts/review.csv) by over 5 m/s, N2's average absolute error was 8.51 m/s, compared with 0.68 on other matched pairs. N2 exceeded the maximum by this margin 27 times, including 24 new conflicts. N4 did so 1,499 times and ERA5 1,764. A conflict warrants review of both measurements. Maximum availability here is much higher than during natural outages.

We retained all verified pairs for the decision. The [sensitivity check](artifacts/unflagged.csv) removed 7,808 flagged hours using the development criteria for prolonged reported calm, very high means and maximum conflicts. Pooled speed MAE fell to 0.634 and 1.347 m/s for N2 and N4 respectively. Both still beat N0 in all four station-balanced tests. Two stations lost all eligible targets in the later-year test of original sites.

## Independence and scope

We used the [693-station temperature roster](../20261229-snotel-s8-validation/package.md) to set station windows, clipping leading and trailing temperature gaps. No other meteorological measurements entered the wind model. Of [125 listed speed sensors and 132 listed mean bearing sensors](artifacts/metadata.csv), [117 and 127 respectively](artifacts/panel.csv) had accepted data within these limits. Height metadata was absent. We used the same WSPDV and WDIRV mean channels and excluded instantaneous, peak and secondary instruments from predictors. The separate WSPDX maximum was read for diagnostics after prediction.

- AWDB hours use the 1980 local standard epoch, with a shift of −87,648 hours from the source epoch and −1 hour for interval ends. The [input check](../../../research/ghcn-rs/snotel/n-validation-input.sql) matched screened speed and vector counts across 486 files. We hashed a further 570 file entries for the maximum projection. These inventories can overlap.
- The [holdouts](artifacts/support.csv) total 3,970 gaps at 114 stations. The 202,069 paired hours covered 106 sites before excluding [321 pairs with estimated inputs](artifacts/grades.csv). All 235 excluded later reserved pairs came from one site. We excluded 2019–21 targets to avoid the pilot. Earlier targets came only from reserved sites. Original wind sites were tested only after 2021. These windows are now spent.
- Rust reused the [development implementation](../../../research/ghcn-rs/snotel/examples/wind.rs) with a [temporary validation patch](../../../research/ghcn-rs/snotel/n-validation.patch). Selection used complete local days, visible anchors and availability alone. All stations lost both fields and both grades simultaneously at target hours. Only visible observations through 2021 entered the regression. N2 could use adjacent visible readings on either side. The 77 original paired sites were the only eligible N4 donors. Every N4 forecast matched exactly after stripping the target's wind data and channel dates. Actual stations without instruments still cannot verify the estimates directly.
- Both Copernicus ERA5 wind components through Open-Meteo cover 113 cells. We extended 96 cached cells after matching the ten overlapping UTC hours and acquired 17 additional histories. Each contains 262,992 hours in 1996–2025 plus ten hours for local alignment and interval midpoints. Upstream grids may incorporate station observations. This was a retrospective test of unseen wind targets. It cannot establish independence from upstream assimilation.

## Reproduction and review

**Ran** with Rust 1.95.0, DuckDB 2.0.1, four Rayon workers and one Polars thread. With the AWDB snapshot, screening database, precipitation roster, development wind database and wind grid cache available, run from the repository root.

```sh
bash research/ghcn-rs/snotel/n-validation.sh
(cd docs/work-packages/20261229-snotel-wind-validation/artifacts && duckdb -list < ../diagnostics.sql)
```

The first command reproduces inputs, masks and forecasts and verifies hashes without scoring. The second reconciles the published summary tables only. The original score used `bash "$src/temperature-guard.sh" duckdb -list < "$src/n-validation-score.sql"` in the prepared stage with `src` set to the absolute SNOTEL research directory. The scorer was tested with synthetic labels first. Keep the grid in ignored Parquet with JSON sidecars. Only digests and aggregates are tracked.

The ERA5 extension took 101.49 s. Clean warm replay took 16.74 s including compilation, 0.63 s for masking and 0.84 s for forecasting with the N4 isolation test. Peak sampled process RSS was 1,681 MiB. Passed `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` in the temporary validation crate, SNOTEL, GHCN research and root workspace. Including the three explicit example test runs, 436 passed and 10 were ignored.

`continuity_review` independently reviewed `1dc15c5..2ab0e2f` before scoring and `2ab0e2f..c75d8fc` afterward. No blockers. All eight decisions and 24 diagnostic rows reconciled. We clarified the direction-only group label and documented the limitations for strong winds, unavailable peer reports and missing maxima.
