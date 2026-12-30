# GHCN precipitation when daily totals disappear

IN PROGRESS · 2026-12-30 · feat/ghcn at 76f9772b

## Precommitment

The [grading experiment](../20261230-ghcn-rain-grading/results.md) found that the unconstrained storm draw lost to raw ERA5 on depth, hourly error and peak magnitude error. Test fallback estimators with **no daily control or daily predictor file**. Use hourly ERA5 and the same masked development gauges. Fit each station separately and leave all direct observations unchanged. No production, archive or grade changes.

Use the original development dates and a second period disjoint for each target. Select up to five calendar years from the remaining support using only accepted hourly masks, breaking ties by complete days, accepted hours then recency. Keep complete fixed-offset local days inside accepted precipitation support and the original candidate interval. Use 1996–2025, 10,958 days including leap days, interval-start UTC and the prior hourly spike exclusions. Retain the prior month, week and single-day schedule, masking both sets in donors. Score hours only against actual answers, days against 24 known reports and calendar months against entirely complete pre-mask dates. No use of legacy reserved answers. Pin selected station and hour counts before fitting. Validation is out of period at the same sites. Different stations may share dates.

## Models

- F0 uses ERA5 directly. F1 uses the fixed storm draw. Refit both periods under the common donor mask.
- F2 averages ERA5 and the inverse-square weighted donor estimate when supported. Fall back to ERA5 when no donor reports.
- F3 calibrates F2 on fully visible days. Remove the smallest daily amounts to match dry-day frequency, then rescale retained amounts to recover local depth with shrinkage. Retain within-day fractions.
- F4 uses F3 daily depth and concentrates the within-day fractions toward the observed ratio of hourly peaks to daily totals on visible wet days.
- F5 uses F3 daily depth and the F1 storm path as timing weights where wet, otherwise F2 timing. F6 applies F4 to ERA5 alone to isolate the effect of donors.

Use the same support across all arms for the primary comparison. Report missing fits separately and test the no-history limit. Choose a candidate before opening validation scores. Look for lower mean absolute error than ERA5 and F1 in monthly depth, wet days and peak rate for whole-month outages at additional stations. Prefer the smallest total of these three errors normalized by F0. Report hourly and daily losses, peak bias including heavy storms, station spread, both cohorts and the subset with no usable daily controls. Avoid claiming a universal improvement if timing or the tail degrades. No threshold tuning on validation. Require independent numerical review.

Mask-only preflight found all 1,077 targets in a disjoint second interval. Reference sites contribute 18,437,232 slots with 18,295,037 reports and 746,554 complete days. Additional candidates contribute 28,260,936 slots with 25,990,700 reports and 1,047,392 complete days. These counts precede the inherited spike filter. Thirty additional sites have no complete day. Their presence in the roster is distinct from availability of answers.

Fresh-period mask construction left 30,299,970 visible, 13,985,755 hidden and 12 spike exclusions. The development mask retains 30,985,575 visible and 14,297,016 hidden. F3–F6 require at least 90 complete training days and 20 wet days for calibration. Otherwise use the uncorrected predictor. Use a 100 mm stabilizer, clamp volume ratios to 0.5–2 and the within-day exponent to 1–4. Train only on complete visible days. For incomplete days apply corrections to missing slots only. For the no-pairs stratum mark the storm and its timing variant unavailable.

## Locked development choice

F4 narrowly minimizes the prescribed sum on additional candidates (2.088606352 against 2.088608909 for F6). Treat these as practically tied. F4 had slightly smaller errors in depth and peak rate in both cohorts. F6 had slightly lower wet-day errors. Select F4 as primary and retain F6 as the no-donor comparison. Do not reselect from the second period. F3 did best on hourly error but underestimated peaks. Keep the original seven configurations and report all. No validation target answers have been scored at this decision.
