# SPEC-US-2027-EVIDENCE · B1 and B2

Research only. [Package](../work-packages/20261224-us-2027-b1-b2/package.md)
scripts produce offline evidence for B3. The catalog and fixed columns in
[SPEC-STATION-DB](SPEC-STATION-DB.md) and [SPEC-PAR](SPEC-PAR.md) govern
identity. Preserve case, raw coordinates, feet and reported years. Convert
feet by 0.3048. Years imply no start or end. Treat ±0.005° in each axis
as a rounding scenario. Report point and footprint relief, including
partial or absent support. Never substitute NED for a product DEM.

Use [SPEC-A10-CORPUS](SPEC-A10-CORPUS.md) and its
[calendar profile](a10-daymet-calendar-profile-v1.json). Keep native day
labels on [1991-01-01, 2021-01-01), no time shifting. Reject wrong dates,
duplicate series keys and undeclared units. Preserve unavailable values
as null with a false mask. Report each field separately and the joint
intersection of rain and both temperatures. A month or year requires
all expected source days for its mask. Report Gregorian completeness
separately for Daymet. No lag across a gap. Wet means >0 mm, with ≥1 mm
sensitivity. Preserve trace flags. No imputation, clipping or flooring.
Compare mm/day, °C, MJ/m²/day and Pa. Keep relative humidity (%) separate
from vapor pressure and deficit. Never infer wet occurrence from normals.

Use geographically grouped fit, calibration and evaluation roles frozen
without weather scores. Exclude known pilot sites from withheld claims.
An independent reference requires documented identity, stationary support,
field coverage and affirmative exclusion from product inputs, including
shared upstream sources. Unknown lineage is ineligible. No reserved USCRN
objects, fitting, evaluation scores or release authority. Record versions,
input hashes, native cells and failures with the evidence.

## Partition freeze

Use floor(x/400000), floor(y/400000) in CONUS Albers EPSG:5070.
First eight hex digits of SHA-256 of ASCII "B12/x/y" (integer block
indices) modulo five give evaluation (0), calibration (1), fit (2–4).
Assign all three A4d blocks to fit. Buffer both sides of any unlike
role pair closer than 50 km by great-circle distance. Quarantine
non-CONUS entries, duplicate identities and location conflicts for
withheld claims. Check point positions as well as target locations.
This is a spatial stress test design, with no assumption of independent
errors within or between blocks. Do not use reserved point values to
choose roles or tune. Require the additional independence gate above.

## Location and record screens

Start with COOP from fixed columns and confirm against the filename. In
NOAA Enhanced MSHR (MMS records), prefer all GHCN IDs intersecting the
window, otherwise use historical IDs as leads. Include reverse links by
those IDs across changes to COOP. Report multiple IDs individually, never
splice them. Count the union of linked [begin,end) intervals clipped to the
window. Unknown begin and open end retain NOAA's sentinel dates. Interpret
dates as administrative coverage, not evidence of daily readings.

Screen locations before climate summaries. Quarantine duplicate codes,
header conflicts, multiple MMS numbers or GHCN IDs in-window, unlinked
epochs, missing history, ≥1 km between documented positions or from the
catalog to any epoch or GHCN point, incomplete terrain or ≥100 m absolute
point elevation difference. The 1 km screen approximates Daymet resolution
and exceeds the rounding radius. The 100 m flag identifies large vertical
offsets for review. Neither establishes a move or a bad elevation. Keep
shorter shifts and incomplete histories visible. These flags restrict
validation, never erase inventory rows. Buffer status takes precedence.

## Daily audit revision 1

Use each product at its native label and location. Keep raw bytes private.
Retain a normalized nullable daily table per source and station, with
separate GHCN-Daily files per linked ID. Only compare summaries on explicit
masks. Cross-product dates are label intersections, not synchronous events.

* GHCN-Daily PRCP, TMIN and TMAX are tenths of mm and °C. Mask -9999,
  nonblank Q flags, PRCP partial accumulations A/B/C/E, ambiguous H/I,
  presumed-zero P and lagged-temperature L. Preserve T traces as reported
  numeric values plus a flag. Keep hourly-derived temperature H identifiable.
  Report both quality-screened series coverage and joint coverage on dates
  with a linked history for that specific ID.
