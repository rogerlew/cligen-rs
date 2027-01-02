# Native station climate database

Start at `5f04f5a` on `feat/ghcn`. Build a single, queryable DuckDB file
for all 50 stations using the selected model families. The operator wants
a modern replacement for flat files. No legacy records or exports.
Preserve the separate [observed baseline](../20261229-station-archive/package.md)
and compare parameters on identical station spans. Keep all stages out
of benchmarks. Check the [contract](../../specifications/SPEC-STATION-CLIMATE.md).

Pin 11,512,696 UTC hour starts and 479,732 local dates across 1,240
whole calendar years in span. Verify the six masks against the frozen
observed baseline and require exact preservation of finite measurements.
Test leap years, endpoints, interval alignment, joined dates and month
support before publishing. Verify a cold read without the staging files.
Require an independent review and a repeat build.

## Ran on 2026-12-29

The local result is `raw/pilot/database/climate.duckdb` on `feat/ghcn`.
Copy that file alone to a reader. Its detached SHA-256 is for verification.
[Coverage](artifacts/coverage.csv) describes the record of each station.
All 11,512,696 hours have air temperature, dew point, RH, precipitation,
wind speed and solar energy. Direction is defined for all non-calm vectors.
The 479,650 full local dates include 321 leap dates. The 82 partial endpoint
dates retain their hours without generating incomplete daily statistics.

| Variable | Originally missing | Additional QC replacements | Estimated |
|---|---:|---:|---:|
| Temperature | 45,267 | 30 | 45,297 |
| Dew point | 52,295 | 156 | 52,451 |
| Relative humidity | 48,271 | 19 | 48,290 |
| Hourly rain | 661,703 | 36 | 661,739 |
| Wind vector without simultaneous matched report | 2,523,104 | 0 | 2,523,104 |

The wind count includes hours with a standalone speed or direction.
The solar column is entirely forcing. `hourly.obs_*` preserves all six
original channels. `reviewed` contains the 209 station-hours where one
or more observations required a separate analysis value. The pilot
decisions below are retrospective, provisional and specific to these data.

## Sources, models and departures from the experiments

[National NOAA inputs](../../specifications/SPEC-GHCNH-NATIONAL.md)
retain the frozen screen. The pilot clips every channel to the same
joint observation span. For each air, dew and rain target, select up
to eight other development stations within 1–300 km by great-circle
distance and individual element eligibility. The 381 air, 362 dew and
250 rain edges cover 50, 49 and 49 targets respectively. A missing
neighbor network contributes no residual. Use only observed donor values.
The full-record application fits retrospectively within the target window.
No synthetic holdout masks, answers or external comparator inputs enter
the database. Preserve isolation from all blind tests.

