# SNOTEL hourly wind reconstruction

**Choose N2 inside local wind records and N4 for modeled wind without local history.** Use the circular endpoint correction for gaps at the six direction-only sites. These are development choices. Wind direction without local history is weak, strong winds are underestimated, and some suspect source readings propagated into the fills. Use the review flags before using this archive for forcing.

## Holdout results

On `feat/ghcn` from `f6518f1`, commit `ca43332` froze the [protocol](protocol.md), [code, masks, input and prediction digests](artifacts/freeze.sha256) before scoring in `34dbe38`. All forecasts covered the same [310,087 paired hours and 33,150 direction-only hours](artifacts/coverage.csv) in 6,460 gaps. The [primary score](artifacts/primary.csv) uses 309,980 verified pairs at 77 sites. It excludes [107 pairs with an agency estimate](artifacts/grades.csv). Compute each site's mean absolute error in speed and root mean squared two-component vector distance, then average across stations. Errors are m/s.

| Model | Speed MAE | Vector RMSE | Pooled speed bias | Pooled direction MAE |
|---|---:|---:|---:|---:|
| N0, ERA5 | 1.610 | 2.602 | +1.193 | 68.3° |
| N1, station regression | 0.499 | 1.073 | +0.027 | 45.7° |
| **N2, regression and endpoints** | **0.472** | **1.031** | +0.027 | 44.2° |
| N3, also peers | 0.470 | 1.043 | +0.025 | 45.9° |
| **N4, ERA5 and peers without local history** | **1.341** | **2.298** | +0.883 | 68.7° |

N2 [beat ERA5](artifacts/wins.csv) on speed at all 77 stations and on vector error at 76. N3 improved speed by another 0.002 m/s but increased vector error by 0.012 m/s. The [frozen sum of ratios](artifacts/ranking.csv) favored N2, 0.68962 versus 0.69298. Peer adjustments in N4 improved both metrics at 64 sites. Without a reporting peer, N4 equaled ERA5 on all 31,549 verified pairs. At genuinely uninstrumented sites there is no direct verification. Local exposure and sensor height remain unknown.

[Pooling by gap and region](artifacts/width.csv), N2 speed MAE was 0.428 m/s through 24 hours and 0.510 for multiday gaps. In Alaska it scored 0.703 versus ERA5 at 1.468 and N4 at 1.310. In the contiguous states N2 scored 0.459 versus 1.626 and 1.364. These summaries weight each row's MAE by its hour count.

### Direction, calm and strong winds

Pooled direction error uses the shorter circular arc where both speeds are positive. Of 280,839 moving observations, N0 issued 280,818 bearings, N2 issued 279,608 and N4 issued 279,072. On [direction-only holdouts](artifacts/direction.csv), the circular bridge improved equal-site error from 75.33° to 70.77°. Those stations cannot verify speed or calm. Their diagnostic compares bearings on all verified hours, even when the separate speed model might predict calm.

- Of 29,141 reported calms, N2 reproduced 2,045. The 28,327 calm classification errors include false positives. Some long calm runs merit source review.
- [Speed bands](artifacts/bands.csv) show N2's direction error falling from 48.7° below 2 m/s on moving winds to 23.0° at 2–8 m/s and 13.2° at 8 m/s or above.
- The 1,933 hours at or above 8 m/s came from only 17 stations. Speeds averaged 11.09 m/s. N2 averaged 7.23 and N4 averaged 5.53. N4's high-speed MAE was 6.15 versus 6.10 for ERA5. N2 reduced absolute speed errors over 5 m/s from 7,201 to 562 across the full test. Avoid using these estimates as gusts or reliable extremes.

## Quality review after scoring

In `70844de` the [archive](artifacts/archive.csv) retained a maximum observed 64.69 m/s and a maximum estimated 64.59 m/s. We checked these against the separate AWDB WSPDX::1 channel **after** scoring. WSPDX did not enter calibration, bridging, model selection or prediction. We matched 246 hashed inputs across the 77 paired stations using the same ending-hour shift, accepted grades and duplicate check. For this diagnostic we considered finite reported maxima from 0 to 200 mph. Treat disagreement as a warning. The maximum itself may also be suspect.

Of 1,061 estimated speeds at least 30 m/s, [all 658 with a matching maximum](artifacts/review/comparison.csv) exceeded it by more than 5 m/s. Station `1105:MT:SNTL` alone had 754 reported and 656 estimated speeds at least 30 m/s. Station `969:AZ:SNTL` had another 379 such estimates. These observations are consistent with source problems propagating through the endpoint correction. The data alone cannot establish a sensor failure or a channel swap. We kept all raw and modeled values unchanged.

Use `reviewed_hours` in the DuckDB. `review_flags` combines [three post-fit checks](artifacts/review/warnings.csv). Bit 1 marks means at least 30 m/s, bit 2 means exceeding co-stamped WSPDX by over 5 m/s, and bit 4 reported zero runs of 24 hours or longer. `review_max_ms` is populated only on flagged rows with a usable maximum. There are 305,373 flagged observations, including 300,707 long-run zeros, and 1,496 flagged estimates. The [earlier masked audit](artifacts/zeros.csv) contains fewer long-run zeros because held blocks interrupt runs. The flags are diagnostic and do not identify every affected estimate.

Only 10,383 of the 524,270 interior speed estimates had matching maxima. The 658 high-speed conflicts came from two sites. The remaining 403 high-speed estimates lacked a maximum. Do not generalize the conflict rate to all stations or gaps.

