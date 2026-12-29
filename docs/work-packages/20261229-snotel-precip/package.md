# SNOTEL precipitation holdout v1

Work on `feat/ghcn` from `b730efd`. Build one deterministic masked precipitation fixture from the [screened snapshot](../20261229-snotel-screen/package.md). Keep the source and station screens unchanged. No model fitting, comparisons or inspection of reserved answers.

## Plan and preregistration

1. Recheck the 1980–2025 local standard calendar, input digests, original masks and station limits. Use the 643 hourly-era sites and the 145 full-record comparison sites. Shared sites use one mask. Freeze development and provisional station and time exclusions before scoring.
2. Hold out cumulative states on days with visible precipitation controls, September–October reset crossings, and contiguous whole-station outages with daily amounts hidden. Retain a small direct hourly test at the sole site reporting PRCP hourly. Do not use gauge differences as truth for hourly precipitation.
3. Publish a standalone input DuckDB plus physically separate development and reserved keys. Verify support, absence of hidden anchors, deterministic replay and aggregate development evidence. Leave the reserved key closed after construction.

## Result

EXECUTED-COMPLETE on 2026-12-29. The [contract](../../specifications/SPEC-SNOTEL.md) and [builder](../../../research/ghcn-rs/snotel/precip.sh) cover 111,898,267 station-hours and 4,662,394 complete local days at 652 distinct sites. The screened hourly windows begin in 1996 or later within the 1980–2025 archive. The fixture preserves actual station limits and the incomplete upstream snapshot described in the [acquisition package](../20261229-snotel/package.md).

The 643 hourly-era sites and 145 strict sites overlap at 136 stations. Each shared station has one panel. Of 173,167 distinct [blocks](artifacts/design.csv), 170,286 fit the hourly-era windows and 33,659 fit the strict windows. The 30,778 that fit both can be compared in pairs. Count them once when pooling.

| Fold | Sites with targets | Blocks | Local years |
| --- | ---: | ---: | --- |
| Development | 534 | 117,092 | Through 2021 |
| Reserved station | 118 | 21,494 | Through 2018 |
| Reserved time | 527 | 28,239 | 2022–2025 |
| Reserved station and time | 118 | 6,342 | 2022–2025 |

The first eight bytes of SHA-256 of `sntl-precip-v1/{id}/station`, interpreted as a big-endian unsigned integer, select reserved sites when divisible by five. Keep Porter Canyon (`2170:NV:SNTL`) in development because it alone reports direct hourly PRCP. Its 2022–2025 targets remain reserved. Exclude 2019–2021 targets at reserved stations due to previous exploration. Prior screening used record availability across the archive, so these are provisional exclusions. Retrospective predictors may see available context at a target station. The design does not establish geographic independence.

## Sampling and interpretation

The [Rust sampler](../../../research/ghcn-rs/snotel/src/precip.rs) ranks local dates deterministically within station and year. Separate masks by at least one unmasked day. Preserve the first and last accepted observation of each channel in each window. Keep guards and closing anchors in the same year and cohort. Every core day needs accepted daily PRCP. Hide direct PRCP over every masked day, including guards.

| Kind | Development blocks | What the model sees |
| --- | ---: | --- |
| `outage` | 8,476 | No local panel inputs over the core or either guard day |
| `october` | 8,156 | September 30 and October 1 controls and outer midnight states, with 47 interior states masked |
| `midnight` | 66,776 | Daily control and two midnight states, with 23 interior states masked |
| `short` | 33,481 | Daily control and visible states bracketing 1, 2, 5, 6 or 12 hidden hours |
| `direct` | 203 | Daily control and outer midnight states, with all 24 direct hours and interior states masked |

Select one [outage](artifacts/outages.csv) per eligible year when possible, before any wet or dry sampling. Choose 3, 7 or 30 days by station-year hash. This yielded 2,893, 2,778 and 2,805 development outages respectively. Select on availability only, avoiding the water-year change. One guard day on each side prevents exact recovery of the core amount by edge subtraction. Surrounding cumulative readings still constrain the extended interval.

