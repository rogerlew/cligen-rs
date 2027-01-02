# B0 — Freeze the GHCN and SNOTEL rebuild inputs

**EXECUTED-COMPLETE** · 2026-12-30 · `feat/ghcn` from `2c520e0e` · Measured inventory and planning estimates

[Build specification](../../specifications/SPEC-CLIGEN-BUILD.md) ·
[Execution plan](../../exec-plans/20261230-cligen-build.md) ·
[Audit code](../../../research/ghcn-rs/build-audit/)

## Decision

Start B1 on fixtures. Keep the legacy trees intact. The sources we need
are present locally, including daily observations and predictor series
stored under earlier validation projects. A portable export still needs
B2. Neither a clean rebuild nor a change in scientific behavior occurred.

| Frozen reference | Stations | Hourly rows | Complete local dates | Partial dates | Tables and views |
|---|---:|---:|---:|---:|---:|
| GHCN station-climate-v4 | 1,077 | 213,529,709 | 8,895,961 | 2,045 | 27 |
| SNOTEL snotel-climate-v3 | 652 | 111,898,266 | 4,662,393 | 77 | 27 |

The [dependency and retention manifest](artifacts/dependencies.json)
covers 242,772 files. Their logical lengths total 287,194,905,042 bytes
including migration evidence, the two reference databases, tools and
the terrain reserve. The inputs and curated decisions total
106,790,681,447 bytes (99.46 GiB). This is an inventory of selected
dependencies, not the entire research workspace or an allocation survey.
Directory entries, compression, APFS clones and links affect space on disk.

## What to preserve and how to remove the old dependencies

The [allowlist](../../../research/ghcn-rs/build-audit/inputs.sh) identifies
the actual files. Its short aliases are relative to the checkout.
[Policy](../../../research/ghcn-rs/build-audit/policy.tsv) assigns producer,
consumers, role and disposition to each group. Only `input` and `decision`
participate in the B0 source identity. Evidence, tools, the DEM reserve
and the read-only verifier remain separate. Nothing is cleared for deletion.

### GHCN

1. All **166,575** original NOAA station-year Parquet files match the
   1980–2025 listing and acquisition SHA-256 receipts. Preserve the full
   remarks, source and quality columns, including reports excluded by
   the original screen. Rebuild `panels.duckdb` and the per-station
   screen from these files. The [population checks](artifacts/source.txt)
   cover 5,543 stations. The original screen admitted 257 precipitation
   and 1,517 temperature series. B3 must reproduce the expanded
   eligibility logic in `examples/eligibility.rs` and `rain-grading/prepare.sh`,
   then `station-expanded/roster.sql`. There are 421 hourly and 656 daily
   candidates in the final roster. Freeze the 1,356 permitted development
   donor IDs and the January 15, 2025 standard offsets. Regenerate the
   21,891 edges with the original eligible elements, distance limits and
   tie order. Preserve screened donors outside the target cohort.
2. The original GHCN-Daily tarball is absent. Its digest survives in
   `source` and `SHA256SUMS`. Revision `3.35-upd-2026122518` of the U.S.
   subset survives in `us-1980-2025.duckdb`. B2 should export `source`,
   `stations` and all 41,265,925 rows of `monthly` as Parquet, retaining
   the entire 269-character `line` including trailing spaces. There are
   8,055,574 PRCP rows. Verify the multiset in both directions with
   `EXCEPT ALL`, then reproduce `station-climate/daily.sql` including
   trace, measurement, quality and source flags. The simplified `daily`
   view loses required detail. Keep the DuckDB until recovery passes.
   If parity fails, recover this exact vintage from backup or a
   checksum-matching archive. Never silently roll the observations forward.
3. Keep the 42 by-station observation-time pairs reached through the
   v3 cache links to O7. They supply report cutoffs absent from the fixed
   records. Recompute `reported.parquet` against these original reports.
   Replay the v3 alignment **before** v4 ingestion. Its pass decisions
   govern the rain veto in `station-rain-rebuild/budgets.sql`. Revised
   alignment follows recovery. Keep the reviewed exclusions, episode
   evidence and sensor intervals, including Temple. Recreate donor panels
   from the screen. Replace the earlier weather file, generated Rust,
   v3 database and its transport files with explicit B3 stages.
4. Materialize the 1,570 ERA5 grid pairs, including links into
   `station-national`, 1,012 CONUS PRISM series plus January 1, 2026
   for the noon UTC boundary, and the 141 packed USCRN solar series
   with 2,872 source files. Export the solar donor inventory from the
   transfer inputs without copying evaluation targets. Freeze the GDAL
   points, samples and topography. Keep all 3,811 verified USGS 2024
   tiles separately for resampling. Rebuild the VRT using portable paths
   if coordinates change.