- Download [ERA5 via Open-Meteo](https://open-meteo.com/en/docs/historical-weather-api)
  from the [OM archive](https://openmeteo.s3.amazonaws.com/?prefix=data/copernicus_era5/).
  The published Open-Meteo file reader 0.0.21 handles transport.
  Use nearest quarter-degree cells, 50 targets and 354 other cells for
  donor air and dew point. Read the 1996–2021 annual blocks followed by
  504-hour chunks 904–974. Interval accumulations take the next timestamp.
  For Jackson, 210,384 API hours matched shortwave exactly after this
  shift. Mean absolute precipitation difference was below 0.000001 mm.
  Air differed by 0.025°C on average at the API rounding precision.
- [PRISM Climate Group, Oregon State University](https://prism.oregonstate.edu/explorer/)
  supplied daily 800 m grid cells without interpolation. The 493,110
  station-days cover all 45 contiguous-US stations in 1996–2025.
  Labels end at noon UTC. The air model also needs the grid day ending
  January 1, 2026 to cover the previous afternoon. This adds no station
  hours. Daily grid rain is cached for diagnostics. It does not force
  the storm draws.
- [T14 and T13](../20261228-temperature-validation/results.md) use
  calendar-aware chained imputation and singleton bridges. T14 uses
  terrain-weighted donor residuals from the 2024 3DEP sampling procedure,
  noon-day corrections and a half-strength daily constraint on fully
  missing local days. T13 handles the five Alaska and Hawaii stations.
  [H13](../20261228-h13/package.md) uses the H9 branch with PRISM.
  Elsewhere, it tapers from H9 to H6 with distance from each humidity
  anchor. The joint resolver can derive a missing temperature from
  paired dew point and RH. Observed and implied values may disagree.
  1,652 hours retain an inconsistency flag.
- Use the [storm model](../20261228-ghcnh-imputation/package.md) with
  a station-specific two-state fit, neighboring gauges and ERA5. Sample
  a single coherent path with the existing backward sampler, member zero
  chosen before inference, seeded by station and absolute UTC hour.
  It preserves intermittent events. A single draw omits ensemble uncertainty.
- [W5G](../20261228-wind-hybrid/package.md) uses only simultaneous
  reports from the pilot network, with the same scalar and vector
  residuals, speed mapping and calm guard. Use the nearest ERA5 cell
  here instead of the development study's bilinear interpolation.
  Use spatial estimates on unbracketed edge gaps within the six-variable
  span. For 1,401 positive speeds without a resolved bearing use the
  ERA5 bearing, looking one hour either side within the span if the
  grid is calm. Preserve a null bearing for calm vectors.
- [F4](../20261228-solar-forcing/results.md) transfers historical
  2015–2017 NOAA USCRN calibration to 6,244,938 hours. F0 supplies the
  remaining 5,267,758 including darkness. The whole series is estimated.
  [Fullhart](../20261229-hourly-peaks/package.md#sources) multiplies
  the mean of complete calendar-month hourly peaks externally. This does
  not reconstruct the subhourly sequence.

## Quality review

A first pass exposed an air temperature of 70°C paired with a 300°C
dew point. Another report implied 67.8°C from 9°C dew point and 4% RH
while temperatures nearby were about 11°C. The additional pilot screen
withholds a thermal triplet if reported temperature differs from ERA5
by more than 25°C, dew point alone if over 40°C or above reported
temperature, and RH if an inversion to missing temperature differs from
ERA5 by over 25°C. These are gross consistency checks. They can reject
real local deviations. Inspect the originals and masks before treating
an individual extreme as an observed event.

The 34 totals of exactly 152.4 mm all coincided with ungraded source
223 FM16 reports. The two larger whole-inch spikes of 203.2 and
228.6 mm occurred on PRISM days reporting 14.72 and 0 mm respectively.
The first simulation repeated suspect six-inch depths in unrelated gaps.
Withhold those three exact values in the pilot targets and rain donors,
including during sampling and wet-state fitting. Preserve each original
in `obs_precip_mm`. This decision does not establish an upper limit on
real storms. Reassess before extending to other networks.

## Observed versus reconstructed

All 600 station-months have humidity means and population SDs,
precipitation moments, transitions, temperature, dew point, solar,
wind and a corrected half-hour peak. The number of complete months
for the peak calculation rose from 5,265 to 15,690. Three station-months
still have fewer than 30 wet days or antecedents of either kind.
Use the sample counts. The [changes](artifacts/changes.csv) include
the additional screening and changes in day coverage. They are not
validation scores. Monthly means of daily minimum and maximum RH changed
by an average absolute 0.080 and 0.053 percentage points respectively.
The corresponding temperature differences were 0.025 and 0.030°C.
Peak estimates changed by an average absolute 3.09 mm/h over 599 common
values. The largest difference was November at Munsing Lakeshore, from
47.61 to 8.43 mm/h after reviewing the 203.2 mm report and increasing
complete November coverage from nine to 21.

## Query and replay

```sql
SELECT station, month, days, tmin_c, tmax_c, rhmin_pct, rhmax_pct, mx30_mm_h
FROM monthly WHERE station='USW00025624' ORDER BY month;

SELECT utc_start, temp_c, dew_c, rh_pct, precip_mm, wind_ms, wind_deg,
       solar_j_m2, fill_mask, review_mask
FROM hourly WHERE station='USW00025624' ORDER BY utc_start;
```

Run `bash research/ghcn-rs/station-reconstruction/replay.sh` at repository
root. The optional first argument is a fresh absolute output directory.
The default forcing cache is this package's ignored `raw/` directory.
For fresh acquisition set `CACHE` to a new absolute directory. Prerequisites
are the national cache and its DuckDB CLI, the observed pilot at
`20261229-station-archive/raw/pilot/stations.duckdb`, NED 2024 mosaic,
the solar transfer donors under `20261228-solar-forcing/raw/transfer/apply/inputs/`,
Rust, Node/npm, GDAL, jq and standard macOS shell tools. The script
checks [frozen Rust source identities](../../../research/ghcn-rs/station-reconstruction/kernels.sha256)
before binding numerical code to the variable station windows. Forcing
is cached as Parquet with JSON sidecars. Updated upstream inputs may
change results. Verify changes before renewing the committed checks.

The cached rebuild took 28.03 seconds including build, model passes,
input hashes, DuckDB publication and verification. The 296,759,296-byte
file opened read-only in DuckDB v2.0.1 with external file access disabled.
Five separate CLI runs of [bench.sql](../../../research/ghcn-rs/station-reconstruction/bench.sql)
gave median warm-cache times of 1 ms for the monthly aggregation,
2 ms across 258,603 Cold Bay hours and 22 ms for the seven-column full
hourly aggregation. These measure query execution and reduction with
the OS cache warm. They exclude exporting all rows to a client. The
bearing column is touched for read timing only.

## Verification and review

The final rebuild with the added baseline digest took 29.13 seconds.
Both passes reproduced the [hourly row checks](artifacts/hourly-checks.csv),
station coverage and summary differences. These DuckDB row hashes are
version-specific regression checks. Use the detached SHA-256 for exact
container verification. Tested `check.sql` in a fresh read-only session.
Reopened the final file with external access disabled after removing
intermediate series. All 11,512,696 rows and 600 monthly summaries remained
available.

Independent reviewer `continuity_review` checked the implementation against
`5f04f5a`. Verified 14 source locks, all six original masks and calendar
bounds, daily and monthly aggregation, transition alignment, Fullhart
estimates, observed comparisons, all 10,200 wind bins and standalone
reads. Found one missing baseline receipt. Added the baseline SHA-256 and
a publication gate. The reviewer verified the correction, combined input
digest and final file hash. No remaining blockers for this research pilot.
Ran formatting checks, Clippy with warnings denied and locked tests in the
root, research workspace and bound pilot build, including leap-year,
clipped midnight, PRISM noon and ERA5 chunk boundary tests.

**EXECUTED-COMPLETE for the native 50-station research database.**
