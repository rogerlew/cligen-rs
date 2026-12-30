# A3 · Functional dependence of the half-hour fraction on daily depth

Start `a5773ae8` on `feat/ghcn`. Research only. Reuse the [A2 calibration,
input checks and development folds](../20261230-station-alpha-a2/package.md).
No changes to production stations or storms. Defer hourly transfer.

## Design before fitting

Use A1 local standard days from 2019-01-01 through 2022-12-28. Each
five-minute UTC end label supplies the preceding bin, translated using a
fixed station offset. Require all 288 bins and the A1 warm wet mask.
Preflight checks 172,044 dates including 118 leap dates, 164,082 complete
days and 34,296 warm wet days. The eligible days need no complete month
or year. Repeat the same leave-year-out and strongest-training-year
omission fits at all 118 sites. Score at observed daily depth P in mm
on the same 32,143 dates with MX support and all 34,056 direct targets.
Do not access reserved weather or external confirmation results.

Rebuild Region from training data for each site, month and fold. Keep
its 16-neighbor calibration, probability at one and conditional shape.
Change the median alone and recenter the distribution as in A2. Fit
the interior knot medians in log excess fraction above b = 1/48,
using equal weight per knot so common tiny storms cannot swamp the tail.
Let u = (α − b)/(1 − b) and x = P/Pc.

| Model | Median relationship |
|---|---|
| A3.0 Region | A2, flat above 100 mm |
| A3.1 Power | u = min(1, x^−β) |
| A3.2 Hill | u = 1/(1+x^β) |
| A3.3 Saturation | u = (1+x^β)^(−1/β) |
| A3.4 Spline | Linear spline in log P and log u with slopes in [−1,0], extending the fitted 30–100 mm trend beyond 100 |

In Saturation the excess intensity I₃₀ − P/24 approaches
2(1 − b)Pc. The lower bound on I₃₀ grows with P. All candidates
honor the observed endpoint regime. Also isolate extrapolation by
attaching only the spline slope above 100 mm to unchanged Region.

Compare α and I₃₀ absolute error, quantile losses, energy-weighted bias
using fixed observed energy, median sensitivity to year omission,
station variation and performance by year. Show separate ≥25, ≥50 and
>100 mm cases. Report the extrapolation subset even if a candidate
scores better in aggregate. These 92 matched deep cases informed this
experiment and cannot provide independent confirmation.

## Implementation and exploratory follow-up

Use `bash research/ghcn-rs/intensity/a3/replay.sh` from the repo root
after [A2 replay](../../../research/ghcn-rs/intensity/a2/replay.sh).
The [preflight](../../../research/ghcn-rs/intensity/a3/preflight.sh)
checks the A1 fixture, year masks and pinned A2 forecasts. The
[Rust evaluator](../../../research/ghcn-rs/src/bin/ghcn-alpha-a2.rs)
accepts `--depth-models` to rebuild all 19 training knots for a given
site, month and fold. No test-year or omitted-year records enter any
training knot. The [functions](../../../research/ghcn-rs/src/bin/ghcn-alpha-a2/depth.rs)
fit on the portion of the curve where the probability of all rain in
30 minutes is below 0.5. At or above 0.5, keep the median at one.
At a crossing interpolate linearly in log depth between the fitted
interior knot and the point where the median reaches one. The analytic
families and slope bounds describe the interior, excluding that
short transition. The crossing and the original empirical endpoint
probabilities depend on the five-minute instrument.

For the three parametric curves minimize squared residuals between
log u at the Region knots and the curve. Fit Pc in mm over 0.001 to
1,000, except Power must fall below one by the first interior depth.
Bound β to 0.01–1 for Power and Hill and 0.1–4 for Saturation.
For Power solve the log-linear least squares problem on the interior
and all four edges of the feasible region. For Hill and Saturation
bisect the loss derivative in log Pc at fixed β for 34 iterations,
including optima at bounds to numerical precision. Evaluate 25 values
of β across its full interval, then ten grids of seven points within
one previous step of the best value. This is a numerical search with
no claim of global optimality for those two families.

For Spline project the log u ordinates onto adjacent slope constraints
by Dykstra's algorithm, stopping when all pair corrections change by
less than 10⁻¹². Fit a straight line to the projected ordinates at
30, 45, 65 and 100 mm versus log P. Continue from the projected 100 mm
value with this slope. Extension uses the same slope starting from
Region's original 100 mm value. Retain the A2 shape including its last
knot for dispersion above 100 mm. Rescale both sides to the desired
median using the [A2 integration rule](../20261230-station-alpha-a2/package.md).
This tests daily concentration at matched depths. No synthetic storm
trajectory is involved.

**Exploratory amendment.** After observing the tradeoff between
Saturation and Region, test Blend. Use Region through its 45 mm knot,
Saturation from 100 mm onward and interpolate their median predictions
using weight `ln(P/45) / ln(100/45)` on Saturation between those depths.
No other blend windows were searched. This is one post-fit candidate
on the same development sample.

## Verification

**Ran** the original A2 replay, A3 with Rayon, and A3 with a single
worker. The [scorer](../../../research/ghcn-rs/intensity/a3/score.sql)
verifies exact Region parity, the common endpoint probabilities, bounded
quantiles and equality of unchanged portions of Extension and Blend.
All 476,784 predictions (including omissions) reproduced in the same
Parquet bytes, SHA-256 `3925fffed571e68e2077aebbc827890f01982bc8a9e5ebf85619b779565f01c2`.
All aggregate tables reproduced. Rust evaluation took 2.31 s with
ten Rayon workers and 9.43 s on one thread, excluding compilation, preflight and
SQL scoring. Workspace formatting, strict Clippy and tests passed
(256 passed, ten ignored). Research formatting, strict Clippy and
eight release tests passed. The raw data remain ignored.

Independent reviewer `expanded_review` identified a material numerical
issue in `27ac12f4`. The initial two-dimensional grid could miss a
better fit, especially for Saturation. The closed-form Power fit and
profiled nonlinear search above replace that grid. The reviewer passed
`31dc5ce7` against `a5773ae8` after rerunning the comparison. All
154 metric rows, 28 energy rows, 21 omission rows and 18 station rows
matched. Region matched an independent 574-request refit within
1.8 × 10⁻¹³. For 409 sampled interior evaluations of at least 3 mm,
Power matched the independent constrained solution within 6 × 10⁻¹⁵.
A different profile grid and bisection precision for the nonlinear
families changed I₃₀ by less than 0.00060 mm/h. No open review findings.

**EXECUTED-COMPLETE** for the development comparison. See
[results](results.md) for limitations and the proposed dispersion test.
