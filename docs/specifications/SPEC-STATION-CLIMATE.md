# Native station climate research database

A single self-contained DuckDB file. No external scans, extensions,
legacy record numbers or station file dependencies. Key stations by NOAA
ID. Store hourly series ordered by station and UTC interval start, local
dates using fixed offsets, daily weather, typed monthly statistics,
sector-specific wind, input receipts and observed-versus-filled support.
Use metric units in column names. This is a retrospective research
archive and must never enter holdout experiments.

Check `identity.schema_id`. The 50-station pilot (`station-climate-v1`)
requires six overlapping measurement spans. The national release
(`station-climate-v2`) uses all screened U.S. joint rain and air records
in the 1996–2025 window. A station's usable interval is the intersection
of its rain and air records. Estimate station gaps only inside each
element's bounds. Keep supplemental weather separate from station
observations and in-record estimates. Never extend a partial boundary day. Preserve observations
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
of the reconstructed vector `wind_ms` (m/s), wind from `wind_deg` (degrees
clockwise from north, null for calm), `precip_mm` and `solar_j_m2`
integrated over the following hour. `wet_probability` is the conditional
storm probability. `rain_donors` counts simultaneous available gauges.
`solar_donors` counts calibration donors and `solar_method` identifies
the source. The pilot uses forcing throughout. In v2, `observed` uses
USCRN Hourly02, S2 estimates internal gaps and F4/F0 supply calibrated
or direct ERA5 solar forcing outside the usable radiation record.

`obs_*` fields retain the six unmodified national QC inputs, including
nulls and suspect values. V2 adds `obs_solar_j_m2`. `fill_mask` bits mark estimated values. Values
1, 2, 4, 8 and 16 denote temperature, RH, dew point, rain and the wind
vector respectively. V2 adds 32 for solar. See `flags`. `review_mask` is the subset replaced
after additional screening, including any flagged observations at the boundary. `reviewed` selects those hours. Raw
wind fields may be present without a matched pair. Check `wind_observed`
for simultaneity and `era_direction` for the direction fallback.
`thermo_flags` preserves the humidity resolver's additional information.
Bits with values 16, 32 and 64 denote derivation from a companion
observation, inconsistent inputs and rounded zero RH respectively.

In v2, `outside_mask` uses the same bits as `fill_mask`. It identifies
supplemental weather outside each sensor record, including derived
moisture values, spatial wind vectors and grid solar forcing. The masks
are disjoint. A zero in both means the channel was observed. A wind
bit describes the pair, even when the speed alone was measured. Query
`element_support` for original and clipped GHCNh bounds, eligibility,
internal gaps and counts. The paired wind and screened solar bounds in
`stations` use integer UTC hours since 1980-01-01. Null means absent.
Thermodynamic bit 8 identifies hours beyond the first or last in-window
moisture observation, where the resolver uses grid dew point. This
may differ from eligibility based on the complete sensor history.

`daily` has independent counts of filled hours and, in v2, hours outside each record. Statistics are null on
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
