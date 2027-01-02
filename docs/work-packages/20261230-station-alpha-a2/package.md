# A2 · Continuous half-hour rainfall fractions

On `feat/ghcn` from `e7e40e03`. Compare to the [A1 wet-day study](../20261230-station-alpha-a1/results.md)
on its development data. This experiment makes no changes to the
station interface, production sampling, RNG streams or grades.

## Plan before fitting

Use the A1 daily Parquet and baseline predictions unchanged. Verify
digests, the A1 calendar checks, and its per-year inventory before
fitting. The fixed local standard days 2019-01-01 through 2022-12-28
come from [I2](../20261229-hourly-peaks-i2/package.md) UTC five-minute
interval ends shifted back one slot and translated by fixed offset.
Expect 172,044 station-days, 118 leap dates, 164,082 complete days
(all 288 slots), and 34,296 warm wet days. Carry over A1's masks.
Use complete warm wet days regardless of month and year completeness.
Keep the same nationwide leave-year-out and strongest-training-year
omission folds, edge exclusions, three-month windows and 32,143 dates
with MX support. Only station ID and coordinates enter from I2 metadata.
Test rows provide the date and depth. Scoring uses the measured peak
and energy. No reserved predictions or records enter this experiment.

Compare these fixed candidates with MX, A1 Depth and A1 Local.

* Smooth fits a depth curve with the national prior worth 20 days.
* Region replaces that prior with the 16 nearest other stations, backed
  by 40 days of support from outside that neighborhood.
* Tail retains Region's median and endpoint probability, increasing
  the regional prior to 100 days for conditional dispersion.
* Wide retains the same center and endpoint probability and borrows
  the shape entirely from other stations across the network.

Use triangular weights over one octave in either direction at each
depth knot. Allow probability mass exactly at one. Interpolate on
log depth and keep quantiles ordered with a common bounded distribution.
Use nearest endpoints outside 0.1–100 mm and count those cases.
Compare α and I₃₀ median errors, aggregate fixed-energy bias, P10,
P90 and P99 pinball loss, strict exceedances, endpoint calibration
and Brier score. Check heavy rain (≥25 and ≥50 mm), year-by-year
performance, station variation and omission sensitivity. Compare the
median and tail separately. Retain the simpler model if stronger pooling
shows no consistent upper-tail benefit. These are repeated development
folds. Do not promote a sampler from this comparison.

## Execution

Run `bash research/ghcn-rs/intensity/a2/replay.sh` from the repository
root with Rust and native DuckDB (tested with 2.0.1). If the A1 files
are missing, first [replay A1](../20261230-station-alpha-a1/package.md).
The [preflight](../../../research/ghcn-rs/intensity/a2/preflight.sh)
checks the [A1 input hashes](artifacts/inputs.sha256) and the [I2 metadata
hash](artifacts/metadata.sha256) and reruns A1 calendar checks against
the pinned inventory. It extracts only A1 Local station-date and omission
keys for each request. [Rust and Polars](../../../research/ghcn-rs/src/bin/ghcn-alpha-a2.rs)
read the daily fixture. Training excludes the entire test and omitted
years for every station. No A1 predictions enter the fit. The four new
models cover 34,056 test dates plus the same number of omission fits.
[Scoring](../../../research/ghcn-rs/intensity/a2/score.sql) joins MX
eligibility after fitting. All data-level files remain under ignored
`raw/`. The [driver](../../../research/ghcn-rs/intensity/a2/replay.sh)
compares the five aggregate tables to the checked-in results.

## Fitting details

The [curve code](../../../research/ghcn-rs/src/bin/ghcn-alpha-a2/curve.rs)
uses depth knots at 0.1, 0.2, 0.3, 0.4, 0.5, 0.7, 1, 1.5, 2, 3,
5, 7.5, 10, 15, 20, 30, 45, 65 and 100 mm. Each warm wet training
day in the center or either adjacent calendar month receives weight
`max(0, 1 − |log₂(depth/knot)|)`. The initial support check found only
one 0.1 mm day across all folds' source data. At this measurement
resolution 0.1 mm must fit in one bin, so the first knot is fixed at
one. This assumption is specific to the USCRN measurement grid.

