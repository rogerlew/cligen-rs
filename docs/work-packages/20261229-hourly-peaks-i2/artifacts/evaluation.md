# I2 evaluation freeze

These are project choices made after inventory and before fitting. No
candidate has been evaluated on the reserved outcomes. Use the exact
[event counts and station roles](events.csv) and [paired hashes](paired.sha256).
A key is the split, station and start hour including the leading dry margin.
The hourly Parquet files enumerate the keys without disclosing subhourly
values. Keep references in a separate scorer process. Only development
references may enter training, diagnostics or selection.

## Predictions and test sets

Start I3 with uniform within-hour rain and a rain-only model. Use 256
equiprobable trajectories per event with common random numbers, a fixed
seed of 20261229 and independent streams by key and draw. Repeat
deterministic forecasts to the same count. Require finite, nonnegative
rain, zero rain in every dry hour and exact conservation at the hourly
boundary. Use I1's 360,000 ticks/mm for one-minute forecasts. Each
hundredth of a millimeter divides into 60 equal integer shares. Score every eligible event. An
unavailable predictor must invoke the frozen fallback. Missing events or
invalid trajectories invalidate the run.

Fit transforms, tune and compare alternatives on development records
only. Keep sites from the same state together in development validation,
exclude training sites within 150 km of validation gauges, and keep
identified shared storm systems together. Before using weather channels,
document timestamps, availability and any ERA5 assimilation of the test
gauges. Do not use held subhourly observations indirectly, including as
neighbor features. Never use GHCNh confirmation data. Freeze the model,
transforms, fallback, seed mapping, scoring code and forecast checksums
before an independent scorer opens test references.

- Spatial U.S. transfer is primary. Report each held state.
- Temporal transfer uses the full later period. Also report the subset
  of 116 stations present in both development and temporal panels.
- German transfer is a separate test. Score against native one-minute
  truth and repeat against matched five-minute truth on identical events.
  Use identical forecasts for both. Report differences in measured maxima
  separately. One country cannot establish global transfer.

## Scores and decisions

Let Y be twice the rolling half-hour depth in mm, giving mm/h. Use every
grid start, even across midnight or a month boundary. For an eventual
calendar statistic assign a window to the local date of its start, require
full observed look-ahead and score only matched eligible months. Preserve
all equal maxima. Use the earliest for deterministic timing and report
distance to the nearest actual maximizing start as a sensitivity. The
interval between the first and last ties may include lower values.

Primary score is ensemble CRPS in mm/h, mean absolute error of draws
against Y minus half the mean pairwise absolute difference over all ordered
draw pairs. Average events within each site, then average sites equally.
Also publish pooled CRPS, median-forecast MAE, bias, 5–95% interval
coverage and width, peak timing error in minutes, wet duration, clock
alignment and concentration separately. Use inverse empirical CDF
quantiles. Define the high tail by the pooled development 95th percentile
of Y. Freeze that threshold before scoring. Check observed-tail mean
signed error and the Brier score of exceeding that fixed threshold.

For a more complex model to advance, require at least 5% lower spatial
CRPS than its control with a paired 95% interval excluding zero gain,
no reversal in the pooled result, no increase in tail Brier score or
absolute tail bias, and no increase in absolute coverage error from 90%
above one percentage point relative to control. Compare rain-only with
uniform, then atmospheric additions with rain-only. A zero control score
cannot be improved. Require the same gates in another panel before
claiming a gain there. Report small samples and missing tail support as
inconclusive. Evaluate Forest and station benefits separately in I6–I7.

Use 2,000 paired bootstrap replicates (seed 20261229), with independent
resampling of sites and common seven-day UTC blocks anchored at the
epoch, assigned by first wet hour. Merge blocks connected
by identified shared storm systems before resampling. Compute each site's
mean with block multiplicities, then weight represented site means by
site multiplicities. For pooled statistics multiply both multiplicities.
Use identical weights across methods and percentile limits at 2.5% and 97.5%.
Report sensitivity to 14-day blocks and dropping one held state at a
time. Time blocks approximate storm dependence where identifiers are
unavailable. The spatial buffer and embargo cannot exclude all synoptic
overlap.
