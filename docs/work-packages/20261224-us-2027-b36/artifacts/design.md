# B3.6 · Monthly depth divided by expected wet days

Use the operator-selected [B3.5 baseline](../../20261224-us-2027-b35/artifacts/design.md)
and its two digest-pinned B3 and B6 fit summaries only. The B3.3 monthly
test already used the same amount source with different probabilities.
The new question concerns the incremental effect on B3.5. No raw daily,
application, calibration, evaluation or confirmation data for scoring.

## Freeze

Keep the B3.5 probabilities. After a wet day retain PRISM and Daymet
in the ratio 3:4 before conditioning. After a dry day keep B3.1.
For w = P(W/W), d = P(W/D), use q = d/(1−w+d) for both models.
Use the existing common-date B3.2 estimate Y in mm per calendar day
from PRISM and gridMET at 3:1. Daymet contributes no amount to Y.
It still affects date eligibility and the expected number of wet days.
For L days, target depth is L × Y, expected wet days L × q, and the
mean per wet day is Y/q. Require positive finite q and report any
subthreshold means. Never clip, re-screen or compensate elsewhere.

B3.6 changes only the conditional mean from B3.5. Hold its spread and
skew fixed to isolate this change. Separately check the previously
discussed exclusion of Daymet from wet-day SD and skew by taking both
from B3.2, as in [B3.3](../../20261224-us-2027-b33/artifacts/design.md).
This is a diagnostic only. Do not select between variants after scoring.
Neither totals nor mean use a ratio of annual averages.

## Evaluation

Use 2,581 matched station-months at 249 stations for >0 mm and 2,535
at 248 for ≥1 mm, each across 42 blocks. At ≥1 mm only precipitation
on qualifying days contributes. Preserve the same masks as B3.5.
Against observed values use the [B3 rule](../../../specifications/SPEC-US-2027-B3.md)
and its seven scales. Require ≥10 blocks per field, ≥2% reduction in
combined scaled MAE, a strict majority of blocks improving, no field
MAE rising by more than 5% and no pooled absolute-error p95 rising by
more than 10%. Average observations within each block then blocks
equally. Compare with B3.5 using transition-implied diagnostics for both
models, at full precision and after B5 six-character and binary32
readback. Require all four comparisons for further qualification.
No tuning or automatic release. Report signed bias separately.

Report station-month depth and wet days using average month lengths
over 1991–2020. Check monthly closure, including rounding and expected
carryover across months. For sites with twelve estimates (171 and 166)
repeat the B3.5 cyclic annual comparison and verify by daily iteration.
These are climatologies over supported months, not complete-year
observations or CLIGEN simulations.

## Hand fixtures

With w = 0.6 and d = 0.1, q = 0.2. For 30 days, PRISM 80 mm and
gridMET 48 mm give 72 mm. Six expected wet days give 12 mm per wet day.
Changing the expected count changes the mean, leaving depth fixed.
Test an invalid wet probability and mismatched month identities.
