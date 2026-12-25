# Dew point for the 1996–2025 station normals

EXECUTED-COMPLETE · research/us-2027-dew-point · December 25, 2026

Use 75% PRISM and 25% gridMET specific humidity. Use either alone
where necessary and Daymet where neither is present. Keep all available
lines in the private station grid and compare only contributing sources.
Replace only the dew-point estimates and associated grades in a new
provisional version. Preserve every previous snapshot and the generator.

Repeat the calendar preflights before the scientific run. Require 10,958
Gregorian days and 10,950 native Daymet days. Keep leap days and omit
December 31 in the eight leap years for Daymet. Use each product's own
complete months for the candidate. Reuse the frozen development comparison
of 41 sites, 492 calendar-month normals and 279,278 linked daily ADPT
values. Match complete months and common days as in the previous analysis,
with ten or more instances per month. No calibration or evaluation points.
Check prior statistics and all 2,765 dispositions. Reproduce all estimates
and the plotted results. Independent scientific and grade review required.

## Findings

The [investigation](../../../tools/pages/static/dewpoint.html) shows
Daymet against PRISM and gridMET and the selected estimates against
NOAA. It links to the Daymet algorithm and its documented limitations.
At 2,617 stations, Daymet averaged 1.26 °C below PRISM and 0.64 °C
below gridMET across 31,404 monthly pairs. The corresponding gaps were
5.24 °C and 4.80 °C below in summer at 198 California and Nevada sites.
The dry-climate correction is a possible explanation. The comparison
cannot isolate its causal effect.

Each development comparison uses the same days as the [previous
analysis](../20261225-us-2027-single-source/artifacts/dew.md). Only
months with complete native data for observations and all four methods
including gridMET RH qualify. Use the shared dates after that screen.
The study averages daily values across those dates for each calendar
month, then gives each of the twelve months equal weight for the
station view. Available matched observations span 10 to 19 occurrences
per calendar month. The candidate uses the full native 30 years wherever
the product is present. No error comparison assumes 30 observed years.

| Dew-point method | Bias °C | MAE °C | RMSE °C |
|---|---:|---:|---:|
| PRISM | +0.142 | 0.208 | 0.524 |
| gridMET specific humidity | −0.516 | 0.660 | 0.785 |
| Daymet vapor pressure | −0.805 | 1.669 | 2.520 |
| 2027.b6.6 | −0.496 | 0.927 | 1.350 |
| 2027.b6.7 | −0.023 | 0.236 | 0.449 |

See [unrounded results](artifacts/study.json). For monthly MAE averaged
within each station, the new blend beat the previous blend at 40 of 41
stations but beat PRISM at only 12. The weights reflect a choice to
balance opposite biases. They are not optimal for every metric. The
41 sites are development evidence with uneven spatial coverage and
potentially shared inputs. No independent accuracy claim follows.

[Scatter plot counts](artifacts/plots.json) use anonymous quarter-degree
bins. Each triplet is the horizontal estimate, vertical estimate and
number of pairs at that position. Divide the first two integers by four
to obtain degrees Celsius. For grid comparisons Daymet is vertical.
For gauge comparisons NOAA is horizontal. Compute errors before rounding.
Avoid linking the plots to station identifiers or publishing individual
records. See [replay](artifacts/replay.md).

## Grade and compatibility checks

The [scope check](artifacts/check.json) found 31,440 paired dew-point
estimates, 612 from Daymet alone, 12 from PRISM alone and 12 retained
historical values. The same 92 stations remain unresolved. Only record
16 changed in 2,621 files. All 2,673 previous comparison payloads and
seven previous archives match exactly. Regional precipitation and
temperature comparisons remain byte-identical. The [grade changes](artifacts/movement.json)
include 825 promotions and 1,796 unchanged A–F station grades. The
remaining 51 S, one E and 92 U stayed the same. Excluding Daymet from
comparisons where it no longer contributes reduces the spread by
construction. A better letter alone cannot establish greater accuracy.

All eight project versions [replayed](artifacts/project.json).
The [ten-year compatibility run](artifacts/smoke.json) produced 9,761,796
daily records. Faithful retry caps remained at 1,620 events across 569
stations, unchanged from 2027.b6.6. No generator code changed.

## Independent review

The independent agent review_dew reviewed 502d839 through 29f9e27.
It reproduced the ten plotted distributions, 41 development sites, 492
matched pairs and 32,064 estimates. It verified the direct counts,
grades and station denominators. Seligman stayed B with 10/144 severe
screens, Ottertail moved from B to A and fl084570 remained F with
45/132 after 12 dew months became S. Annette retained S, ak505076
retained E and ak500657 retained U. No material findings. The reviewer
verified the working-tree correction to a misplaced browser assertion
that had expected the dew-point note on precipitation as well.

## Verification and disposition

Both calendar preflights, 14 climate tests, six notebook tests, five
project tests, Ruff, Prettier, Node syntax, actionlint, PRISM map colors,
station readback and comparison checks passed. Two independent runs of
the study and of the snapshot reproduced the same outputs. The public
build repeated exactly. Cargo fmt, Clippy with warnings denied and cargo
test passed (256 passed, 10 ignored).

Public, staged, private review and local diagnostic builds passed the
Chromium and axe checks at 1,366 and 390 pixels. Only the review build
was deployed on forest port 8040. All 2,735 HTTPS assets matched the
[manifest](artifacts/manifest.sha256). Five diagnostic or unavailable
paths returned 404. All 48 desktop and mobile captures matched the
local preview, including both settings for each plot group. All 209
sparse precipitation station grids reproduced the previous omissions.
The prior review tree remains available for rollback. The new version
is provisional. Public integration of the research stack remains open.
