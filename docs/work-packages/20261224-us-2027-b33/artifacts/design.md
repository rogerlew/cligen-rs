# Fixed design · B3.3

This is a development comparison on reused data. B3.2 and the simple split
have already been examined. No refitting, new site selection, regional rules
or threshold changes. The new hypotheses are frozen before computing them.

Use only the [B6 fit file](../../20261224-us-2027-b5a-b6/artifacts/science.json)
with SHA-256 f109bf902b296fe7dd2fdb1351143b49b8999cee041be181c602de3512b37649.
Select baseline and common, matching point values, calendar masks and days.
Require 2,581 station-months at 249 stations (>0 mm), 2,535 at 248 (≥1 mm),
42 blocks each. Exclude the operational-mask arm. At ≥1 mm depth includes
only qualifying amounts. Never infer all-rain totals from that sensitivity.

Let B denote B3.1 and D denote B3.2 on the same dates. D pools PRISM and
gridMET at 3:1 before conditioning. B gives half the starting mass to Daymet.
Preserve B transitions. For dry-to-wet probability d and wet-to-wet w define
q = d/(1−w+d). This is stationary within a month. D's wet contribution Y,
in mm per calendar day, is the matched monthly total divided by eligible days.
Set the wet-day mean to Y/q. No adjustment of SD or skew to force a pass.
Fail on nonfinite values, invalid probabilities, singular or zero q. Report
means below the wet threshold. Never drop problem rows.

* Reproduce B and D and the previous split (B occurrence and wet fraction,
  D conditional mean, SD and skew, recomputed contribution).
* Primary B3.3 uses B transitions, q, Y/q, D SD and D skew. Contribution q × mean.
* One attribution control changes only the B mean, keeping B SD and skew,
  with the same q and contribution calculation. This isolates the constraint.
  B3.2 already showed a skew regression at ≥1 mm. No search across combinations.

Compare the seven B3 endpoints with matched point values, using original B
diagnostics as the reference. Report mean signed bias and MAE with equal
block weights, pooled absolute-error p95, scaled MAE and blocks improved.
Require ≥10 blocks per field, ≥2% scaled gain, majority wins and no field
regressing by >5% in MAE or >10% in p95 at either threshold. Repeat on
transition-implied q and q × mean for every arm so scoring does not depend
on comparing empirical frequency with implied frequency. Keep the observed
targets unchanged. A favorable result must survive both comparisons.

Check monthly closure before and after the B5 six-column conversion and
binary32 readback. Use mean Gregorian month lengths for a standard 1991–2020
calendar. For stations with all twelve estimates propagate expected occupancy
day by day through the repeating 30-year calendar, initialized at its cyclic
fixed point. Compare resulting expected monthly depths with D targets
before and after rounding. This calculation examines carryover, not generated
storms. Report aggregate absolute deviations only. No catalog application,
release, independent validation, or B5 observation reads.
