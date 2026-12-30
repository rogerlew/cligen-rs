# SNOTEL solar v2

**Use `docs/work-packages/20261229-snotel-solar-v2/raw/solar.duckdb` for the 534-station S8 solar panel.** This read-only archive covers each station's actual support within 1996–2021. It contains 72,046,839 hours and 3,001,908 complete local dates. The [v1 archive](../20261229-snotel-solar/package.md) remains available for reproduction.

## What changed

Treat each AWDB solar timestamp as the beginning of the hour, following [independent validation](../20261229-snotel-solar-validation/package.md). The [clock conversion](../../../research/ghcn-rs/snotel/solar-v2.patch) is `t = period − 87648` hours since 1980-01-01 in local standard time. Translate the original screen's solar spans and gaps one hour later before intersecting them with air support. Keep the ERA5 flux ending at the next UTC hour. No other field changed clocks.

The [boundary audit](artifacts/boundaries.csv) found 16 readings at the first air hour that v1 had excluded. Nineteen readings moved to the exclusive end of an air window and dropped out. All 3,009,676 shared physical readings retained their values and grades. The [source](artifacts/grades.csv) in this period is SRADV. SWINV contributed only in later years of validation.

We ran the original [Rust fill](../../../research/ghcn-rs/snotel/examples/solar.rs) again using all available readings. The new local dates determine the review flags, same-hour analogs, endpoint times, donor residuals and regional calibration.

| [Hourly output](artifacts/archive.csv) | Sites | Hours |
|---|---:|---:|
| Retained AWDB, method 6 | 36 | 3,009,692 |
| L3 inside those records, method 3 | 36 | 555,564 |
| L5 over air windows lacking radiation, method 5 | 498 | 68,481,583 |

`reconstructed` contains the 36 station records. `modeled` contains estimates for the other 498 windows. Method 5 reduces to ERA5 when no eligible peers exist. The fallback matched v1 across 13,918,791 hours at 100 sites. Check `spatial_support.potential_peers` for geographic availability. The regional estimate can still use calibration when no neighbor reports at a particular hour.

## Daily energy and warnings

[Daily totals](artifacts/energy.csv) require 24 local hours. Sum the hourly means in W/m² and multiply by 0.0036 for MJ/m². Among 148,532 complete dates in measured records, 92,151 had 24 source readings. The remaining 2,853,376 complete dates in the database belong to modeled windows.

[Flagged complete dates](artifacts/warnings.csv) fell from 1,838 to 1,196. There are 1,199 flagged dates including partial days. Warning bits overlap. The largest retained total is 129.45 MJ/m² at `910:WA:SNTL` on 2014-03-22. All 24 hours were reported. The sensor total exceeds the review threshold and should be checked before use. See the [station breakdown](artifacts/review.csv) and `review_reasons`. Both methods still have larger errors than ERA5 on strong radiation in validation.

## Reproduction and checks

Run from the repository root with the screened AWDB Parquet archive, station screen and S8 air archive.

```sh
bash research/ghcn-rs/snotel/solar-v2.sh
```

The [builder](../../../research/ghcn-rs/snotel/solar-v2.sh) checks the source and ERA5 digests and uses the 404-cell cache or repacks it if absent. It stages the database privately and publishes it only after checks. Existing files are verified in place. With v1 present it also runs the [migration audit](../../../research/ghcn-rs/snotel/solar-v2-compare.sql). No holdout answers are needed. The database and caches are ignored by Git.

A separate check rebuilt the daylight envelope from the ERA5 Parquet cells and recalculated all four warning bits using observed values only. It matched all 3,565,256 measured-record hours across 148,574 complete and partial dates.

Two builds agreed on the filled Parquet digests, [logical database signatures](artifacts/database.csv) and every report. We [rechecked](../../../research/ghcn-rs/snotel/solar-v2-check.sql) station bounds, leap day and all complete dates using integer hour bins. Each daily total agreed to within 10⁻⁹ MJ/m², including the corresponding grade counts and warning masks. The separate v1 file SHA-256 was unchanged at `5fdbdbde44069f718bc18e98bf06980f711ea5d96774fb177c4325c499dbe125`.

Warm replay took 19.38 seconds with four Rayon workers and one Polars thread. The Rust fill took 1.68 seconds and DuckDB assembly took 8.07 seconds. The largest sampled process RSS during replay was 1,217 MiB. The root workspace and GHCN and SNOTEL research crates passed `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test`. With explicit example tests, 435 passed and 10 were ignored.

`continuity_review` independently reviewed `879a8eec..ccf936e9`. No blockers. The reviewer reconciled the clock, boundaries, routing, full versus partial dates and warnings and checked the separate publication path.
