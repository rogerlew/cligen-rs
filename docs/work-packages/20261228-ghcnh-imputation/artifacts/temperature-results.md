# Reconstructing daily lows and highs from hourly temperatures

Development experiment on `feat/ghcn`, based on `190e4f9`, December 28, 2026.
The [plan](temperature-plan.json) and [case audit](temperature-preflight.csv)
preceded fitting. The existing precipitation model is unchanged.

**Carry T8 forward where PRISM is available.** Adding the PRISM adjustment
to T6 reduced the equal-station mean of the two daily MAEs from 0.716 to
0.478 °C. T8 improved that score at all 41 covered stations. Its hourly
MAE fell from 1.417 to 1.191 °C. PRISM may incorporate observations from
the target station, so these are development results with access to a
gridded product. The holdout cannot establish the same improvement during
a real station outage. ERA5 assimilation can also introduce dependence.

**Keep T7 and T6 as controls without PRISM.** T7 had the lowest average
error across all 50 sites, but beat T6 at only 16. T6 cost about half as
much and made fewer hourly freezing-crossing mistakes (3.01% vs 3.17%).
Adding the terrain and slope terms alone hurt the average relative to T4.
The endpoint taper recovered much of that loss. At the 41 covered sites,
simple linear interpolation led on the 723 single-hour masks (0.538 °C
vs 0.630 for T8). T8 led the hourly estimates at each longer width.

**Keep T9 as a daily diagnostic.** It led on days with no observations
and on individual hidden extrema. On partly visible days it often extended
the range more than necessary. It cannot supply an hourly sequence.
A useful next test would constrain T8 with T9 only when a whole day is
missing, and compare linear interpolation on isolated hours. Freeze that
rule before trying it on new stations or times. No hybrid was tested here.

## Matched results

All ten methods share 41 stations and 3,412 days. The first two error
columns give equal weight to each station. Hourly MAE pools 48,367 hidden
hours. The two full-day columns pool 1,493 days with all 24 hours hidden.
All errors are MAE in °C. Runtime covers the full scope of each method,
50 stations for T0–T7 and 41 for T8–T9.

| Method | Tmin | Tmax | Hourly | Full-day Tmin | Full-day Tmax | 10 workers, s |
|---|---:|---:|---:|---:|---:|---:|
| T0 Linear | 2.940 | 3.563 | 5.269 | 6.607 | 7.692 | 0.062 |
| T1 Station climatology | 2.063 | 2.417 | 3.953 | 3.731 | 4.212 | 0.059 |
| T2 Nearby station anomalies | 0.841 | 0.734 | 1.482 | 1.572 | 1.368 | 0.277 |
| T3 Corrected ERA5 | 0.929 | 0.606 | 1.495 | 1.684 | 1.099 | 0.075 |
| T4 Neighbor ERA5 residuals | 0.860 | 0.583 | 1.407 | 1.545 | 1.049 | 0.882 |
| T5 Terrain and vertical gradient | 0.897 | 0.651 | 1.471 | 1.596 | 1.128 | 0.871 |
| T6 Endpoint taper | 0.825 | 0.608 | 1.417 | 1.594 | 1.130 | 0.864 |
| T7 Hourly MICE | 0.806 | 0.575 | 1.364 | 1.469 | 1.048 | 1.699 |
| T8 T6 with PRISM | **0.593** | **0.363** | **1.191** | 1.120 | 0.667 | 0.872 |
| T9 Daily MICE | 0.766 | 0.461 | — | **0.979** | **0.563** | 0.955 |

On the 1,919 partly visible days T8 achieved 0.279/0.164 °C for Tmin/Tmax,
compared with 0.645/0.391 for T9. If all occurrences of an observed low
were hidden (1,986 days), T8 and T9 scored 1.068 and 0.951 °C respectively.
For hidden highs (also 1,986 days) those errors were 0.634 and 0.546 °C.
T8's daily range MAE was 0.770 °C and its freeze classification error
was 2.37%. T9 had the lower freeze-thaw error, 3.25% vs 3.40%.
T8's cold-low and hot-high errors were 0.811 °C and 0.269 °C.

Across all 50 stations, including eight in Alaska and one in Hawaii,
T7 scored 0.793/0.590 °C with a pooled hourly MAE of 1.380 °C.
T6 scored 0.818/0.606 and 1.422 °C respectively. T3 reproduced the
[regional control](regional-scores.csv) on all 57,719 hidden hours to
reported precision, including 1.50371691 °C MAE and 2.07448661 °C RMSE.

## Data and scoring

- The fixed window starts at 2019-01-01 08 UTC and ends just before
  2022-01-01 08 UTC. All targets span the window. The original masked
  development roster supplies the targets and all neighbors. No prediction
  extends station support. The sandbox denies reads of the private labels.
  The separate scorer verifies every ordered output key, finite value,
  checksum, station and visible bound before joining reference temperatures.
