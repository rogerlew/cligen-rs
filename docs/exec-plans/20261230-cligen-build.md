# Rebuild the two climate archives from a portable snapshot

## Purpose / Big Picture

An operator with a checkout and the declared data can build either network
offline, interrupt it, resume and verify the result against today's
published science. A second run explains why it can skip work. Changing
one measurement rebuilds only affected partitions in the fixture graph.
National builds use the frozen snapshot and whole-network stages.
Disk reclamation comes after proof of recovery.

## Progress

- [x] 2026-12-30 18:00 UTC. Recorded the [design and local evidence](../work-packages/20261230-cligen-build-design/package.md) and proposed [CLI and data contract](../specifications/SPEC-CLIGEN-BUILD.md).
- [x] 2026-12-30 18:26 UTC. [B0](../work-packages/20261230-cligen-build-b0/package.md) froze the inventory, signatures and disk budget.
- [x] 2026-12-30 18:53 UTC. [B1](../work-packages/20261230-cligen-build-b1/package.md) verified the Rust planner, receipts, recovery and publication on fixtures.
- [x] 2026-12-30 19:34 UTC. [B2](../work-packages/20261230-cligen-build-b2/package.md) verified portable intake, daily parity and relocation.
- [x] 2026-12-30 21:00 UTC. [B3](../work-packages/20261230-cligen-build-b3/package.md) matched all 25 GHCN scientific relations and verified reconstructed provenance. The historical identity differs.
- [x] 2026-12-30 21:36 UTC. [B4](../work-packages/20261230-cligen-build-b4/package.md) rebuilt SNOTEL v3. All 652 hourly signatures matched. Six summaries reproduced exactly under serial recalculation and differ from the historical parallel reductions.
- [x] 2026-12-30 23:19 UTC. [B5](../work-packages/20261230-cligen-build-b5/package.md) rebuilt both networks independently and as an atomic private pair. All station signatures matched. Both external audits explained the strict differences. Repeat and verify reused all 24 stages.
- [x] 2026-12-30 23:39 UTC. [B6](../work-packages/20261230-cligen-build-b6/package.md) matched fresh builds after fixture edits and interruption. The national rehearsal retired 22 intermediates and recovered GHCN intake byte for byte.

## Surprises & Discoveries

At design time the published [GHCN](../work-packages/20261230-ghcn-rain-rebuild/package.md)
and [SNOTEL](../work-packages/20261230-snotel-porter/package.md) files
passed existing checks. Existing replay commands can verify an old
destination without building it. The GHCN v4 script also consumes v3
and a weather database. SNOTEL v3 upgrades v2, which upgrades v1.
Both networks reuse I7 storm donors. The SNOTEL intake requires queues
and JSON sidecars as well as readings. The GHCN daily controls survive
locally as a separate DuckDB. None of these observations proves a clean
build. The design machine had approximately 18 GiB free at inspection.
Measure again before staging anything.

B0 found all fixed-width daily source lines and 42 separate cutoff caches.
Preserve the original v3 alignment for the v4 veto. GHCN records physical
intermediate hashes in logical provenance. B3 must report any mismatch
and resolve it before claiming parity. SNOTEL clips one initial hour at
1005:CO:SNTL. The reference includes that correction.

B3 reproduced the original climate factors with a single writer. Wind
partitions and the weather DuckDB can encode identical rows differently.
The full accumulation join exceeded the spill allowance. Partitioning by
station kept the check bounded without discarding any accumulation.

The historical SNOTEL publisher omitted the single-thread instruction
immediately above the daily summary. Two parallel rehearsals diverged
in the last digits. Preserving the serial setting makes the summary
calculations reproducible. Porter peak averages use the original
station-only join after reconciliation.

## Decision Log

