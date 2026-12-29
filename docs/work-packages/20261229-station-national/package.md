# National station climate database

On `feat/ghcn` from `24aa05d`. Build a self-contained, station-ordered
DuckDB database for the [full 202-station inventory](../20261229-station-records/package.md).
The user selected this as the station interface. Preserve the 50-station
pilot and use its [native climate schema](../../specifications/SPEC-STATION-CLIMATE.md)
with explicit support for missing sensors and observed radiation.
The release is for retrospective research. It includes unmasked data
across station roles. Keep it out of training, model selection and
holdout scoring. No synthetic outages, answer keys or comparator data
entered the build.

## Open the database

From the repository root, use DuckDB v2.0.1.

```sh
duckdb -readonly docs/work-packages/20261229-station-national/raw/database/climate.duckdb
```

```sql
SELECT station, name, state, first_local, last_local, whole_years_in_span,
       air_model, wind_model, solar_hours
FROM stations ORDER BY state, station;

SELECT month, days, complete_months, tmin_c, tmax_c, rhmin_pct, rhmax_pct,
       dew_c, daily_precip_mm, mx30_mm_h, solar_mj_m2, wind_ms
FROM monthly WHERE station = 'USW00025624' ORDER BY month;

SELECT utc_start, temp_c, dew_c, rh_pct, precip_mm, solar_j_m2, wind_ms,
       wind_deg, fill_mask, outside_mask, review_mask, solar_method
FROM hourly WHERE station = 'USW00025624'
  AND utc_start >= '2020-01-01' AND utc_start < '2021-01-01'
ORDER BY utc_start;
```

## What the file contains

All 202 U.S. stations with qualifying rain and air records, covering
44 states. The 1996–2025 parameter window contains 39,857,321 hours
from April 26, 1996 through December 31, 2025 across the network.
The inventory has 38,569,472 hours with both measurements before
additional screening. Individual stations span 12–28 whole years.
The archive includes 4,246 whole station-years, 54,271 complete months
and 1,660,521 complete local days. Of 1,660,896 dates, 1,136 are leap
days. The 375 partial dates retain their hours and counts. Their daily
statistics stay null. The separate observed-run window remains 1980–2025.

The database holds 2,424 monthly climate profiles including humidity
extrema, 41,208 wind sector rows and complete hourly weather for each
station's own interval. `annual` and `support` expose the record behind
each summary. Fullhart scales the average of complete monthly hourly
maxima for `mx30_mm_h`. No subhourly storm shape is inferred.

[Input inventory](artifacts/inventory.csv) ·
[Station coverage](artifacts/coverage.csv) ·
[Hour origins](artifacts/origins.csv) ·
[Observed comparison](artifacts/changes.csv) ·
[Replay checks](artifacts/hourly-checks.csv)

An internal gap is bounded by a measurement record. A supplemental
value outside that record has its own `outside_mask` bit. This includes
dew point derived from RH and temperature where there is no dew sensor.
Never treat the continuous series as evidence that a sensor existed.
No station hours precede or follow the joint rain and temperature span.
The observed comparisons use days with 24 original reports for each
variable independently. The differences include sampling changes and
screening effects. They do not estimate predictive error.

## Inputs and methods

The [pilot](../20261229-station-reconstruction/package.md) documents
the fixed kernels. The national build changes their inputs and support.

- Use 4,884 NOAA GHCNh station-years and all six national QC channels.
  Compute simultaneous wind pairs from original timestamps and source
  identifiers. Verify each measurement count against the independent
  national gap inventory. Keep raw observations, including flagged ones.
  Air, dew and precipitation use up to eight eligible development
  neighbors at 1–300 km. All 202 air targets have neighbors, as do
  200 dew and 195 precipitation targets. Only available observations
  contribute to residuals or gauge estimates.
- Use 198 target cells and 714 additional donor cells of Copernicus
  ERA5 via Open-Meteo. The target fields are air and dew temperature,
  precipitation, shortwave and both 10 m wind components. Donors need
  air and dew. Shift hourly accumulations to interval start. Sample
  2024 USGS 3DEP terrain at 1,019 locations. Oregon State University's
  PRISM Climate Group supplied 2,016,272 daily 800 m station records.
  Use daily extrema and mean dew point. Retain grid precipitation in
  the cache for diagnostics. January 1, 2026 extrema cover the final
  noon-UTC grid day without adding station hours.
- T14 uses PRISM at 184 sites. T13 serves 14 Alaska and four Hawaii
  sites. H13 uses the PRISM H9 branch or the H9/H6 taper elsewhere.
  Keep the pilot's 25°C air discrepancy screen and dew consistency
  review. Beyond the combined humidity anchors use ERA5 dew constrained
  to air and derive RH. At USW00093987 on December 29, 2025 at 04 UTC
  this applies to one internal hour because the sensor records continue
  beyond the last in-window observation. `thermo_flags & 8` identifies
  this fallback. Retain 32,375 inconsistent input flags and 2,115
  rounded zero RH flags. Port Alsworth accounts for 5,186 of 5,443
  reviewed dew observations.
- The storm model uses fixed member zero. Compensated summation in
  the logistic objective resolves a line search failure at the original
  convergence tolerance. All 11,512,696 pilot precipitation depths and
  wet probabilities match exactly. Keep the pilot's repeated 152.4,
  203.2 and 228.6 mm spike screen. At USW00003104 exclude ten more
  reports at 759.5, 762.0, 764.5, 767.1 and 769.6 mm. Preserve the
  153.4 mm report at USW00023907. Review flags are research judgments.
  The single rain path cannot express storm uncertainty.
