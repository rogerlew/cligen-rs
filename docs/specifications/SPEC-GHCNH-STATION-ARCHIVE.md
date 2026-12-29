# GHCNh station research archive v1

Private development product. Mirror the [B4](SPEC-US-2027-B4.md) separation
of identity, metadata, source digests, field definitions, evidence, primary
slots and hashed research documents. Key by NOAA station and prospective
`<station>.par`. No historical lineage, B3 letters or implied compatibility
with release readers. Do not substitute nearby legacy parameters.

Use the national QC panels and the frozen six-element span intersected with
1996–2025. Add fixed UTC offset to hour starts since 1980. No daylight saving.
Keep per-element 24-bit masks (bit zero at local midnight). Count partial
dates and missing hours. Require 24 accepted hours for each daily statistic
independently. Never fill, pad a boundary, or turn missing rain into zero.
Complete months and years require every local day for the given element.

Use all complete days by calendar month. Preserve daily `rhmin_pct` and
`rhmax_pct`, their monthly means and population standard deviations in
percentage points, paired with count and year support. Include zero.
Retain dew point separately. Use native units for daily records, file units
for legacy slots. Use population moments including standardized third central
moment when defined. Wet days exceed zero. Condition transitions on the
immediately preceding complete day across month and year boundaries.
Use [I0](../work-packages/20261229-hourly-peaks/package.md) Fullhart factors
on means of complete local month maxima only. Keep sector support and
direction review flags after the simultaneous-report audit. Preserve explicit
null dispositions for missing or undefined slots, including solar and
TimePk without a selected supported series. Keep storm type and TP6 unresolved.
No legacy export from incomplete inputs. Rebuild into a new directory,
record source and logical hashes and bind the closed database by SHA-256.

## Relations

- `identity` binds the schema, window, DuckDB version and digest of `sources`.
  The latter includes per-year NOAA Parquet receipts and builder inputs.
  `metadata` preserves NOAA station lines. `stations` has coordinates, local
  inclusive endpoints, whole years in span, offsets, direction screen,
  climate class, Fullhart coefficient and unresolved scalars.
- `support` holds the independent national gap inventory clipped to each span,
  one row per station and element. `daily` has one row per intersected local
  date. Temperatures and dew point are °C, rain and peak hour depth are mm.
  `t_mask`, `dew_mask`, `rh_mask`, `p_mask`, `direction_mask` and `speed_mask`
  describe separate observed hours. The wind masks include the pre-screen
  direction series. A set bit says nothing about simultaneous reporting.
- `month_support` and `year_support` count complete days by element. Compare
  each count with `calendar_days` to determine completeness. `humidity_monthly`
  pools the individual daily extrema by calendar month. `years` counts years
  contributing at least one day, `complete_months` counts fully observed
  instances. The two `complete_month_rh*_pct` columns pool only their days.
- `wind_support` counts accepted speeds, matches, calms, unmatched speeds
  and raw variable reports. `wind_sectors` has 16 compass sectors per month,
  clockwise from north with 22.5° bins centered on compass points. The
  denominator for frequency includes matched calms.
- `fields` maps the 79 legacy rows and four RH additions to units and
  record numbers. `details` has 996 slots per station. `estimate` uses
  research units (mm, mm/h, °C, m/s, percent, fractions or dimensionless
  moments), `file_value` uses [PAR units](SPEC-PAR.md) before rounding.
  RH fields `rhmin`, `rhmax`, `sd_rhmin` and `sd_rhmax` have no legacy
  record or file value. `primary_slots` includes all monthly fields and
  excludes the 12 TimePk bins. `station_documents` contains the full station
  row and ordered slots as JSON with SHA-256 over the stored UTF-8 text.
  Preserve the database for masks and detailed support.
- A non-null estimate describes the available sample. `sparse_rain` marks
  the precipitation tuple if fewer than 30 wet days or fewer than 30
  antecedents of either type contributed. Population skew is zero for two
  different values and undefined at zero variance. `wind_review` preserves
  the direction screening decision. `fullhart` is a corrected station
  estimate. These dispositions convey no release approval.