* Daymet V4 R1 uses dayl seconds times daylight srad W/m² divided by
  1,000,000. Preserve vp Pa. Use the reported elevation and projected
  query point. No off-grid nearest-land replacement.
* gridMET uses automatic NetCDF scale and offset, subtract 273.15 from
  kelvin, multiply daily mean shortwave W/m² by 0.0864. Keep both RH
  extrema in %. Track nonpermanent values separately and exclude them
  from strict counts when the file declares a cutoff. Missing vintage
  flags are unknown. No reconstruction of dew point.
* PRISM Daily uses SI, direct tdmean, horizontal soltotal and hPa × 100
  for deficit extrema. Pin release inventories and the actual CSV bytes.
  Keep each field's raw spatial support. Audit archived normals input
  lists separately by month and network-qualified identifier.
* Exclude negative amounts, energy and pressures, out-of-domain RH,
  and both members of inverted endpoint pairs. Report losses, preserve
  raw values, allow physically plausible extremes. No inferred humidity
  consistency. Monthly statistics use complete source months and report
  eligible years. Keep wet counts, lag denominators and transitions on
  consecutive eligible days. Compare only development summaries. Reserve
  calibration and evaluation weather from discrepancy analyses.

Point coverage also includes daily mean dew point (ADPT ÷ 10 °C),
RH minimum, maximum and average (%), AWND ÷ 10 m/s and TSUN minutes
(0–1,440). The last two measure mean speed and sunshine duration.
Neither can support a wind rose or horizontal radiation target.

## Evidence layout

CSV is UTF-8. Treat file keys, identifiers, month masks and year masks as
strings, including leading zeros. Missing cells are empty. Preserve the
catalog columns in stations.csv. All elevations are metres except catalog
elevation and explicitly named feet. Distances are great-circle km using
radius 6,371.0088 km. epochs.csv is the in-window history by par, with
unclipped dates and explicit matching key. The role in stations.csv is the
only geographic allocation. The fold records the initial block assignment.

The source prefix is prism, gridmet, daymet or ghcn. Join each source's
support, coverage and quality tables on (par, cell). A cell identifies the
native grid row and column, the Daymet tile and inferred NA pixel or regional
query, or a NOAA station ID. Regional query coordinates are projected metres,
not inferred cell centers. Reported minus product uses the legacy feet value
converted to metres. Joint means simultaneous valid P, Tmin and Tmax.
Linked joint also requires NOAA metadata for that particular ID on the date.

Coverage records use one field per row. Available counts finite supplied
values after source-specific flags, before physical screens and vintage
exclusions. Invalid counts physical failures on these values. For GHCN,
quality columns ending in _q and _measurement count quality and subsequent
measurement-flag exclusions among supplied readings. Columns named days,
months and years count strict eligible periods. Pack first date, month or
year into the least significant bit of the first byte and continue in
chronological order, zero padded. Store month and year bytes as hex and
the daily bytes as a SHA-256 digest. Dates with no eligible value are null
in the private daily Parquet. The monthly table contains precipitation sums,
wet-day counts and means for other fields, null for incomplete source months.
These are offline research artifacts without a runtime Parquet contract.

In quality tables wet and mm1 correspond to >0 and ≥1 mm. Pairs counts
adjacent eligible transitions, pair_wet and pair_mm1 count valid transitions
starting wet, ww ends wet after wet and dw ends wet after dry. Suppress
point weather summaries outside fit. Keep support and exclusion counts.
Treat a trace flagged T according to the reported number for thresholds.

common.csv uses the exact date intersection across all three grids for each
field and the additional linked GHCN requirement for with_point. Use Daymet
expected days to count complete shared periods and civil counts to show
the cost of the calendar. The 24-year tabulation describes availability at
80% of years. It confers no eligibility for normals or independent inference.
Fit differences are descriptive differences of within-source means on
matching valid labels per field, aggregated across stations. No spatial
correction, weighting or model selection. A year count can never authorize
use of an observation whose source independence is unproven.
