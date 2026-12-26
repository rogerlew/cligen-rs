# A4e-X1 prospective freeze · 25 December 2026

## Prior exposure and estimands

[A4d freeze](../../20261224-a4d-stochastic-evaluation/artifacts/freeze.md),
inputs, comparisons and thresholds apply in full. Its 12 station and
12 POWER failures, four rejected runs (119/122 day 36012 at +22 f32
steps above 360, 132/135 day 32313 at +44), 80 nonpositive and 305
bad RH proxies remain on hold. Tahoe original burn zero day 15592
at +28 is a fifth diagnostic. Replay the unchanged matrix twice,
including control, warnings and failures, before any new simulation.
Verify source angle bound, strict neighbors, invalid fields, F4.0 text
and a separate diagnostic trace. No substitution or relaxation.

Use New Meadows id106388, Mt Wilson ca046006 and Fish Springs ut422852
in that order. For each run continuous years 1–30 then 1–100, original
then K10, burns 1234, 48000, 95000 fastest. Keep A4a YAML interpolation
(default none), faithful QC, case numbers 100–135 and A4c PCG64 seed
20261224 + case, one word/day. Use these paired comparisons in order.

1. Re-score identical A4d pairs on the new fixed .par normals. Then
   regenerate with only the station changed to 2027.b6.7, reusing the
   old fit and same draws. Hypothesis H1 is fewer station failures.
   Check identity, coordinates, elevation, lineage, old retained fields
   and calendar before attribution. Separate altered storms across
   releases from target changes. Never correct precipitation.
2. H2 asks if updating only the PRISM fit to 1996–2025 reduces failures
   on these new parents. Keep raw native deficits and scalar.
3. H3 asks if [a4e_center_v1](../../../specifications/SPEC-A4E.md)
   can meet the station and physical gates with identical selections.
   If station groups still fail, test a4e_balance_v1 separately to
   isolate residual sampling drift. It is a constrained sensitivity
   only. Retain every failed attempt. No search or threshold changes.

## Roles and preflight

Allow only the sealed A4b/c/d inputs from their replay instructions,
B3.8 .7 release, handoff and source receipts, and B12-1 and B310-1
public PRISM AN91d 800 m historical batches for the four current cells.
No reserved points, USCRN or A9/A10 confirmation. Select cells by
station support. Check batch sums and units. Replicate the original
POWER LST, GHCN-D, PRISM and gridMET windows, coverage and masks exactly
against A4d inputs.json. Use these exposed references descriptively.
No new point acquisition. Screen hourly metadata for overlapping records
within 1 km and 100 m, stable history, actual simultaneous fields,
known time, QC and independent lineage. Require all 24 hours for a day,
all days for months and years, all months and all four domains at each
site for independent support. No direct phase inference from snow depth.

Use native_label_identity_v1 for PRISM dates ending 12 UTC on
[1996-01-01,2026-01-01), 10958 Gregorian days per field, 10957
possible lags, 360 months, 30 years. Use all seven fields per A4b,
mm, °C, MJ/m²/day, hPa ×100 to Pa. Require complete extraction. Retain
S0 reversals as failures, exclude whole reversed rows in X1 with both
touching lags removed. Reject other invalid data. Require all dates
for complete periods and at least two donors and two predecessors
per month/state, no cross-gap links. Use all eligible days for daily
fit, including traces. Pin actual counts and hashes before fitting,
then seal verified companions before comparison. Exercise leap, Daymet,
edge, local/UTC, ordering, unit and mask fixtures. No time shifts or
event alignment. All new fits and overlapping checks are development.
Fish Springs repeats the method. No untouched tests or national inference.

## Gates per site × duration × family

