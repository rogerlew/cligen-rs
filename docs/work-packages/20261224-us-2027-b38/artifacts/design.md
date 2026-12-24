# B3.8 · Two training targets for one wet/dry chain

[Previous finding](../../20261224-us-2027-b37/artifacts/results.md).
Changing frequency while holding wet-after-wet fixed worsened wet
after dry. Test one alternative. Correct both the wet fraction and
persistence on training blocks, allowing both transitions to change.
Use the operator-selected B3.5 for comparisons. No source or model
search. This design uses findings from the same development population.

## Frozen estimator

Let w and d denote B3.5 wet-after-wet and wet-after-dry probabilities.
For each threshold fit two constant shifts on the log odds, shared
over all stations and all months in the training set. For an odds
multiplier k use F(p,k) = kp / (1 − p + kp). This transformation
preserves probability bounds without clipping or changing station ranks
within a fold. Solve the two coupled moment equations in order.

1. Find a so the training average of W = F(w,exp(a)) equals the gauge
   average probability of rain after a wet day.
2. Holding those updated W values, find b so the training average of
   Q = D/(1 − W + D), D = F(d,exp(b)), equals the gauge average
   counted wet fraction. Use the average of station-month fractions,
   not a ratio of pooled totals. The second equation incorporates the
   persistence correction. Verify the result also gives
   D = Q(1 − W)/(1 − Q).

Use deterministic bisection on [−30,30] for each log shift and verify
both residuals below 1e−12. Reject unbracketed targets, invalid or
nonfinite values and singular chains. Use one vote per block, equal
station-month weights within each block. Hold out each of 42 blocks
in turn. Fit on the other 41 only. Each row receives exactly one
out-of-block prediction. Do not learn from the held-out gauge, use
a station-specific correction, reassign roles or fit to test errors.
Report median training multipliers across folds for interpretation only.

For each matched month of mean Gregorian length L, retain the B3.6
target L times Y (75% PRISM, 25% gridMET depth per day on shared
dates). The mean per wet day is Y/Q. Keep B3.5 wet-day SD and skew.
Require finite probabilities, a valid wet-day mean meeting its
threshold, and balance. Reject infeasibility without skipping rows,
clipping, or adjusting depth. No fallback. No B3.7 PRISM-only count.

## Tests and decisions

Use only the [B3.4 pinned inputs](../../20261224-us-2027-b34/artifacts/design.md).
No raw observations, calibration, evaluation or confirmation access.
Preserve B3 support at >0 mm (2,581 station-months at 249 sites) and
≥1 mm (2,535 at 248). At the latter only qualifying depths count.
Check B3.5 and B3.6 scores against their records. The decision comparator
is B3.5. Evaluate both thresholds at full precision and after the B5
six-character and binary32 readback with transition-implied diagnostics.
For further qualification require all four to pass the [B3 rule](../../../specifications/SPEC-US-2027-B3.md).
Require ≥10 blocks per field, ≥2% lower combined scaled absolute error,
a strict majority of block wins and no field with MAE increasing >5%
or pooled absolute-error p95 increasing >10%. Score all seven endpoints
with equal block weights and existing scales. Keep the decision fixed.

Report signed bias and MAE. Check stationary closure, rounded drift and
cyclic expected wet days and depth on the 171 and 166 complete sites.
Follow B3.7's repeating 1991–2020 calendar. Verify by daily recurrence.
These are analytical development estimates, not independent validation.
No release or operational refit follows from this test.

## Fixtures

Multiplying the odds of 0.5 by 1.5 gives 0.6. Multiplying the odds of
0.2 by 4/9 gives 0.1. The resulting chain has q = 0.2. For 72 mm in
30 days the mean is 12 mm per wet day. Check recovery of known shifts,
uneven block sizes, changed held-out gauge values, alignment, invalid
probabilities, subthreshold means and rounding. Verify the fold-specific
moments and every station-month prediction by separate arithmetic.