For October require at least 24 accepted interior states and keep the water-year reset explicit. Never difference across it. For midnight gaps seek a wet and a dry day per quarter. For short gaps seek one per quarter. Both require complete gauge coverage over the masked states. The direct supplement seeks up to six wet and two dry days per quarter using the visible daily control and complete hourly coverage. These conditional samples deliberately enrich wet days. They cannot estimate population wet-day frequency.

## Development evidence

Of [4,791,272 development labels](artifacts/development.csv), 4,662,070 carry V and 129,202 carry E. Report V separately as the primary benchmark.

| Quantity | V | E | Interpretation |
| --- | ---: | ---: | --- |
| Gauge | 4,591,388 | 78,970 | Cumulative state in mm. A state difference is not direct hourly truth. |
| Daily | 62,043 | 50,232 | Outage totals. 25,146 V days are wet. |
| Direct | 8,639 | 0 | Hourly intervals. 517 are wet, all at Porter Canyon. |

[Direct observations](artifacts/direct.csv) cover 359 complete development days, including 127 wet days, plus 23 hours on a partial day. Of the 272 complete days with a visible control, [108 were wet in both sources](artifacts/direct-controls.csv), 87 dry in both, 68 wet only in the daily record and nine wet only in the hourly record. Totals differed on 183 days, by more than 2.54 mm on 51. The other 87 complete days fell inside outages.

A [clock check](artifacts/clock.csv) on 2,109 unmasked training days with adjacent daily observations found mean absolute differences of 0.615 mm for the labeled day, 0.949 mm for the previous day and 1.120 mm for the next. Keep the labeled day. Report control conservation, occurrence disagreement and hourly timing separately. Evaluate conditional wet-day timing on days wet in both sources and disclose the denominator. Do not rescale the observations to force agreement. This one-site diagnostic cannot establish network-wide timing performance.
## Replay and use

Run from the repository root with the frozen SNTL Parquet cache, Cargo and DuckDB CLI (tested with 2.0.1). Set `CACHE` to relocate the source cache. The script rebuilds the screen if absent. It does not fetch upstream observations.

```sh
bash research/ghcn-rs/snotel/precip.sh
cd docs/work-packages/20261229-snotel-precip/raw/v1
duckdb -readonly fixture.duckdb -c '
  SELECT kind, count(*) AS blocks, count(DISTINCT id) AS stations
  FROM development_blocks GROUP BY kind ORDER BY kind'
```

- `fixture.duckdb` contains masked inputs and target geometry. Use only `training_hourly` and `training_daily` to fit models. Do not join back to source data or other gauges at the same station.
- `development.duckdb` is for scoring frozen development predictions. Match `block,t,field` against `observed` for V labels or `answers` for the grade breakdown.
- `reserved/answers.duckdb` stays closed during model development. The builder writes it only on initial publication. File separation and owner permissions reduce accidental use. They cannot prevent the owner from opening it.

Only code, [replay digests](artifacts/replay.sha256) and compact aggregate evidence enter Git. The script checks source catalogs and station counts, then validates the [calendar, masks and key scope](../../../research/ghcn-rs/snotel/precip-check.sql). Replays compare canonical window, block and development label digests and all nine reports, including [station coverage](artifacts/stations.csv), [visible controls](artifacts/controls.csv) and [channel accounting](artifacts/counts.csv). Replays check existing files for presence and leave the publication untouched. They do not attest the bytes of an existing database.

## Verification

An independent review found 15 December 31 development masks with a promised closing gauge reading in reserved 2022. Requiring the closing boundary to fall in the same calendar year fixed this before publication. The second review confirmed all 217,232 development endpoints on conditional gaps, no exposed values or grades in the masks, and exact matches for 50,926 development labels recomputed from four stations in the source Parquet. No reserved answers were inspected.

All 11 SNOTEL tests passed. Formatting, Clippy with warnings denied and tests passed for the standalone crate, parent research crate and workspace. A separate rebuild matched every screening report byte for byte. A warm replay with ten Rust workers and one Polars thread per task took 16.4 seconds with the screen already present. No model was fitted or compared in this package.
