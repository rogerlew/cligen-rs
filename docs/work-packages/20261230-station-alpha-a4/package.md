# A4 · Depth-dependent dispersion around a fixed daily median

Start `0ff003d6` on `feat/ghcn`. [A3 Blend](../20261230-station-alpha-a3/results.md)
is frozen, including the endpoint mass. Test whether depth-dependent
spread improves the distribution of rolling half-hour fractions and
I₃₀ on the same USCRN development years. No reserved data, production
behavior, RNG, station profiles or grades change.

## Protocol before calibration

Repeat the A1 calendar and inventory checks before fitting. Use
five-minute UTC interval ends shifted back one bin and translated to
fixed local standard time. Expect 172,044 station dates at 118 sites,
2019-01-01 through 2022-12-28 including 118 leap dates, 164,082
complete days of 288 bins, and 34,296 warm wet days. Keep A1's warm
screen and year-edge exclusions without requiring complete months
or years. Preserve all 34,056 direct targets, 32,143 with MX support,
including 3,000 matched at ≥25 mm, 709 at ≥50 mm and 92 above 100 mm.

Cross-fit dispersion within each leave-year-out fold. For each of
the other three years, refit A3 on the two years excluding both that
year and the outer test year, across all gauges. Estimate dispersion
from the resulting out-of-sample errors at daily depths ≥12.5 mm.
The outer predictor receives no test outcomes for calibration. Reuse
the exact Blend forecasts for evaluation at the observed daily depths.
These repeated development folds cannot establish independent skill.

Preserve the conditional median and probability at one. Test these
alternatives to the A3 upper spread, excluding the discrete endpoint.

* Taper scales positive deviations from the median by min(1,65/P).
* Fraction estimates positive deviations relative to available space
  above the median, on a bounded scale.
* Rate additionally scales the transformed deviations by daily depth.
* Odds uses the transformed difference in log odds above the daily
  floor, relative to the fitted median.
* Both uses Odds above the median and estimates lower deviations as
  a fraction of the distance between the median and the daily floor.

Use the network of cross-fitted residuals with triangular log-depth
weights at 25, 45, 65, 100 and 150 mm. Use a factor of two on either
side. Interpolate across log depth and stop at the last knot. Blend
learned quantiles from zero weight at 25 mm to full weight at 65 mm.
Preserve the endpoint probability and physical bounds. No fitting to
observed energy, net bias or evaluation scores.

Compare mean quantile loss at 1, 5, 10, 25, 50, 75, 90, 95 and 99% in
I₃₀ units, P90 and P99 losses, empirical coverage, interval width,
fixed-energy mean error and bias. Check depth and year panels and
paired station changes. Favor consistent distributional skill over
forcing aggregate bias to zero. Retain the control if the evidence
does not support a change.

## Execution and methods

Run `bash research/ghcn-rs/intensity/a4/replay.sh` from the repository
root after [A3](../../../research/ghcn-rs/intensity/a3/replay.sh) with
stable Rust and native DuckDB (tested on 2.0.1). The [driver](../../../research/ghcn-rs/intensity/a4/replay.sh)
checks the A3 digest and reruns its calendar and fixture preflight.
It builds the [nested requests](../../../research/ghcn-rs/intensity/a4/preflight.sh)
using only eligible station-date keys and depths. For an outer fold
holding out 2022, for example, the 2019 residuals come from fits using
2020 and 2021. A3's `omitted` field here holds the outer test year.
The [preparation checks](../../../research/ghcn-rs/intensity/a4/prepare.sql)
verify 22,680 distinct fold/date/site keys across 12 year pairs.
Each of 7,560 calibration dates occurs in three folds. Only the outer
training years contribute to that fold's [calibration samples](artifacts/support.csv).
The final median for every scored date comes from the pinned three-year
A3 fit. Nested calibration uses shorter two-year fits and may include
extra uncertainty from estimating the median.

### What the Rust model estimates

For depth P in mm, let a be the observed half-hour fraction, m the
frozen median, b = 1/48 and e the frozen probability of a = 1.
For the changed dates m is strictly between b and 1 and e < 0.5.
Train the positive side only on m < a < 1, and the negative side
on a < m. There were no exact median ties in these calibration samples.

