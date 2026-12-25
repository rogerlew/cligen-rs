# SPEC-STOCHASTIC-CALIBRATION — Joint daily station companion

**Study v1 · [A4b-STOCH](../work-packages/20261224-a4b-stochastic-calibration/package.md) · offline development only**

## Surface and question

The offline fitter consumes aligned daily weather from one
product and one site. A4c will use the companion to select one intact
weather vector given precipitation occurrence, amount, season and prior
weather. Can we represent that dependence and its support without
changing a single A4a precipitation or storm draw?

[Continuous climate v2](SPEC-STOCHASTIC-PARQUET.md) stays unchanged.
No runspec selector, operational station schema or calibration service
is introduced. The first study uses empirical residuals. It does not
fit a new rainfall law or generate hourly weather.

## Input contract

The [pilot manifest](../work-packages/20261224-a4b-stochastic-calibration/artifacts/pilot.json)
pins stations, windows, fixture bindings and units. The
[source audit](../work-packages/20261224-a4b-stochastic-calibration/artifacts/sources.md)
describes the acquisition checks. Freeze the actual provider manifests
and source-to-role mappings before reading weather values for fitting.

| Ordered field | PRISM Daily | gridMET comparison | Normalized unit |
|---|---|---|---|
| Precipitation | `ppt` | Daily depth | mm/day |
| Tmin, Tmax | `tmin`, `tmax` | Daily extrema in °C | °C |
| Horizontal solar | `soltotal` | Daily mean shortwave in W/m² × 0.0864 | MJ/m²/day |
| Scalar dew point | Raw `tdmean` | Unfloored MetPy estimate from mean T and mean RH | °C |
| Moisture minimum, maximum | `vpdmin`, `vpdmax` in hPa × 100 | RHmin, RHmax in percent | Pa or % according to product |

Use binary64. Preserve original precision and conversion provenance.
PRISM uses `linear_vpd_v1`, gridMET uses `melodist_h4_v1`. Keep each
product in its own file. Require gridMET extraction provenance for both
native RH extrema and the derived scalar. Record the producer revision,
MetPy version and units. Recompute the scalar from the arithmetic means
of the temperature and RH pairs to check the extraction before fitting.
Exclude previously floored or unverifiable preparations. Equality at
Tmin alone cannot establish a floor. VPD measures a deficit. The two extrema cannot
be inferred from scalar dew point. Wind, CLIGEN text and generated RH
are outside the fit inputs.

## Eligibility before fitting

Normalize each source to ordered proleptic Gregorian dates, preserving
its daily labels and recording the UTC boundary. Each half-open window
has its own complete date axis. Reject duplicates, gaps in the axis,
reversals, partial windows, mixed cells or roles, unknown units and
undeclared fill codes. Represent documented missing measurements as
nulls with unavailable flags. Carry one explicit source eligibility flag
per date. Record how the producer obtained it.