- The 50 stations supplied 1,249,589 visible hours and 57,719 artificial
  gaps measured in hours. Exclude 7,892 missing hours without truth.
  Score a local day only with 24 reference hours and at least one masked
  hour. This leaves 4,117 days including 1,778 entirely masked days.
  Use the [fixed standard offsets](temperature-offsets.csv), checked with
  three winters of local time-zone rules. Ignore partial calendar days
  at the window edges. These are extrema sampled hourly. Independent daily
  thermometers may record more extreme values between samples.
- [Scores](temperature-score.csv) include signed prediction minus truth,
  MAE and RMSE. For each of the five mask durations group hours by their
  original width and days by the longest overlapping mask. For time of
  extreme use the first tied occurrence and signed difference in clock
  hours within the day. A remaining visible tie disqualifies an extreme
  from the hidden-only group. Cold minima are at most −10 °C and hot
  maxima at least 30 °C.
- Binary MAE gives the fraction misclassified. Freeze means a minimum
  below 0 °C. Freeze-thaw also requires a high at or above 0 °C. Count
  hourly sign changes across that boundary on adjacent reference pairs
  with at least one hidden hour. [Paired scores](temperature-summary.csv)
  average each station's Tmin and Tmax MAEs equally, then weight stations
  equally. Negative differences favor the row method. Wins exclude ties.
  These are descriptive results on repeated gaps within a small set of
  sites. No reserved cases or national confirmation were used.

## Predictors and timing

T0–T2 use only visible station data in this window. T3 corrects ERA5 by
the target's mean visible departure for each UTC month and hour. T4 uses
inverse squared distance on concurrent donor departures from each donor's
corrected ERA5. Use up to eight [neighbors](temperature-edges.csv) at
1–300 km. T5 multiplies weights by an exponential penalty on absolute
elevation, topographic position and grade-vector differences with scales
750 m, 200 m and 0.25. The [terrain](temperature-terrain.csv) uses the
2024 USGS one-arc-second DEM, 90 m offsets and a 1 km ring. Regress the
residuals on relative elevation each hour with 0.25² km² added to the
weighted variance. T6 tapers endpoint residuals to zero at six hours
inside a bounded outage.

T7 uses the [pinned Epistat dependency](source-register.md) for predictive
mean matching of hourly temperature and the neighbor residual, conditioned
on raw and corrected ERA5 and daily and annual harmonics. Both chained
experiments use five donors, three sweeps and 16 deterministic chains
per station. They score the mean of the draws.

T8 uses the PRISM day ending at noon UTC. It learns separate corrections
for lows and highs from fully visible grid days. It moves each missing
value halfway toward the corrected range, using its relative position in
the reconstructed range. A constant day uses the midpoint. Window fragments
retain T6. Local days are scored only after this adjustment.

T9 fits lows and highs jointly using complete training days, both overlapping
PRISM days, ERA5 extremes, seasonal harmonics and a T6 estimate that treats
each day as a full outage. This proxy omits same-day observations from the
endpoint step, including for training days. The underlying month-hour bias
still uses all visible training observations. Each paired draw is sorted
and expanded to contain visible observations before averaging.

[Timings](temperature-timing.csv) measure local release binaries on an
Apple M4. Include sandbox launch, cache checks, I/O, model fitting,
prediction and output. Exclude acquisition, compilation, scoring and
comparison. Report the median of three ten-worker runs with one Polars
reader thread. The single-worker runs took 1.940 s for T6, 6.574 s
for T7, 2.036 s for T8 and 2.386 s for T9. All worker counts returned
identical [forecast manifests](temperature-forecasts.sha256) and bytes.

The [replay](../../../../research/ghcn-rs/README.md#temperature-extremes)
uses the existing ERA5 target cache and 312 additional donor series from
[Open-Meteo ERA5](https://archive-api.open-meteo.com/v1/archive), nearest
cells without elevation adjustment. [PRISM Climate Group, Oregon State
University](https://prism.oregonstate.edu/explorer/bulk.php) supplied
44,977 daily Tmin/Tmax pairs, AN91d 800 m, interpolation disabled.
The [transport hashes](temperature-transport.sha256) identify discarded
responses. The [cache hashes](temperature-cache.sha256) pin the normalized
Parquet and JSON files. Refreshes may change upstream bytes.

## Verification

The independent reviewer `temperature_review` checked the temperature
changes against `190e4f9`, reconstructed the rankings and checked all
6,471 score rows, 18 paired summaries, calendar boundaries, masks and
timings using published aggregates and code. The requested derivation
query and calendar and masking tests are included. Review closed cleanly.
The author reran all ten configurations from cache, matched the frozen
forecasts and all published scores, and ran formatting, Clippy and tests
in both Rust workspaces.
