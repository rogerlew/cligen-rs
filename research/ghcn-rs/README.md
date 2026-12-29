# U.S. hourly screening and holdouts

Work on one station or the nine development sites during edits. Both paths
run the same Rust code as the national build. Rust owns screening and
masking. Polars reads and writes Parquet. DuckDB publishes the databases
and runs the aggregate checks. This standalone crate keeps Polars out of
the CLIGEN build.

The [imputation work package](../../docs/work-packages/20261228-ghcnh-imputation/package.md)
records development progress and remaining stages. External comparisons require the
[fresh-agent protocol](../../docs/work-packages/20261228-ghcnh-imputation/benchmark-dispatch.md).
The commands below run only the existing archive workflow.

For W0–W3 see the [wind replay](../../docs/work-packages/20261228-wind/package.md#implementation-and-replay)
and [development results](../../docs/work-packages/20261228-wind/results.md).
The [W4 and W5 station experiments](../../docs/work-packages/20261228-wind-hybrid/package.md#reproduce)
reuse the masked wind inputs with new outage schedules.
The [blind daily wind comparison](../../docs/work-packages/20261228-wind-comparison/results.md)
uses the second schedule and scores frozen W5G on complete hidden days.

For the [I0 hourly peak experiment](../../docs/work-packages/20261229-hourly-peaks/package.md#replay-and-outputs),
run `bash research/ghcn-rs/intensity/replay.sh` with the national masked archive.
For [I1 synthetic peak bounds](../../docs/work-packages/20261229-hourly-peaks-i1/package.md#replay),
run `bash research/ghcn-rs/intensity/i1/replay.sh`. It needs no weather archive.
For [I2 measured rainfall pairs](../../docs/work-packages/20261229-hourly-peaks-i2/package.md#replay),
run `bash research/ghcn-rs/intensity/i2/replay.sh`. The initial run downloads
NOAA and DWD archives. Later runs reuse the ignored source cache.
For [I3 rainfall-only reconstruction](../../docs/work-packages/20261229-hourly-peaks-i3/package.md#replay-and-representation),
run `bash research/ghcn-rs/intensity/i3/replay.sh` with the I2 development fixture.
For [I4 prestorm surface conditions](../../docs/work-packages/20261229-hourly-peaks-i4/package.md#replay),
run `bash research/ghcn-rs/intensity/i4/replay.sh` with the USCRN cache and national GHCNh archive.
For [I4R retrospective weather](../../docs/work-packages/20261229-hourly-peaks-i4r/package.md#replay-and-provenance),
run `bash research/ghcn-rs/intensity/i4r/replay.sh` with the same archives and the verified I4 run.
For [I5 atmospheric and terrain predictors](../../docs/work-packages/20261229-hourly-peaks-i5/package.md#replay-and-provenance),
run `JOBS=16 bash research/ghcn-rs/intensity/i5/replay.sh` with the I2 fixture, 2024 USGS mosaic, GDAL and c-blosc. The first run streams global WeatherBench 2 chunks and caches station slices.
For [I6 independent transfer](../../docs/work-packages/20261229-hourly-peaks-i6/package.md#replay-and-provenance),
run `bash research/ghcn-rs/intensity/i6/replay.sh` at the frozen implementation with the I2 fixture. This reproduces the completed evaluation and reads the test references in a separate scoring process.
For [I7 station parameter recovery](../../docs/work-packages/20261229-hourly-peaks-i7/package.md#replay-and-attribution),
run `bash research/ghcn-rs/intensity/i7/replay.sh` with the I2 native cache and I6 forecasts. The script verifies the I0 map and produces research Parquet and a JSON sidecar.

For [hourly burst identification](../../docs/work-packages/20261229-storm-continuity/package.md#replay-and-provenance),
run `bash research/ghcn-rs/intensity/continuity/replay.sh` with the I3 and I4R development outputs and national masked hourly inputs.
For [burst intensity and clock sensitivity](../../docs/work-packages/20261229-burst-intensity/package.md#replay),
run `bash research/ghcn-rs/intensity/burst/replay.sh` with the verified continuity cache.
For [whole-event peak rate estimation](../../docs/work-packages/20261229-burst-rate/package.md#replay-and-attribution),
run `bash research/ghcn-rs/intensity/rate/replay.sh` with the same cache.
For the [completed 2018 R2 stability check](../../docs/work-packages/20261229-rate-validation/results.md#data-and-replay),
run `bash research/ghcn-rs/intensity/validation/replay.sh` with the continuity cache. The script fetches missing 2018 NOAA inputs.

For [station dates and year counts](../../docs/work-packages/20261229-station-records/package.md),
run `bash research/ghcn-rs/station-records/replay.sh` with the national metadata and I0 timezone dependencies.

For the [50-station parameter pilot roster](../../docs/work-packages/20261229-station-pilot/package.md), run `bash research/ghcn-rs/station-records/pilot.sh` with the national metadata and I0 cache.
For the [observational station archive](../../docs/work-packages/20261229-station-archive/package.md), run `bash research/ghcn-rs/station-archive/replay.sh`. The DuckDB includes daily and monthly RH extrema. Keep these unmasked measurements out of imputation experiments.
The standalone [SNOTEL workflow](../../docs/work-packages/20261229-snotel/package.md) covers acquisition, recovery, hash checks and development DuckDB replay. Keep this cache separate from the GHCNh database.

Run `bash research/ghcn-rs/snotel/precip.sh` from the repository root to rebuild the [SNOTEL precipitation fixture](../../docs/work-packages/20261229-snotel-precip/package.md) from that cache. Fit only on `training_hourly` and `training_daily` in the masked database. Keep keys out of the prediction process.

Run `bash research/ghcn-rs/snotel/screen.sh` for the [1980–2025 channel screen](../../docs/work-packages/20261229-snotel-screen/package.md) and standalone gap database.

Run `bash research/ghcn-rs/snotel/baselines.sh` for [P0–P2 development scores](../../docs/work-packages/20261229-snotel-baselines/package.md). The script verifies the prediction hashes before scoring.

Run `bash research/ghcn-rs/snotel/experiments.sh` for the [P3–P5 comparison](../../docs/work-packages/20261229-snotel-p345/package.md) against P2. A cold run fetches missing ERA5 precipitation for the development cells.

Run `bash research/ghcn-rs/snotel/p6.sh` to compare [P6](../../docs/work-packages/20261229-snotel-p6/package.md) with the frozen P2 and P5 predictions on identical development hours.

Run `bash research/ghcn-rs/snotel/p7.sh` to isolate the [P7 wet-day taper](../../docs/work-packages/20261229-snotel-p7/package.md) against frozen P5 and P6 predictions.

Run `bash research/ghcn-rs/snotel/prism.sh` for the [P8–P10 reconstruction comparison](../../docs/work-packages/20261229-snotel-prism/package.md). A cold run retrieves daily PRISM precipitation for the continental development sites. The cache is separate from the GHCNh point extracts.

Run `bash research/ghcn-rs/snotel/validation.sh` after preparing the development caches to replay [P8 with P7 fallback](../../docs/work-packages/20261229-snotel-validation/package.md). This checks masked prediction hashes and daily conservation without opening a key. All three SNOTEL v1 reserved folds have been scored.

Run `bash research/ghcn-rs/snotel/temperature.sh` after preparing the screened roster and precipitation fixture. The [SNOTEL temperature experiment](../../docs/work-packages/20261229-snotel-temperature/package.md) replays eight development candidates and builds `raw/temperature.duckdb` through 2021. Query `station_hours` and `station_days` for observation provenance, imputed hours and review flags.

Run `bash research/ghcn-rs/snotel/thermal-validation.sh` with the development caches to verify [S7 validation forecasts](../../docs/work-packages/20261229-snotel-temperature-validation/package.md) without reopening the temperature key. S7 missed the daily criterion in two folds and remains exploratory.

Run `bash research/ghcn-rs/snotel/s8.sh` with the same development caches to replay [S8](../../docs/work-packages/20261229-snotel-s8/package.md). It checks estimated daily extrema, repeats the development tests with extra 24-hour gaps and builds a separate DuckDB. Run `cargo test --manifest-path research/ghcn-rs/snotel/Cargo.toml --example s8` for its guard tests.

Run `bash research/ghcn-rs/snotel/s8-validation.sh` with the S7 validation caches to reproduce [S8 validation](../../docs/work-packages/20261229-snotel-s8-validation/package.md) masks and forecasts without scoring. S8 passed all five comparisons for retrospective reconstruction with local station history.

Run `bash research/ghcn-rs/snotel/humidity.sh` with the S8 development database for [joint RH and dew point reconstruction](../../docs/work-packages/20261229-snotel-humidity/package.md). Use `reconstructed` for stations with humidity records and `sensorless` for exploratory modeled series. The script verifies the database against a fresh replay.

Run `bash docs/work-packages/20261229-snotel-humidity-validation/verify.sh` with the development humidity archive and prior temperature validation caches to [verify R5 and R6](../../docs/work-packages/20261229-snotel-humidity-validation/package.md). The replay checks both air conditions, visible zero runs and published summary tables without reopening held answers.

Run `bash research/ghcn-rs/snotel/wind-archive.sh` with the screened SNOTEL snapshot and S8 development archive to [reconstruct wind](../../docs/work-packages/20261229-snotel-wind/package.md). The script builds `raw/wind.duckdb` under the wind work package. Start with `reviewed_hours` and `wind_review_reasons`. The `kind` field distinguishes paired measurements, direction-only sites and entirely modeled series.

Run `bash research/ghcn-rs/snotel/n-validation.sh` with that archive, its grid and the original precipitation roster to [verify N2 and N4 transfer](../../docs/work-packages/20261229-snotel-wind-validation/package.md). It replays the held wind masks, both forecasts and the no-history check without scoring again.

Run `bash research/ghcn-rs/snotel/wind-hybrid.sh` to reproduce [the limited-history wind experiment](../../docs/work-packages/20261229-snotel-wind-hybrid/package.md) through the masked forecasts. The archive keeps its N2 and N4 policies.

For the [national database](../../docs/work-packages/20261229-station-national/package.md), run `bash research/ghcn-rs/station-national/replay.sh` from the repository root with the screened national inputs and forcing caches documented there. The command writes a standalone `climate.duckdb` with 202 stations. Read the [schema and masks](../../docs/specifications/SPEC-STATION-CLIMATE.md) before treating any channel as observed.

For the [50-station pilot](../../docs/work-packages/20261229-station-reconstruction/package.md), run `bash research/ghcn-rs/station-reconstruction/replay.sh` at repository root. Open the resulting `climate.duckdb` read-only. See the [schema and flags](../../docs/specifications/SPEC-STATION-CLIMATE.md).

## Edit and run

From the repository root, with the [pinned NOAA cache](../ghcn/README.md#historical-download-and-pilot-tooling)
in place, build once with Rust 1.95.0 or compatible. Keep the build directory
outside the data tree. Rayon runs one worker per available logical CPU.
Limit nested Polars work to one thread per worker. DuckDB runs separately.

```sh
h=docs/work-packages/20261226-ghcn/raw/hourly
n="$h/national"
r=research/ghcn-rs
export CARGO_TARGET_DIR="$PWD/target/ghcn-rs"
export POLARS_MAX_THREADS=1
cargo build --release --locked --manifest-path "$r/Cargo.toml"
bin="$CARGO_TARGET_DIR/release/ghcn-hourly"
"$bin" "$h" "$h/dev" USW00004136
"$bin" "$h" "$h/dev" --pilot
```

Reissue the build after edits. Supply multiple IDs separated by spaces to
run a custom subset. Use distinct output directories for concurrent runs.
The executable prints the active directories and stage times. Look under
`screen-*/USW00004136/` for quality, gaps and eligible panels and under
`mask-*/dev/USW00004136/` for blocks and masked inputs. Use the specific
version printed for that run. Keep answers away from the estimator.

| Work per invocation | One station above | Nine pilots |
| --- | ---: | ---: |
| Verify sources, screen and mask in a new directory | 337 ms | 553 ms |
| Rebuild masks from cached panels | 32 ms | 115 ms |
| Check existing outputs | 3.6 ms | 4.0 ms |

Measured on the development Mac with 10 workers, release binary, including
process startup and excluding compilation. First row is one run per fresh
directory with the OS file cache left alone. Other rows are medians of
three runs each. To measure masking alone, move the active mask directory
aside between trials in a disposable development directory.

Screen checkpoints depend on the pinned manifest, Cargo.lock, field names,
axis length and screen.rs. Mask checkpoints also depend on mask.rs, rng.rs
and the pilot list. A mask edit reuses screened observations. A cached
station subset skips the inventory scan. Cache hits check output names
and sizes against completion receipts. They cannot detect same-size
corruption. Use a new directory to verify source bytes again or after
changing logic outside those keys. Interrupted station writes stay in
temporary directories until rename. The worker pool checks for 12 GiB of
free disk periodically.

## National replay

Supply manifest.csv, receipts.csv and the native parquet/YYYY files at
the hourly root. The manifest hash is pinned in src/main.rs. Each new
screen verifies sizes, ETags, SHA-256 receipts, row counts, station IDs
and timestamps. Use a fresh output directory for a new publication.
The local [DuckDB CLI v2.0.1](https://github.com/duckdb/duckdb/releases/tag/v2.0.1)
is under the ignored national/bin directory on the development machine.

```sh
export PATH="$PWD/$n/bin:$PATH"
sql="$PWD/$r/sql"
"$bin" "$h" "$n" --publish
(cd "$n" && duckdb -no-agent -batch -bail -list :memory: < "$sql/summary.sql")
```

Omit the last argument to screen and mask all stations without publishing.
Repeat that command to resume. Publication refuses existing databases and
partial builds. Inspect any interrupted publication before retrying.
Keep both generated screen and mask directories at their absolute paths.
The panels view in panels.duckdb and the inputs view in masked.duckdb
read those Parquet arrays directly. The quality, gap, outage block and
answer tables are materialized. Use development.duckdb for development
scoring. Leave reserved.duckdb and the test answer files sealed.

To read one development site directly from the published fixture, run

```sh
duckdb -no-agent -readonly "$n/masked.duckdb" -list "
SELECT element, first_hour, len(vals) AS span_hours, list_count(vals) AS visible
FROM inputs WHERE role='dev' AND station='USW00004136';"
```

## Verification

```sh
cargo fmt --check --manifest-path "$r/Cargo.toml"
cargo clippy --release --locked --all-targets --manifest-path "$r/Cargo.toml" -- -D warnings
cargo test --release --locked --manifest-path "$r/Cargo.toml"
# Optional comparison against the original nine-site databases in ../region
(cd "$n" && duckdb -no-agent -batch -bail -list :memory: < "$sql/parity.sql")
```

The optional precipitation audit counts raw reports by convention. Run it
only against the verified snapshot with no additional Parquet files. It
scans each year separately to bound memory and can run independently of
the development loop.

```sh
(
  set -eo pipefail
  cd "$n"
  for year in $(seq 1980 2025); do
    echo "SET VARIABLE yr=$year;"
    cat "$sql/rain.sql"
  done | duckdb -no-agent -batch -bail -csv :memory: |
    awk 'NR==1 || !/^year,/' > national-rain-regimes.csv
)
```

See the [screening policy](../../docs/specifications/SPEC-GHCNH-NATIONAL.md)
and [national results](../../docs/work-packages/20261226-ghcn/package.md#national-processing).

## Masked prediction and scoring

The Rust development binary currently handles temperature and rain.
The scorer runs separately. These commands assume macOS with sandbox-exec,
the existing national checkpoint and DuckDB CLI v2.0.1. Run from the
repository root. Set up once per terminal.

```sh
set -e
r=research/ghcn-rs
h=docs/work-packages/20261226-ghcn/raw/hourly
p=docs/work-packages/20261228-ghcnh-imputation
export CARGO_TARGET_DIR="$PWD/target/ghcn-rs"
export PATH="$PWD/$h/national/bin:$PATH"
export POLARS_MAX_THREADS=1
cargo build --release --locked --manifest-path "$r/Cargo.toml"
im="$CARGO_TARGET_DIR/release/ghcn-impute"
screen="$CARGO_TARGET_DIR/release/ghcn-hourly"
work="$PWD/$p/raw"
fx="$work/final"
mkdir -p "$work"
```

The current development machine already has a verified `final` fixture.
For a new build choose a fresh directory. The native predictor only needs
the first two commands below. The remaining commands add optional Spokane
features for replay. Staging uses the cached NOAA and ERA5 files and
downloads missing ERA5 responses from the pinned public requests. Exact
normalized feature digests must match. A change requires a new fixture.

```sh
fx="$work/rebuild"
"$im" export "$h" "$fx"
cmp "$fx/preflight.json" "$p/artifacts/preflight.json"
"$r/stage-spokane.sh" "$fx"
"$screen" "$h" "$fx/inputs/gauges.bin" --spokane-donors
```

To iterate, rebuild after edits and use a new output path. Cache the
fixture across runs. The predictor refuses direct access to the private
scoring directory. Do not disable this check on another platform. Supply
equivalent read isolation with a permission-denied response to the
private manifest probe. The macOS launcher is for trusted native code and
is never a sandbox for external software.

```sh
scope=taper:USW00004136
trial=$(mktemp -d "$work/trial.XXXXXX")
"$r/predict-macos.sh" "$im" "$fx" "$trial/pred" "$scope"
"$im" score "$fx" "$trial/pred" "$scope" > "$trial/scores.csv"
cat "$trial/scores.csv"
```

| Scope | Result |
| --- | --- |
| Station ID, `pilot`, `fifty`, `all` | Interpolation or dry control and UTC month-hour climatology |
| Same with `neighbors:` prefix | Same-hour inverse-distance estimate from masked development donors |
| Same with `taper:` prefix | Add temperature corrections from the visible edges of the actual gap |
| `era5:USW00004136` | Raw and locally corrected ERA5 on 2019–2021 local years |
| `hybrid:USW00004136` | Temperature with eight donor ERA5 departures |
| `gauges:USW00004136` | Rain with five short-window gauges |

Use `score-window` in place of `score` for the Spokane station to restrict
all methods to the same local years. The `all` scope always means eligible
temperature and precipitation channels in the development partition only.
Prediction output is a sparse internal cache. It cannot be fed to CLIGEN.

To verify all nine reports and the short-window coverage decision, run

```sh
trial=$(mktemp -d "$work/verification.XXXXXX")
"$r/replay-development.sh" "$im" "$fx" "$trial/results"
sql="$PWD/$r/sql"
db="$PWD/$h/national/panels.duckdb"
(cd "$fx" && duckdb -no-agent -readonly -batch -bail -csv "$db" < "$sql/spokane-coverage.sql") > "$trial/coverage.csv"
cmp "$trial/coverage.csv" "$p/artifacts/spokane-coverage.csv"
```

Allow about 3 GiB for a fresh development fixture and 2 GiB per complete
verification run. Inspect partial `.building` directories after interruption
and use a fresh name. Preserve the national inputs, original mask directories
and the fixture. Scratch predictions can be discarded after comparison.
See [measured results and limitations](../../docs/work-packages/20261228-ghcnh-imputation/artifacts/development.md).

## Annual rain gauges

Start with the [masked development fixture](#masked-prediction-and-scoring)
and its build environment, including `fx`, `work`, `r`, the locked release
binaries and DuckDB 2.0.1 on PATH. This extension requires the national
NOAA cache, station catalog, panel summaries and development masks. It
does not require the Spokane feature export. Run from the repository root
on macOS. The staging command fetches uncached ERA5 requests, verifies
normalized inputs, and either installs or byte-compares `inputs/annual`.
Reuse that directory for model edits.

```sh
set -e
"$r/stage-annual.sh" "$fx"
trial=$(mktemp -d "$work/annual-run-XXXXXX")
"$r/replay-annual.sh" "$fx" "$trial/replay"
```

For a fast single-site experiment or a changed model, choose a fresh
output directory and run prediction and scoring separately. Replace
`USW00004136` with `all`, `fifty` or `prior` for a full experiment.

```sh
rain="$CARGO_TARGET_DIR/release/ghcn-rain"
scope=USW00004136
"$r/predict-macos.sh" "$rain" "$fx" "$trial/$scope" "$scope"
"$rain" score "$fx" "$trial/$scope" "$scope" > "$trial/$scope.csv"
```

See the [annual gauge results](../../docs/work-packages/20261228-ghcnh-imputation/artifacts/window-results.md)
for cohort definitions, timing trials, source attribution and limitations.

## Regional storm diagnostics

Use the same [development fixture](#masked-prediction-and-scoring)
at `docs/work-packages/20261228-ghcnh-imputation/raw/final` on macOS,
the national cache and DuckDB binary, original development masks, GDAL
with `gdallocationinfo` and the 2024 3DEP VRT. From the checkout root
run the following with an unused run name.

```sh
p=docs/work-packages/20261228-ghcnh-imputation
shasum -a 256 -c "$p/artifacts/epistat-implementation.sha256"
research/ghcn-rs/replay-regions.sh regional01
research/ghcn-rs/time-regions.zsh
```

Replay downloads missing Open-Meteo ERA5 responses into `raw/regions/era`
and reuses existing JSON. It verifies the normalized values, rebuilds the
masked gauge cache, checks or installs `final/inputs/regions.bin`, runs
sandboxed prediction and compares five reports under `raw/regions/regional01`.
Retain the original cache if an upstream response changes. Investigate
digest changes before assigning a new fixture identity. Use a new run
name after failure. The optional timing command uses the packed cache.

See [regional results](../../docs/work-packages/20261228-ghcnh-imputation/artifacts/regional-development.md)
for the three-year donor rules, timing, storm metrics and limitations.

## Conditional storms

Use the [annual rain gauge fixture](#annual-rain-gauges) and its release
build environment. No additional data acquisition is necessary. These
commands verify the deterministic estimates and all 32 draws against the
tracked manifests, hourly scores, event diagnostics and summaries.

```sh
set -e
shasum -a 256 -c "$p/artifacts/epistat-implementation.sha256"
trial=$(mktemp -d "$work/storm-run-XXXXXX")
"$r/replay-storm.sh" "$fx" "$trial/replay"
RAYON_NUM_THREADS=1 "$r/replay-storm.sh" "$fx" "$trial/single"
"$r/time-storm.zsh" "$fx" "$trial/timing" > "$trial/times.csv"
```

For model edits, run the isolated predictor on a fresh output directory
and score the frozen files separately. Use `scope=draws` for simulation.
The extra actions `blocks` and `thresholds` apply to `storm` only.

```sh
scope=storm
rain="$CARGO_TARGET_DIR/release/ghcn-rain"
"$r/predict-macos.sh" "$rain" "$fx" "$trial/$scope" "$scope"
"$rain" score "$fx" "$trial/$scope" "$scope" > "$trial/$scope.csv"
"$rain" events "$fx" "$trial/$scope" "$scope" > "$trial/$scope-events.csv"
```

[Measured results](../../docs/work-packages/20261228-ghcnh-imputation/artifacts/storm-results.md)
cover gap length, wet-hour accuracy, event timing, rainfall extremes
and the limits of individual weather realizations.

## Daily PRISM constraints

Use the [annual gauge fixture and build environment](#annual-rain-gauges)
including `fx`, `r`, `p` and `work`. Run at the repository root with
DuckDB 2.0.1 on PATH. Acquisition uses curl and jq. Four serial
[PRISM Explorer](https://prism.oregonstate.edu/explorer/bulk.php)
requests obtain precipitation at 41 CONUS sites. Existing Parquet sources
are reused. The stage command checks metadata and normalized dates,
locations, amounts and digests. It regenerates the frozen bridge under
the macOS sandbox, then installs or verifies the PRISM fixture.
A changed normalized series or forecast needs a new experiment identity.

```sh
set -e
shasum -a 256 -c "$p/artifacts/epistat-implementation.sha256"
"$r/stage-prism-window.sh" "$fx"
trial=$(mktemp -d "$work/prism-run-XXXXXX")
"$r/replay-prism-window.sh" "$fx" "$trial/replay"
RAYON_NUM_THREADS=1 "$r/replay-prism-window.sh" "$fx" "$trial/single"
```

For model edits, reuse the staged bridge and choose a fresh output name.
The first two commands after the binary assignment form the timed loop.
Use `audit`, `blocks` and `events` in place of `daily` for other diagnostics.

```sh
rain="$CARGO_TARGET_DIR/release/ghcn-rain"
"$r/predict-macos.sh" "$rain" "$fx" "$trial/change" prism
"$rain" score "$fx" "$trial/change" prism > "$trial/score.csv"
"$rain" daily "$fx" "$trial/change" prism > "$trial/daily.csv"
```

See the [paired results and exposure limitations](../../docs/work-packages/20261228-ghcnh-imputation/artifacts/prism-results.md).

## Local PRISM and ERA5 cache

From the repository root, use the masked fixture and locked release
environment. These commands work with the current development window.

```sh
set -e
r=research/ghcn-rs
p=docs/work-packages/20261228-ghcnh-imputation
fx="$PWD/$p/raw/final"
export PATH="$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national/bin:$PATH"
export CARGO_TARGET_DIR="$PWD/target/ghcn-rs" POLARS_MAX_THREADS=1
cargo build --release --locked --manifest-path "$r/Cargo.toml"
"$r/stage-weather.sh" "$fx"
"$r/verify-weather.sh" "$fx"
```

On a hit the stager verifies the files offline. On a miss it uses local
sources first and downloads any missing responses. Supply `era5`,
`era5-donors` or `prism` after the fixture path to stage only one product.
For an offline check without any acquisition, use `verify-weather.sh`
alone. It checks all 99 pairs in Rust, then independently streams all five
original projections through DuckDB and SHA-256. No weather CSV is saved.
For a pre-migration fixture, run the stager followed by
`"$r/verify-weather.sh" "$fx" --retire-fixture-csv` before verifying
the annual and PRISM stages. Only matching legacy weather tables are
removed. The station roster and experiment reports remain available.

Each station has a Parquet file and JSON sidecar in
`$fx/inputs/weather-v1/PRODUCT/`. The sidecar identifies the requested
coordinates, source, time convention, units, coverage and checksums.
Any missing part or mismatch stops the run. Rebuild in a fresh fixture
when inputs change. The cache contains external predictors only.

```sh
cd "$fx/inputs/weather-v1"
duckdb -no-agent :memory: "SELECT station,
  TIMESTAMP '1980-01-01' + utc_hour * INTERVAL 1 HOUR AS start_utc,
  temperature_2m_c, precipitation_mm
  FROM read_parquet('era5/USW00004136.parquet') ORDER BY utc_hour LIMIT 5"
duckdb -no-agent :memory: "SELECT station, prism_date, precipitation_mm
  FROM read_parquet('prism/USW00004136.parquet') ORDER BY prism_date LIMIT 5"
```

The original PRISM deliveries are also stored as typed Parquet plus JSON
under `raw/prism-window`. The older Spokane delivery is in
`docs/work-packages/20261226-ghcn/raw/prism/r302c899`. In the relevant
source directory, run the absolute path of `research/ghcn-rs/prism-source.sh`
with `verify 2019` (or `verify data` for Spokane). Use `export` instead
of `verify` to stream the original provider format to a legacy consumer.

See [migration evidence and timing](../../docs/work-packages/20261228-ghcnh-imputation/artifacts/weather-cache.md).

## Epistat precipitation evaluation

Use the same masked fixture and Parquet cache as [the PRISM study](#daily-prism-constraints).
From the repository root, with DuckDB 2.0.1 on PATH, replay the 41 covered
sites at one and ten workers. This is a native Rust dependency. No external
benchmark software or external prediction files are needed.

```sh
set -e
r=research/ghcn-rs
p=docs/work-packages/20261228-ghcnh-imputation
export CARGO_TARGET_DIR="$PWD/target/ghcn-rs"
shasum -a 256 -c "$p/artifacts/epistat-implementation.sha256"
cargo build --locked --release --manifest-path "$r/Cargo.toml" --bin ghcn-rain
fx="$PWD/$p/raw/final"
trial=$(mktemp -d "$PWD/$p/raw/epistat-XXXXXX")
"$r/replay-epistat.zsh" "$fx" "$trial/replay"
```

The [results](../../docs/work-packages/20261228-ghcnh-imputation/artifacts/epistat-results.md)
separate the three planned predictor sets from the follow-up without
adjacent target wet indicators. The script checks the forecast manifests,
hourly and event reports, gap groups and paired comparisons. Wall times
are machine dependent. Use the following commands for one fast iteration.

```sh
rain="$CARGO_TARGET_DIR/release/ghcn-rain"
scope=mice-prism-no-anchors
RAYON_NUM_THREADS=10 POLARS_MAX_THREADS=1 "$r/predict-macos.sh" "$rain" "$fx" "$trial/iteration" "$scope"
"$rain" score "$fx" "$trial/iteration" "$scope"
```

## Temperature extremes

Use the masked development export and the station ERA5 cache from the
[regional study](#regional-storm-diagnostics). The macOS replay requires
DuckDB 2.0.1, jq, GDAL 3.13, the NOAA station list, 2024 elevation mosaic
and a release build. From the repository root run

```sh
set -e
r=research/ghcn-rs
p=docs/work-packages/20261228-ghcnh-imputation
export CARGO_TARGET_DIR="$PWD/target/ghcn-rs"
export PATH="$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national/bin:$PATH"
fx="$PWD/$p/raw/final"
trial=$(mktemp -d "$PWD/$p/raw/temperature-XXXXXX")
shasum -a 256 -c "$p/artifacts/temperature-implementation.sha256"
"$r/stage-temperature.sh"
cargo build --locked --release --manifest-path "$r/Cargo.toml" --bin ghcn-temperature
tool="$CARGO_TARGET_DIR/release/ghcn-temperature"
"$r/replay-temperature.zsh" "$tool" "$fx" "$trial/replay"
```

Staging derives the masked graph, checks the fixed offsets and extracts
terrain at 346 locations. It requests any uncached donor ERA5 and PRISM
temperatures, validates and packs them into two Parquet tables with JSON
sidecars under `inputs/temperature-v1`. Transport files are discarded
after packing. The exact normalized files must match the frozen digests.
Upstream revisions or different Parquet writers can require a new snapshot.
Use the existing fixture for offline prediction and skip staging if installed.

Replay times one run at one worker and three at ten, checks identical
forecast bytes, verifies the manifests, reconstructs the case audit and
compares every score and paired summary with the published results.
For a single iteration use a fresh output directory per arm.

```sh
export POLARS_MAX_THREADS=1 RAYON_NUM_THREADS=10
"$r/predict-macos.sh" "$tool" "$fx" "$trial/iteration" T8
"$tool" score "$fx" "$trial/iteration" T8 > "$trial/iteration.csv"
```

See the [temperature results](../../docs/work-packages/20261228-ghcnh-imputation/artifacts/temperature-results.md)
for coverage, timing, the distinction between sampled and instrument
extremes and the limits of using gridded data on station holdouts.

## Temperature hybrid

With the [temperature extremes](#temperature-extremes) fixture installed
and `ghcn-temperature` rebuilt, run the following from the repository root
using the same DuckDB and shell settings.

```sh
shasum -a 256 -c "$p/artifacts/temperature-hybrid-implementation.sha256"
run=$(mktemp -d "$PWD/$p/raw/hybrid-XXXXXX")
"$r/replay-hybrid.zsh" "$tool" "$fx" "$run/replay"
```

The [hybrid experiment](../../docs/work-packages/20261228-ghcnh-imputation/artifacts/temperature-hybrid-results.md)
replays T6–T9 alongside T10–T14. It checks forecast files for byte parity
across worker counts, compares the original control manifests and rebuilds
the diagnostic scores and equal-station summaries. For one iteration use

```sh
RAYON_NUM_THREADS=10 POLARS_MAX_THREADS=1 "$r/predict-macos.sh" "$tool" "$fx" "$run/half" T14
"$tool" diagnose "$fx" "$run/half" T14 > "$run/half.csv"
```

## Temperature station validation

[Results](../../docs/work-packages/20261228-temperature-validation/results.md)
and [pre-score design](../../docs/work-packages/20261228-temperature-validation/package.md)
apply only to the frozen methods and selected 64 test station windows.
These cases are consumed. Do not use them for model selection, parameter
fitting across targets or confirmation of subsequent changes.

On macOS with the same national mask directories, DEM, jq and DuckDB
2.0.1, run from the repository root. Use a fresh sibling of the fixture
for prediction. The sandbox rejects outputs nested under the fixture.

```sh
set -eu
r=research/ghcn-rs
v=$r/validation
p=docs/work-packages/20261228-temperature-validation
a=$p/artifacts
export PATH="$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national/bin:$PATH"
export CARGO_TARGET_DIR="$PWD/target/ghcn-rs"
mkdir -p "$p/raw"
run=$(mktemp -d "$PWD/$p/raw/replay-XXXXXX")
tool="$CARGO_TARGET_DIR/release/ghcn-temperature"
shasum -a 256 -c "$a/implementation.sha256"
cargo build --manifest-path "$r/Cargo.toml" --release --locked --bin ghcn-temperature
fx="$PWD/$p/raw/fixture"
# For a fresh cache use fx="$run/fixture" and run "$v/stage.sh" "$fx".
(cd "$fx/inputs" && shasum -a 256 -c "$OLDPWD/$a/cache.sha256")
"$v/predict.zsh" "$tool" "$fx" "$run/predictions"
cmp "$run/predictions/forecasts.sha256" "$a/forecasts.sha256"
cmp "$run/predictions/audit.csv" "$a/audit.csv"
```

Staging checks the station split, clock, visible counts and expected
keys before collecting external fields. The normal API path may need
more than one quota window. Resume with the same arguments and retain
completed groups. The original acquisition used the bulk source described
in the results for three groups. The installed normalized cache works
offline. A provider revision or a different Parquet writer can change
a digest. Do not silently accept revised files.

To reproduce the **published aggregates** without accessing any answers,
run the following with the same shell variables.

```sh
cp "$a/audit.csv" "$a/scores.csv" "$run/"
sql="$PWD/$v/paired.sql"
(cd "$run" && duckdb -no-agent -batch -bail :memory: < "$sql")
cmp "$run/summary.csv" "$a/summary.csv"
```

Only the scoring step of this separate validation package uses the
projected answers. The invocation at the blind lock was
`"$v/score.sh" "$tool" "$fx" "$run/predictions" "$run/results"`.
It checks the source and forecast locks and the blind audit before
opening the selected station files. Keep private inputs and results
under ignored local storage. The original development commands have no
access to this package's answers during prediction.

## Joint humidity and dew point

See the [plan](../../docs/work-packages/20261228-humidity/package.md) and
[results](../../docs/work-packages/20261228-humidity/results.md). From
the repository root on macOS, use Rust 1.95.0, DuckDB CLI 2.0.1, jq,
Bash and zsh. The original sealed stage is under ignored local storage.
The following replay reads it offline and requires a new output directory.

```sh
r=research/ghcn-rs
p=docs/work-packages/20261228-humidity
s="$PWD/$p/raw"
export CARGO_TARGET_DIR="$PWD/target/ghcn-rs"
export PATH="$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national/bin:$PATH"
shasum -a 256 -c "$p/artifacts/implementation.sha256"
cargo build --release --locked --manifest-path "$r/Cargo.toml" --bin ghcn-humidity
tool="$CARGO_TARGET_DIR/release/ghcn-humidity"
mkdir -p "$s"
run=$(mktemp -d "$s/replay-XXXXXX")
"$r/humidity/replay.sh" "$tool" "$s/rebuilt" "$run/predictions"
```

To recreate the stage, first build the national development mask
`1397b0e217b4e086`, the development weather and donor caches and the
[temperature hybrid](#temperature-hybrid) forecasts. Point `air` at the
directory containing T13 and T14. The paths below are the original
local paths. Use a fresh directory for each rebuild.

```sh
base="$PWD/docs/work-packages/20261228-ghcnh-imputation/raw"
air="$base/hybrid/first/10-1"
stage=$(mktemp -d "$s/stage-XXXXXX")
if test -f "$s/transport/year_2019.bin"
then
  mkdir "$stage/transport"
  cp "$s"/transport/year_*.bin "$s/transport/chunk_904.bin" "$stage/transport/"
fi
"$r/humidity/stage.sh" "$stage" "$base/final" "$air"
"$r/humidity/replay.sh" "$tool" "$stage" "$stage/predictions"
```

Staging checks the development support and keys before downloading PRISM
AN91d daily mean dew point. It reuses local bulk ERA5 strips when present.
The alternative Open-Meteo archive API path requests the same nearest
cells with elevation correction disabled. Quota prevented a full test of
that path. Input and truth hashes must match even after a fresh download.
A changed upstream snapshot or Parquet encoding can prevent an exact
replay. Keep the sealed Parquet cache and JSON sidecars. The staging script
deletes temporary weather responses only after verifying the result.

For the recorded run an external transport utility
(`@openmeteo/file-reader` 0.0.21, GPL-2.0-only, neither linked nor
distributed here) extracted point strips from
`https://openmeteo.s3.amazonaws.com/data/copernicus_era5/dew_point_2m/`.
Read `year_2019.om`, `year_2020.om`, `year_2021.om` and `chunk_904.om` as
721 × 1440 × hours arrays. In the sorted `transport/points` order generated
by staging, use zero-based row round(4 × (latitude + 90)), column
round(4 × (longitude + 180)). Store one complete time series per point
as little-endian float32 in each corresponding .bin file, no header.
The Rust normalizer uses hours [216,224) of the 504-hour chunk for the
first eight hours of 2022. The same extraction on air temperature matched
all 999,552 values in 38 cached target series at 0.1 °C precision.
The [transport hashes](../../docs/work-packages/20261228-humidity/artifacts/transport.sha256)
identify the original extracts before normalization.

Prediction runs in the macOS sandbox. Only C can read the conditional
temperature projection. Both masks use three ten-worker runs and one
single-worker run, with one Polars thread per process. The driver compares
all outputs, checks frozen forecast hashes and runs the scorer separately.
It verifies the final scores and summaries and reproduces the H0–H8 score
digest by excluding H9. The original timing and forecast receipts under
`artifacts/initial/` are historical records.

## H10 validation

The [frozen plan](../../docs/work-packages/20261228-humidity-validation/package.md)
and [results](../../docs/work-packages/20261228-humidity-validation/results.md)
cover both PRISM arms. This is a research replay on the previously scored
windows. Use the macOS environment described under [joint humidity](#joint-humidity-and-dew-point),
GDAL, the 2024 3DEP mosaic and the original national station archive and
mask. Start at the repository root with the preserved local cache.

```sh
r=research/ghcn-rs/humidity-validation
p=docs/work-packages/20261228-humidity-validation
s="$PWD/$p/raw"
export CARGO_TARGET_DIR="$PWD/target/ghcn-rs"
export PATH="$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national/bin:$PATH"
shasum -a256 -c "$p/artifacts/implementation.sha256"
work=$(mktemp -d "$s/replay-XXXXXX")
"$r/stage.sh" "$work/stage" "$s"
"$r/build.sh" "$work/build"
"$r/predict.zsh" "$work/build" "$work/stage" "$work/run"
"$r/score.sh" "$work/stage" "$work/run" "$work/results" locked
for f in routes answers scores summary
do
    cmp "$work/results/$f.csv" "$p/artifacts/$f.csv" || exit 1
done
```

The build makes a private copy of the Rust research crate, binds its
calendar, roster and input readers to this fixture and verifies the
generated source hashes. That preserves the original development and
temperature locks. Air runs first, followed by H6, H9 and H10 together.
HV14 uses normal coverage and HV13 withholds PRISM entirely. Scoring
checks the forecast files, pins the selected station and variable keys
and runs separately in DuckDB. Use `synthetic` in place of `locked` to
exercise the analysis with constant answers in a fresh output directory.
The committed answers.csv contains only a digest.

To restage weather from the original bulk strips, create a fresh stage
directory, copy the ignored `transport` subdirectories containing points
and .bin files there and pass only that stage path to stage.sh. It will
request daily Tmin, Tmax and mean dew point from the PRISM Climate Group,
Oregon State University, AN91d 800 m, without interpolation. Weather
downloads can change. The normalized Parquet and JSON hashes must match.
The saved cache is the offline replay source.

To regenerate bulk strips, use select.sh with a fresh absolute directory.
Use the same external Open-Meteo file reader and coordinate indexing as
the [development extraction](#joint-humidity-and-dew-point). For each of
`temperature_2m`, `dew_point_2m` and `precipitation`, extract Copernicus
ERA5 files from `https://openmeteo.s3.amazonaws.com/data/copernicus_era5/<field>/year_<year>.om`
for 2015 through 2018. Under `transport/<field>/` save points and
`year_<year>.bin`. Use locations for the two temperatures and targets for
precipitation, preserving their order. Each array contains all hourly
values per point as little-endian float32. Rust selects [08Z,08Z) for
instantaneous temperature and dew point. Rain ending one hour later uses
[09Z,09Z). This alignment matched 43,750 hourly precipitation values from
five prior cached station series. The [transport receipt](../../docs/work-packages/20261228-humidity-validation/artifacts/transport.sha256)
includes the original PRISM responses before disposal. The time zones
came from geo-tz 8.1.11 coordinate lookup. Stage checks the pinned
standard offsets against January zone rules for 2015 through 2018.

## H11 validation

H11 keeps H9 on continental U.S. stations through a full PRISM outage
and H6 in Alaska and Hawaii. The [design and forecast lock](../../docs/work-packages/20261228-h11/package.md)
uses a separate 2011–2013 window. The replay uses the macOS requirements
from [H10 validation](#h10-validation) and the national mask, terrain,
and ignored weather cache. Run from the repository root.

```sh
set -eu
r=research/ghcn-rs/h11
p=docs/work-packages/20261228-h11
s="$PWD/$p/raw"
a="$PWD/$p/artifacts"
export CARGO_TARGET_DIR="$PWD/target/ghcn-rs"
export PATH="$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national/bin:$PATH"
shasum -a256 -c "$a/implementation.sha256"
w=$(mktemp -d "$s/replay-XXXXXX")
q="$w/protocol"
"$r/bind.sh" "$q"
(cd "$q" && shasum -a256 -c "$a/protocol.sha256")
"$q/stage.sh" "$w/stage" "$s"
"$r/check-score.sh" "$w/stage" "$w/check"
"$q/build.sh" "$w/build"
"$q/predict.zsh" "$w/build" "$w/stage" "$w/run"
"$q/score.sh" "$w/stage" "$w/run" "$w/results" locked
for f in routes answers scores summary
do
    cmp "$w/results/$f.csv" "$a/$f.csv"
done
```

The launcher binds the H10 scripts to the new calendar, roster, and
four-method Rust writer. It regenerates the new and returning groups
from prior public site lists. The build checks generated Rust source
digests before compilation. The offline stage reproduces the selected
weather channels from masked observations and reuses the pinned ERA5 and
PRISM caches. To rebuild those caches, follow the H10 bulk instructions
with the H11 launcher, locations and targets, using 2011 through 2014
inclusive for the source strips. Use stage.sh with only the fresh stage
path after populating transport. This requests PRISM again. Published
weather snapshots can change. The run requires identical normalized
Parquet and JSON hashes.

The synthetic check injects a known one-point contrast without reading
answers. The separate locked scorer verifies prediction hashes, routing,
bounds, and preservation of visible reports before projecting the
selected humidity channels. Only an answer digest goes into answers.csv.
In summary.csv the delta is H11 minus the method numbered in control.
The combined groups natural and grid_off use each outside station once.
The two continental comparisons reuse the same masks and truth.

## H12 validation

[H12](../../docs/work-packages/20261228-h12/package.md) selects the
humidity estimator from grid availability and the duration of a gap
in the masked station moisture observations. Use the H11 validation
environment, national masks, 3DEP terrain and cache. Run at repository
root on macOS. This replays the original scored keys.

```sh
set -eu
r=research/ghcn-rs/h12
p=docs/work-packages/20261228-h12
s="$PWD/$p/raw"
a="$PWD/$p/artifacts"
n="$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national"
export CARGO_TARGET_DIR="$PWD/target/ghcn-rs"
export PATH="$n/bin:$PATH"
shasum -a256 -c "$a/implementation.sha256"
w=$(mktemp -d "$s/replay-XXXXXX")
q="$w/protocol"
"$r/bind.sh" "$q"
(cd "$q" && shasum -a256 -c "$a/protocol.sha256")
"$q/stage.sh" "$w/stage" "$s"
sed "s|@A@|$a|g;s|@N@|$n|g" "$r/natural.sql" > "$w/natural.sql"
(cd "$w" && duckdb -no-agent -batch -bail :memory: < natural.sql)
cmp "$w/natural.csv" "$a/natural.csv"
"$r/check-score.sh" "$w/stage" "$w/check"
"$q/build.sh" "$w/build"
"$q/predict.zsh" "$w/build" "$w/stage" "$w/run"
"$q/score.sh" "$w/stage" "$w/run" "$w/results" locked
for f in routes answers scores summary duration
do
    cmp "$w/results/$f.csv" "$a/$f.csv"
done
```

The bound trial uses the same bulk weather procedure as H10 with
2007–2010 annual ERA5 strips and the H12 locations and targets.
Run the generated select.sh in a fresh staging directory before
extracting strips. To refresh PRISM and normalize those extracts,
supply only the absolute stage path to stage.sh. Normalized weather
hashes must match. Source revisions may require the saved offline cache.
The synthetic check exercises the scorer with known short-gap errors.
The independent SQL routing audit derives bracketing times from masked
station channels. No test width or forecast error enters prediction.
The [duration report](../../docs/work-packages/20261228-h12/results.md)
distinguishes gap length, distance to an anchor and artificial mask size.

## H13 validation

[H13](../../docs/work-packages/20261228-h13/package.md) blends resolved
dew-point estimates near visible moisture reports when PRISM is absent.
Use the [H10 environment](#h10-validation) on macOS and the H13 cache.
Run from the repository root. This reproduces a scored experiment.

```sh
set -eu
r=research/ghcn-rs/h13
p=docs/work-packages/20261228-h13
s="$PWD/$p/raw"
a="$PWD/$p/artifacts"
n="$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national"
export CARGO_TARGET_DIR="$PWD/target/ghcn-rs"
export PATH="$n/bin:$PATH"
shasum -a256 -c "$a/implementation.sha256"
w=$(mktemp -d "$s/replay-XXXXXX")
q="$w/protocol"
"$r/bind.sh" "$q"
(cd "$q" && shasum -a256 -c "$a/protocol.sha256")
"$q/stage.sh" "$w/stage" "$s"
"$r/check-score.sh" "$w/stage" "$w/check"
"$q/build.sh" "$w/build"
"$q/predict.zsh" "$w/build" "$w/stage" "$w/run"
"$q/score.sh" "$w/stage" "$w/run" "$w/mock" synthetic
"$q/score.sh" "$w/stage" "$w/run" "$w/results" locked
report="$PWD/$r/report.sql"
(cd "$w/results" && duckdb -no-agent -batch -bail :memory: < "$report")
cmp "$w/results/continuity-report.csv" "$a/continuity.csv"
for f in routes answers scores summary duration changes
do
    cmp "$w/results/$f.csv" "$a/$f.csv"
done
```

For new downloads follow the H10 bulk procedure using H13 select.sh
and 2003–2006 annual strips (2004 has 8,784 hours). Use stage.sh
with only the fresh absolute stage directory after saving the three
transport directories. Revisions to weather products may require the
saved offline cache to match the pinned hashes. Normalized series
stay in ignored Parquet with JSON sidecars. The synthetic checks use
constant answers. The locked projection reads only the selected RH
and dew-point keys. See the [results](../../docs/work-packages/20261228-h13/results.md)
for the split between new and returning stations and the interpretation
of the step errors.

The post-lock `report.sql` computes descriptive wins and ties at the
published station precision. It corrects four control rows affected by
floating-point summation order. The locked scorer and all MAEs remain
unchanged.

## Partial PRISM outage validation

[Design and masks](../../docs/work-packages/20261228-prism-outages/package.md)
and [results](../../docs/work-packages/20261228-prism-outages/results.md).
Use the H10 environment on macOS, national masks, 2024 terrain and
the ignored outage cache. This repeats a scored experiment.

```sh
set -eu
r=research/ghcn-rs/prism-outages
p=docs/work-packages/20261228-prism-outages
s="$PWD/$p/raw"
a="$PWD/$p/artifacts"
n="$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national"
export CARGO_TARGET_DIR="$PWD/target/ghcn-rs"
export PATH="$n/bin:$PATH"
shasum -a256 -c "$a/implementation.sha256"
w=$(mktemp -d "$s/replay-XXXXXX")
q="$w/protocol"
"$r/bind.sh" "$q"
(cd "$q" && shasum -a256 -c "$a/protocol.sha256")
"$q/stage.sh" "$w/stage" "$s"
"$q/build.sh" "$w/build"
"$q/predict.zsh" "$w/build" "$w/stage" "$w/run"
"$q/score.sh" "$w/stage" "$w/run" "$w/mock" synthetic
"$q/score.sh" "$w/stage" "$w/run" "$w/results" locked
for f in routes answers scores summary primary
do
    cmp "$w/results/$f.csv" "$a/$f.csv"
done
```

To rebuild the weather cache, run the generated select.sh on a fresh
absolute stage path. Follow the [H10 transport procedure](#h10-validation)
with 1999 through 2002 annual strips including leap year 2000. Pass
only the stage path to stage.sh after saving the three transport
directories. It acquires PRISM and generates separate complete and
masked Parquet inputs. Upstream revisions may require the original
local cache for a hash match.

V15 and HV15 identify the partial validation inputs. V15 calls T14
on days with both labels available and restores T13 elsewhere.
HV15 scores H13 and H11 with this air estimate. The switch
comparisons use the same station-hour pairs across all arms.

After replay, reproduce the separate post-score disagreement table
using the same paths. The diagnostic uses forecast values and keys.

```sh
mkdir "$w/diagnostic"
diag="$PWD/$r/disagreement.sql"
(cd "$w/diagnostic" && cat "$w/results/blind.sql" "$diag" | duckdb -no-agent -batch -bail :memory:)
cmp "$w/diagnostic/disagreement.csv" "$a/disagreement.csv"
```

## Six-hour temperature taper validation

Use the [H10 environment](#h10-validation), the national station masks,
2024 terrain and the taper weather cache. The [plan](../../docs/work-packages/20261228-air-taper/package.md)
and [report](../../docs/work-packages/20261228-air-taper/results.md)
describe a scored experiment. Run from the repository root on macOS.

```sh
set -eu
r=research/ghcn-rs/air-taper
p=docs/work-packages/20261228-air-taper
s="$PWD/$p/raw"
a="$PWD/$p/artifacts"
n="$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national"
export CARGO_TARGET_DIR="$PWD/target/ghcn-rs"
export PATH="$n/bin:$PATH"
shasum -a256 -c "$a/implementation.sha256"
w=$(mktemp -d "$s/replay-XXXXXX")
q="$w/protocol"
"$r/bind.sh" "$q"
(cd "$q" && shasum -a256 -c "$a/protocol.sha256")
"$q/stage.sh" "$w/stage" "$s"
"$q/build.sh" "$w/build"
sed 's/^for job in 10-1 10-2 10-3 1-1;do$/for job in 10-1;do/' "$q/predict.zsh" > "$w/quick.zsh"
zsh "$w/quick.zsh" "$w/build" "$w/stage" "$w/run"
"$q/score.sh" "$w/stage" "$w/run" "$w/mock" synthetic
"$q/score.sh" "$w/stage" "$w/run" "$w/results" locked
for f in routes taper answers scores summary primary
do
    cmp "$w/results/$f.csv" "$a/$f.csv"
done
```

The fast replay runs all five forecasts once at ten workers. To repeat
the timing series and single-worker parity checks, use the original
`"$q/predict.zsh"` in place of `zsh "$w/quick.zsh"`. Both paths verify
the same forecast hashes. The air decoder checks the sparse Rust
temperature outputs before the humidity resolver. The scoring run
checks the resolved daily extrema independently.

For a fresh cache follow the [partial outage procedure](#partial-prism-outage-validation)
using this package's generated select.sh and stage.sh with 1995–1998
annual strips. Include 8,784 hours in 1996. Upstream product changes
may require the original local cache for exact replay.

For the descriptive post-score table, use the same verified replay
directory. This step also verifies the answer digest and station rows.

```sh
diag="$PWD/$r/diagnostic.sql"
mkdir "$w/diagnostic"
(
  cd "$w/diagnostic"
  ../results/air_keys "$w/run/10-1" "$a/sites.csv" > air.ndjson
  cat ../results/blind.sql ../results/project.sql "$q/score.sql" "$diag" | duckdb -no-agent -batch -bail -csv :memory:
  rm air.ndjson
  for f in routes taper answers scores summary primary guard
  do
      cmp "$f.csv" "$a/$f.csv"
  done
)
```

## Daily thermal comparison

The [thermal benchmark](../../docs/work-packages/20261228-thermo-comparison/package.md)
uses 18 original development stations, masked local-day fields, and
frozen Rust D forecasts. From the repository root on macOS, with the
national DuckDB binary on PATH, verify the closed receipt checks and
rebuild the native scores and masked input hashes offline.

```sh
export PATH="$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national/bin:$PATH"
node research/ghcn-rs/thermo-comparison/test.mjs
research/ghcn-rs/thermo-comparison/replay.sh
```

The offline weather cache lives under the ignored work package
`raw/bulk` directory. For rebuilding it use the H10 nearest-point
bulk ERA5 procedure in humidity site order. Save points and the
shortwave_radiation, wind_u_component_10m, wind_v_component_10m and
precipitation strips in matching field directories. Use year_2019,
year_2020, year_2021 and chunk_904 for the extra UTC hours. Compile
`weather.rs` with Rust 2024 and run from the bulk directory, sending
its stdout to weather.ndjson. The stage script takes that absolute
directory and verifies the existing station and forecast digests.
The replay restores these strips from the normalized Parquet file
for just the 18 paired sites. Temporary daily files are private,
short-lived inputs to the external software.

Only fresh isolated agents may run the external comparisons. Follow
the [dispatch rules](../../docs/work-packages/20261228-ghcnh-imputation/benchmark-dispatch.md).
The coordinator binds a single-use local socket to a sealed invocation,
verifies hashes, runs separate station sandboxes and releases only
validated aggregates. Invocation files and private outputs are disposable.

For the authorizing user, `provision-license.sh` installs a benchmark-only
launcher in the disposable 2.1.1 runtime. The launcher passes `-la y`
automatically on the basis of the local approval marker at
`~/.config/cligen-rs/weppcliff-benchmark-2.1.1`. Removing that marker
revokes automatic provisioning. The project does not distribute a
user's approval or change upstream software. Contributor agreements
are outside the scope of the authorization.

## Solar development experiment

From the repository root on macOS, run
`bash research/ghcn-rs/solar/replay.sh`. It verifies the staged cache,
runs the six candidates with ten and one workers in separate sandboxes,
verifies each forecast digest and reproduces the [scores](../../docs/work-packages/20261228-solar/results.md).
Requires the existing DuckDB CLI in the national work directory.

For a fresh stage, leave the fixture directory absent. Reuse the original
national development masks and obtain the NOAA and grid inputs as follows.

```sh
p=docs/work-packages/20261228-solar
raw="$PWD/$p/raw"
mkdir -p "$raw/era"
bash research/ghcn-rs/solar/fetch.sh "$raw"
awk -F, 'NR==FNR{split($1,s," ");a[s[1]];next}$1 in a{print $1,$2,$3}' \
  research/ghcn-rs/solar/stations docs/work-packages/20261228-humidity/artifacts/sites.csv > "$raw/era/points"
```

Use the [external point extraction procedure](#joint-humidity-and-dew-point)
on Copernicus ERA5 via Open-Meteo. In the new `era` directory run the
standalone point reader with the field set to `shortwave_radiation`.
The input URLs are
`https://openmeteo.s3.amazonaws.com/data/copernicus_era5/shortwave_radiation/<strip>.om`.
Extract every hour at the nearest 0.25° cell in points order, no
elevation adjustment. Write each strip as row-major little-endian
float32 in `<strip>.bin`. The shapes for year_2019, year_2020, year_2021
and chunk_904 are 29 × (8760, 8784, 8760, 504) respectively. The
standalone transport used @openmeteo/file-reader 0.0.21, outside the
Rust implementation. Replay checks [transport hashes](../../docs/work-packages/20261228-solar/artifacts/source.sha256)
before converting. Upstream data revisions require a new fixture.
Raw downloads, caches and forecasts stay in ignored storage.

## Independent S2 solar validation

From the repository root on macOS with the validation fixture available,
run `bash research/ghcn-rs/solar-validation/replay.sh`. The script builds
the locked release binary, runs isolated inference with ten and one
workers and verifies all forecast hashes before scoring. Use
`--restage` to verify the cohort and rebuild the fixture separately
from the cached sources. See the [validation report](../../docs/work-packages/20261228-solar-validation/results.md).

For a new download use the existing national masks, station catalog
and CLI described above. The original station lists must be available.

```sh
v=research/ghcn-rs/solar-validation
raw="$PWD/docs/work-packages/20261228-solar-validation/raw"
bash "$v/select.sh"
cmp "$v/targets" "$raw/targets"
bash "$v/fetch.sh" "$raw"
mkdir -p "$raw/era"
awk '{print $1,$4,$5}' "$v/targets" > "$raw/era/points"
```

Repeat the [solar grid extraction](#solar-development-experiment) in
that era directory with the 94 new points and annual strips year_2015,
year_2016, year_2017 and year_2018 (8760, 8784, 8760, 8760 hours).
The first interval starts 2015-01-01 08Z. The first source value ends
at 09Z. Include hours 0 through 8 of 2018 to cover the final intervals.
Run replay after extraction. The source manifests are pinned to the
original snapshot. Revisions require a new validation identifier.

## Daily solar comparison

The [solar comparison](../../docs/work-packages/20261228-solar-comparison/package.md)
uses only the development channels. Run `bash research/ghcn-rs/solar-comparison/replay.sh`
on macOS to reproduce the native daily predictions, exact scoring keys
and synthetic handoff checks. Run `zsh research/ghcn-rs/solar-comparison/time.zsh`
after staging to time the 27-site hourly-to-daily batch. Append `other`
for the seven-site diagnostic. The private
timing build skips S3–S5, writes S2 daily energy in Parquet and checks
all 1,008 estimates against the frozen forecasts. Neither command
launches external software for imputation.

The offline replay uses weather.parquet and its JSON sidecar in the
comparison package's ignored raw/data directory. To reconstruct the
weather cache use the [solar point list](#solar-development-experiment)
and 2019–2021 grid procedure for temperature_2m, dew_point_2m,
wind_u_component_10m, wind_v_component_10m and precipitation, in separate
field directories under raw. Verify artifacts/transport.sha256 from raw.
Compile weather.rs with Rust 2024, run from raw and redirect stdout to
weather.ndjson. Use DuckDB to save the cache.

```sql
COPY (FROM read_json_auto('weather.ndjson') ORDER BY station,field)
TO 'data/weather.parquet' (FORMAT PARQUET, COMPRESSION ZSTD);
```

Only fresh agents can run the external methods under the
[dispatch protocol](../../docs/work-packages/20261228-ghcnh-imputation/benchmark-dispatch.md).
The trusted gate derives its station and metric checks from the
thermal harness. The sealed commands, individual outputs, and
temporary station inputs are disposable.

## Whole-station solar forcing

Use [F4](../../docs/work-packages/20261228-solar-forcing/results.md)
when a supported station has ERA5 shortwave and no measured radiation
channel. Keep S2 for interior gaps at instrumented sites. These are
research tools on the feat/ghcn branch. No climate v2 output defaults
change.

Run from the checkout root on macOS. The standard offline replay uses
the existing national DuckDB CLI, prior solar validation **inputs**,
thermal weather cache and ignored forcing source directory.

```sh
v=research/ghcn-rs/solar-forcing
bash "$v/replay.sh"
zsh "$v/time.zsh"
```

The private package path is
`docs/work-packages/20261228-solar-forcing/raw`. The initial replay
writes there. A repeat builds a fresh subdirectory to avoid overwrites.
The protocol lock refers to the experiment at 2b4614c, before adding
variable-length transfer. Replay verifies equality of the frozen
development and confirmation forecasts in the extended build.

To restage the original inputs, run `bash "$v/select.sh"`, compare
raw/stations with the tracked stations file, then run
`bash "$v/fetch.sh" "$PWD/docs/work-packages/20261228-solar-forcing/raw"`.
Repeat the [external ERA5 extraction](#solar-development-experiment)
with this package's raw/era/points. Use 142 rows in station order,
with year_2019, year_2020, year_2021 and chunk_904. Replay checks
the [source file hashes](../../docs/work-packages/20261228-solar-forcing/artifacts/source.sha256)
before packing. The earlier historical observations come only from
the pinned 2015–2017 [solar validation](#independent-s2-solar-validation)
masked files. The 18 additional demonstration sites use the existing
[thermal weather cache](#daily-thermal-comparison).

### Use the holdouts

The private archive.duckdb contains sites (coordinates, inclusion and
fold), records (hourly ERA5 and accepted USCRN truth), history (earlier
masked inputs) and operational (ERA5 for the 18 additional sites).
Keep this database out of prediction sandboxes. Inspect eligible targets
with the following query.

```sql
SELECT fold,count(*) AS stations,sum(accepted) AS hours_with_truth
FROM sites WHERE status='included' GROUP BY fold ORDER BY fold;
```

For each fold the only predictor files are folds/FOLD/inputs/targets.parquet
and donors.parquet. Every target has a full ERA5 series and zero target
observations. The confirmation IDs are excluded from all training files.
The outputs/apply folder contains the 34 unmeasured examples with JSON
sidecars. Transfer inputs are under transfer/apply/inputs.

### Run F4 on another station

Build the release binary with the replay above. Supply the exact
[bounded target schema](../../docs/specifications/SPEC-GHCNH-IMPUTATION.md#transfer-to-an-uninstrumented-site)
and a copy of the earlier donors.parquet in a new fixture's inputs/
directory. Use only stations outside the donor roster, and split
disjoint station histories into supported intervals. Supply ERA5 as
a contiguous, ordered list of interval means, in W/m². Use a fresh
destination outside the fixture. From the checkout root, with
FIXTURE and DESTINATION set to those paths, run

```sh
POLARS_MAX_THREADS=1 RAYON_NUM_THREADS=10 research/ghcn-rs/predict-macos.sh \
  target/ghcn-rs/release/ghcn-solar-forcing "$FIXTURE" "$DESTINATION" transfer
```

The thermal example spans 2019–2021. Transfer can read other supported
spans inside 1980–2025. The older data and short windows have not been
validated. Never infer new station endpoints from a grid.
