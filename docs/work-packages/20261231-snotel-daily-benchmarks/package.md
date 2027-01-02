# SNOTEL daily development benchmarks

**EXECUTED-COMPLETE.** Both external methods passed the temperature
and wind checks on the complete eligible panels. The MICE solar result
was indistinguishable from a zero forecast on the published metrics.
No PHIGI solar comparison passed.
The [local notebook](../20261231-station-explorer-refresh/raw/site/benchmarks.html#snotel)
keeps these comparisons separate from 2022–25 independent validation.

Base 8c1a12be, existing feat/ghcn workspace, local review only.
[Protocol](protocol.md) · [Execution plan](../../exec-plans/20261231-snotel-daily-benchmarks.md) ·
[Source](../../../research/ghcn-rs/snotel/daily-benchmarks)

## Matched development results

**Ran.** [Matched daily MAE and times](artifacts/matched.json) ·
[All attempts and timings](artifacts/attempts.csv) ·
[Native subgroup checks](artifacts/samples.json)

Each row covers the same station-days for all reported systems.
A dash means that no result was accepted for that exact sample.
“Full” refers to the eligible development panel for the measure.

| Measure | Group | Sites | Days | First and last eligible dates | Rust | MICE | PHIGI |
|---|---|---:|---:|---|---:|---:|---:|
| S8 minimum, °C | Full | 156 | 21,324 | 1996-05-09 to 2021-12-28 | 0.980 | 3.536 | 3.367 |
| S8 maximum, °C | Full | 156 | 21,324 | 1996-05-09 to 2021-12-28 | 0.830 | 4.071 | 4.442 |
| N2 speed, m/s | Full | 77 | 11,410 | 2000-08-10 to 2021-12-30 | 0.332 | 0.561 | 0.471 |
| L3 solar, MJ/m² | Full | 24 | 3,232 | 2002-11-27 to 2021-12-12 | 2.088 | 7.514 | — |

**Solar diagnostic.** The full MICE solar aggregate has the same MAE
(7.514), bias (−7.514) and RMSE (10.959 MJ/m²) as an
[all-zero reference](artifacts/zero.json) to within 1e−10. Only 31
observed totals were zero. We checked the units against the public
input guide and computed the reference after release from the frozen
observations. The gate rejects absent targets and accepts literal zeros.
The coincidence does not identify a cause. We retained the run and
make no claim about solar gap-filling skill from it.

### Accepted external batches

Times in seconds. Both extrema use a single temperature batch per method.

| Panel | Method | Group | Sites | Wall | Station median | Station p95 | Scoring |
|---|---|---|---:|---:|---:|---:|---:|
| Solar | [MICE](artifacts/receipts/4ec08c94-d0ca-47c3-a8b8-4d5f39da279c.json) | Full | 24 | 57.864 | 21.1115 | 27.624 | 0.404 |
| Temperature | [MICE](artifacts/receipts/50a7e8b8-b2a7-402a-8d70-58fde5a5b13c.json) | Full | 156 | 352.070 | 21.7935 | 28.234 | 1.793 |
| Temperature | [PHIGI](artifacts/receipts/79f77c37-1db0-4d06-89ac-111539ade0a4.json) | Full | 156 | 482.882 | 30.5825 | 37.581 | 1.742 |
| Wind | [MICE](artifacts/receipts/e1bddc9b-a949-4f1b-b8a4-16ec1634de02.json) | Full | 77 | 162.263 | 20.1440 | 28.742 | 0.847 |
| Wind | [PHIGI](artifacts/receipts/126209f7-1497-47e8-8a47-8f391c9e5b75.json) | Full | 77 | 161.843 | 19.5780 | 26.169 | 0.858 |

### Failed attempts

We retained all 17 requests, 17 receipts and 17 timing records. Four
D1 MICE runs failed. Two temperature batches failed before scoring and
the wind and solar batches failed output validation. The full PHIGI
solar run and all seven availability groups failed the D2 visible
agreement test. That test requires at least 98% agreement within
0.1 MJ/m² at each site. No score was released for these groups.
Their combined coverage was 24 sites and 3,232 station-days. The
failure code does not identify which stations or dates disagreed.
The seven PHIGI group timings include overlap in sets (1, 2, 3),
(4, 5) and (6, 7), with at most nine concurrent station processes.
All successful full D2 batches ran separately. Failed times appear
only in the attempt ledger and individual timing records.

## External disposition

[Dispatch amendments](dispatch.md) · [Initial hold](artifacts/dispatch.csv) ·
[Synthetic attempts](artifacts/preflight.ndjson) · [Requests and receipts](artifacts/receipts)

The initial hold records the state **before** the operator clarified the
ephemeral roles and asked us to proceed. This changes the access assumption
in the [original protocol](../20261228-ghcnh-imputation/benchmark-dispatch.md).
The agent interface can drop conversation history but still provides host
tools. Agent access restrictions relied on instructions. We gave each
fresh runner a single local capability, with no repository or answer
material in the handoff. Station processes ran in separate sandboxes.
Each request bound the inputs, station selection, invocation, runtime,
launcher, profile, scorer, case counts, timeout and method before launch.
A separate scoring process checked the daily predictions and signed
the result. The gate checked the signature and contents before release.
It released no prediction rows. The coordinator removed the per-run
directories and discarded the keys. The offline checks below verify the
published hashes and counts. They cannot reauthenticate destroyed keys.

We used the approved local 2.1.1 provisioner and a noneditable installation
of revision `a82362114d495c7d41c1ff1f18c5853e905b9970` from local storage.
Seven of 31 synthetic handoffs passed, including one for each final
method and panel. We tried two temperature transports for MICE.
For D2 the [public CLI](https://ryanpmcg.github.io/WEPPCLIFF-Python/user-guide.html)
used `-d ./Input -f weather.csv -u m -bf 0 -id -pm -st --seed 20261228 -mp 1`
and `-gf legacy` for MICE or `-gf phigi` for PHIGI.
The [weather input](https://ryanpmcg.github.io/WEPPCLIFF-Python/03-preparing-your-own-weather-data.html)
uses local midnight, next midnight for the end of a precipitation day,
°C, m/s, degrees and mm. Convert solar MJ/m² per day to W/m² by dividing
by 0.0864 and output Langleys to MJ/m² by multiplying by 0.04184.

We used the original station spans for D1. The first temperature request
had a string count for the second field and failed before scoring. We
required integer counts for the rest. After failed D1 attempts we tested
full calendar years (D2), leaving station fields blank beyond the observed
span. We compared every original input row against the padded version.
Calendar lengths changed from 1,098,103 to 1,104,536 for temperature,
453,720 to 460,229 for wind and 129,835 to 131,860 for solar. All 35,966
target keys and the original station observations stayed fixed.

On a failed full D2 panel we attempted every nonempty group from the
original availability split. Within each panel we sorted stations by
the fraction of days with complete visible station inputs, breaking
ties by station ID. Groups 1–4 are the four quartiles in increasing
order for stations whose records started on January 1 and ended on
December 31. Groups 5–8 are the same quartiles for other endpoints.
We ranked before splitting by endpoints. Solar group 8 was empty.
No split used forecast values. The groups describe these records only.

The [thermal comparison](../20261228-thermo-comparison/results.md) documents
daily mean direct dew point as the common moisture output. There is no
supported direct RH comparison against guarded R5 in that interface.
Only [Porter Canyon](../20261229-snotel-humidity/package.md) supplies
direct dew point in this development panel. We omitted that single-site
diagnostic, inferred RH and precipitation as outcomes.

## Native development results

**Ran.** Each row weights eligible station-days equally.
[Coverage](artifacts/coverage.csv) · [Native errors](artifacts/native.json) ·
[Visible support](artifacts/support.csv). Bias is prediction minus observation.

| Measure | Sites | Days | First to last eligible date | MAE | RMSE | Bias |
|---|---:|---:|---|---:|---:|---:|
| S8 minimum, °C | 156 | 21,324 | 1996-05-09 to 2021-12-28 | 0.980 | 1.495 | +0.011 |
| S8 maximum, °C | 156 | 21,324 | 1996-05-09 to 2021-12-28 | 0.830 | 1.364 | −0.260 |
| N2 scalar mean speed, m/s | 77 | 11,410 | 2000-08-10 to 2021-12-30 | 0.332 | 0.628 | +0.031 |
| L3 solar energy, MJ/m² | 24 | 3,232 | 2002-11-27 to 2021-12-12 | 2.088 | 3.430 | −0.214 |

These samples informed model development. No claim about unseen sites,
station grades or a particular sensor failure follows.
The Rust fits use hourly context and target grids. S8 and L3 can also use
peers. PRISM and ERA5 may reuse station reports. The external methods
received site metadata, masked daily fields and ERA5 auxiliaries.
We checked the 404 cached grid files per variable against their hashes
and omitted each panel’s target grid. The auxiliaries include mean dew
point and rain, plus temperature extrema, solar and wind where those
were outside the panel. This compares systems with different predictors.

### Calendar and masks

The original roster check restricts 534 sites to 73,568,136 candidate
hours. Observed temperature spans cover 73,567,533 hours. We used the
fixed −8 or −9 hour offsets from the roster and intersected actual support
with the 227,928-hour 1996–2021 axis. Only complete hidden local days
with 24 distinct V readings qualified. Nine temperature, eight wind and
three solar cases fell on February 29. No month or year threshold applies.
We checked clocks, source counts, masks, original prediction digests,
station IDs, repeated keys, forecast coverage and boundary clipping.
No unmasked archive was scored. The S8 database supplied its roster and
support metadata for wind and solar.

- [S8](../20261229-snotel-s8/package.md). Reproduced the combined original
  and challenge digest, then used only the original development masks.
  Of 3,065,316 daily control rows we blanked both values and grades on
  279,887 days. These include every one of the 162,038 dates with a
  hidden temperature hour. Sixteen retained pairs had inverted extrema
  on fully visible days. The source values stayed intact. Neither these
  pairs nor any control was exported as a daily predictor. The unchanged
  model used its no-control route on the test dates. The legacy S8 result
  includes controls, combines extrema and weights stations equally.
- [Wind](../20261229-snotel-wind/package.md). Of 310,087 paired hidden
  hours, 309,980 passed both verification flags. Kept all eligible speed
  days. The separate direction gate has 9,695 days with both resultants
  at least 0.1 m/s. No direction or calm scores appear in the explorer.
- [Solar](../20261229-snotel-solar-v2/package.md). Replayed the frozen
  one-hour shift on the same physical masks. The shifted key and visible
  records matched 3,009,676 v2 values and grades. The replay excludes
  19 old readings at the exclusive end and omits 16 newly available
  first-hour readings. None are targets. Reaggregating 141,821 verified
  hidden hours at interval starts gave 3,232 complete days. The earlier
  end-stamped 3,747-day result does not apply.

### Performance

[Prediction trials](artifacts/timing.json) on Apple M4, four Rayon
workers and one Polars thread. Each median covers five trials after
one warm-up. All 18 batches matched the staged output digests. Each
trial includes process launch, cached inputs, hourly fits, predictions
and Parquet writes. It excludes staging, control suppression, digest
checks and daily aggregation.

| Rust batch | Sites processed | Median seconds |
|---|---:|---:|
| Initial temperature forecast and S8 | 534 | 3.346 |
| N0–N4 including six direction-only sites | 83 | 0.387 |
| Shifted L0–L5 including no-history forecasts | 36 | 0.238 |

Each parallel fit uses a shared station panel. No separate station
processes were timed, so station median and p95 are unavailable.
[Scoring](artifacts/scoring.json) took 0.899 s across the three panels
in one DuckDB process, including launch, loading the frozen daily files,
calendar checks, pooling and JSON output. No speedup estimate.

For each external batch we timed launch through exit across the station
processes on the same Apple M4. This includes conversions and station
file I/O. It excludes initial input staging, copying results into the
scorer and the separate scoring attempt. We used up to ten concurrent
processes with a 300 s limit per station. The attempt ledger gives
wall time, station median, nearest-rank p95 and scoring time in ms.
An empty scoring cell means the batch failed before scoring.

## Replay and verification

From the repository root on macOS, use the S8, wind and solar development
caches described above. Use a fresh scratch directory inside ignored raw.
The SHA-256 manifests bind the protocol, scripts, masked inputs,
key lists, station calendars, truth and forecasts. The directory entries
in fixture.sha256 are ordered hashes of file digests.

```bash
set -euo pipefail
umask 077
export PATH="$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national/bin:$PATH"
p="$PWD/docs/work-packages/20261231-snotel-daily-benchmarks"
s="$PWD/research/ghcn-rs/snotel/daily-benchmarks"
mkdir -p "$p/raw"
scratch=$(mktemp -d "$p/raw/replay.XXXXXXXX")
trap 'rm -r "$scratch"' EXIT
shasum -a256 -c "$p/artifacts/freeze.sha256"
shasum -a256 -c "$p/artifacts/external.sha256"
(cd "$p/artifacts" && shasum -a256 -c evidence.sha256)
node "$s/test.mjs"
node "$s/external/test.mjs"
node "$s/external/verify.mjs"
bash "$s/replay.sh" "$scratch/stage"
(
 cd "$scratch/stage"
 duckdb -no-agent -bail -list :memory: < "$s/freeze.sql"
 bash "$s/identity.sh" | cmp - "$p/artifacts/fixture.sha256"
 node "$s/time.mjs" > ../timing.json
 cat "$s/native.sql" "$s/score.sql" | duckdb -no-agent -bail -list :memory:
 cmp aggregate.json "$p/artifacts/native.json"
 bash "$s/external/replay.sh"
)
```

To regenerate the public tables from the frozen records, run
`node "$s/external/verify.mjs" --write`. The ordinary verifier above
compares both tables without writing. Each accepted result has a matching
synthetic invocation hash and the final D2 scoring code digest.
The replay also verifies the [original](artifacts/weather.sha256)
and [calendar-year](artifacts/padded.sha256) input hashes. It checks
the same D1 station membership file in both stages.

The external replay stops at the masked input files. It needs no
comparator. Another external invocation would require fresh provisioning,
a new synthetic preflight, new requests and fresh runners.

**Ran.** Two fresh builds agreed on all 25 fixture digests and the
aggregate JSON. Timing values vary by run. The scorer checks ordered
calendars, units via field identity, missing output, duplicates, finite
ranges, hidden keys and per-site visible agreement. For native replay the
visible observations are carried through, so the visible test is a
projection check only. The tolerance compares binary floating-point
differences directly, consistent with the earlier solar protocol.

Independent reviewer `daily_review` checked 8c1a12be plus the local D1
changes. The first review found that all-null visible predictions could
pass in a mixed panel and valid solar alone could fail. It also found
that a closed failure could bypass authentication. We counted missing
agreement as zero and authenticated both statuses before parsing.
At [final freeze](artifacts/freeze.sha256) `7f949ae0` the reviewer
verified the fixes, including wrong keys, two stations and single-panel
tests. All five fields passed at 98% visible agreement and failed at
96% and zero. The independent daily reconstruction matched all keys
and pooled errors within 2.14 × 10⁻¹⁴. No outstanding review findings.
The corrected scorer reproduced the initial native aggregate byte for byte.

Reviewer `daily_review` also checked the D2 input and scoring code,
the restoration of D1 membership after padding, pooled subgroup errors
and the solar diagnostic. The largest difference between the weighted
group MAE and the full panel was below 7 × 10⁻¹⁵. We kept direction
as a gate condition only. The reviewer identified that the offline
verifier could miss an orphan file or a removed D1 attempt. It now
requires exactly the four D1 failures, the complete D2 dispatch and
one request, receipt and timing file for every run. The reviewer
verified the fixes against all 51 records and reconciled the accepted
counts, MAEs and times with the notebook. No open findings.
A fresh staging replay matched both sets of weather hashes, group
membership, daily samples and zero references. The D2 row comparison
found no changes to the original masked inputs. We removed the disposable
runtimes, launch handles and private staging files.

Root formatting, Clippy with warnings denied and Cargo tests passed
(262 passed, 10 ignored). The local reader refresh changed only
benchmarks.html and its site.json digest. Rechecked every manifest
asset, all 1,729 profile bodies and 1,729 station record manifests.
Both explorer browser checks passed on Chromium 149 with Playwright
1.61.1. One earlier run with an alpha Playwright build timed out
during leap-day keyboard navigation. The stable run passed at both
1440 and 390 px, including 15 record cases and 323 source/download
rows with masks and grades. Directory, Methods and station climate
screenshots matched the originals byte for byte at both widths.
Checked the new coverage and timing tables, links and navigation.
No archive, grade or model change. No remote publication.

### Notebook layout follow-up

The SNOTEL link now opens the WEPPCLIFF comparison immediately after GHCN.
The older `#development` anchor opens the same heading. The independent
2022–25 tests have their own `#snotel-validation` link. Both networks
present temperature first, then solar energy and wind speed. The batch
tables use the same columns. Wider Rust workloads stay separate.

**Ran.** Verified the rendered dates, counts, scores and timings against
the pinned aggregates with both explorer browser checks at 390 and 1440 px.
The GHCN and independent validation tables remained byte-identical. The
only change in the local site manifest was the Benchmarks page digest.
No rerun or change to the benchmark evidence.
