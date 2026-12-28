# Local weather cache migration

2026-12-28 · Evidence mode Ran · [Build and read](../../../../research/ghcn-rs/README.md#local-prism-and-era5-cache)

The development cache lives at `raw/final/inputs/weather-v1/` within
this package. Polars reads the station files directly. Rayon parallelizes
station reads and each Parquet decoder uses a single thread. The operating
window and fitted methods are unchanged. This cache covers the staged
2019–2021 window. It does not extend the 1980–2025 station archive.

| Directory | Sites | Rows | Fields |
| --- | ---: | ---: | --- |
| era5 | 50 | 1,315,200 | UTC hour start, 2 m temperature and precipitation |
| era5-donors | 8 | 210,432 | UTC hour start and 2 m temperature |
| prism | 41 | 44,977 | ISO date ending at noon UTC and daily precipitation |

The 99 Parquet files and 99 JSON sidecars occupy 7,466,712 bytes on the
development machine. The [station digests](weather-v1.sha256) identify
each ordered f64 series by product and station, independent of Parquet
encoding. Rust validates each axis, roster, field and sidecar. The
[implementation pins](weather-implementation.sha256) identify the cache
code and its integration. Earlier implementation manifests refer to
the respective historical revisions.

[ERA5](storm-results.md) from ECMWF via Open-Meteo uses 26,304 consecutive
hours per site from 2019-01-01 08:00 UTC through 2022-01-01 08:00 UTC
exclusive. Temperature belongs to the hour start and rain to the hour
ending one hour later. [PRISM](prism-results.md) from Oregon State
University covers all 1,097 labels including both partial boundary days.
Keep the original exposure limitations. These are external predictors.
There are no private labels, mask-dependent fits or generated observations
in these files.

## Verification

- Built from the pinned normalized projections. Rebuilt from retained
  provider sources with the legacy weather tables removed. All 99
  pairs compared byte for byte. A changed sidecar and a missing
  Parquet file both failed validation in a scratch fixture.
- Verified the 50-site temperature and rain series, rain-only projection,
  daily rain, Spokane series and donor projection independently using
  DuckDB. All five original SHA-256 values matched. The four annual
  PRISM deliveries and older Spokane source with daily extrema also
  reconstructed exactly from their source Parquet files and headers.
- Removed 18 verified weather CSVs totaling 290,186,248 bytes, including
  duplicates in earlier replay directories. Retained ERA5 HTTP responses,
  PRISM receipts, rosters, manifests and score reports. Large weather
  files and all cache sidecars remain in Git-ignored raw directories.
- All nine original development reports, the regional pack and reports,
  annual experiments, analytic storms, sampled storms and daily PRISM
  results matched. Replayed the storm and PRISM experiments with one
  and ten workers. Root and standalone Rust formatting, Clippy and
  tests passed. The standalone build used the locked release profile.
- On the Apple M4, median sandboxed prediction plus hourly scoring over
  [five warm trials](weather-v1-timing.csv) was 0.223 s for the 50-site
  storm experiment and 0.307 s for 32 draws. The [prior measurements](storm-timing.csv)
  were 0.431 and 0.504 s. Both measurements exclude compilation, staging
  and auxiliary reports. Timing reflects this machine and fixture.
- Independent reviewer `annual_review` checked `81dc94e` against the
  tracked projections, calendars and 99 product/station identities.
  The review identified legacy fixture files interfering with staging
  and a missing scratch directory on offline PRISM hits. Revision
  `ecc3130` added the explicit verified retirement path and creates
  the scratch directory. The reviewer verified both fixes with no
  remaining blockers. The author performed live migration and replay.