- 2026-12-30. Preserve the B0 strict comparison. For SNOTEL additionally
  [recompute summaries](../specifications/SPEC-CLIGEN-BUILD.md#snotel-reduction-audit)
  from historical final hours and compare every value exactly. This is
  independent evidence for B5. It does not change the B0 release gate.

- 2026-12-30. Keep the strict B0 result separate from the B3
  [lineage audit](../specifications/SPEC-CLIGEN-BUILD.md#b3-lineage-comparison).
  Require independent typed comparisons for regenerated data and
  pinned identities for the two binder edits. Keep releases unchanged.

- 2026-12-30. Export unchanged inputs as independent APFS clones on
  the research volume. Preserve all GHCN-Daily flags in fixed-width
  Parquet. Pin the accepted ID separately from the movable directory.

- 2026-12-30. Use an independent Rust package at `research/cligen-build/`
  with a locked dependency graph. Keep the generator workspace separate.
  Reuse scientific kernels and SQL. Make the build graph explicit in Rust.
- 2026-12-30. First reproduce the established releases. Preserve their
  semantics and single-file reader interfaces. Keep acquisition separate
  and offline execution mandatory for parity testing.
- 2026-12-30. Treat prior databases as read-only verification evidence.
  GHCN daily is a source of observations to preserve and export in B2.
  Retain all existing caches pending proof of recovery.

## Outcomes & Retrospective

B1 passed on synthetic stations. The first run executed 12 partitions,
the repeat zero. Two B2 exports produced identical manifests. The
offline reader verified 215,316 payloads and relocated a nine-file
sample with the historical directories denied. Reproduce intake with
the [B2 commands](../../research/cligen-build/README.md#b2-portable-intake).
B3 ran all 15 stages in 1,099.963 seconds and reused all 15 in
145.726 seconds. The 1,077 station signatures and 213,529,709 hourly
rows matched B0. All 711 changed hashes were accounted for. The strict
comparison still differs in sources and identity. Keep the candidate
private and retain the historical databases for B5. After the approved
build-cache cleanup and B3, 39.5 GiB remained available.

The [GHCN operator guide](../../research/cligen-build/README.md#b3-ghcn-v4-candidate)
covers the offline build and the separate comparison.
The [SNOTEL guide](../../research/cligen-build/README.md#b4-snotel-v3-candidate)
covers the nine stages, strict audit and recalculation. The B4 cold
build took 410.939 seconds. A repeat verified and reused all nine stages
in 139.910 seconds. A separate verify took 127.098 seconds.
B5 used a 64 GiB serial budget with immutable hard-linked releases
and the existing read-only inputs. B0 estimated 96 GiB with transient
publication copies and 108 GiB with concurrent construction. Those
layouts were not tested. Use the [B5 operator guide](../../research/cligen-build/README.md#b5-local-release-pair)
for the real national store.
The B6 rehearsal reduced the disposable store from 41,058,968 to
13,264,960 KiB. APFS shared most blocks with B5. Free space increased
by 681,082,880 bytes. The paired repeat took 89.797 s with zero rebuilds.
The fixture rebuilt three, four and six of twelve partitions for local,
donor and shared changes. Future national snapshots still need finer
dependency tracking to achieve that granularity.

## Context and Orientation

A snapshot is the immutable inventory of source observations and supporting
data. A partition is the smallest independently verifiable unit of work.
A receipt records what produced a partition and what was checked. A store
holds disposable work and immutable outputs, outside the snapshot.

Start with `research/ghcn-rs/`. For GHCN trace `station-expanded/replay.sh`,
`station-climate/replay.sh` and `station-rain-rebuild/replay.sh` back to
the national screen, precipitation roster, station clocks and forcing
caches. For SNOTEL trace `snotel/climate/build.sh`, `snotel/climate/i7/replay.sh`
and `snotel/climate/porter/replay.sh` back to `snotel/screen-input.sql`
and packed AWDB. Read [GHCN climate](../specifications/SPEC-STATION-CLIMATE.md)
and [SNOTEL climate](../specifications/SPEC-SNOTEL.md#station-climate-archive)
before defining any transformation. Do not execute historical benchmark
scripts or import their workspaces.

## Plan of Work

Each B package gets a dated record under `docs/work-packages/` when
execution begins. Prefix its slug with `cligen-build-b` and the number.
Keep this plan current and remove completed roadmap rows as they close.

### B0 — Inventory before any migration

Walk both dependency graphs down to observations, decisions, tools and
external forcing. Record a producer, consumers, identity, byte count and
retention policy for every dependency. Distinguish reproducible derivatives
from irrecoverable inputs. Identify export routes for the GHCN daily
record and any predictor trapped in a validation directory. Document the
exact frozen I7 donor panel and station screening populations.

Use read-only DuckDB queries to inventory tables, types, keys, masks and
calendar support. Freeze logical reference signatures and exceptional
column rules, the exact source revisions and immutable regression fixtures.
Estimate storage by volume from measured partitions including spill, WAL,
existing files and concurrent builds. Demonstrate the estimates on a small
example. Exit with reviewed dependency and retention manifests, reference
rules, a disk budget and a named resolution for every absent input.
Do not delete anything to make the estimate fit.

### B1 — Build engine on small fixtures

Implement the CLI contract, versioned manifests, key calculation, graph
validation, resource scheduling, atomic receipts, writer lock and local
publication. Use tiny deterministic synthetic fixtures with two networks,
one shared predictor, a cross-station donor, independent variables and a
leap boundary. Run `plan` before and after a build. Require zero execution
on the second build and a precise explanation for every invalidation.
Inject failures before and after commit, corrupt an output, change a
dependency and attempt concurrent writers. A failed operation must leave
the prior release readable. Keep cleanup preview-only.

### B2 — Portable sources and predictor caches

Provide versioned Rust importers or exporters for each B0 input. Capture
all needed sidecars and absence evidence. Translate the retained daily
records without dropping trace codes, measurement flags or station
metadata. Compare the resulting daily queries with the original archive.
Separate immutable predictor inputs from computed features and remove
runtime dependencies on absolute paths, earlier workspaces and online
fetches. Copy a small snapshot to a second path. With network access
disabled, require identical keys, calendar counts and masks. Removing
one sidecar must identify exactly which input needs restoration.

### B3 — GHCN v4

After B1 and B2, migrate the GHCN stages from sources through screening,
donors, weather, daily controls, revised precipitation ingestion, I7 and
assembly. Preserve the reviewed weather exclusions and the corrected
hourly ingestion policy. Exercise boundaries, leap days, Temple, Pensacola,
dry-control conflicts and severe storms. Compare all tables against the
v4 reference using B0 rules. Require 1,077 stations, 213,529,709 hourly
rows and exact observed and imputed masks. Prove the old weather and v3
databases can be absent during construction.

### B4 — SNOTEL v3

B4 also depends on B1 and B2 and can proceed independently of B3 within
the disk budget. Replace the fixture roster dependency with reproducible
screening. Carry primary and secondary AWDB data, interval conventions,
daily precipitation controls, solar, moisture and wind policies, 139 I7
estimates and the Porter Canyon reconciliation into one build. Exercise
October resets, partial sensor histories and missing elements. Require
652 stations, 111,898,266 hourly rows, exact flags and parity at Porter
Canyon and the other 651 sites without a v1 or v2 database.

### B5 — Clean rebuild and equivalence

Use a clean checkout with pinned dependencies already available. Mount
only the documented source snapshot read-only and an empty writable
store. Deny network access and hide historic raw directories, reference
databases and cached outputs. Build each network alone and both together.
Introduce the external baseline only to the verifier. Compare every
table and produce a portable difference report. Repeat with a different
worker count and relocated inputs. Exercise downstream readers using
only the resulting single files. Require independent review of the clean
build evidence, zero unexplained differences and a successful no-op pass.

### B6 — Incremental performance and cleanup

Use disposable copies of the B5 store. Benchmark cold, no-op, one local
change, one donor change, a shared grid change, forced interruption and
single-partition loss. Record partitions executed, elapsed time, bytes
read and written, peak memory and peak temporary disk. Compare results
to a full rebuild of each changed fixture. Test that an unrelated
network stays untouched and a changed donor reaches all dependent sites.
Enable cleanup application only after B5. Check the preview against
actual reclaimed space. Reject stale plans, links, active work and
shared live dependencies. After pruning, repeat a no-op, then reconstruct
a selected output from retained inputs and verify equivalence. Do not
remove historical work-package data as part of this test.

## Concrete Steps

From the repository root, these read-only commands locate the reference
archives on the design machine. Set `PATH` to an installed DuckDB 2.0.1
CLI if the local research installation is unavailable.

```sh
pk=docs/work-packages
export PATH="$PWD/$pk/20261226-ghcn/raw/hourly/national/bin:$PATH"
gh="$pk/20261230-ghcn-rain-rebuild/raw/output/climate.duckdb"
sn="$pk/20261230-snotel-porter/raw/snotel-climate-v3.duckdb"
df -h .
for db in "$gh" "$sn"; do
  duckdb -readonly -csv "$db" -c 'SELECT * FROM identity; SELECT count(*) FROM stations; SELECT count(*) FROM hourly;'
done
```

Run the following interface against the B1 synthetic fixtures. For real
networks use the B3, B4 and B5 guides linked above. `INPUTS`
and `STORE` are operator-supplied absolute paths to separate directories.
`REFERENCE` points to the separately mounted verifier baseline directory.
For B1 the fixture directory supplies the baseline. Put DuckDB 2.0.1 on
PATH or set `CLIGEN_BUILD_DUCKDB` as described in the [operator guide](../../research/cligen-build/README.md).

```bash
REFERENCE="$PWD/research/cligen-build/fixtures"
INPUTS="$REFERENCE/inputs"
STORE="$PWD/research/cligen-build/store"
export CARGO_TARGET_DIR="$PWD/research/cligen-build/target"
cargo build --release --locked --offline --manifest-path research/cligen-build/Cargo.toml
exe=research/cligen-build/target/release/cligen-build
args=(--snapshot "$INPUTS/snapshot.json" --store "$STORE")
"$exe" plan --all "${args[@]}" --json
"$exe" build --all "${args[@]}"
"$exe" verify --all "${args[@]}" --full --baseline "$REFERENCE/baseline.json"
"$exe" build --all "${args[@]}"
"$exe" clean --all "${args[@]}" --intermediates
```

With a single kit, national adapters build private candidates. With
both kits they build a private release mapping, even when selecting
one network. The B5 external checks run separately from cache verification.
The fixture full comparison is separate from national audits. For a
paired national store use both kits and follow the
[cleanup and recovery guide](../../research/cligen-build/README.md#b6-cleanup-and-recovery).

## Validation and Acceptance

Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`
and `cargo test` at repository root. Repeat in
`research/cligen-build/` with locked dependencies and run all affected
scientific crate tests. Check clock and coverage before every expensive
execution. Apply the [repository review policy](../../AGENTS.md) to the
implementation, calculations, grades and full rebuild evidence. Close
each package only after recording its gates and review disposition.

## Idempotence and Recovery

Rerun `plan` after failure, inspect the invalidation reason, restore a
missing immutable input by digest or free sufficient space outside the
protected set, then rerun the identical `build` command. Keep failed
staging separate. No manual deletion of a published output is a retry
step. If the public mapping is stale, verify the last known good
immutable release before atomically restoring its mapping.

## Artifacts and Notes

Commit small manifests, aggregate checks, fixture contracts, timing
summaries, discrepancy reports and review records in the owning package.
Keep input data, binaries, stores, per-row differences and private
machine paths out of Git. Use snapshot-relative identifiers. Record a
failed gate honestly and preserve the last verified release.

## Interfaces and Dependencies

[Build specification](../specifications/SPEC-CLIGEN-BUILD.md) governs the
CLI, store and manifests. Use stable Rust, the pinned DuckDB engine,
Rayon and Polars. Record compiler, dependency lockfiles and native tool
versions. Existing Bash, BSD sed, jq and Node acquisition paths may be
needed to prepare the initial snapshot. Remove them from the offline
execution path or declare and pin any remaining runtime explicitly.

Revision 2026-12-30. Initial plan records B0–B6 and separates the design
from the pending clean-build demonstration.

Revision 2026-12-30 B0. Recorded the measured inventory, publication
assumptions and strict provenance risk before starting the build engine.

Revision 2026-12-30 B1. Recorded verified engine capabilities, runnable
fixture commands and the boundary between synthetic and real inputs.

Revision 2026-12-30 B2. Recorded portable input verification, relocation,
the operator commands and outstanding production build budgets.

Revision 2026-12-30 B3. Recorded the GHCN rebuild, verified reuse and
the distinction between scientific parity and historical provenance.

Revision 2026-12-30 B4. Recorded the deterministic SNOTEL calculation,
independent verification, observed historical differences and timings.

Revision 2026-12-30 B5. Recorded the serial admission budget,
the private paired release interface and independent equivalence checks.

Revision 2026-12-30 B6. Recorded measured change propagation, physical
recovery requirements and the difference between logical payload size
and space recovered on a shared volume.
