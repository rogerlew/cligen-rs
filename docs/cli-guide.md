# cligen Command-Line Guide

This is the human-facing guide to the `cligen` executable. Normative details
remain in the linked specifications, but ordinary use should not require
reading the specification set.

## Install and inspect

```console
cargo install --path crates/cligen
cligen --help
cligen stations list
```

`cligen` never downloads data during validation or generation. Station and
PRISM data are acquired only by explicit `sync` commands and are verified
against embedded sizes and SHA-256 hashes before publication to the local
cache.

## Run from a runspec

Create `inp.yaml`:

```yaml
cligen_runspec: 1
station:
  par: id106388.par
mode: continuous
simulation:
  begin_year: 1
  years: 30
  interpolation: none
rng:
  burn: 0
generation_profile: faithful_5_32_3
qc_filter: faithful
output:
  cli: climate.cli
  overwrite: false
  quality: true
```

Then validate and run:

```console
cligen validate inp.yaml
cligen run inp.yaml
```

Relative paths resolve from the runspec's directory. Existing destinations
fail closed unless `overwrite: true` is explicit. Successful generation emits
the `.cli`, provenance JSON, and—by default—a quality-report JSON companion.

## Generate continuous climate with relative humidity

Use a development build with [capabilities v3](specifications/capabilities-v3.schema.json)
or [v4](specifications/capabilities-v4.schema.json).
From the repository root, run the New Meadows example in a fresh directory.

```sh
d=docs/work-packages/20261224-a4a-stochastic-parquet/artifacts
out=$(mktemp -d)
cp fixtures/new-meadows-id/id106388.par "$out/station.par"
cp "$d/continuous.yaml" "$out/inp.yaml"
cargo run --release --bin cligen -- validate "$out/inp.yaml"
cargo run --release --bin cligen -- run "$out/inp.yaml"
```

The [original-stream example](work-packages/20261224-a4a-stochastic-parquet/artifacts/continuous.yaml)
selects `stochastic_parquet_v1`. For a ten-stream burn use the
[K10 example](work-packages/20261224-a4a-stochastic-parquet/artifacts/k10.yaml)
in a fresh directory. Both require `output.cli` and `output.parquet`.
The default profile continues to write climate v1 when Parquet is requested.

Read `weather.cli.parquet` alone for daily forcing. The two RH endpoints
assume constant vapor pressure from generated dew point. All days have
`source_observed=false`. Inspect `diagnostics.saturated_at_tmin` in
`weather.cli.provenance.json` for the number of days when RHmax would
exceed 100%. At New Meadows this occurs on 9,784 of 11,322 days in
the original-stream example. See the [continuous contract](specifications/SPEC-STOCHASTIC-PARQUET.md).

## Run a mapped observed series

Start with a complete Gregorian series for one site and an explicit donor
station. This offline example runs from the repository root with synthetic
weather and a test donor.

```sh
a=docs/work-packages/20261223-a3-observed-parquet/artifacts
out=$(mktemp -d)
cp fixtures/mt-wilson-ca/ca046006.par "$out/station.par"
cp "$a/inputs/site.prn.parquet" "$out/"
cp "$a/site.yaml" "$out/inp.yaml"
cargo run --bin cligen -- validate "$out/inp.yaml"
cargo run --bin cligen -- run "$out/inp.yaml"
```

For your own series, edit the [example YAML](work-packages/20261223-a3-observed-parquet/artifacts/site.yaml).
Keep `mode: observed`, select `generation_profile: observed_parquet_v1`
and replace the legacy `observed.prn` block with the complete mapping.
Set `observed.parquet` to a single literal file. Bind exact column
names and declare conversions in YAML. The [flow guide](observed-weather-flow.md)
covers RH, daily TD, daily VP and VPD choices. Explicit years must agree
with the file. Omit years to use the whole span. Join any supplemental
wind before writing the input or omit both wind roles for generated wind.
Every date needs complete forcing, even when a Boolean observation mask
marks it as padded.

Keep both output paths. Use `site.cli.parquet` for full precision,
humidity pairs, source masks and the standalone header. The 13-column
`site.cli` retains a single daily dew point. A 0.02 mm storm can appear
as 0.0 mm there. The text provenance and default quality sidecars use
provenance 2 and quality envelope 3 respectively. Match the run ID before
reusing a sidecar. Disabling quality leaves any prior report untouched.