- Use W5G with 83 paired histories. One sparse site, USW00026562,
  has 37 pairs. Below 720 pairs preserve measured scalar speeds where
  available. Outside the first and last pair, including 118 sites
  without pairs, use ERA5 plus available spatial wind residuals and
  keep measured speeds. The vector mask requires an audited pair.
  Only 19 sites meet the original direction eligibility screen.
  Direction is null for calm and defined for every moving hour.
- Acquire 2,462 [NOAA USCRN Hourly02](https://www.ncei.noaa.gov/pub/data/uscrn/products/hourly02/)
  station-years by WBAN, position and clock. Trim leading NUL padding
  before parsing, check monotone UTC timestamps and shift interval ends
  back one hour. Of 119 matching stations, 103 have usable solar
  measurements. Sixteen Alabama sites have none. Accept nonnegative
  readings with flag zero before the review described below. S2 uses
  station history for internal gaps. F4 uses the pilot's 69 USCRN
  calibration sites from 2015–2017, excluding the target, its ERA5
  cell and sites within 25 km. F0 supplies the direct grid fallback.

## Radiation review

Flag the entire local day when reported energy exceeds 40 MJ/m²,
any reported hourly mean exceeds 1,350 W/m² or an hour exceeds
100 W/m² with zero ERA5 shortwave at that hour throughout the
centered 15-day window. These are conservative research screens.
Remove rejected days from local S2 history, retain original reports
and mark bit 32 of `review_mask`. This affected 24,235 measurements on
1,040 station-days. Quinault on August 15–16, 2010 exceeded 112 MJ/m²
each day before review. Reconstructed totals are 20.68 and 20.56.
The screen applies to inputs. Five reconstructed Panther Junction
days in 2012 exceed 40 MJ/m², up to 42.04. Check those dates before
using this archive to study radiation extremes.

## Reproduce

Run from the repository root on macOS with the locked Rust dependencies,
DuckDB CLI v2.0.1, Bash, BSD sed, patch, shasum, jq, Node/npm, curl
and GDAL. The [national workflow](../../specifications/SPEC-GHCNH-NATIONAL.md)
starts from the bulk GHCNh download. Retain the station-year Parquet,
national quality and gap tables, screened donor panels and development
ID list. The other upstream dependencies are the 2024 terrain VRT,
[I0 factors](../20261229-hourly-peaks/package.md) and the 69-station
[solar calibration panel](../20261228-solar-forcing/package.md).

```sh
bash research/ghcn-rs/station-national/replay.sh
```

The script creates a new run directory under this package's ignored
`raw/` directory. It prints the path after passing the publication checks.
The optional first argument is a fresh absolute output directory.
`CACHE` selects an absolute cache directory. A new cache retrieves ERA5,
PRISM and NOAA Hourly02, reusing compatible pilot forcing when present.
Keep linked caches available for replay. The published file stands alone.
Use a fresh cache to change upstream inputs. Provider revisions can
change the results. The published inputs digest is
`5f7aaa6d2e220c932ff5448f5d5889ef80b098722714033487887d2950f7e3ac`.
Inspect `sources` for 9,268 file receipts.

The [builder](../../../research/ghcn-rs/station-national/replay.sh)
binds pinned pilot code into an isolated research crate. Rust and Polars
handle station arrays. Rayon parallelizes stations, with one Polars
thread per operation. DuckDB validates the alignment of every key as it
reads five streams positionally, sorts by station and UTC, then reduces
in a fixed order. Publication checks compare four aggregate receipts
as well as the preflight inventory. Archive and forcing data stay out
of Git.

## Evidence and disposition

- Executed complete on December 29, 2026. The first published file is
  1,240,477,696 bytes. Its SHA-256 is
  `5d4444e106f68839a051d58340101434f85aed1d5b7556dd0a5ef23a9f4d7df5`.
  A second build from cached forcing and the original national
  station-year inputs produced the same identity, sources and all
  hourly rows. A single-thread positional comparison using `IS DISTINCT
  FROM` found zero differences in 14 relations, including daily and
  monthly values, wind sectors and support. DuckDB physical file
  hashes differ across builds.
- Cached replay took 133.86 s on a ten-core Mac16,13. Stage took
  8.65 s, rain 4.24 s, wind 2.33 s, solar 0.83 s, thermal 61.05 s,
  publication 28.90 s and final checks 5.86 s. The total includes
  compilation, hashing and preflight. Cold acquisition is separate.
- With external access disabled, the [pilot read benchmark](../../../research/ghcn-rs/station-reconstruction/bench.sql)
  took a median 2 ms for seven weather aggregates over 258,603 Cold Bay
  hours and 58 ms for the whole network. Five warm repetitions followed
  one warmup. These timings include decoding and reduction, excluding
  bulk client transfer.
- Formatting, Clippy with warnings denied and tests passed in both the
  root workspace and the research crate. The bound executable passed
  Clippy and all nine tests. No generator changes.
- Independent reviewer `continuity_review` examined the expansion from
  `24aa05d` and verified the published revision above. The initial review
  found the Quinault fault and the single humidity endpoint. Added
  solar screening, retained the original measurements, and documented
  the distinction between humidity anchors and clipped sensor spans.
  The reviewer independently recomputed the entire radiation rule
  with zero differences and verified the fixes, bounds, standalone
  reads and provenance. No open blockers.
- The five remaining high solar totals at USW00022016 were June 16,
  July 31 and August 3–5, 2012. This retrospective archive has no
  independent performance grade.
