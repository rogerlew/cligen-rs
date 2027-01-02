# A7 · Hourly transfer validation and second HTML report

**Ready for a separate start. Hold here.** This plan contains no
validation forecasts or scores. Do not run it as part of A6 replay.
The requested deliverable at validation is a standalone interactive
`report.html` in a new A7 work package. Preserve [A5](../20261230-station-alpha-a5/report.html)
as the first report. Keep native generation, station documents,
DuckDB archives and published grades unchanged.

## Questions and controls

1. Does a local hourly history improve daily peak predictions over
   the regional curve on later weather at stations outside development?
   How much of the improvement from five-minute training survives?
2. Does it outperform the existing MX.5P path on identical dates,
   including heavy days and upper quantiles?
3. How much information survives cumulative gauge quantization and
   limited support? Evaluate this separately. A successful instrument
   simulation alone cannot establish skill on mountain stations.

Freeze Bounds as the primary hourly transfer. Use all complete,
warm, unfilled hourly histories for this test. For every
candidate supply station, month and daily amount at prediction time.
No test-day hourly pattern, measured peak, storm duration or energy
enters the predictions. Reuse the A6 physical bounds, 32 donors,
time separation, season weights, neighborhood and A3/A4 fits. When
local evidence is absent, A6 gives full weight to the regional curve.
Report unsupported local knots and dates separately.

Controls on the same dates are Region, Native, Pulses, uniform rain
within each hour, and measured MX.5P using A5's standard conversion,
eligibility and fixed 4,096 draws. Also report a practical hourly
MX.5P comparator on the subset with supported [I0 Fullhart coefficients](../20261229-hourly-peaks/package.md).
Use complete calendar months of fixed hourly maxima. Never apply a
station multiplier to individual events. Report missing coefficient
counts without substituting a pooled factor. Preserve Taper as a
spread diagnostic using the same median. Keep Gauge, Sparse and
Ticks in a separate instrument comparison. Report both full and
coarsened support. Avoid interpreting treated ticks as direct rainfall.

## Calendar, separation and panels

* Pin the development manifest and reader, A6 configuration, donor
  tie order and scoring code before forecast generation. Preserve a
  stable donor row order independent of evaluation targets. Check
  source hashes, date bounds, leap dates, masks, complete months,
  complete years and station-month eligibility before fitting.
* **Primary transfer panel.** Start with the 25 USCRN sites outside
  the 118 A1 development sites. Restrict paired donors to those 118
  sites and exclude every donor in the target state. Rebuild the
  16-neighbor coordinate index after exclusions. Withhold all target five-minute
  profiles and peaks from the hourly branch and every calibration.
  Use target five-minute training peaks only for the Native and
  measured MX controls. Never omit a station because it performed
  poorly. Tabulate sites without historical support.
* **Broader replication.** Retain the five state groups in A6 at
  the original 118 gauges, withholding the entire target group from
  donors and spread fitting. Report both panels separately, plus
  a combined table. The 2023–2025 outcomes have been summarized in
  A5. They are unseen in A6 development but cannot be called a fresh
  blind test of the entire model family.
* **External check.** Use the I2 Alabama regional gauges outside A5
  as a separate panel after verifying station identity, hour alignment,
  native resolution and complete pre-cutoff history. Exclude Alabama
  donors. State any previous use. Report empty or unsupported cells.
  Do not mix these gauges into the national USCRN comparison.
* Use fixed standard days and within-day rolling six-bin windows.
  For USCRN use available history from 2006 through 2022-12-28.
  Keep the A6 spread-calibration split within 2006–18. Score
  2023-01-03 through 2025-12-30, preserving the five-day gap.
  Repeat A1's warm wet rule. Report the gap between the strict
  five-minute thermal screen and a deployable hourly temperature
  proxy as a sensitivity. Quantize only training histories.
* Write predictions and input/configuration digests before joining
  measured outcomes. Score all feasible direct predictions and
  the matched MX subset separately. Repeat the ten-complete-month
  support restriction from A5. Report day counts, sites, individual
  years, station wins, station-weighted and day-weighted results,
  ≥25 mm, ≥50 mm and >100 mm. Include uncertainty using paired
  station resampling and annual differences. Distinguish geographic
  clustering and the limited number of extreme days.

## Decision and report

Primary scores are mean absolute error of predicted median I₃₀
and mean pinball loss at A4's nine quantiles. Compare both with
Region and MX on matched dates. Report the fraction of the Native
improvement recovered only where Native beats Region. Show absolute
differences even when ratios are undefined. Report P90 and P99
losses, endpoint frequency, interval coverage and width, and signed
and absolute fixed-energy errors. Do not promote a candidate on a
network sum that conceals unstable site, depth or annual errors.
Keep the primary choice frozen through reporting. A result with
conflicting metrics needs a qualified conclusion.

The report should follow A5's typography, colors, units and station
lookup. Explain how the hourly bounds work with a measured example.
Show five-minute observations alongside the same rain aggregated to
hours. Give readers a depth and month selector, common random ranks
and paired resampling across the same four climate settings as A5.
Compare MX.5P, regional, hourly and native distributions. Show the
coarse-gauge stress separately and distinguish measured, quantized
and reconstructed data. Include the full denominator and exclusions
for every panel, downloadable evidence and the audit trail. Check
offline desktop and mobile interaction, deterministic replay and
independent numerical review.

This is a station-parameter transfer test. A later generator study
must still verify realized half-hour peaks, event duration and timing,
energy, the probability of all rain within 30 minutes and 30- and
100-year output before production activation.