The profile leaves legacy PRN selection, v1 files, stochastic PRISM and
the default generator unchanged. Downstream integration remains deferred.
See [publication recovery](specifications/SPEC-OBSERVED-PARQUET.md#publication-and-recovery)
before retrying after a crash.

## Add hourly air to observed weather

Use a development build that returns [probe 4](specifications/capabilities-v4.schema.json)
from `cligen capabilities --json`. Start with [inp.yaml](work-packages/20261225-observed-hourly-contract/artifacts/inp.yaml).
Select `observed_hourly_parquet_v1` and keep the daily bindings. Under
`observed.hourly`, name a second prepared file, its source, UTC interval
start column, temperature column and unit, fixed offset in minutes east
of UTC, and `bounded_smooth_v1`. Match all 24 slots of every local date,
including masked dates. Resolve daylight saving and product day boundaries
upstream. The [offline walkthrough](work-packages/20261225-observed-hourly-delivery/package.md)
runs both commands and checks the complete result in a fresh directory.

Keep the original inputs for regeneration. A [v3 reader](specifications/SPEC-OBSERVED-HOURLY-PARQUET.md)
can recover all forcing from `site.cli.parquet` alone. The text file
remains daily. This profile uses the original nine-stream burn and
leaves storm timing to the existing generator and consumer.

## Find and cache station parameter files

```console
cligen stations sync us-2015
cligen stations nearest --lat 46.73 --lon -117.0 --collection us-2015 -n 10
```

`stations nearest` reports deterministic haversine ordering and the absolute
cached `.par` path. Put that path in a runspec for an explicit station run.
Within the station command family, only `stations sync` may contact the
network.

## Run a PRISM-localized stochastic climate

```console
cligen prism sync
cligen stations sync us-2015
cligen prism query --longitude -117.0 --latitude 46.73 --json
cligen prism run --longitude -117.0 --latitude 46.73 --years 30 \
  --output-dir pullman-prism
```

By default, `prism run` chooses the closest donor that completes ordinary
localization from the nearest ten `us-2015` stations. It then localizes six
monthly `.par` rows and runs the unchanged faithful generator. Candidates that
cannot represent the requested normals are recorded and skipped; the command
fails if none of the ten is usable. It never silently switches selectors or
expands the pool.

The evaluated exploratory selectors remain available explicitly:

```console
# PRISM rank-sum over distance, latitude, precipitation, Tmax, and Tmin
cligen prism run --longitude -117.0 --latitude 46.73 --years 30 \
  --station-selection prism-rank-sum-localizable \
  --output-dir pullman-rank-sum

# WEPPcloud-like distance/latitude/elevation/precipitation reference selector
cligen prism run --longitude -117.0 --latitude 46.73 --years 30 \
  --station-selection elevation-prism-reference-localizable \
  --target-elevation-m 717 \
  --output-dir pullman-elevation-reference
```

All automatic modes rank the same nearest-ten pool and filter for ordinary
localizability. The elevation value is a user-supplied selection target; it
does not add terrain downscaling or lapse-rate adjustment.

The output directory includes the canonical request, method record, PRISM
receipt, station-selection receipt, source and localized `.par` files, runspec,
climate, ordinary provenance and quality companions, and a top-level manifest.
The selection receipt binds the selected source `.par` and executing cligen
binary by SHA-256, while the top-level manifest independently hashes the
complete artifact set.

If an exact donor has an all-dry occurrence month but PRISM has positive
precipitation, the ordinary command fails closed. An explicit research
extension can repair that month with an independent-day assumption:

```console
cligen prism run --longitude -116.5 --latitude 33.25 --years 30 \
  --station-id ca040983.par \
  --degenerate-occurrence-repair independent-prism-v1 \
  --output-dir repaired-prism
```

The command prints a warning for every repaired month. The localization
receipt records the original parameters, PRISM target, continuous limiting
frequency, F6.2-snapped wet frequency, encoded values, source `.par` SHA-256,
and distinct profile ID. The companion station-selection receipt records the
source `.par` and executable SHA-256 values. `method.json` also identifies the
ordinary base method, active repair method, governing contract, and declared
independence assumption. The mean is recomputed after the
probability snap so the serialized station remains anchored to the PRISM
monthly expectation. PRISM does not observe daily persistence; the repair's
`PWW=PWD=q` choice is an explicit independence assumption. Omitting the flag
preserves ordinary fail-closed behavior. Automatic donor eligibility is always
evaluated without repair, so toggling this flag cannot change an automatically
selected donor; repair is intended to rescue an explicitly requested source.

## Choose an exact PRISM donor

Use the bytewise, case-sensitive ID from the registered `us-2015@2026.07`
catalog, or provide a `.par` file directly:

```console
cligen prism run --longitude -117.0 --latitude 46.73 --years 30 \
  --station-id id106152.par --output-dir pullman-exact-id

cligen prism run --longitude -117.0 --latitude 46.73 --years 30 \
  --station-par /absolute/path/to/station.par --output-dir pullman-exact-par
```

Exact requests never fall back to another donor. The file form may be a
symlink; the receipt preserves both the requested and resolved path. The file
is read once, and that byte snapshot is used for parsing, localization,
publication, and SHA-256 identity.

`station-selection.json` records the requested and effective method, every
automatic candidate and rejection, the selected source `.par` SHA-256, and the
executing `cligen` binary SHA-256. `artifact-manifest.json` independently hashes every
published artifact and the executable, providing cryptographic provenance at
the preprocessing and output boundaries.

## Related contracts

- [runspec and `run`/`validate`](specifications/SPEC-RUNSPEC.md)
- [station collections and queries](specifications/SPEC-STATION-DB.md)
- [PRISM query, selection, localization, and artifacts](specifications/SPEC-A10-STOCHASTIC-PRISM-COMPARATOR.md)
- [PRISM station-source CLI](specifications/SPEC-A12R4-STATION-SOURCE-CLI.md)
- [output provenance](specifications/SPEC-PROVENANCE.md)
- [quality report](specifications/SPEC-QUALITY-REPORT.md)

## Replay a WEPPpy burn

For release 6.0.1, verify the installation against the release inventory and compare the full
`cligen capabilities --json` response with the adjacent v2 JSON features.
Require `capabilities_version: 2`, `k10_burn_supported: true` and the
requested selector in `generation_profiles`. Fail if any check fails.

For WEPPpy 5.323-k10.1 continuous or PRN use `wepppy_k10_v1`.
For mapped input use `observed_parquet_wepppy_k10_v1`. Retain faithful QC,
the original station bytes including any modifications, dates, interpolation,
input weather and effective burn. A burn discards draws on each of ten streams.
The default faithful profile burns only K1–K9. Omission and zero give equal
weather. Preserve the original command echo when its spelling matters.
The generator always adds its profile marker. The modified PRISM, E-OBS and
AGDC wrappers supply 12345 when appropriate. Pass that value explicitly to
replay such a run. Neither profile changes station data or selects a launcher.

Run the [continuous](work-packages/20261224-k10-release/artifacts/continuous.yaml),
[PRN](work-packages/20261224-k10-release/artifacts/observed-prn.yaml) and
[mapped](work-packages/20261224-k10-release/artifacts/mapped.yaml) examples
from the repository root after building the release binary.

```sh
out=$(mktemp -d)
cp fixtures/new-meadows-id/id106388.par fixtures/mt-wilson-ca/{ca046006.par,ws.prn} "$out/"
cp docs/work-packages/20261223-a3-observed-parquet/artifacts/inputs/site.prn.parquet "$out/"
cp docs/work-packages/20261224-k10-release/artifacts/*.yaml "$out/"
for example in continuous observed-prn mapped
do
  target/release/cligen validate "$out/$example.yaml" &&
  target/release/cligen run "$out/$example.yaml" || exit 1
done
```

The mapped case tests native precision and storm timing. The fork cannot
read Parquet. See the [profile matrix](specifications/SPEC-GENERATION-PROFILES.md#wepppy-k10-revision-6-cligen-rs-601)
for report versions, limits and QC choices.