A day is usable only if its source flag and all seven availability flags
are true and all seven values are present. For supplied values reject
nonfinite numbers, negative rain or solar, reversed temperatures,
VPD outside 0 ≤ min ≤ max and RH outside 0 < min ≤ max ≤ 100.
Keep valid dew points above Tmin. Check the
[A3 pressure domain](SPEC-OBSERVED-PARQUET.md#daily-humidity-in-cligen-rs)
before derived diagnostics. Preserve traces. Do not fill, floor, clip
or silently remove invalid values.

Record axis size, source-eligible days, missing counts by field, joint
days, adjacent pairs and complete months and years per partition.
Reconcile expected counts with the source inventory before fitting.
Retain all eligible days for daily summaries. A period statistic needs
all its dates eligible. A lag requires consecutive eligible dates in
the same site, source and role. Keep legitimate month and year transitions
within a partition. Never bridge a gap or a fit/validation boundary.

### S0 and X1 partition handling

S0 holds any partition with invalid supplied values. The operator
authorized a separately identified development pass, A4b-X1, for
otherwise valid records with reversed native extrema. Preserve the
S0 decision. Record each affected date and failed pair, leave field
availability intact, set source eligibility false and reject the entire
row before normalization. Keep the date with a null normalized vector.
Exclude both touching lags and mark the month and year incomplete.
No sorting of extrema, imputation or other repair is permitted.
All other invalid fields still fail closed. The pilot's two extraction
adapters require complete native fields and reject incomplete extracts.
See [dispositions and support](../work-packages/20261224-a4b-stochastic-calibration/artifacts/results.md).

## Fit and companion

Use a separate fit for each station and product. Keep validation values
out of normalization, seasonal centers, support counts and residuals.
Freeze the procedure on the two development sites before applying it
unchanged to the third site. This tests repeatability at another location,
without claiming that the fitted parameters transfer there.

1. Set wet to precipitation greater than zero, and report the separate
   ≥1 mm diagnostic. Keep wet amount continuous. Preserve the empirical
   wet amount rank within month using average ranks for ties divided by
   wet count. Rank is null on dry days.
2. Represent temperature by midpoint and diurnal range. For the solar
   component use horizontal daily energy divided by the positive
   [CLIGEN daily radiation maximum](../../crates/cligen/src/daily.rs)
   at the donor latitude and source day of year, converted from langleys
   to MJ/m² with factor 0.04184. Pin the original `solar_rmx` calculation
   and day index in test vectors before fitting. Store the denominator
   and count ratios above one without clipping. Reject a nonpositive
   denominator in this pilot.
3. Take component means by calendar month and wet state over eligible
   fit days in date order. Subtract them from the six components
   (midpoint, range, solar ratio, dew point, moisture min and max).
   Preserve each residual vector intact with date, rain depth, rank and
   the previous eligible day's index when the lag is valid. Lagged
   temperature and moisture use that day's own seasonal center.
4. Report day, distinct year and lag counts for all 24 month/state
   combinations, including empty cells. An empty cell has null centers
   and no sampling support. Flag singleton and constant components.
   Do not borrow another month, source or site. A4c must explicitly
   handle or reject unsupported requests before generation.

For each source and site write `station.weather.parquet` with one
ordered row per eligible fit day, and `station.weather.json` with
schema version 1, source and station hashes, site and cell geometry,
input roles and conversion lineage, fit window, eligibility receipt
hash, method, component units, centers, support and logical row hash.
The payload is derived from daily data. Keep it under the source access
and redistribution terms. The [v1 freeze](../work-packages/20261224-a4b-stochastic-calibration/artifacts/contract.md)
defines exact types, ordering, canonical hashes and rejection fixtures.
No consumer may infer a generation profile from the presence of a file.

## Acceptance

**Mechanical gates.** Independently rebuild twice. Require identical
logical hashes, support, dates, paired identities and valid lag links.
Reconstruct every eligible fit row from centers and residuals. Require
exact rain depth, identities, masks and ranks, and absolute error at
most 1e-9 in each original normalized weather unit. Verify no held-out
dates or labels affect the fit. Check mutation of validation values
using synthetic fixtures. Archive discrepancies and unsupported cells.

**Development diagnostics.** Report wet/dry contrasts, wet amount
association with thermal range, solar and humidity, lag-one dependence,
and joint endpoint distributions by month and source. Give counts and
nulls for undefined statistics. Compare fit and withheld distributions
with common units and support. Record the fraction of eligible
validation days with a supported month and wet state. Name any uncovered
contexts in the handoff. Do not tune on validation or pool the products.

For New Meadows, apply A4a's constant-pressure calculation to the
source Tmin, Tmax and dew point. Report strict exceedance at both
temperatures, separately from equality at saturation. Compare the
derived RHmax with supplied gridMET RHmax on the same rows. Count
TD below Tmin, then repeat the diagnostic with max(TD, Tmin) on a
separate copy to isolate the historical WEPPpy adjustment. Never use
that copy for fitting. For PRISM compare the implied cold and
warm deficits, max(0, E(T) − E(TD)), with the supplied VPD minima and
maxima. Report endpoint pressure inconsistencies separately. This is
a diagnostic of the endpoint assumption, without evidence of the actual
hour of an extremum. No A4a generated year is paired to an observed year.

Mechanical success permits a bounded A4c development experiment on the
documented support. A4d owns independent skill evaluation and the
promotion decision. No threshold for weather realism is inferred from
the 86.4% A4a control frequency.
