# Matched native batch timings

**EXECUTED-COMPLETE.** Local review on feat/ghcn, base 8c1a12be.
The [Performance tables](../20261231-station-explorer-refresh/raw/site/benchmarks.html#performance)
now use the same target stations and dates as the daily accuracy rows.
The earlier wider experiments are still listed separately.

[Protocol](protocol.md) · [Trials and daily output hashes](artifacts/timing.json) ·
[Calendar and coverage](artifacts/inventory.csv) ·
[Native timing harness](../../../research/ghcn-rs/matched-timings)

## Measured batches

**Ran.** Apple M4, release binaries, warm local inputs. Wall time in seconds.
We excluded one warm-up and took the median of five timed runs.
The evidence also records the elapsed time of the warm-up.

| Panel | Batch ID | Sites | Station-days | Workers | Median |
|---|---|---:|---:|---:|---:|
| GHCN temperature and dew point | air | 18 | 615 | 10 | 2.009 |
| GHCN solar | sun | 7 | 239 | 7 | 0.080 |
| GHCN wind, ≥280 visible days | dense | 11 | 546 | 10 | 0.387 |
| GHCN wind, <200 visible days | sparse | 40 | 1,485 | 10 | 0.552 |
| SNOTEL temperature | temperature | 156 | 21,324 | 4 | 1.737 |
| SNOTEL solar | solar | 24 | 3,232 | 4 | 0.193 |
| SNOTEL wind | wind | 77 | 11,410 | 4 | 0.318 |

The clock starts before process launch. It includes reading the staged
inputs, fitting on masked histories, shared donor preparation, hourly
inference for the target sites, intermediate writes and a separate
single-threaded DuckDB process to write daily CSV output. GHCN uses
the project sandbox launcher. SNOTEL uses the research executables
from a fresh directory with links to the masked inputs. Each process
uses one Polars thread. Compilation, fixture assembly, reference
checks, scoring and cleanup fall outside the clock.

The systems match on the benchmark keys and daily measures. The Rust
routines use full masked hourly histories and may compute intermediate
fields or other hours at the selected sites. Only the benchmark days
enter the final daily export. The external station processes use daily
inputs and produce full calendars. The existing external wall times
describe single successful batches. Worker counts, available predictors,
launches and file formats differ. These measurements do not isolate
algorithm speed. We reused the approved external evidence without
launching external software.

## Reconciliation

- [GHCN thermal](../20261228-thermo-comparison/results.md) uses the joint
  development mask. Time T14 for the 15 covered sites and T13 for the
  other three. Pass the newly written predictions into the D moisture
  pass. That pass verifies each air file against its original hash. H13
  uses the tracked transition policy and the original H6 and H9 branches.
  The covered sites need only H9. Include the original shared air and
  moisture donor fits.
- [GHCN solar](../20261228-solar-comparison/results.md) retains S0–S2
  on the seven accepted sites. The previous 0.029 s measurement included
  daily aggregation within the Rust workflow. This run writes hourly
  Parquet and starts the same DuckDB exporter as the other six rows.
- [GHCN wind](../20261228-wind-comparison/results.md) loads all 169
  stations on the second W5G development schedule. Restrict inference
  to the two accepted groups separately. Retain their original indices
  in the donor array. Check scalar speed on every date and resultant
  bearing on 542 and 1,476 eligible dates.
- [SNOTEL](../20261231-snotel-daily-benchmarks/package.md) reproduces the
  original 25 fixture digests. S8 runs after the initial temperature pass
  with the same suppressed controls. Use the original N2 speed and
  direction estimates, with bearings checked on 9,695 dates. L3 uses
  the interval-start replay, including regional preparation. Keep all
  534 temperature, 83 wind and 36 solar support sites available when
  preparing inputs. Only the target loops are restricted to the table
  above. No validation records or model changes.

We bound the GHCN cases to the four published key digests. The frozen
SNOTEL reference binds all three local-date lists and their forecasts.
GHCN hours start at UTC hour 341888 since 1980-01-01 and use the station
offset before daily grouping. SNOTEL hours are already local. Each target
requires 24 distinct hours. The inventory records first and last dates,
February 29 and companion-field counts. There is no month or year
eligibility threshold. Preflight rejected an unfiltered solar reference
and a wind input from the first development schedule. We corrected
both before the recorded run. The scratch moisture fixture also needed
an unreadable sentinel to exercise the existing sandbox check.

All seven warm-ups and 35 trials matched their daily references. The
largest absolute difference was 3.56 × 10⁻¹⁵ °C or less. Each panel's six
daily files were byte-identical. The final verification compares keys,
counts and missingness exactly. The 1e-9 numerical tolerance applies in
native units, with circular distance for wind bearing.

## Reproduce

Use the existing development caches on macOS, DuckDB 2.0.1, Rust 1.95.0,
Node 26 and Python 3. Python prepares scratch source copies. Rust and
DuckDB perform prediction and aggregation. From the repository root run
the following with Bash.

```bash
set -euo pipefail
umask 077
w="$PWD/docs/work-packages"
g="$PWD/research/ghcn-rs"
s="$g/snotel/daily-benchmarks"
u="$g/matched-timings"
t="$w/20261231-matched-native-timings"
export PATH="$w/20261226-ghcn/raw/hourly/national/bin:$PATH"
export LC_ALL=C CARGO_BUILD_JOBS=3
shasum -a256 -c "$t/artifacts/freeze.sha256"
(cd "$t/artifacts" && shasum -a256 -c evidence.sha256)
shasum -a256 -c "$w/20261231-snotel-daily-benchmarks/artifacts/freeze.sha256"
mkdir -p "$t/raw"
z=$(mktemp -d "$t/raw/replay.XXXXXXXX")
trap 'rm -r "$z"' EXIT
bash "$s/replay.sh" "$z/sn"
(cd "$z/sn" && duckdb -no-agent -bail -list :memory: < "$s/freeze.sql")
bash "$u/prepare.sh" "$z"
(cd "$z" && shasum -a256 -c "$t/artifacts/inputs.sha256")
python3 "$u/build.py" "$z"
(cd "$z" && node "$u/time.mjs" --check && node "$u/time.mjs" > trials.json)
cat "$z/trials.json"
```

[Binary hashes](artifacts/binaries.sha256) identify the recorded build.
Absolute build paths can affect them. The measurement build reused a
local Cargo release cache in the scratch target directory. A fresh build
may compile more dependencies. Timing variation is expected.

## Review and gates

Independent reviewer `native_timing_review` checked 8c1a12be plus the
local harness, evidence and page. The reviewer found a relative-path
issue in prepare.sh. We resolve the package directory before changing
directories and verified a relative invocation against the input hashes.
The reviewer confirmed the fix, input scopes, station-day hashes, all
seven medians, rounding, displayed values and workload descriptions.
No outstanding findings.

Both Chromium checks passed at 1440 and 390 px. Compared the affected
performance screenshots and verified unchanged GHCN, SNOTEL, validation,
directory, Methods and station climate screenshots byte for byte.
Only benchmarks.html and its digest changed in the local site.

Root `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`
and `cargo test` passed (262 passed, 10 ignored). Ran
`node tools/station-explorer/verify.cjs` and
`node tools/station-explorer/verify-records.cjs` using Playwright 1.61.1
and Chromium 149. The verifier pins the [timing evidence](artifacts/timing.json)
and recomputes the medians for the seven matched samples.

### PHIGI failure labels

The local page marks failed PHIGI comparisons with **F** in the error
and timing tables. The note after each table distinguishes the failed
[GHCN solar](../20261228-solar-comparison/results.md) and
[wind](../20261228-wind-comparison/results.md) synthetic checks from
the [SNOTEL solar agreement failures](../20261231-snotel-daily-benchmarks/artifacts/attempts.csv).
Verified the eight markers and the four adjacent explanations at both
browser widths. All numeric table values stayed unchanged.

### Shared benchmark methods

The local [Methods section](../20261231-station-explorer-refresh/raw/site/benchmarks.html#methods)
describes MICE and PHIGI, the daily scoring rule and the differences in
available inputs once for both networks. Dates remain with each network.
Desktop and mobile checks passed. All ten tables and four PHIGI failure
notes matched the previous HTML byte for byte.
