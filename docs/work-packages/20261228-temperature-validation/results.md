# Temperature holdout at 64 new stations

**Decision.** Retain the operator's T14 with T13 fallback as the selected
candidate. T13 passed both planned checks outside PRISM coverage. T14
improved average daily extremes but narrowly missed the hourly requirement
at the covered stations. Keep T8 available as the comparison. No tuning,
production switch, parameter generation or precipitation change was made.

The [pre-score lock](package.md) at `a2d7d5f` predates answer projection.
It required a lower equal-station mean of daily Tmin and Tmax MAEs and no
increase in pooled hourly MAE in each subset. All errors are in °C.
Differences are candidate minus control. Each 95% interval is a paired
station bootstrap for the **daily** difference, with 10,000 resamples.

| Stations | Candidate / control | Daily MAE | Difference (95% interval) | Hourly MAE | Wins / ties / losses |
|---|---|---:|---:|---:|---:|
| 48 contiguous U.S. | T14 / T8 | 0.3638 / 0.3745 | −0.0107 (−0.0304 to +0.0041) | 0.8807 / 0.8778 | 27 / 0 / 21 |
| 14 Alaska, 2 Hawaii | T13 / T7 | 0.6861 / 0.7014 | −0.0153 (−0.0248 to −0.0071) | 1.3379 / 1.3492 | 13 / 3 / 0 |
| All 64 | Selected / prior policy | 0.4444 / 0.4562 | −0.0119 (−0.0266 to −0.0007) | 0.9905 / 0.9910 | 40 / 3 / 21 |

The combined improvement does not satisfy the separate covered-site
requirement. Shared donors and regional weather can correlate station
errors. Treat these intervals as descriptive of this station sample.

## What changed

- Covered Tmin/Tmax MAEs fell from 0.444/0.305 to 0.441/0.286. On
  1,601 completely hidden dates, the corresponding day-weighted errors
  fell from 0.853/0.634 to 0.841/0.573. The median station improvement
  was only 0.0008. One station contributed 0.364 of the sum of paired
  improvements. The planned analysis includes every station.
- T14 reduced covered hourly RMSE from 1.373 to 1.282, even though MAE
  edged up. The error of the hourly change at local midnight increased
  from 0.664 to 0.705 over 2,262 eligible pairs. Freeze-thaw disagreement
  rose from 1.62% to 1.64% (one additional day). Hourly MAE on 168-hour
  masks increased from 0.836 to 0.846. On 720-hour masks it fell from
  0.968 to 0.967.
- The fallback improved equal-station Tmin/Tmax from 0.783/0.620 to
  0.761/0.611. On 247 isolated hours outside coverage, linear interpolation
  cut MAE from 1.156 to 0.390. The 492 fully missing days there were
  unchanged by construction. Freeze-thaw disagreement stayed at 2.91%.
- Across 64 sites the selected policy had Tmin/Tmax MAEs of 0.521/0.367,
  hourly bias −0.053, hourly RMSE 1.497 and daily range MAE 0.696. The
  masked station-only T2 check scored 0.710/0.606 and hourly MAE 1.220.
  These estimates concern hourly sampled extremes, not thermometer extrema
  between reports.

[Paired results](artifacts/summary.csv) label the selected policy V14
and the split-specific control V8. V13 always uses T13. V2, V6 and V7
are the other unchanged controls. [All diagnostics](artifacts/scores.csv)
use the [original definitions](../20261228-ghcnh-imputation/artifacts/temperature-results.md).
Daily summary scores weight stations equally. Group records in the
diagnostics pool eligible dates or hours instead.

## What was independent

The 64 [targets](artifacts/sites.csv) were outside the development split.
None of the 381 [donors](artifacts/edges.csv) were targets. Selection
used only stations, dates, coordinates, masks and missingness. All 262
eligible sites entered the deterministic ranking. The test uses the 48
selected continental sites and all 16 eligible Alaska/Hawaii sites.
Excluded near-coincident sites and exact-name donors reduce alias risk.
Historical relocations and unrecorded aliases remain unresolved. The
validation period and PRISM labels follow the development window.
Station-specific fits can see surrounding unmasked observations on both
sides of the gap, as in retrospective reconstruction.

