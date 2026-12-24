# B3.5 · One change to the probability of a wet day after a wet day

B3.4 already showed smaller P(W/W) errors with gridMET removed. Test
whether that improvement survives the other fields. These are reused
development data. Neither this test nor the earlier observation provides
independent validation.

## Calculation

Use only the B3.4 [pinned summaries and omission calculation](../../20261224-us-2027-b34/artifacts/design.md).
Preserve all dates, masks and support. Require 2,581 station-months,
249 sites above 0 mm and 2,535 station-months, 248 sites at ≥1 mm,
42 blocks each. Never screen again. Keep wet after dry, wet-day mean,
SD and skew at B3.1 values. Replace wet after wet alone using PRISM and
Daymet in their existing relative masses 3:4 times each source's
eligible previous-wet pair count. Retain any all-grid tie. Verify
against the published B3.4 omission errors. No other candidate.

For wet after wet w and wet after dry d, recompute stationary wet share
q = d / (1 − w + d) and depth per calendar day q times wet-day mean.
At ≥1 mm depth excludes smaller amounts. Use the gauge's observed
frequency and daily depth throughout. Compare with B3.1 on each basis.

* Primary comparison derives q and depth from transitions for both arms.
* Historical scoring check uses B3.1 empirical frequency and depth and
  compares to the same transition-derived candidate, as in B3.3.
* Readback checks both arms after B5 six-character formatting and
  binary32 parsing of five station parameters, recomputing q and depth.

Require the [B3 rule](../../../specifications/SPEC-US-2027-B3.md)
at both thresholds on all three bases before further qualification.
Score the seven B3 fields. Require at least ten blocks per field,
at least 2% lower scaled mean absolute error, a strict majority of
block wins, and no field increase above 5% for average absolute error
or 10% for pooled 95th percentile absolute error. Average within each
block then equally over blocks. Report signed bias separately.
No new weights, tuning, calibration, evaluation or confirmation.

## Expected annual change

For sites with all monthly estimates (171 and 166 respectively), propagate
both transition pairs through the repeating 1991–2020 calendar at cyclic
equilibrium as in B3.3, before and after formatting. Compare mean expected
wet days and mm per year to the twelve gauge rates multiplied by mean
Gregorian month lengths. Summarize with equal block weights. Also report
the number of sites getting drier. This is a descriptive climatological
check, not an observed complete-year total or a simulation. Never use
it to overrule the decision.

## Hand calculation

Use B3.4's example. PRISM, gridMET and Daymet rates are 0.2, 0.4 and
0.6 over 100, 200 and 150 prior wet pairs. P(W/W) changes from 5/11
to 7/15. With d = 0.1 and wet-day mean 10 mm, q changes from 11/71
to 3/19. The direction need not agree at every site. Verify unchanged
fields, ties, broken alignment, the annual calculation and all gates.
