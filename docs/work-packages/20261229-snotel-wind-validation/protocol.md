# Independent validation of SNOTEL N2 and N4

Start from `1dc15c5`. Keep the [wind development equations](../20261229-snotel-wind/package.md), units, controls, sampler and quality rules fixed. Commit input and prediction receipts, split, model and scorer before evaluating the held speeds and bearings once. Development outputs remain read-only. No tuning, replacement or post-score exclusion of labels.

## Targets and predictors

Use the 693-site S8 roster with wind observations inside the actual air record. The four paired tests are reserved sites through 2018, reserved sites in 2022–25, the original wind sites in 2022–25, and development air sites with speed measurements beginning after 2021. Omit 2019–21 as targets because of the original SNOTEL pilot. Retain visible earlier measurements for calibration. Tests use fresh wind targets. Other weather fields, including air measurements and daily controls, are not predictors. Screening previously examined availability.

Draw by availability alone. Require complete local days and visible adjacent anchors for each 1, 2, 5, 12, 23, 24, 72, 168 or 720 hour gap. At paired stations require both channels at every selected hour. Hide both channels and grades simultaneously at every site before fitting. At direction-only stations hide the bearing separately. Use no maximum wind input for prediction.

Limit N1 and N2 regression fitting to visible measurements through 2021, even at reserved sites. N2 retains visible local endpoints up to 12 hours either side, including later years. A new sensor without pre-2022 speed history has only endpoint correction over ERA5. N4 uses contemporaneous peers drawn from the 77 paired development stations, excluding the target. Require exact N4 agreement after reloading each target without either local wind channel or its support dates. Preserve N0 as ERA5 control. This is retrospective reconstruction. Gridded inputs may incorporate station data.

## Decision and diagnostics

Require every forecast and a nonempty verified sample in each paired test. Apply the development criterion separately to N2 and N4 in each test. Both mean absolute speed error and horizontal vector RMSE must be strictly below N0 before rounding. Compute each metric within station then average stations equally. Include verified pairs with zero speed. Require all four tests for an unrestricted recommendation. Report N2 versus N1 for the incremental effect of endpoint correction. Keep the six-hour regression bins and all other parameters fixed. Compare the circular endpoint correction with grid bearings separately on direction-only stations. There is no speed truth in that test.

Report pooled errors and bias, site wins, conditional circular error and coverage on moving winds, calm errors, high winds (≥8 m/s), widths, peer availability and Alaska. For diagnostics only, compare the held mean to co-stamped WSPDX using the development review threshold (>5 m/s over the maximum). Also show the effects of retaining or excluding review warnings, including means ≥30 m/s and measured calm runs ≥24 hours. Report when maxima are missing and how often estimated means exceed available maxima. No diagnostic changes the primary result.
