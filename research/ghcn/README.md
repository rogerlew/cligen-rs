# U.S. hourly station research

Use [NOAA GHCN-Hourly](https://www.ncei.noaa.gov/products/global-historical-climatology-network-hourly) for observed forcing. The study window is 1980–2025. Each element at each station has its own first and last accepted hour. Only internal gaps can be filled. The separate 1996–2025 window applies to future station normals and parameter files.

## Rebuild the archive

Run from the cligen-rs repository root on macOS or Linux. Python 3.12 is the tested runtime. All bulk data and derived databases belong under the ignored work-package raw directory.

```sh
raw=docs/work-packages/20261226-ghcn/raw
h="$raw/hourly"
uv venv --python 3.12 "$raw/venv"
. "$raw/venv/bin/activate"
uv pip install -r research/ghcn/requirements.txt
python -m pytest -q research/ghcn
# Only on a fresh download
python -m research.ghcn.hourly_source
python -m research.ghcn.hourly_cache
# Also works offline with a retained manifest, station list and Parquet files
python -m research.ghcn.hourly_views
```

The source command pages through the NOAA object store by year and US station prefix. Keep `manifest.csv` and `ghcnh-station-list.txt` with the native files in `parquet/YYYY/`. The catalog maps all 5,543 IDs with at least one file to the station list. The 2026-12-26 inventory has 166,575 objects totaling 85,149,768,186 bytes. Its SHA-256 is `272ed20f3dc151f8e11b4abc9ebb7b0f02082fa1472852355bd08678758b4588`. The station list hash is `ff451fafc8f251560029e9ed31ebf0f4d12a2ddd492516c0b166c3744cad182a`. NOAA can replace objects. A different manifest describes a different snapshot. Use a new `--root` for it. Recovering the exact snapshot requires matching source files.

Repeat the cache command after an interruption. It locks the directory, verifies downloaded sizes, ETags and Parquet footers, and rechecks existing files. It stops below 12 GiB free. Inspect any failed object before moving it outside the cache and retrying. Preserve the original manifest. `status.json` records the most recent progress. Require `state=complete` and the final `receipts.csv` with SHA-256 and report counts before treating the collection as complete. A stale running status alone does not establish that a worker is alive.

Open `ghcnh-us.duckdb` read-only. The `reports` view reads the original NOAA columns with a filename. Keep this cache exclusive to the manifest. Rebuild the views after moving the cache. Coverage is based on filenames and expected byte counts. Restrict queries by filename for a small scan.

```sql
SELECT * FROM coverage ORDER BY year;
SELECT station, name, state, lat, lon FROM stations WHERE station='USW00004136';
SELECT station, date, temperature, precipitation, precipitation_quality_code
FROM reports WHERE filename LIKE '%/GHCNh_USW00004136_2020.parquet'
ORDER BY date LIMIT 24;
```

## Screen station histories

```sh
python -m research.ghcn.hourly_panels --regional
python -m research.ghcn.hourly_holdout --regional
```

The regional run covers the nine IDs in `hourly_db.PILOTS` across the full window. Omit `--regional` for the national run. Screening resumes by station and skips stations whose expected files are still arriving. Use a fresh result directory after a change to data or policy. Require all intended stations in `processed` before drawing conclusions.

- `region/panels.duckdb` or `national/panels.duckdb` stores quality summaries, internal outages, eligible arrays, and the joint temperature and precipitation view `targets`. Arrays begin at `first_hour`. An absent series has no support. The nominal UTC study axis has 403,248 hours, including 12 leap days. An end-stamped report at 2026-01-01 00 UTC would close the final hour, but it lies outside the source files. Leave that boundary clipped.
- [NOAA documentation](https://www.ncei.noaa.gov/oa/global-historical-climatology-network/hourly/doc/ghcnh_DOCUMENTATION.pdf), sections V–IX, governs report codes. `hours.py` implements a conservative subset. For airport running totals take the final report within the hour and require minute 45 or later. Reject a failed final report. Shift top-of-hour totals from sources 345 and 382 back one hour. Reject multi-hour accumulations and unsupported conventions. Use the nearest clock hour for instantaneous reports. Raw observations and flags remain available. Some apparent gaps reflect these rules. Source flags alone cannot certify outliers.
- Provisional per-element thresholds are 87,660 accepted hours, 90% coverage, maximum gap 2,160 hours and at most 5% of hours in gaps of at least 720 hours. Joint targets also require 87,660 overlapping hours. These screens are for sensitivity analysis. They can exclude a useful modern segment when a station has an early outage.
- `masked.duckdb` holds station-wide blocks and masked inputs with fixed seeds. The development and reserved answer files stay separate. Regional records are development only. National roles are provisional station splits. Before confirmation, remove colocated aliases, freeze spatial and chronological exclusions, and audit assimilation and station exposure. Never hand answer files or the original target panel to the estimator.

## Replay the hourly experiment

```sh
# These commands use a separate development fixture. Start with fresh output paths.
python -m research.ghcn.hourly_db --pilot
python -m research.ghcn.hourly_fixture
export WEPPCLIFF="$HOME/src/WEPPCLIFF-Python"
sh research/ghcn/hourly_pilot.sh "$h/spokane"
```

Use a [WEPPCLIFF-Python checkout at a823621](https://github.com/ryanpmcg/WEPPCLIFF-Python/tree/a82362114d495c7d41c1ff1f18c5853e905b9970) with its own Python 3.12 `.venv` and `requirements.lock`. The adapter calls the upstream post-mask MICE engine and PHIGI daily temperature and rainfall stages with monthly clusters and seed 42. It supplies ERA5 solar to both. This comparison excludes the full storm workflow and subhourly erosivity. The candidate also sees regional observations and additional reanalysis fields. Differences measure the systems with those inputs.

The pilot uses 2018–2022 reports for nine Northwest stations to bound the 2019–2021 Spokane 17 SSW evaluation. Use UTC−8 year-round for this station. Temperature samples represent the clock hour and rainfall represents the following hour. All target fields disappear together in synthetic outages. Donor channels need at least 80% coverage over the pilot. The estimator fits a temperature residual and separate rainfall occurrence and positive amount models to unmasked hours. It preserves measured temperature and rain. [Open-Meteo](https://open-meteo.com/en/docs/historical-weather-api) supplies ECMWF ERA5, nearest cell without elevation scaling. Preserve the response and URL files in `raw/era5`. Wind, radiation and dew point are ERA5 forcing, with dew point bounded at air temperature.

`hourly.parquet` contains UTC and fixed local hour starts. The original [v2 contract](../../docs/specifications/SPEC-OBSERVED-PARQUET.md) stores one row per day. The pilot aggregates complete years to `site.prn.parquet`, then invokes cligen-rs to write `spokane.cli.parquet`. All daily masks are false because the complete weather vector is never fully observed. New Meadows provides an existing storm parameter file for this interoperability check only. CLIGEN generates its own storm shape. The hourly file preserves the actual reconstructed sequence.

## Optional daily archive

```sh
python -m research.ghcn.archive --fetch
python -m research.ghcn.fixture
```

The daily importer streams NOAA's `ghcnd_all.tar.gz` and uses the companion `ghcnd-stations.txt` to resolve locations. It checks both against `snapshot.json` and reads the version inside the archive. The extracted files are unnecessary. For a different NOAA release choose an empty root and pass `--root DIR --pin DIR/snapshot.json --new-snapshot --fetch`. Keep the new pin with its files.

`us-1980-2025.duckdb` preserves fixed-width monthly lines across elements. The daily view converts screened PRCP, TMIN and TMAX from tenths to mm and °C. Keep trace zeros, reject missing and failed QC, exclude presumed or unreported precipitation codes P and I, and reject both sides of reversed extrema. `par_window` limits dates to 1996–2025. No station parameter files are generated. The daily fixture and preliminary daily disaggregation experiment are separate from the hourly study.

## Optional daily PRISM predictors for the hourly pilot

Use the same environment, masked fixture and WEPPCLIFF checkout as above.
The fetch step uses the [WEPPpy PRISM transport](https://github.com/rogerlew/wepppy/tree/d90a2f86e300ff338c035e2aa8805fabe2f6c014/wepppy/climates/prism)
at a pinned revision. Only acquisition requires pyproj.

```sh
uv pip install pyproj==3.8.0
WEPPPY="$HOME/src/wepppy" sh research/ghcn/prism_fetch.sh
sh research/ghcn/hourly_pilot.sh "$h/spokane-prism" --prism
```

Keep the [PRISM Climate Group, Oregon State University](https://prism.oregonstate.edu/data/)
CSV and receipt under `raw/prism/r302c899/`. Fetch reuses a verified job.
Inspect and move an incomplete job aside before retrying. A fresh export
can have a different timestamp or revised data. Compare the digest in
`site.json` to the recorded snapshot before claiming exact replication.

[Daily PRISM](../../docs/specifications/SPEC-GHCNH-PRISM.md) supplies
precipitation, Tmin and Tmax as predictors. The hourly timing still comes
from hourly inputs. The grid day ends at 12 UTC. The model never forces
measured hours to match grid totals. Use the original model for 1980 or
outside coverage. PRISM uses station observations, so a masked station may
still influence the grid. Keep this comparison separate from independent
validation.

## National screening and holdout replay

Use the activated research environment from the repository root. Keep
the regional and national output directories separate. Start with the
complete NOAA cache and its original manifest and receipts.

```sh
pkg=docs/work-packages/20261226-ghcn
export PYTHONPATH="$PWD"
python -m research.ghcn.hourly_views
python "$pkg/artifacts/verify_hourly.py"
python "$pkg/artifacts/screen_national.py"
python "$pkg/artifacts/rain_regimes.py"
python -m research.ghcn.hourly_holdout
python "$pkg/artifacts/national_summary.py"
```

The file audit reads every file and verifies both digests, the report
count, required fields, and station and year bounds from Parquet metadata.
The six-worker screen runs the same rules as `hourly_panels` over disjoint
sets of whole stations. Use either screen on a fresh national directory.
The parallel screen stages per-worker databases in `national/part*/national`
and links to the same source Parquet. Repeat after interruption to resume
at completed stations. Inspect any partial `panels.building` before moving
it aside. Merge only after all workers have closed their databases.

The holdout builder reads consecutive station records in order. It stops
on duplicate or interleaved panels. Keep all three fixture databases
together and separate answers from prediction inputs. If interrupted,
move the incomplete fixture files aside and repeat from the screened
panels. The summary reads only panel metadata, masked inputs and outage
blocks. It checks block masking, support endpoints and missing-hour totals.
The provisional test split is for future evaluation after the exposure
audit. Leave the reserved answers sealed.