The [estimator](../../../research/ghcn-rs/src/bin/ghcn-alpha-a2/dispersion.rs)
transforms a positive residual to `z = h × (a − m) / (1 − a)`.
The three choices for h are 1 for Fraction, P/50 for Rate, and
`(1 − b)/(m − b)` for Odds. For Odds this gives exp of the change
in log odds on the normalized interval [b,1], minus one. Both uses
the Odds upper model and `z = (m − a)/(m − b)` on the lower side.
The other alternatives keep the A3 lower half.

For each depth knot K, use `max(0, 1 − |log₂(P/K)|)` as the sample
weight. Use the weighted empirical inverse CDF of z at integer
percentiles 1–100 with zero displacement at percentile zero. Interpolate
the z ordinates across log depth, evaluating h at the target depth.
Above 150 mm keep the last grid, with h still varying as specified.
Convert to positive displacements `(1 − m)z/(h + z)` for the upper
side or `(m − b)z` for the lower. Connect the resulting displacements
linearly in probability. This construction uses a finite upper
training maximum for the continuous component. The discrete mass at
one remains separate. Unseen bursts can exceed that empirical range.

For quantile level p below 0.5 evaluate the lower distance at 1 − 2p
and subtract it from m. For 0.5 < p < 1 − e evaluate the upper
distance at `(p − 0.5)/(0.5 − e)` and add it to m. Return one at and
above the endpoint threshold. Interpolate these quantiles with A3
using `clamp(ln(P/25)/ln(65/25), 0, 1)`. Taper instead scales only
A3's continuous positive displacements above 65 mm. Use the exact
piecewise-linear quantile integral for the mean, weighting the upper
and lower displacements by 0.5 − e and 0.5 respectively. Include
`e(1 − m)` as the fixed endpoint excess.

### Scoring and verification

The [scorer](../../../research/ghcn-rs/intensity/a4/score.sql)
uses the average of nine pinball losses in mm/h. For level p and
observed minus forecast intensity r, loss is `max(pr, (p − 1)r)`.
Lower scores are better. The P10–P90 interval includes ties. P90 and
P99 exceedances are strict. Energy uses the same measured five-minute
energy times distribution-mean I₃₀ as [A3](../20261230-station-alpha-a3/results.md).
Bias is the percentage error in the sum. Absolute errors are averaged
per day. Evaluate site differences on paired dates with ties within
10⁻¹². The primary matched panels retain A1's MX eligibility. The
direct panel includes all 34,056 targets.

**Ran** the A2, A3 and A4 replays. All 204,336 A4 forecasts retained
their A3 median and endpoint probability exactly. Control P10, P90,
P99 and mean matched the A3 file. One and ten workers produced
byte-identical nested forecasts and A4 Parquet. SHA-256 of
`raw/dispersion.parquet` was `aa4750e20c8f85116b26230102c7c64256f22af61edefc3dd23eceaf3d66066e`.
With ten Rayon workers the nested refits took 1.55 s and the A4
forecasts took 0.28 s. One worker took 8.38 s and 1.22 s respectively.
These are release timings excluding compilation, preflight and SQL.
Workspace formatting, strict Clippy and tests passed (256 passed, ten
ignored). Research formatting, strict Clippy and 12 release tests
passed. Only aggregate evidence enters Git.

Independent numerical reviewer `expanded_review` passed tree `400af3a2`
against `0ff003d6`. The reviewer verified all 22,680 nested requests,
the absence of outer-year leakage, 52,920 shared A3 omission predictions,
all four summary tables and exact center and endpoint parity. Independent
reconstruction for all 3,167 direct targets strictly above 25 mm matched
expected fractions within 4.5 × 10⁻¹⁶ and fitted quantiles within
1.6 × 10⁻¹⁵. The reviewer requested a more precise description of the
interpolated odds scale and verified the clarification above. No
unresolved findings.

**EXECUTED-COMPLETE** for A4. The [results](results.md) recommend Both
for further validation with Taper as a comparator. The study does not
authorize production use.