The [blind audit](artifacts/audit.csv) reconciled 1,683,456 target hours,
1,571,322 visible values, 42,447 natural gaps and 69,687 hidden measurements
on the Gregorian UTC axis. The 52,956 covered and 16,731 outside hours
yielded 3,710 and 1,169 eligible fixed-standard-time days respectively.
The scorer projected only the selected temperature keys. No national
reserved database, precipitation answers or other test channels were used.
These 64 station windows are now consumed for confirmation. Future changes
must use a fresh split.

**Accepted limitation for retrospective gap filling.** We masked station
reports locally and used the published grids without recomputing them.
If a withheld report contributed to a grid, the measured error may
understate the error during a real outage. This applies to T14 through
PRISM and ERA5 and to T13 through ERA5.

[PRISM's dataset description](https://data.prism.oregonstate.edu/PRISM_datasets.pdf#page=12)
describes the station inputs in its daily products. [ECMWF's reanalysis
description](https://www.ecmwf.int/sites/default/files/elibrary/2018/80922-operational-global-reanalysis-progress-future-directions-and-synergies-nwp.pdf#page=41)
describes surface temperature assimilation. Neither establishes exclusion
of our hidden station reports. These results test transfer to withheld
stations and later dates using available grids. They cannot establish
performance when the same observations were absent from grid production.
T2 avoids both gridded temperature products.

## Acquisition and checks

The cache holds 445 ERA5 hourly series and 48 PRISM daily pairs per grid
date. PRISM supplied 52,656 pairs from its 800 m AN91d product. The
[Open-Meteo archive](https://open-meteo.com/en/docs/historical-weather-api)
supplied 384 nearest-cell ERA5 series with elevation correction disabled.
The public API reached its daily quota. For the last 61 locations we
read the identical dataset from [Open-Meteo on AWS](https://github.com/open-meteo/open-data)
under `data/copernicus_era5/temperature_2m/chunk_904.om` through
`chunk_956.om`. Each block covers 504 hours, starting at Unix hour
504 times the chunk number. Coordinates are nearest quarter-degree
cells indexed from −90° and −180°. Rows in each extracted block follow
the first three locations in group aa followed by groups aq through as.
The [bulk checksums](artifacts/bulk.sha256) cover the point list and
little-endian float strips. The standalone Rust normalizer matched all
78,984 temperatures across the three overlapping cells after rounding
to the API's tenth-degree precision. This includes transport edge hours.

The external [Open-Meteo file reader](https://www.npmjs.com/package/@openmeteo/file-reader)
0.0.21 (GPL-2.0-only) decoded the public OM transport in an isolated
local tool. No library source was consulted or copied. No project code
imports, links or redistributes this tool. Standard staging uses the API
for every series and checks normalized cache hashes. The [transport
hashes](artifacts/transport.sha256) include three locally normalized batches.
The [cache hashes](artifacts/cache.sha256) pin the actual Parquet files
and JSON sidecars used by both runs.

[Timing](artifacts/timing.csv) includes launch, local reads, fitting and
forecast writes. Across 64 sites the selected policy took 3.513 s with
one worker and a median 1.764 s with ten on the Apple M4. The control
took 3.097 s and 1.703 s. All forecasts were byte-identical across
worker counts. The author repeated the blind staging checks, reproduced
the earlier T0–T14 predictions, matched the earlier hybrid scores and
ran formatting, Clippy and tests in both Rust workspaces.

## Final review

Reviewer `validation_review` independently reconciled all 7,056 aggregate
rows with the public audit and recomputed all 18 paired summaries,
including the uncertainty bounds, to six decimals after the blind lock
at `a2d7d5f`. The reviewer used a separate Python arithmetic check on
public aggregates only. The engine and scorer use Rust and the summary
query uses DuckDB. No review code or Python dependency was added to the
pipeline. No outstanding findings. The [replay instructions](../../../research/ghcn-rs/README.md#temperature-station-validation)
describe the frozen implementation and the limit on reusing these sites.
