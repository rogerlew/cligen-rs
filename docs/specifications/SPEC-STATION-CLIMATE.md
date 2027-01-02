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

## Expanded GHCN archive (station-climate-v3)

The [expanded build](../work-packages/20261230-ghcn-climate/package.md) uses the v2 units, table keys and calendar rules, the [corrected sensor records](SPEC-GHCN-WEATHER-SUPPLEMENT.md) and the changes below. It is a retrospective research archive. Use a reader that recognizes `identity.schema_id = 'station-climate-v3'`. The [producer](../../research/ghcn-rs/station-climate/replay.sh) validates source masks, hourly alignment, control totals and monthly support before publication. Keep this unmasked product out of validation and model training.

### Station and rainfall fields

`stations.cohort` describes the original precipitation eligibility path. Both cohorts have hourly output. `lo` and `hi` are the inclusive start and exclusive end in hours since 1980-01-01 UTC. `first_local` and `last_local` are inclusive. `whole_years_in_span` counts complete local calendar years. The joint observation counts use simultaneous original accepted temperature and rain, before additional review.

- `hourly.rain_gap` is zero for retained gauge hours. A positive value is the full contiguous gap length in hours after review. Values 1 through 12 use C5. Longer gaps use F4 on complete dates and the underlying gauge and grid blend on partial edge dates. A daily constraint can adjust either estimate. `wet_probability` is null because this deterministic path does not estimate a wet likelihood.
- `hourly.rain_control` is zero for retained or unconstrained values, 1 for an estimate constrained by an aligned daily total and 2 for the proportional observation-time correction. Bit 8 in `fill_mask` marks every estimated precipitation value. Bit 8 in `review_mask` marks a replaced report. `obs_precip_mm` holds the original value.
- `rain_alignment` stores agreement by station and daily source. `rain_fits` counts total gaps in hours, short outages in hours and short hours with insufficient fit support. `rain_review` lists screened and retained tail reports plus additional episode exclusions. Its `hr` is the UTC index. `rain_episodes` holds supporting station-day comparisons. `sensor_review` records the earlier thermal intervals.
- `rain_windows` holds 24-hour windows with missing reports and a qualifying control, keyed by station and UTC start. `clock_level` is zero for ordinary local dates. Values 1 and 2 indicate a qualified reporting hour with at least 80% and 95% wet agreement respectively. `route` values 1–4 allocate missing mass by the predicted hourly series, grid, regional gauges or uniform timing. A negative value means an observation conflict (−1) or an overlapping shifted window (−2). The weight is zero for skipped controls, one for aligned dates or the missing fraction for shifted dates. `after_mm` equals `before_mm` plus the weighted difference from `reported_mm` within numerical tolerance.
- Join `rain_support` to `support` on station, year `y` and month `m` for observed, estimated, controlled and reviewed hours. `estimated_rain_extremes` identifies modeled values above 100 mm in one hour for inspection. No probability or quality grade follows from reconstruction alone.

### Peak estimates and support

Use `stations.mx30_factor` and `mx30_method`. `fullhart_factor` remains null where a published coefficient was unavailable. In those cases `i7_factors` stores the station estimate, draw quantiles and support, and `i7_monthly` stores the warm-event calibration diagnostics. `monthly.mx1_mm_h` is the mean of maximum hourly depths across complete instances of that calendar month. `mx30_mm_h` is this rate times the selected station factor. Both assembled and observed monthly calculations apply the same factor. The observed baseline uses the original QC fields, including reports subsequently flagged. The assembled record replaces flagged reports. Missing observations, undefined moments and unavailable transitions remain null in the relevant fields.

## National precipitation rebuild (station-climate-v4)

The [rebuild](../work-packages/20261230-ghcn-rain-rebuild/package.md) keeps the v3 calendar, input weather, eligibility and original observation baselines. `hourly.obs_precip_mm` is still the v3 gauge series. For updated gauge observations select `precip_mm` where `rain_gap=0`. Use `rain_ingest` to identify the reason the two fields differ.

| Code | Interpretation |
|---:|---|
| 0 | No change to the original input |
| 1 | Recovered nominal interval ending at the following :00 stamp |
| 2 | Recovered a raw aviation rain group checked against a positive validator amount |
| 3 | Recovered a full aviation amount in place of a smaller report, supported by an accumulation |
| 4 | Explicit gauge unavailability |
| 5 | Corroborated instrument outage |
| 6 | Truncated aviation report |
| 7 | Original retrospective rejection from `rain_review` |

Codes 1–3 represent recovered measurements. Codes 4–7 represent original reports replaced by estimates, with bit 8 in both `review_mask` and `fill_mask`. The original values remain available for source comparisons. `rain_support.observed_hours` counts accepted measurements after recovery. The original `element_support`, station eligibility and joint coverage, and `observed_monthly` describe the original screen.

`rain_blocks` stores applied three- and six-hour constraints with UTC interval start, duration in hours, reported depth and applied depth. The latter may include a small rounding adjustment to preserve accepted values. A six-hour interval can contain an already reconciled three-hour interval. Never sum overlapping depths. `rain_windows.route=5` means accepted amounts and subdaily constraints fully determined the day's depth. Other routes describe the residual allocation after these constraints. `rain_timing_review` collects estimated peaks above 100 mm and allocations with `weak_timing`. This flag requires at least 50 mm assigned to gaps, more than ten times the amount predicted for those gaps before reconciliation, and some rain timing left to model after the block constraints. `block_count` counts the applied windows, including nested windows. This is a diagnostic and does not assign station grades.