## Archive and inputs

The local read-only `raw/wind.duckdb` contains 70,017,322 rows on the [S8 development roster](../20261229-snotel-s8/package.md). Join using `sid,t` within this roster, or triplet and local standard timestamp. The archive is for research and leaves production databases and generation profiles untouched.

| View | Sites | Hours | Interpretation |
|---|---:|---:|---|
| `reconstructed` | 77 | 7,641,653 | Measured wind channels and their interior gaps |
| `direction_only` | 6 | 746,663 | Retained and bridged bearings with N4 speeds |
| `sensorless` | 451 | 61,629,006 | Entirely modeled within measured air support |

We preserved 6,803,369 speed reports and 7,800,060 bearings, including all retained grades and calm-hour bearings. `station_hours` combines the views. `reviewed_hours` adds the QC columns. `speed` is in m/s. `bearing` retains the source degrees when present. `direction` is defined only for positive speed, with north normalized to 0°. Calm vectors are zero. Among the paired records, 314,014 hours were outside the speed span and 246 moving hours were outside direction support. They stay incomplete. `station_days` requires 24 complete vectors and provides [daily summaries](artifacts/days.csv). Its maximum is the largest hourly mean.

- Reconciled 387 Parquet sources to screened wind counts, clipped to actual air support. Of [98 listed speed and 104 listed direction sensors](artifacts/metadata.csv) on this roster, 77 and 83 respectively [overlap the development record](artifacts/panel.csv) with accepted values. No height was supplied. Exclude instantaneous bearings, peak directions, gusts and secondary ordinals from estimation. No inference of a 10 m measurement height.
- Use AWDB local standard time, subtract 87,648 hours for the 1980 epoch and one hour for interval-ending WSPDV::1 and WDIRV::1. Accept unambiguous V, C or E values in 0–145 mph and 0–360°. Convert mph by 0.44704. See [sensor grades and overlap](artifacts/sensors.csv). Mask whole local days or parts of them with visible adjacent anchors. Remove both fields and both grades at all targets together. The [support table](artifacts/support.csv) gives actual counts by width.
- Packed both Copernicus ERA5 10 m components via Open-Meteo for 404 cells. Each UTC series spans 227,928 hours in 1996–2021 plus ten hours through 09 UTC on January 1, 2022. Average vectors at the two interval ends with fixed offsets of −8 or −9 hours. ERA5 may use station data. This experiment tests retrospective imputation on the development panel. It does not demonstrate independent geographic transfer.

## Estimators

The [Rust example](../../../research/ghcn-rs/snotel/examples/wind.rs) fits regularized linear corrections to scalar speed, eastward velocity and northward velocity separately. Features are an intercept, grid speed and both grid components, with the three wind inputs divided by 3 m/s. Shrink station coefficients toward zero with a diagonal penalty of 72, then shrink each month and six-hour bin toward the station fit with penalty 168. The corrected vector sets the bearing and the scalar estimate sets speed. Bound predicted speeds to the source range. Near-zero vectors use the grid bearing or nearest moving grid hour.

N2 adds the residual at the nearest complete observation on each side, inverse-distance weighted and tapered to zero by hour 13. N3 adds peer residuals before this bridge. N4 uses the peer residual against ERA5 alone. Select up to eight other paired stations on the same clock 1–250 km away. Weights are the reciprocal of 0.2 plus squared distance in units of 80 km and squared elevation difference in units of 600 m. Clip each residual component to ±8 m/s, multiply the weighted sum by 0.45 and divide by total weight plus one. Direction-only gaps use the N2 bridge on unit vectors relative to grid direction. Missing bearings remain undefined at estimated calm.

## Reproduction and review

**Ran** from the repository root with the AWDB snapshot, station screen, S8 archive, DuckDB 2.0.1, Rust 1.95.0 and four Rayon workers.

```sh
bash research/ghcn-rs/snotel/wind-archive.sh
```

The wrapper runs [the frozen core](../../../research/ghcn-rs/snotel/wind.sh), then adds [the review tables](../../../research/ghcn-rs/snotel/wind-review.sql) on a staged copy. It compares source hashes, masks, forecasts, scores, refitted files and logical signatures of the [core](artifacts/database.csv) and [review](artifacts/review/signature.csv) before publication. The initial ERA5 fetch took 6 min 39 s. Warm core replay took 26.25 s, including 0.42 s for prediction, 3.56 s to reconstruct all stations and 9.58 s for DuckDB construction and checks. Full replay with review took 32.91 s. Sampled peak child RSS stayed below 1.7 GiB. Grid Parquet, JSON sidecars and DuckDB are ignored.

Passed `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` for the SNOTEL crate, GHCN research crate and root workspace. With explicit humidity and wind example tests, 431 passed and 10 were ignored. Tests cover leap years, local boundaries, calm, circular north, shrinkage, bridges and masked anchors. The synthetic scoring check and an independent rebuild of the forecasts preceded scoring.

`continuity_review` independently checked `f6518f1..ca43332` before scoring, `ca43332..70844de` for the scores and archive, and `70844de..56ed1e1` for post-fit flags. No blockers. We documented conditional direction coverage, the limited maximum comparison and uncertainty at uninstrumented sites. The reviewer independently reconciled the rankings and quality counts. Keep the development selection fixed for independent testing at reserved sites and in later years.