### SNOTEL

1. [AWDB intake](artifacts/awdb.txt) independently reproduced the locked
   roster and request-list digests. Preserve all 934 stations, both queues,
   8,947 primary and 2,865 supplemental Parquet/JSON pairs. Of 27,820
   requests, 11,812 returned data, including 800 partial responses.
   Record the 16,008 without returns explicitly. Most were outside the
   narrowed acquisition scope. A queued job alone is no evidence of a
   missing observation. Retain partial and absent-element metadata and
   prefer full receipts. Pruned HTTP bodies need no new download for B2.
   Ignore stale transfer markers as measurements.
2. Rebuild the screen and 652-site roster from that intake. The old
   precipitation fixture supplies only station selection and windows.
   Compare its roster in migration checks only. The initial roster has
   111,898,267 hours. `snotel/climate/inputs.sql` trims `1005:CO:SNTL`
   to its first temperature at 2000-10-01 01:00 local. Preserve the
   one-hour difference and the interval-start solar shift.
3. Extract only paired predictor files from the temperature validation
   grid and PRISM directories, precipitation validation grid and PRISM
   station/time directories, and SNOTEL PRISM history. The validation
   `precip.parquet` is an alias of history. Count and copy it once.
   Preserve v1 humidity, wind, solar and dew caches. All five ERA5
   families have 479 cells each. Preserve each accumulation shift
   and the Alaska fallback. No hidden labels, model predictions or
   validation workspaces belong in the snapshot.
4. Rebuild the unmasked base, apply I7 then reconcile `2170:NV:SNTL`
   using the pinned AWDB jobs, ERA5 cell `518_250`, PRISM history/recent
   and the reviewed clock. Check all 4,018 Porter Canyon daily actions.
   Eliminate the v1 and v2 file dependencies only after parity.

### Shared science and tools

Retain `kg.bin`, its header and the Fullhart coefficient table. Recreate
the GHCN lookup without importing the masked I0 study. Where the class
has no Fullhart factor, both networks use the same [118 I7 donors](artifacts/i7.csv).
Each hourly and subhourly development file matched the I2 receipt after
mapping `hourly/dev` and `reference/dev` to the I6 locked stage. The
events inventory also matched. Export these 236 files and the inventory.
Do not export temporal, spatial or external evaluation series. Verify
19 GHCN and 139 SNOTEL target factors plus their monthly profiles.

Source code is pinned by the full Git revision in the manifest and
the Cargo lockfile digests. This audit used Rust/Cargo 1.95.0, DuckDB
2.0.1 `8d78114e90`, Bash, jq and Node 26.0.0 for orchestration. Legacy
preparation uses BSD sed, patch, GDAL 3.13.0, geo-tz 8.1.11 with ICU
78.3 on this host, and the Open-Meteo reader lock (0.0.21). B2 can
avoid those acquisition tools by freezing the extracted series, offsets
and terrain. Pin the offline compiler, native dependencies, crate sources
and SQL before B5. The measured tool group records local identities,
not a complete vendored toolchain. Per-file acquisition receipts take
precedence over dates inferred from filenames. For sources without a
vendor revision, preserve exact content and sidecars. B2 must record
redistribution terms before any external distribution.

## Comparison rules

[baseline.json](artifacts/baseline.json) binds the verifier to the B0
source ID, scientific policy revision, artifact hashes, table and view
types, ordered columns, logical types, nullability, null counts, keys,
partition ranges, row counts and SHA-256 signatures. The source ID hashes
compact JSON of sorted input and decision ID/digest pairs. Each group
digest hashes the UTF-8 path, decimal byte count and file digest separated
by tabs, one LF-terminated line per sorted checkout-relative path.
B2 must preserve the mapping from these logical paths to portable files.
The detailed index stays in ignored storage.

Use the pinned DuckDB serialization of each typed row in schema order.
The baseline records the exact encodings. For ordinary relations compare
sorted complete row digests, including multiplicity, within each recorded
range. An empty key denotes multiset comparison. Multiple rain blocks
can share one UTC start. Duration distinguishes all 427,773 blocks.
For hourly data, sort by UTC within local year and combine yearly hashes
in order for each station. [GHCN](artifacts/ghcn.csv) and
[SNOTEL](artifacts/snotel.csv) freeze station bounds, hour counts,
signatures, direct non-null counts, and fill, outside and review bit
counts. The [calendar checks](artifacts/calendar.txt) cover every UTC
key, fixed offsets, leap and partial dates, months and years. The local
axis is 1996–2025 within station support. Calendar completeness says
nothing about whether a measurement was direct. Flags can overlap.

