# Reproducible climate database builds

**B1–B6 implemented for frozen national inputs and controlled mutation fixtures** · [Execution plan](../exec-plans/20261230-cligen-build.md) · [Design record](../work-packages/20261230-cligen-build-design/package.md)

A clean checkout, a locked toolchain and a documented input snapshot must
suffice to rebuild either station database offline. The second build must
perform no scientific work. After an interruption the same command resumes
from verified outputs. A change to one input must invalidate every result
that depends on it and leave unrelated results reusable.

## Authority and scope

The Rust CLI owns input verification, execution order, resource
limits, receipts, recovery and publication. Scientific behavior belongs to
the existing Rust and SQL implementations and their contracts. The first
release must reproduce these two unmasked retrospective research archives.

| Network | Consumer contract | Stations | Hourly rows | Daily rows | Monthly rows |
|---|---|---:|---:|---:|---:|
| GHCN | [station-climate-v4](SPEC-STATION-CLIMATE.md#national-precipitation-rebuild-station-climate-v4) | 1,077 | 213,529,709 | 8,898,006 | 12,924 |
| SNOTEL | [snotel-climate-v3](SPEC-SNOTEL.md#porter-canyon-reconciliation) | 652 | 111,898,266 | 4,662,470 | 7,824 |

Counts describe the current snapshot. A new snapshot needs a new baseline.
Build each network as one self-contained DuckDB file readable without the
build directory. Preserve existing schemas, units, masks, grades, warnings,
support counts, provenance and station IDs. Keep existing readers, CLIGEN
generation, MX.5P, public releases and the explorer unchanged. The
[station-alpha study](../work-packages/20261230-station-alpha-a8/package.md)
is closed. Holdout development, external benchmarks, grade changes and
site publishing have no place in the build graph.

## Build from a documented boundary

Acquisition writes immutable files and a versioned `snapshot.json`.
B0 identifies each external observation, predictor, calibration input and
curated decision by logical ID, role, network, relative path, byte count,
SHA-256, source revision and applicable clock, units, period and coverage.
A manifest may reference sorted partition inventories by digest. Include
sidecars used for interpretation and the source and redistribution terms
for external data. Reject duplicate IDs, missing partitions, absolute
paths, traversal and symlinks escaping the input root. Separate absence
recorded at acquisition from files lost after acquisition.

| Boundary | Required evidence or input |
|---|---|
| GHCN hourly | Original NOAA station-year Parquet, inventory, receipt digests, metadata, source flags, aviation remarks and clock evidence. Retain the screening population and donor pool, including rejected targets used as donors. |
| GHCN daily | The same NOAA daily snapshot, station inventory and all source flags used for controls. Preserve the version and exact fixed-width records or prove a lossless Parquet export and readback. |
| SNOTEL | AWDB roster, primary and supplemental request queues, Parquet and JSON pairs, partial returns, absent elements, sensor identity, grades and offset metadata. |
| Predictors | ERA5 and PRISM tiles or immutable extracted series with their JSON receipts, grid coordinates, units, clocks and source revisions. Include solar and wind inputs, 2024 terrain support and the climate-class grid. |
| Shared calibration | Fullhart coefficients, frozen I7 development inputs and donor identities, model versions, exclusions, manual corrections and their source evidence. Document how every derived donor input is regenerated or frozen. |

The local GHCN-Daily `us-1980-2025.duckdb` currently supplies daily
observations. Preserve it until a portable replacement passes parity.
B0 must distinguish inputs that can be exported from inputs that need
reacquisition. B2 must demonstrate the chosen daily representation before
a clean-build claim. A future NOAA release cannot silently replace it.

Historic weather databases, prior climate releases, grading workspaces,
holdout fixtures, generated Rust source trees and validation directories
are **migration references**. Extract legitimate inputs such as donor
membership or station selection rules into versioned records. Regenerate
computed rosters and other build products. Do not ship validation labels,
hidden masks or already imputed target series as source observations.
Final databases and reference signatures may be opened by verification
only, after candidate construction. No stage may discover inputs in
`docs/work-packages/*/raw`, a user's home or a network cache by convention.

## Operator interface

The commands below describe the interface. The B1 fixture adapter, B2 intake tool
and both national candidate adapters are implemented. See the [operator guide](../../research/cligen-build/README.md) for runnable paths. `--snapshot` selects the manifest and its parent directory is the
read-only input root. `--store` names a separate build root. Both options
are required. Select exactly one of `--all` or `--network ghcn|snotel`.
The default is offline. Missing files produce a list of logical IDs and
expected digests. Acquisition is a separate operation.

```sh
cligen-build plan --all --snapshot inputs/snapshot.json --store build --json
cligen-build build --network ghcn --snapshot inputs/snapshot.json --store build
cligen-build build --all --snapshot inputs/snapshot.json --store build
cligen-build verify --all --snapshot inputs/snapshot.json --store build --full --baseline reference/baseline.json
cligen-build clean --all --snapshot inputs/snapshot.json --store build --intermediates
```

- `plan` is read-only, including on an empty store. Show topological order,
  stage and partition, action, reason, dependencies, input identities,
  estimated bytes read and written, peak additional space, free space and
  the limiting stage. Mark unknown estimates explicitly. Report all
  missing inputs together. An unapplied valid plan returns success.
- `build` executes that plan after checking it under the writer lock.
  Re-evaluate changed facts before use. Verify staged outputs and publish
  locally. Report reused, rebuilt, blocked and failed partitions, timings,
  peak memory, disk high-water mark and resulting release paths.
- `verify` is read-only. Check the selected release, identities, file
  hashes and schema. `--full --baseline FILE` also rehashes the source snapshot, validates
  all published tables and compares logical signatures with the selected
  baseline. Report missing baseline data as incomplete verification.
- `clean --intermediates` previews exact eligible files, reasons and
  estimated reclaimable bytes. Application requires `--apply PLAN_ID`
  with the ID printed by the preview. Recompute under lock and refuse a
  stale plan. An empty preview succeeds. The command never deletes inputs,
  reference databases, releases, receipts, active work or unrelated files.

All commands accept `--json` for a single versioned result on stdout.
Include `schema_version`, `command`, `snapshot_id`, `networks`, `status`,
`stages`, `resources`, `releases` and `errors`. Send progress to stderr.
Every error includes a stable category, affected ID and recovery action.
Exit codes are 0 for success, 2 for invalid arguments or manifests, 3 for
missing or corrupt inputs, 4 for insufficient resources or lock contention,
5 for stage failure and 6 for verification failure. Interruption returns
a nonzero status and leaves the prior release readable.

## Stage graph

Express dependencies in Rust, with typed inputs and outputs. Use immutable
Parquet partitions and JSON receipts between expensive stages. Use DuckDB
for joins, reductions and final assembly. Reuse the Rust reconstruction
kernels with Rayon and Polars. Avoid dynamic source splicing or mutable
working directories shared between stages.

| Stage | Scope and material dependencies | Output |
|---|---|---|
| Inventory and normalization | Per source partition, flags, clocks, metadata and ingestion policy | Original readings, corrected interval keys, validity and source lineage |
| Eligibility and donors | Network, measurement, coverage windows, station coordinates, screening and review decisions | Station windows, eligible donors, neighbor edges and support |
| Predictors | Distinct grid cell, field and period plus spatial and temporal transforms | Validated forcing series with explicit missingness |
| Reconstruction | Network, measure or coupled group, target, donor inputs, selected models, forcing and controls | Unmasked values, observations, masks and diagnostics |
| Daily and peak inputs | Complete local days, precipitation constraints, phase inputs and eligible months | Daily summaries, storm evidence and Fullhart or I7 inputs |
| Parameters and evidence | Station record, eligible dates, transitions, correction factors and existing grading rules | Monthly and annual statistics, support, grades and warnings |
| Assembly and verification | Entire network and provenance | Independently readable candidate, signatures and audit receipt |

Choose the smallest safe partition. A per-station fit may use the full
station history. A changed donor invalidates every dependent fit, including
other stations. A change in eligibility can alter the neighbor graph even
for a previously unused donor. Carry both the old and new dependency sets
through planning. Recompute affected cross-year transitions, adjacent-day
controls, rolling windows and season boundaries. Broaden the partition when
the dependency cannot be bounded. Do not assume model independence from
field names. An isolated humidity change must leave independent rain
work reusable, while coupled products must be refreshed.

Normalize UTC interval starts and fixed local-standard dates using each
network's documented transforms. Search the 1980–2025 source period where
available. Preserve the published 1996–2025 station windows, including
partial endpoints. Never extrapolate beyond station support. Before fitting,
check uniqueness, leap days, offset and boundary cases, observed and missing
counts by variable and complete-day, month and year masks. Keep estimated
and direct observations distinguishable. Retain the existing GHCN
precipitation alignment and reviewed exclusions, SNOTEL reset handling,
interval-start solar and the Porter Canyon exception.

## Identity, receipts and recovery

A stage key is the SHA-256 of the canonical UTF-8 JSON object below.
Use sorted object keys, no whitespace, unique keys, ordered lists, integer
counts and exact string representations for noninteger configuration
values. Sort named inputs by ID. Exclude timestamps, absolute locations,
hostnames and elapsed time. A key contains only the relevant input
partitions. A change elsewhere in the snapshot must not invalidate all work.

```json
{
  "version": 1,
  "stage": "reconstruct",
  "partition": "ghcn/USW00003055/precipitation",
  "implementation": "<digest of relevant code, SQL and locked dependencies>",
  "configuration": "<digest of scientific settings, clock and RNG policy>",
  "inputs": [{"id": "<partition ID>", "digest": "<content digest>"}],
  "parents": [{"id": "<upstream partition>", "key": "<verified key>"}],
  "output_contract": "<versioned schema and verifier>"
}
```

Record the full snapshot ID, repository revision and local changes,
executable hashes, tool versions, platform, worker counts, per-stage seeds
where applicable, timing and resource observations in the run receipt.
Include settings that can affect results in the key. Changes in scheduling
may be excluded only after worker-count equivalence is demonstrated.
Never key a stage solely on a Git commit, filename, mtime or file size.

1. Keep immutable objects under `objects/<key>/` and a receipt there with
   the key material, output paths, byte lengths, file and logical digests,
   row and key counts, bounds, masks, schema and validation results.
   Run logs live under `runs/<run-id>/`. An existing output alone proves
   nothing. A cache hit requires a matching verified receipt and intact
   required outputs. Missing, stale or corrupt objects trigger targeted
   repair. Invalid source inputs stop dependent work.
2. Use a single OS writer lock per store and bounded parallelism inside
   the run. Readers use only immutable published releases. Write private
   temporary files on the destination filesystem, close DuckDB, checkpoint
   any WAL, reopen read-only and validate before committing. Flush data
   and receipts, then atomically rename the completed directory. A failed
   attempt cannot be reused. Restart from verified partition boundaries.
3. Stage verified releases under `releases/<release-id>/`. A release ID
   covers the network, snapshot, terminal key and output contract. Maintain
   one atomic `current.json` mapping networks to immutable files. For
   `--all` replace the mapping only after both pass. A single-network run
   preserves the other mapping. Record the prior mapping for rollback.
   A no-op leaves release bytes, receipts and publication pointers unchanged.
4. A verified downstream object can survive cleanup of its intermediates.
   Resolve expected keys from manifests before scheduling work. Traverse
   upstream execution only when a requested result needs rebuilding.
   Never silently trust a missing dependency required by an executing stage.

## Resource and cleanup policy

`--threads`, `--memory-bytes`, `--scratch-bytes` and `--reserve-bytes`
are shared limits. Default to available logical CPUs, one coordinated
memory and spill budget, and a free-space reserve disclosed by the plan.
B0 measures representative pressure and records conservative defaults.
Count source staging, concurrent outputs, DuckDB temporary space, WAL,
publication copies, and the previous release on each affected volume.
Do not count the same retained file twice or assume copy-on-write savings.
If a peak is unknown, budget it explicitly before starting that stage.
Reduce concurrency or batch size where possible, then stop before
exhaustion. Recheck free bytes at partition boundaries.

Use a shared scheduler for Rayon, Polars and DuckDB so nested workers
cannot each claim the entire machine. Start with one Polars thread per
parallel Rust job and bounded DuckDB writers. Record cold and warm timing,
throughput and peak memory and temporary bytes separately from acquisition.

A cleanup plan lists only explicitly owned, regenerable intermediates.
Verify retained inputs and release receipts, account for all networks
sharing a cache, and reject symlinks, escaped paths, identity changes and
active references. Leave unknown files alone. Apply only
after B5 has verified clean recovery. The command has no authority over existing
research directories. Retirement of prior archives requires a separate
decision.

## Acceptance

B0 writes a versioned baseline.json for the verifier. Bind it to the
snapshot ID, scientific policy revision, network and output schema.
List the reference artifact digest, table and partition names, key order,
column rules, row counts, signatures and any required read-only reference
values for tolerant comparisons. Keep the baseline outside the build
store. An ordinary build performs internal checks and publishes only to
the local store. Full verification records a separate result tied to the
baseline and release IDs. A candidate that fails external comparison is
ineligible for distribution. Never replace the reference with that
candidate.

Freeze reference signatures and per-column rules before comparing outputs.
Check every published table, column type, key, null mask and multiplicity,
including source lineage. Order by declared stable keys, encode typed
values unambiguously and compare partition digests. For tables without a
unique key, sort complete typed rows and retain duplicates. A byte hash
identifies a specific DuckDB artifact. Logical equivalence must survive
changed storage order and compaction.

Require exact IDs, times, counts, source flags, observations, grades,
model selections and categorical decisions. Default to exact numeric
comparison. Any justified per-column floating-point tolerance must be
frozen before the run with units, absolute and relative limits. Compare
such columns row by row and report maximum differences. Never normalize
away changed missingness or lineage. Explicitly enumerate any permitted
volatile fields and compare their semantics separately. Reject unexpected
tables, omissions, duplicate hours, extrapolation, conservation failures
or unexplained differences. Preserve discrepancy samples and prevent
release approval on failure.

The release gate is a network-disabled rebuild from an empty store, with
the earlier work-package trees unavailable, followed by full verification,
a no-op rerun, targeted invalidation, interrupted recovery, a changed
worker count and cleanup followed by selective reconstruction. The
[execution plan](../exec-plans/20261230-cligen-build.md) assigns the
fixtures, evidence and gates to B0–B6.

## B1 fixture adapter

The first executable contract is `cligen-build-fixture-v1`. It accepts
only [synthetic snapshots](../../research/cligen-build/fixtures/inputs/snapshot.json).
Each input declares `id` (network/station/variable), a relative path,
length and SHA-256. Its file is an array of 26 nullable integers, one
per UTC interval start from 2024-02-28 23:00 through 2024-03-01 00:00.
The synthetic unit is a count. Offsets are zero. A target takes its
own observed value or the first available raw fallback in declared
order for that hour. No other inference is allowed. Reject uncovered
hours. Emit `series, utc_hour, value, origin` in lexical series and
integer UTC hour order. The fixture uses Unix hours. No calendar month
or year is eligible for climatology.

Each normalized input and each completed target is a Parquet object.
Assembly writes a standalone DuckDB with one `hourly` table per network.
Fixture verification uses a separate JSON baseline of sorted row digests
and the full source snapshot ID. Release IDs use the network projection
of that snapshot so changes to unrelated inputs preserve the other
publication. A run records the global ID. Use the B6 command for cleanup
application. B2–B5 implement actual intake and scientific verification.

## B2 portable intake

`cligen-snapshot` is the offline Rust migration and verification tool.
`export --repo ROOT --index FILE --output DIR` selects the pinned B0
input and decision groups from the migration index. The index is only
needed at export. The output uses independent copy-on-write files on
APFS by default. `--copy` requests physical copies. Fail on drift or
insufficient space. Never replace a published snapshot.
`verify --snapshot DIR/snapshot.json --expect ID` checks the portable manifest,
partition inventories and payload digests without opening the migration
sources. Pin the ID from the separate B2 acceptance receipt. Omitting
`--expect` only verifies internal consistency. Both export and sample
require a fresh destination and a fresh adjacent staging directory.
`sample --snapshot DIR/snapshot.json --output DIR` exports a
small, explicitly non-production relocation fixture from that snapshot.

The `cligen-snapshot-v1` manifest binds the B0 source ID, scope, source
group identities and sorted partition inventories. Paths are relative to
the snapshot root. Input identity includes SHA-256 and byte count.
Preserve absent requests separately from missing files. The snapshot
contains no prior climate databases, validation labels or model outputs.
Daily observations are fixed-width records in Parquet with station and
source tables. The fixture-only build adapter remains separate.

## B3 GHCN v4 candidate adapter

Use `cligen-build plan|build|verify --network ghcn --ghcn-kit DIR` with
the B2 `--snapshot` and an exclusive `--store`. Prepare the locked native
tools separately. The kit freezes executable kernels and recipe bytes.
Run on macOS with filesystem and network isolation. Require the B2 ID,
an initially empty store or a matching verified cache, and the B0 disk
budget. The adapter uses whole-network stage receipts. Finer invalidation,
joint release mapping and disposal remain later work. Only a private
candidate is created. A historical release is never a construction input.
Verify the candidate separately against B0. Report physical provenance
differences in full and withhold historical parity on any mismatch.

### B3 lineage comparison

Keep B0 strict verification unchanged. A B3 candidate may separately
pass a reconstructed-lineage check. Require the same 27 relations,
schemas and column order. Match all 25 scientific relations with B0
exactly, including hourly station signatures and masks. Check both
remaining relations as follows.

- `sources` must have identical source keys, multiplicity, station
  assignments and nulls. All observation, decision and predictor hashes
  must match. Rehash each changed file. Only the two tool preparation
  scripts (`station-expanded/bind.sh` and `station-rain-rebuild/bind.sh`),
  regenerated wind-vector partitions and the new weather intermediate
  may differ. Check historical binder hashes against revision `3823f2c2`.
  The only permitted binder edit redirects scratch for tool preparation.
- Compare all wind pairs and weather tables by typed multiset, including
  duplicate counts. Confirm the weather identity is derived from its
  actual inputs. Preserve separate digests for the kit and stage payloads.
- Recompute `identity.inputs_sha256` from the sorted candidate sources
  using the v4 rule. All other identity fields must match.
- Run the original Temple and sensor checks, the 13-hour storm audit,
  the dry and storm day controls, and Pensacola. Report every changed
  digest and retain the strict result independently. No tolerance
  applies to the B0 signatures. An unexplained difference fails this
  migration. Passing it grants no authority to replace or delete a release.

## B4 SNOTEL v3 candidate adapter

Use `cligen-build plan|build|verify --network snotel --snotel-kit DIR`
with an accepted B2 manifest and a dedicated store. Follow the
[operator guide](../../research/cligen-build/README.md#b4-snotel-v3-candidate).
The resource profile admits a cold store at 62 GiB available including
the 10 GiB reserve. Receipts cover the nine national stages, the kit,
the driver, the snapshot and each direct parent's key and payload hash.
Except for system resources, the sandbox allows reads of the kit,
snapshot, declared parent data and the private attempt. It denies network
access and writes outside the attempt. A repeat verifies cached content
before reporting reuse. Only the private candidate path is returned.

Derive the roster and support from the primary and supplementary AWDB
queues, response receipts, measurements and original screening rules.
Require the independently pinned panel hashes, the 11-element count
checks and the one-hour support correction at `1005:CO:SNTL`. Preserve
the fixed-offset clocks, interval-start solar assignment, October reset,
mask meanings, precipitation pulse exclusion, model policies, I7 donors
and Porter Canyon reconciliation. Verify the newly built predecessors
inside assembly. Never read a previous SNOTEL database or validation
fixture to produce the candidate.

### SNOTEL reduction audit

The original SNOTEL extraction of the national summaries skipped the
single-thread setting before `daily`. B4 retains that setting for the
summary queries. Keep the B0 result intact and report every differing
relation. A separate diagnostic checks for order-dependent floating-point
differences without authorizing a tolerance or changing any release.

1. Require the B0 table inventory, schemas, keys, row and null counts,
   hourly partition signatures and masks, and the exact Porter Canyon
   ledger. All relations outside `daily`, `daily_controls`, `monthly`,
   `monthly_change`, `observed_monthly` and `wind_sectors` must match
   the original signatures exactly.
2. Recompute these six relations independently from the frozen final
   hourly values, station metadata, factors and controls with one
   reduction thread. Recompute Porter peak means on station-only
   support as in the original upgrade. Pin the reference file, recipe and recalculated
   database digests. Compare all typed rows by key. Require exact
   equality, including the derived views.
3. Against the historical summaries, check every key, non-floating
   value and null position exactly. Reject nonfinite values. Report
   changed floating-point counts, maxima and example keys by column.
   The diagnostic cannot promote a candidate that differs from B0.

The shared national runner can read the recorded B3 cache across this
refactor. The old driver identity is eligible only for the original
snapshot, kit and stage when the recomputed key with its verified
parents equals the accepted B3 key. Require the original payload
digest and receipt as well. A new graph uses the current driver.

## B5 local national publication

With both kits, `--all` builds SNOTEL then GHCN serially in a single
national store. A single-network build in that store preserves the
unselected entry. Use `plan`, `build` and `verify` with the same kit
selection. Keep the B3/B4 single-kit candidate commands available.
Validate both requested terminal objects before changing `current.json`.
Write immutable files and receipts below `releases/<release-id>`, save
the previous mapping and replace the mapping atomically. Bind release
identity to the network, schema, snapshot, terminal key and file digest.
A verified no-op must leave these files untouched. Local releases are
private pending external comparison. The B0 distribution gate stands.

Use `--rayon-workers N` to change the station kernels' Rayon pools
within each kit's normal limit. Include the override in the execution
key and reject old kits that ignore it. This does not resize explicit
GHCN screen pools, Polars or SQL recipes. Supply both kit paths for
local publication even when selecting one network. Use one writer lock
and immutable same-volume hard links to avoid duplicating terminal
files. A writable copy requires a separate export. Reserve 22 GiB for
SNOTEL, 27 GiB for GHCN, 5 GiB for WAL and spill, and an additional
10 GiB for SNOTEL's archive transition while it runs. Serial peak
including the 10 GiB reserve is 64 GiB for an empty store. This
replaces the B0 estimate only for this measured, serial layout.

## Hourly Parquet export

The [QP3 adapter](../../research/cligen-build/hourly/README.md) consumes the
B5 pair through verified E2 station partitions. Keep this downstream
store separate from B5 so exporter changes never invalidate reconstruction.
Expose `plan`, `build` and `verify`. Pin the B5 files, station metadata
and E2 catalog, bind station keys to local inputs, schema, profile and
implementation, and verify file contents on reuse. Publish a complete
pair by switching a single local pointer after all stations pass the
[reader contract](SPEC-QUANTIZED-PARQUET.md). No external publication.

## B6 intermediate retirement and restoration

`clean --intermediates` remains a preview. Pass `--apply PLAN_ID`
only to this command to recompute the preview under the store writer
lock. Bind it to the canonical store, snapshot, selection, current
release mapping, validated receipts and owned payload identities.
Refuse a changed preview, unsafe links, active writer or unverifiable
retained data. Retain receipts, terminal objects, releases and work
directories. Omit dependencies shared with an unselected network.
Report logical bytes separately from filesystem space actually freed.

For a paired national store supply both kits and the original worker
settings. A pruned stage retains its key and output digest so a valid
release can be reused without rebuilding its intermediates.
`build --network NAME --restore STAGE` requests reconstruction of a
specific intermediate from verified inputs and required parents.
Restoration cannot replace a published file or change its receipt.
The national source snapshot stays frozen. Use changed fixtures for
partition-level dependency tests. Their timing measures the scheduler
and fixture kernels only.

The B5 adapter keys are eligible for maintenance only when the
[recorded kit, snapshot, stage and output](../../research/cligen-build/paired/b5.json)
match and the complete key can be recomputed with the B5 driver.
The release mapping must agree with the requested graph. Cleanup
detaches payloads individually by rename after writing retirement
markers bound to retained receipts. A cut during removal can leave
private diagnostic files. A new plan covers remaining attached
payloads. Current, prior and unselected releases remain untouched.

The restore command requires the original stage directory and receipt.
An intentionally retired payload or missing selected data directory
can be rebuilt. Reconstruction proceeds in dependency order and
requires byte-identical output. Reject a physically different replay.
For a different lineage build a new store and rerun external audits.
Report retirement separately from cache reuse and successful
reconstruction. Keep the strict historical distribution gate unchanged.

The one-command process can reuse a verified SHA-256 for read-only,
multiply linked DuckDB files with the same device, inode, size and
nanosecond modification and change times. Keep the descriptor open
until process exit. The next invocation verifies contents anew.
