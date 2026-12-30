# Local calibration of C3 for partial precipitation gaps

EXECUTED-COMPLETE · feat/ghcn from cea59e18 · 2026-12-30

## Frozen protocol

The [earlier experiment](../20261230-ghcn-rain-partial/results.md) found that C3 nearly balanced depth in aggregate, despite large errors at individual stations and one suspect report in Nevada. Can we reduce station-level water imbalance without losing the advantage of conditioning on observations?

Use 349 sites from the earlier development half, disjoint from that validation set, with Indian Springs outside the study. Use **new held-out dates**. These stations and their visible history contributed to previous work. No claim of new stations. Use the original masked inputs, grid, station spans, time conventions and development donors from [station confirmation](../20261230-ghcn-rain-confirm/package.md). Skip every date touched by the confirmation masks. Greedily pair untouched consecutive local dates, using alternate pairs for testing to leave contiguous history available. Rotate within-day 1, 6 and 12 hour gaps and midnight-crossing 6 and 12 hour gaps by calendar and station hash. Keep old outages missing. Do not consult prior answers or any reserved national test data. Score only complete gaps, counting each complete original date once for daily diagnostics. No new downloads, station daily totals or production changes.

### Candidates

Compare raw ERA5 F0, the existing calibrated gauge blend F4, unaltered C3 and three local estimates. Fit separately at each station and duration on **all** sliding windows where the entire pseudo-gap and both bordering hours are visible. Use the same retrospective information for all models. Do not use the interior observations to form boundary corrections. One missing neighbor at inference means its contribution is zero.

- L0 scales ERA5 by a local water balance factor without any boundary adjustment.
- **C5 is primary.** Scale C3 after nonnegative clipping. C3 adds observed minus ERA5 at each boundary with weight 0.5 raised to the distance in hours.
- C6 tests whether C3 transfers too much of a storm to the next hour. Estimate one gain multiplying both corrections by least squares on the hourly ERA5 residuals before clipping. Shrink toward gain one with 100 mm² of quadratic penalty and constrain to [0,1]. Then clip and scale as in C5.

Compute each depth factor as (observed + 100 mm) / (estimated + 100 mm), bounded to 0.5–2. Divide both sums by window length before shrinkage to account for overlapping windows. Require 90 times the duration in eligible windows and 20 wet interior windows. Otherwise use unit gain and scale. Never fit on predictions.

### Decision

Primary comparison is C5 against C3 on the mean across stations of the absolute **net** gap depth error per hidden hour. Pool all durations and both geometries within a station first. Compare paired changes by resampling stations within each network 2,000 times. Also report gap depth MAE, hourly MAE, completed daily peak MAE, hidden heavy peaks above 10 mm/h, false wet and missed wet gaps and aggregate bias by network, duration and midnight status. Compare C6 and L0 as diagnostics. Do not promote on aggregate bias alone or ignore damage to storm peaks or typical errors. Any further model change requires fresh evidence.

### Preflight before fitting

The mask schedules 91,385 gaps over 14,917,320 slots, with 9,863,290 visible reports and 637,427 withheld answers. All 85,362 complete gaps enter scoring, 64,777 at 256 USC sites and 20,585 at 93 USW sites. Any naturally missing hour inside a scheduled gap excludes that gap. All 349 sites are distinct from the previous validation roster and from donors.

## Reproduction and disposition

Run `bash research/ghcn-rs/rain-local/replay.sh` from the repository root after the [partial-day experiment](../20261230-ghcn-rain-partial/package.md). The [Rust model](../../../research/ghcn-rs/rain-local/model.rs) uses Rayon and Polars with the prior masked donor reader and F4. The prior scorer uses this study's candidate names and expected counts. It verifies aligned hours, finite nonnegative estimates, exact preservation of observations and untouched unknowns outside scheduled gaps. DuckDB produces aggregate reports and Rust resamples stations. Large files and per-site estimates remain under ignored `raw/`.

The cached replay took 9.27 s, including tests and builds. Six-model fitting and prediction took 1.56 s and scoring took 1.20 s. SHA-256 checks matched all eight [summary tables](artifacts/summary.csv), per-station fits, fixture counts and errors. Rust formatting, Clippy with warnings denied and tests passed in the workspace (256 passed, 10 ignored) and the four release research examples. No production function changed.

Independent reviewer `local_c3_review` checked `cea59e18..3aeab858` against protocol `7604b3a9`. Clean review, no findings. The reviewer reproduced the station comparison and bootstrap bounds, verified C5 scaling and wet status for all 85,362 gaps and reproduced the USW overnight sensitivity. The [decision](results.md) retains C5 for further testing and records both the midnight shortfall and the slight increase in heavy-peak error. No archive, grade or default changed.