No floating tolerances or volatile columns are authorized. Physical
DuckDB hashes identify the references. Logical parity compares all
relations, including provenance. Every GHCN source digest, SNOTEL
published request digest and predictor digest was found in the inventory.
**B3 has a provenance risk.** GHCN stores hashes of generated source,
Parquet and `weather.duckdb` inside `sources` and folds those hashes
into `identity.inputs_sha256`. Equivalent values can still produce
different provenance. Report those differences separately and require
exact parity or a separately reviewed contract migration before approval.
Never copy historic provenance onto newly generated outputs.

## Disk budget

All paths resolve to the same data volume here. `df -k .` showed
19,246,018,560 bytes (17.92 GiB) free during the audit. Existing inputs,
intermediates and 13,585,637,376 reference bytes already reduce free space.
Do not add them again. [The probe](artifacts/probe.txt) wrote Zstandard
Parquet and then ordered DuckDB tables for the two longest records on each
network in private scratch. It measured committed WAL before checkpoint
and temporary space during assembly. With two threads and a 256 MB
memory limit these samples did not spill. They sample storage only.

| Additional GiB | GHCN | SNOTEL |
|---|---:|---:|
| Stage cache | 27 | 27 |
| Candidate | 7 | 10 |
| Temporary publication copy | 7 | 10 |
| WAL allowance | 1 | 1 |
| Spill allowance | 4 | 4 |
| Single network with 10 GiB reserve | 56 | 62 |

[Estimate](artifacts/budget.json) and [calculation](../../../research/ghcn-rs/build-audit/budget.mjs).
Scale sample Parquet by the full hour count. Add the measured historical
screen and stage groups, including earlier weather and climate generations
as a conservative allowance. Apply 25% headroom, rounding up to GiB.
For the candidate use the larger of the existing file and scaled sample
DuckDB with the same headroom. Reserve another candidate-sized copy during
publication. The WAL and spill amounts are proposed limits per active
network. Enforce them with batch sizes, checkpoints and free-space checks.
These are planning estimates. B1 must stop on unknown or unbounded costs.

Allow **96 GiB free sequentially** if the first network retains its cache
and one release while the second runs. Retaining both copies costs
103 GiB. Concurrent builds require 108 GiB with a single reserve.
Copying inputs and decisions locally adds 110 GiB (10% staging headroom),
bringing the concurrent estimate to 218 GiB. If staging on a separate
empty volume reserve 120 GiB there and 108 GiB on the build volume.
These estimates assume a preinstalled toolchain and frozen terrain
samples. Budget any additional toolchain installation and temporary
daily export separately before B2. No space is credited for future
cleanup. Full builds do not fit here today.

## Reproduction and review

From the repository root on a machine with the historical inputs,
locked crate cache, jq, Node, Bash and the pinned DuckDB binary, run

```sh
bash research/ghcn-rs/build-audit/replay.sh
```

The driver writes a fresh ignored audit directory. Rust hashes bytes
in parallel, DuckDB performs the data scans and Node coordinates
queries and assembles receipts. The replay compares frozen evidence
before remeasuring host-dependent space. It never invokes a legacy
builder. For this audit the work ran in batches. Rechecked all paths
and sizes against the consolidated allowlist, reran source, calendar,
AWDB and packaging checks and compared all ten artifacts. The
[regression probe](../../../research/ghcn-rs/build-audit/regression.sh)
reproduced two reference signatures after reversing physical order.
One changed value changed one signature, adding an identical row changed
the multiset hash, and a duplicate UTC key failed validation. Initial
four-station and whole-daily-table queries exceeded the no-spill limit.
The driver now uses two-station hourly and 64-station daily batches.

Root formatting, strict Clippy and tests passed. The Rust inventory
example passed formatting, locked offline release Clippy and compilation
under the test harness. Its functional checks are the inventory and
acquisition comparisons above. No grades, estimation code or published
data changed.

Independent reviewer `b0_review` inspected the B0 working revision
on `2c520e0e` and verified the fixes. Added the generated weather
manifest, removed a duplicate PRISM alias, checked the full hourly
population and rejected fractional UTC keys. Recorded the provenance
risk and temporary-copy assumption above. The reviewer independently
matched the snapshot ID, CSV hashes, hour and direct observation counts,
input bytes and budgeting arithmetic. No blocking findings remain.