Use A4d score.py and decide.py definitions including all twelve months,
all replicates, equal monthly weights, absolute station errors and median
paired increases ≤0.5 °C each Tmin, Tmax, TD and ≤0.5 MJ/m²/day solar.
Two successes suffice to describe a group. Require all three for complete
support. Require ≥4/7 strictly improved monthly lag and wet-depth
association MAEs each and no monthly mean MAE increase for any field
against POWER, all 12 common months per statistic. Retain A4d pooled,
monthly, point, RH, joint and wet-tail diagnostics. Report wet >0,
≥1 mm, hot dry, cold and warm wet per A4d, plus seasonal wet/dry and
wet midpoint within ±2 °C. No independent-sample uncertainty claims.
Zero nonpositive endpoint pressures, zero invalid RH/VPD and all
[SPEC-A4E](../../../specifications/SPEC-A4E.md) checks for reconstructed
use. Distinguish bounded scalar RH and native proxies. Audit every
protected byte, process digest, donor selection, seed, stream state and
readback on independent builds. Missing groups, failed gates or absent
independent support hold qualification.

## Application

Use unlocalized Tahoe ca048758, synthetic 1980–2025 (16802 dates),
Fourier, faithful QC, burn 17, original/K10 indices 136/137. Replay
handoff hashes. Run both controls and physically admissible center
forcing in Blackwood hills 195/417 distributed and standard. Include
a TD-only contrast applying the same conditioned depression to parent
midpoint. Compare legacy_rst −1.5 °C with harder_pomeroy_hourly
offset zero on each identical file. All other settings fixed. Compare
daily protected text exactly, check rounding, pressure and temperature
domains and retain sidecars. Hold invalid cases. No watershed fit.

Use pinned Forest winter replay with actual opening snow presence,
require exact received P and fixed-cover SWE/RM reproduction. Area
weight elements by hill, test phase sum plus omitted traces vs received
P (0.001 mm/day tolerance) and cumulative P less omitted, rain+melt
and SWE change (0.1 mm per element over run, investigate deviations).
Report incoming snow/rain and winter near-freezing (|air| ≤2 °C),
complete October–September years 1981–2025 first peak SWE, March 31
stock, first subsequent ≤1 mm day (censor absent), surface runvol
per hill area. Separate mixed forcing from scalar-only sensitivity,
including melt effects. No observational skill claim.

## Pre-outcome amendment · 15:34 PST

The metadata review found one small public eligible series. Supersede
the no-acquisition sentence only for the exact NOAA ISD Global Hourly
72289093136 (KMWS, MMS 1877), public yearly CSVs 1996–2025, no alternate
IDs. Distinct from reserved stations, near Mt Wilson, exposed through
PRISM. No new fit input. Require same-report T and TD, QC 1/5,
earliest eligible pair per UTC hour, conflicting duplicates masked.
Report gross checks separately. Count one-hour precipitation support
only. Check site and history, 262992 UTC bins, 00–23 daily, all 24
needed. Compare monthly averages of eligible daily extrema of T,
coincident E(T)−E(TD) and RH, plus daily mean TD, report complete
periods separately. No direct radiation or phase assumption. Treat
coverage and any comparison as descriptive even if complete.

## Supplement after metadata preflight, before hourly summaries

The pinned headers contain MW manual present-weather codes. Count
coverage of unambiguous QC 1/5 MW1 rain (60–65, 80–82), snow (70–75,
85–86), mixed (68–69, 83–84) with concurrent QC 1/5 T and dew, including
|T| ≤2 °C. Use the ISD format p.106. Count reports, not water amounts
or a validation sample. No modification of gates or forcing.

## Operator amendment after outcomes · 15:46 PST

Move from tolerance acceptance to quality disclosure. This is a change
in how results inform use after seeing the matrix and Forest outputs.
Retain the entire prospective design, the triggered balance sensitivity
and every A4d comparison above as history. Do not use tolerance counts
to qualify A4e. Apply [the disclosure contract](../../../specifications/SPEC-A4E.md)
to every delivered forcing and the core results. Preserve physical,
identity and consumer safeguards. No grade or production changes.
