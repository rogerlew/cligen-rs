# GHCNh station research archive

Start at `e207977` on `feat/ghcn`. Build a separate, reproducible
DuckDB archive on the [fixed development pilot](../20261229-station-pilot/package.md).
Follow the [archive contract](../../specifications/SPEC-GHCNH-STATION-ARCHIVE.md).
Keep the B4-style research layer separate from generator exports.
No change to releases, scoring, imputation, grades or the runtime.

Preflight the 11,512,696 inclusive local hour starts, 479,732 intersected
dates and 1,240 whole calendar years in span. Pin the observed counts from
the screened masks before estimation. Test the local calendar and partial
days. Verify humidity and precipitation independently from source hours,
audit matched wind and replay the logical archive. Use only the frozen
development roster for the observational baseline, outside the benchmark.
Never feed it into model development or use answer files.

## Ran on 2026-12-29

The Rust builder reused national receipt verification and screening for
1,475 NOAA station-year files. It ran with Rayon across the 50 sites
and single-threaded Polars inside each worker. DuckDB verified the
[hour counts](artifacts/support.csv) from national gap boundaries and
matched all six sets of observation masks by station and element. The
date axis contains 321 leap days across sites. SQL independently replayed
RH extrema and rain totals against the existing national panels for all
479,732 station-days, then checked all four monthly humidity estimates.

[Station coverage](artifacts/coverage.csv) includes endpoints and numbers
of complete days, months and years. Use each field's own support. All 50
stations have 20–28 whole calendar years inside the joint span. Only 30
have even one year without a missing humidity hour. No observations
were filled. This is the observed baseline for a later reconstruction.

| Element | Days with 24 observations |
|---|---:|
| Relative humidity | 469,991 |
| Temperature | 469,059 |
| Dew point | 468,096 |
| Precipitation | 375,645 |

Each of 600 station-month combinations has 578–930 complete RH days
spanning 20–30 contributing years. The monthly estimates are means
and population SDs of the daily minima and maxima sampled hourly.
Subhourly extremes can be more pronounced. For example, Cold Bay in
January has 851 usable days across 29 years. Mean daily minimum RH is
74.30% and mean maximum RH is 94.01%. There are 17 Januarys without
a missing hour there.

Requiring complete month instances instead gives a median of 18
instances across the 600 combinations. Only 140 have 24 or more.
Averaging over all station-month combinations, the absolute change
is 0.59 percentage points for mean minimum RH and 0.44 for mean maximum
RH. This sensitivity cannot detect all biases caused by missing reports.

## Parameter support

- [Dispositions](artifacts/dispositions.csv) cover 49,800 slots. All
  2,400 humidity extensions are present. They remain separate from the
  legacy dew point row. 40 precipitation slots have sparse support.
- Apply the [I0 coefficients](../20261229-hourly-peaks/package.md#sources)
  only to the mean of complete month maxima. There are 5,265 complete
  precipitation months and 599 supported calendar-month estimates.
  Monroe Regional Airport in Louisiana has no complete October. Even
  the best-supported combination has only 17 complete instances.
- The [wind audit](../20261228-wind/package.md) required matching speed
  and direction observations from the same station alias, source and
  FM15 or FM16 report within ten minutes of the hour. Recorded zero
  speeds can qualify without a numeric bearing. 8,989,592 matched hours
  include 1,199,599 calms. Another 2,460,583 accepted speed hours lack
  a match. The separate count of 482,803 variable-speed-code reports
  is a report count before deduplication. Five stations have at least
  one sector with fewer than 30 samples, affecting 40 of 9,600 sectors.
  All 36 original direction flags remain.
- 1,801 slots are unavailable. These include the missing October peak,
  1,200 solar slots without station-period forcing and 600 experimental
  TimePk bins. Storm type and six-hour depth remain unresolved scalars.
  The archive provides no generator files, historical donor assignments
  or B4 agreement grades. To produce legacy exports, run supported
  internal-gap reconstruction, resolve solar, timing and scalar sources,
  review sparse groups, then render, read back and exercise each file.

## Replay

From the repository root with the national hourly cache, station list,
[station inventory](../20261229-station-records/package.md) dependencies,
I0 development file and factor cache available, run

```sh
bash research/ghcn-rs/station-archive/replay.sh
```

The script prints a fresh ignored `raw/` location for `stations.duckdb`.
Keep it with `stations.duckdb.sha256`. The original local run is in
`raw/pilot/`. Open read-only and query for example

```sql
SELECT station, month, rhmin_pct, rhmax_pct, sd_rhmin_pct, sd_rhmax_pct,
       days, years, complete_months
FROM humidity_monthly
WHERE station = 'USW00025624'
ORDER BY month;
```

The 17,313,792-byte standalone database took 6.67 seconds to build
and 6.91 seconds to replay locally with a warm release build and DuckDB
v2.0.1. All [logical digests](artifacts/logical.sha256) and aggregate
receipts matched. Exact file hashes are local to each run. The source
digest includes code and SQL, so deliberate changes require revalidation
of the receipts.

## Review and disposition

Independent reviewer `continuity_review` reviewed the changes against
`e207977` and found one blocker. June at Barstow-Daggett has two wet
days of different depths. The sample correction was undefined, but the
population skew is exactly zero. Added a two-value case and an equal-value
regression check. The reviewer verified the correction, sparse flag,
daily support, monthly parameters, sector moments and document and
database hashes. No remaining blockers. Formatting, Clippy with warnings
denied and locked tests passed in the standalone research and root
workspaces. **EXECUTED-COMPLETE for the observational research archive.**