At each knot, separate the site's samples from its nearest 16 other
stations by great-circle distance and the rest of the network. Break
distance ties by station ID. The regional prior adds the remaining
network's normalized distribution with weight 40 to the nearby
weighted observations and normalizes that sum. Use just the available
group if one is empty. Add this prior at weight 20 to the site's
weighted observations. Tail uses weight 100 for shape only. Wide uses
all other sites for shape only. Smooth gives the combined nonlocal
distribution weight 20, ignoring distance. When no other site has
support, use the local distribution. These are fractional sample
weights, without normalization by the number of days per station.

For each knot estimate the weighted probability of α = 1 separately.
For fractions below one, store the weighted inverse CDF at integer
percentiles 0–99 (zero uses the sample minimum). Use 1 as the limiting
value at percentile 100. This last interpolation is a modeling choice
that can affect extreme quantiles. Join percentiles linearly. For an
endpoint probability p below 0.5, evaluate this conditional function at
`0.5 / (1 − p)` to find the full median. Otherwise the median is one.

Interpolate the median, p and conditional quantiles in log depth. Add
an interpolation point at p = 0.5 when the median reaches one. Borrow
the center model's shape if all dispersion donors have α = 1. Extend
the neighboring interior shape through a knot with no interior data.
Rescale the lower and upper parts of the conditional quantile function
linearly to hit the intended full median, preserving bounds 1/48 and 1.
Skip rescaling when the median is already in the mass at one. Integrate
the piecewise linear function, splitting the interval containing the
median, and add the discrete endpoint contribution. This produces a
consistent conditional mean and quantile set. The candidates describe
distributions at given daily depths. No random storm was generated.

Use A1's errors, fixed observed energy and strict exceedance convention.
Score the probability of α = 1 with the mean squared difference from
the binary observation (Brier score). The disjoint energy panels are
a post-fit diagnostic for cancellation across the final depth knot.

## Verification

**Ran** parallel and single-worker replays. Both produced identical
aggregate tables and identical forecast Parquet (SHA-256
`16bc0f3a80cfe5e024273f8e43478dc3b8daa48d6c373518bf97d22ddcbc57bc`).
The Rust fit took 0.48 s wall time with Rayon and 2.00 s with one worker,
excluding preflight, compilation and scoring. The SQL checks cover
ordered bounded forecasts, endpoint consistency, identical Region,
Tail and Wide medians and endpoint probabilities, and matched keys.
Five research tests passed. Rustfmt, strict Clippy and workspace tests
passed (256 passed, ten ignored). The [results](results.md) report
the limitations at large depths. Replays use only local source files.

Independent numerical review by `expanded_review` of `159b705f` versus
`e7e40e03` found three spurious P99 wins for Smooth against A1 Local
from summing identical forecasts in different orders. Tree `2a5b52c7`
pairs each date before averaging loss differences. The reviewer confirmed
the correction from 27 to 24 and replicated all 22 station comparisons,
127 score rows, 32 energy panels, 16 sensitivity rows and 60 reliability
rows. An independent distance and weighted-quantile calculation on 574
requests covering all 16 folds and every depth above 100 mm matched
Smooth and Region medians and endpoint probabilities within 9 × 10⁻¹⁴.
All 68,112 requests shared exact Region, Tail and Wide centers.
Independent checks of P10, P90, P99 and integrated means on 548
non-degenerate requests per model agreed within 7 × 10⁻¹⁴. Review
passed with no unresolved findings.

**EXECUTED-COMPLETE** for A2. Keep Region for hourly transfer research
with the upper-tail and depth-limit caveats in the results.
