# I7 · Recovery of station rainfall parameters

Base `2cc4d2d` on `feat/ghcn`. Evaluate the station consumer of the
[frozen I6 reconstructions](../20261229-hourly-peaks-i6/results.md).
This is a short-record development comparison. The I6 outcomes have
already been used. No new tuning, production parameters, synthetic
climate, GHCNh confirmation data or WEPP-Forest run.

## Freeze before measuring errors

The station window remains 1996–2025. Only I2's 2019–2025 observations
are available. Use the separate spatial, temporal and German panels
unchanged, with the same 256 I3 member counters and 64 donor IDs.
Evaluate all 56,451 eligible storms. Reproduce and verify the multiple
pulse summary of every draw and the complete first trajectory against
the [I6 hashes](../20261229-hourly-peaks-i6/artifacts/forecasts.sha256).
Report by panel, state and Beck class. The overlapping temporal sites
and repeated German scoring grids are not additional independent samples.

### MX .5 P

Follow the [project station estimator](../20261229-event-reconstruction/package.md#cligen-station-statistics-19962025)
and [I0](../20261229-hourly-peaks/package.md). Select complete
year-months at I2 fixed local standard time with an additional complete
hour for forward windows. Require the entire interval, including that
hour, within the panel. A missing native interval invalidates its hour.
Require every wet hour, including any wet look-ahead, to belong to an
eligible I2 event. Months with censored, cold or otherwise excluded wet
hours cannot be treated as complete liquid reconstructions. Keep complete
dry months. Apply these same masks to every estimator. Tabulate exclusions.

Within each member take the largest rolling 30-minute depth whose
**start** falls in each eligible local year-month. Search five-minute
starts for I3 and USCRN. For Germany use native minute starts and repeat
on the matched five-minute grid. Average twice those depths by calendar
month over eligible years, then take the ensemble median. Save the 5th
and 95th percentiles too. Convert rates from mm/h to in/h once at the
parameter boundary. Use I0's same map lookup and published multiplier
on the mean of fixed hourly maxima. Never multiply reconstructed peaks.
Exclude sites missing a coefficient from paired I0 comparisons only.
The unadjusted hourly baseline and I3 retain them.

### TimePk

Use I2 liquid events with six dry hours on either side, including those
outside eligible MX months. Assign year by the first wet hour locally.
Within each event apply the [USDA 15-minute convention](https://www.ars.usda.gov/ARSUserFiles/50201000/WEPP/cligen/cligenparms.pdf#page=5)
by summing fixed quarters, removing zero quarters, and dividing the
midpoint of the earliest maximum by the resulting wet duration.
Use the 12 cumulative fractions at i/12, i = 1…12, including equality,
as in [Fullhart et al.](https://essd.copernicus.org/articles/13/435/2021/).
No extra threshold or calendar-day split. Use I2 events as the sampling
unit. This adaptation does not claim historical preprocessing parity.
Compare against uniform rain in each hour. Because uniform creates
ties, repeat with each maximizing quarter given equal weight within
its event for observations and both forecasts. Aggregate each member
over events before summarizing its CDF. Preserve all 12 bins.

## Decisions

Primary comparison is the seven held U.S. states. Measure paired
absolute error, signed error, RMSE and central 90% ensemble coverage.
Average absolute errors within each station across supported calendar
months or 12 CDF coordinates, then weight sites equally. Also pool
coordinates, show support in years and check MX cells with ≥3 years.
Use station-paired bootstrap intervals conditional on the sampled years
(2,000 replicates, seed 20261229) and leave one calendar year out across
all sites, recomputing each parameter. Years keep shared storms together
approximately. Check U.S. state omission. Neither method gives climatological
uncertainty. Mark cells without support and single-site groups as descriptive.

For each statistic require at least 5% lower equal-site MAE than its
control, positive lower paired 95% gain limit, no pooled reversal and
no worsening in absolute site-weighted bias. Require TimePk to pass
under both tie rules. A zero control error cannot be improved. Evaluate
each transfer setting separately. Passing warrants longer-record tests
only. Keep I0 external and keep production unchanged until the 1996–2025
normal can be evaluated.

## Replay and attribution

Run from repository root using the locked Rust research crate, DuckDB
CLI 2.0.1, Bash and shasum. With the existing I2 and I6 caches, run
`bash research/ghcn-rs/intensity/i7/replay.sh`. Optional arguments
specify a fresh output directory and an existing I6 run. For a new
workspace without either cache, use the following commands.

```sh
root=$PWD/docs/work-packages/20261229-hourly-peaks-i7/raw
mkdir -p "$root"
bash research/ghcn-rs/intensity/i2/replay.sh "$root/i2"
export I2_FIXTURE="$root/i2/fixture" I2_NATIVE="$root/i2/preflight"
bash research/ghcn-rs/intensity/i7/replay.sh "$root/run"
```

When the I6 cache is missing the script regenerates just the locked
predictions. Without an I0 grid it uses curl and GDAL to retrieve and
convert the pinned map. The script checks the native, staged, forecast
and grid inputs, the calendar inventory, the parameter Parquet digest
and the aggregate CSVs. Polars writes deterministic Parquet with a
JSON sidecar. The output stays in the ignored run directory.
The [report](../../../research/ghcn-rs/intensity/i7/report.sql) checks
CDF bounds and ordering, station support and German grid comparisons.

`parameters.parquet` contains one estimate for each supported station,
parameter, coordinate and year omission. `omit=0` uses all available
years. `support` counts years for peak intensity and events for TimePk.
`control` is the I0 estimate or the uniform-hour CDF. `hourly` gives the
uncorrected monthly baseline. `observed`, `estimate`, `lo` and `hi` are
the measured value, ensemble median and 5th and 95th percentiles.
`mx` and `matched` use mm/h, `mx_in_h` gives the median in inches/hour.
`timepk` and `ties` use probabilities. The 256 member index aligns the
same draw number across storms. Each event retains its own random stream.

Sources are the [I2 NOAA USCRN and DWD measurements](../20261229-hourly-peaks-i2/package.md#source-rules-and-attribution)
and [I0 map and coefficients](../20261229-hourly-peaks/package.md#sources).
Deutscher Wetterdienst CDC, © 2024, [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).
We computed station summaries and errors from the filtered records.
The map is from Beck et al. (2018) and the published correction factors
are from Fullhart, Nearing and Weltz (2021). No external meteorological
source code was used. See [results and review](results.md).
