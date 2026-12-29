# Native station climate research database v1

A single self-contained DuckDB file. No external scans, extensions,
legacy record numbers or station file dependencies. Key stations by NOAA
ID. Store hourly series ordered by station and UTC interval start, local
dates using fixed offsets, daily weather, typed monthly statistics,
sector-specific wind, input receipts and observed-versus-filled support.
Use metric units in column names. This is a retrospective development
archive and must never enter holdout experiments.

Use the exact joint station spans from the 1996–2025 pilot within all
six measurement spans. A missing value can be estimated only inside that
intersection. Never extend a partial boundary day. Preserve observations
and distinguish simultaneous wind vectors from standalone scalar reports.
Keep grid solar energy explicitly identified as forcing. Pool 24-hour
local days for daily statistics, use complete months for Fullhart rates,
and retain the year and day counts. Condition rain transitions on adjacent
complete days only. Use population SD and standardized third moments.
Leave undefined moments null. Preserve separate humidity and dew point
statistics. Retain quality flags and the observed baseline for comparison.
Verify axis counts and exact hourly masks against the baseline.

## Reader contract

Use `stations.station` (NOAA ID) and `hourly.utc_start` (timestamp in UTC)
as the logical key. `stations` includes coordinates, elevation in meters,
fixed UTC offset in hours, inclusive local endpoints, counts of whole
calendar years in span and method choices. Use `local_date` for calendar
aggregation. The physical sort order is station then UTC time. Always
specify `ORDER BY` when consuming a time series.

`hourly` supplies instantaneous `temp_c`, `dew_c`, `rh_pct`, scalar speed
of the paired vector `wind_ms` (m/s), wind from `wind_deg` (degrees
clockwise from north, null for calm), `precip_mm` and `solar_j_m2`
integrated over the following hour. `wet_probability` is the conditional
storm probability. `rain_donors` counts simultaneous available gauges.
`solar_donors` counts calibration donors and `solar_method` identifies
the grid transfer or its fallback. Solar always comes from forcing.

`obs_*` fields retain the six unmodified national QC inputs, including
nulls and suspect values. `fill_mask` bits mark estimated values. Values
1, 2, 4, 8 and 16 denote temperature, RH, dew point, rain and the wind
vector respectively. See `flags`. `review_mask` is the subset replaced
after additional pilot screening. `reviewed` selects those hours. Raw
wind fields may be present without a matched pair. Check `wind_observed`
for simultaneity and `era_direction` for the direction fallback.
`thermo_flags` preserves the humidity resolver's additional information.
Bits with values 16, 32 and 64 denote derivation from a companion
observation, inconsistent inputs and rounded zero RH respectively.

`daily` has independent counts of filled hours. Statistics are null on
the clipped first and last days if the span covers fewer than 24 hours.
`support` contains year-month coverage and the maximum fixed hourly depth
on complete months. `annual` records calendar-year coverage. `monthly`
contains the station climatology. RH and temperature are means and
population SDs of daily extrema. Dew point and speed use daily means.
Solar uses daily energy in MJ/m². `wet_mm`, `wet_sd_mm` and `wet_skew`
use positive daily totals. `daily_precip_mm` includes dry days. Transition
probabilities are fractions assigned to the second day. `mx30_mm_h`
multiplies the mean of complete month maxima by the Fullhart factor.
It estimates a rate across years, never a measured event peak.

`wind_sectors` counts all in-span hours including partial days. Sector
−1 is calm and sectors 0–15 are centered every 22.5 degrees starting at
north. The 17 fractions sum to one. `observed_monthly` stores comparable
statistics from complete observed days only. `monthly_change` subtracts
the observed baseline from the reconstruction. `links` stores the
development donor graph for rain, air and dew point. `identity` and
`sources` bind the calculation and its inputs. Runtime readers need only
the DuckDB file.
