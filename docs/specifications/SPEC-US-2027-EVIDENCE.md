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
