# B3.7 · Fixed monthly depth, wet-day frequency and persistence

Development only. Reuse the two pinned [B3.4 inputs](../../20261224-us-2027-b34/artifacts/design.md).
No raw daily, calibration, evaluation or confirmation reads. No catalog
application, simulator or release change. No independent validation claim.

## Choice before scoring

Use PRISM's empirical wet fraction q. The previously published B3
[scores](../../20261224-us-2027-b3a-b3b/artifacts/scores.csv) give it
the lowest equal-block wet-frequency MAE among the three individual
grids at both thresholds. At >0 mm PRISM scored 2.216 percentage points,
Daymet 2.338 and gridMET 6.944. At ≥1 mm the corresponding values are
1.720, 3.120 and 4.639. B3.5 already does better above zero than any
individual grid. Test one fixed source for both thresholds and all
months. Report how often PRISM ranks first when omitting each block in
turn, separately per threshold. These checks never change the choice.

Keep B3.5 wet after wet w, wet-day SD and skew. Keep B3.6 depth Y per
calendar day, 75% PRISM and 25% gridMET on identical dates. Daymet still
enters w and date support. Estimate wet after dry d = q(1−w)/(1−q)
from stationary flow balance, and mean wet-day depth Y/q. Do not round
the expected number of days to an integer. Require finite probabilities,
0 < q < 1, 0 ≤ w < 1, 0 < d ≤ 1 and amounts meeting the threshold.
For invalid rows report aggregate failures and reject. Never drop or
clip. Check the same constraints after B5 formatting and binary32
decoding. Verify q, Y and wet/dry flow at full precision. Verify the
rounded probabilities against their own implied q and report drift
from the targets. No correction of w, weights, masks or variance.

## Test

Require all 2,581 >0 station-months at 249 sites and all 2,535 ≥1
station-months at 248 sites across 42 development blocks each. Compare
to observed rates on each threshold's same dates. At ≥1 mm count only
qualifying amounts. Score against B3.5, both arms using transition-implied
frequency and depth at full precision and again after readback. Report
B3.6 for attribution. Require the [B3 rule](../../../specifications/SPEC-US-2027-B3.md)
at each threshold and precision. The seven-field scaled absolute error
must fall by ≥2%, with ≥10 blocks per field and a strict majority improving.
No field's mean absolute error may rise by >5%, nor its pooled absolute
error 95th percentile by >10%. Average within blocks then equally over
blocks. Report signed bias and errors in the two derived parameters.

Check monthly and annual impacts with the [B3.6 convention](../../20261224-us-2027-b36/artifacts/design.md).
Repeat the 1991–2020 calendar at cyclic equilibrium for 171 and 166
complete sites. Compare exact and rounded expected days and depth to
stationary targets and verify with daily iteration. Annual figures
are descriptive, not observed complete-year totals.

## Fixtures

In a 30-day month with Y = 2.4 mm per calendar day and w = 0.6, q = 0.2
requires d = 0.1 and 12 mm per wet day. At q = 1/6, d = 0.08 and the
mean is 14.4 mm. Both give 72 mm. Test d = 1 at w = 0.5 and q = 2/3,
an impossible q = 0.8 at w = 0.5, zero and nonfinite inputs, mismatched
months and the ≥1 mm lower bound.
