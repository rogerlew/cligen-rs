# cligen-build

For hourly Parquet from an existing B5 pair and lossless E2 station
records, use the [hourly export adapter](hourly/README.md).

The B1 engine runs the [two-network fixture](fixtures/inputs/snapshot.json).
It needs Rust 1.95, cached dependencies for the locked offline build, and
the DuckDB 2.0.1 CLI (8d78114e90) with built-in Parquet. On the research
machine, from the checkout root, the local tool can be selected explicitly.

```bash
export CLIGEN_BUILD_DUCKDB="$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national/bin/duckdb"
```

Otherwise put the pinned `duckdb` on PATH. From this package directory,
run the example in Bash. The store is local and ignored by Git.

```bash
export CARGO_TARGET_DIR="$PWD/target"
cargo build --release --offline --locked
exe=target/release/cligen-build
args=(--snapshot fixtures/inputs/snapshot.json --store store --all --json)
"$exe" plan "${args[@]}"
"$exe" build "${args[@]}"
"$exe" verify "${args[@]}" --full --baseline fixtures/baseline.json
"$exe" build "${args[@]}"
"$exe" clean "${args[@]}" --intermediates
```

A fresh plan schedules 12 partitions. The second build reuses all 12.
Inspect `store/current.json` for the release IDs. Each database lives at
`store/releases/<release_id>/climate.duckdb`. The reports give paths
relative to the store. For a single network replace `--all` with
`--network ghcn` or `--network snotel`. All commands run offline.
`--json` emits one compact object. The default is indented JSON.

### Execution and recovery

- `plan` validates declared sources and receipts without writing. Check
  `resources.admissible` before starting. The plan can explain a resource
  shortfall even when execution would fail. Read estimates cover the
  stage inputs. Cache checks and run metadata add I/O.
- `build` takes the OS lock and repeats planning. Rerun after interruption.
  It keeps old releases and private failed attempts. Cache repair moves
  damaged objects under the run directory. Keep those for diagnosis.
  A no-op still writes a run report. It leaves object receipts, publication
  pointers and releases unchanged.
- `verify` checks the selected current mapping, receipt, file hash,
  reopened schema, rows, time axis, missingness and logical signature.
  `--full --baseline FILE` additionally checks every declared input and
  the separately frozen snapshot and network signatures.
- `clean --intermediates` lists the eligible Parquet files and total bytes.
  A network-specific preview protects objects used by the other current
  release. See the B6 application command below.

The scheduler defaults to available CPUs, 1 GiB shared memory, 256 MiB
scratch and a 10 GiB free-space reserve. Use `--threads`, `--memory-bytes`,
`--scratch-bytes` and `--reserve-bytes` to change these limits. Each active
job reserves 128 MiB memory and 8 MiB scratch with one DuckDB thread,
64 MiB database buffer limit and no spill. These are fixture allowances.
They govern admission, not process-wide OS quotas. Each partition reserves
1 MiB for Parquet or 8 MiB for DuckDB. Publication reserves another copy.

The [build contract](../../docs/specifications/SPEC-CLIGEN-BUILD.md)
defines the input and output schemas. This fixture only tests data movement,
dependency tracking and publication. The [GHCN adapter](#b3-ghcn-v4-candidate) runs the national scientific kernels.

### Development checks

```bash
cargo fmt --check
cargo clippy --locked --offline --all-targets -- -D warnings
cargo test --offline --locked
```

Run the ordinary debug tests to include commit-boundary fault injection.
The tests use disposable stores. The release binary ignores the debug
fault environment variable.

## B2 portable intake

Run the following from the checkout root. Use the same pinned DuckDB CLI
as above. The portable reader needs the executable, DuckDB and the entire
snapshot directory. The [acceptance receipt](../../docs/work-packages/20261230-cligen-build-b2/artifacts/acceptance.json)
supplies a trusted ID. Keep it separate from any data copy under test.

```bash
src=research/cligen-build
b2=docs/work-packages/20261230-cligen-build-b2
export CARGO_TARGET_DIR="$PWD/$src/target"
cargo build --release --locked --offline --manifest-path "$src/Cargo.toml" --bin cligen-snapshot
exe="$CARGO_TARGET_DIR/release/cligen-snapshot"
snapshot="$b2/raw/portable/snapshot.json"
id=$(jq -er .receipt.snapshot_id "$b2/artifacts/acceptance.json")
"$exe" verify --snapshot "$snapshot" --expect "$id"
```

After moving the directory, change `snapshot` to the new manifest path.
Verification reads every payload and checks the request queues, sidecars,
calendar probes and inventory. Without `--expect` it checks internal
consistency alone. Restore a damaged file at its reported relative path
with the expected SHA-256 and verify again. Keep unrelated files, even
logs, outside the snapshot. The B1 fixture runner still takes its own
synthetic inputs. B3 consumes the GHCN inputs and B4 consumes SNOTEL.

### One-time migration from the B0 machine

Only export needs the historical checkout. Use the B0 `index.tsv`, or
regenerate it with [B0 replay](../ghcn-rs/build-audit/replay.sh) and
select `index.tsv` in its printed audit directory. The exporter checks
the pinned source groups and the frozen station bounds from
`20261230-ghcn-climate/raw/sites.csv` used only to test daily controls.
Choose a fresh destination with an existing parent. This example uses
the variables above and creates a separate copy.

```bash
index=docs/work-packages/20261230-cligen-build-b0/raw/index.tsv
out="$b2/raw/second-export"
"$exe" export --repo . --index "$index" --output "$out"
"$exe" verify --snapshot "$out/snapshot.json" --expect "$id"
```

The default requires a common APFS volume. Use `--copy` for physical
copies, including migration to another filesystem. Allow the indexed
input size for that mode plus 4 GiB of conversion space and the default
10 GiB reserve (`--reserve-bytes`). Hashing uses Rayon. Set `--threads`
to limit workers. DuckDB uses up to eight threads, a single writer thread
per daily export, an 8 GiB buffer limit and no spill. Failed nonempty
`.partial` directories stay available for diagnosis. Choose a fresh
destination for a retry. Verify an existing export in place.

On macOS, run the relocation test with `jq` and `sandbox-exec`. Use a
fresh proof directory outside `docs/work-packages`. The script moves
one sidecar in its second disposable copy, then restores and retests it.

```bash
bash research/cligen-build/relocation.sh "$snapshot" "$PWD/target/b2-proof"
```

## B3 GHCN v4 candidate

Use the B2 snapshot from above with a **new, dedicated local store**.
Run these commands in Bash at the checkout root on macOS. The B3 profile
uses the pinned DuckDB CLI, Rust 1.95, cached locked dependencies for
both research crates, BSD sed, patch, shasum and sandbox-exec. Use a
volume with at least 56 GiB free after tool preparation. This includes
10 GiB of reserve. Keep the store and kit separate from the snapshot.
Use the same kit for retries.

```bash
set -euo pipefail
src=research/cligen-build
b2=docs/work-packages/20261230-cligen-build-b2
b3=docs/work-packages/20261230-cligen-build-b3
snapshot="$PWD/$b2/raw/portable/snapshot.json"
kit="$PWD/target/b3-tools"
store="$PWD/$b3/raw/build"
exe="$PWD/$src/target/release/cligen-build"
mkdir -p "$b3/raw" target
CARGO_TARGET_DIR="$PWD/$src/target" cargo build --manifest-path "$src/Cargo.toml" --offline --release --locked
# Prepare once, in a fresh destination. This also runs the bound kernel tests.
bash "$src/ghcn/compile.sh" "$kit"
args=(--network ghcn --ghcn-kit "$kit" --snapshot "$snapshot" --store "$store" --json)
"$exe" plan "${args[@]}" > "$b3/raw/plan.json"
"$exe" build "${args[@]}" > "$b3/raw/build.json"
"$exe" verify "${args[@]}" > "$b3/raw/verified.json"
db="$store/$(jq -er .candidate.path "$b3/raw/verified.json")"
```

Tool preparation invokes the historical Rust kernel binders in new
directories. It compiles and tests offline, then collects the frozen
programs and recipes. It reads no observation or prior release.
The runtime consumes the prepared kit. It rehashes the B2 inputs, checks
calendar and sidecar evidence, then runs each stage with the network
disabled and writes restricted to a fresh attempt. The scheduler runs
one national stage at a time. Screening uses available CPUs. Other
Rust kernels use eight Rayon workers with one Polars thread each.
DuckDB uses the bounded batch settings in the recipes.

Stage keys include the kit, adapter, snapshot, parent keys and verified
parent payload digests. A cold plan cannot know intermediate file hashes
yet. Pending keys are provisional. On interruption, inspect
`runs/<stage>-<attempt>/stage.log` and repeat the same build command.
Completed objects stay intact. A corrupt receipt or changed payload
fails verification. Recover the affected object from a trusted copy
or build in a fresh store. Switching kits conservatively invalidates
the network. The final DuckDB is an independently readable candidate.
The operator controls distribution. No existing database is replaced.

### Independent comparison

Keep verification separate from the sandbox that builds the candidate.
The B0 verifier uses the pinned DuckDB CLI on PATH, Node 26 and jq.
Use a fresh report directory. A strict mismatch exits 6 after recording
`comparison.json` and the exact source differences. If the only changes
are the provenance columns, run the additional lineage audit. It
requires the original weather workspace and the B2 Git revision.

```bash
pk=docs/work-packages
ref="$pk/20261230-ghcn-rain-rebuild/raw/output/climate.duckdb"
old="$pk/20261230-ghcn-multivariate/raw"
report="$PWD/$b3/raw/independent"
PATH="$kit/tools:$PATH"
status=0
bash "$src/ghcn/verify.sh" "$db" "$report" "$ref" || status=$?
case $status in
  0) echo "Exact B0 match" ;;
  6) bash "$src/ghcn/lineage.sh" "$b3/raw/verified.json" "$kit" "$report" "$old" "$store" ;;
  *) exit "$status" ;;
esac
```

Alternatively, start both checks in a fresh report directory with a
single command. This overlaps the strict audit with the wind and weather
comparisons. The six-argument form runs the strict verifier itself.

```bash
bash "$src/ghcn/lineage.sh" "$b3/raw/verified.json" "$kit" "$report" "$old" "$store" "$ref"
```

The second audit verifies replacement hashes, typed weather rows, wind
vectors, and the source names, stations and metadata. A successful
lineage audit still leaves the historical digest differences on record.
See the [work package](../../docs/work-packages/20261230-cligen-build-b3/package.md)
for the exact results and release status.

## B4 SNOTEL v3 candidate

Use Bash from the checkout root on macOS. Use the same toolchain as B3
and the locked dependencies for `research/ghcn-rs/snotel`. Check that
the pinned DuckDB CLI is on PATH. Prepare a fresh tool directory once.
Allow at least 62 GiB free on the build volume after tool preparation,
including the 10 GiB reserve. Keep the store separate from the kit and
snapshot. The build accepts only the approved B2 snapshot.

```bash
set -euo pipefail
src=research/cligen-build
pk=docs/work-packages
b4=$pk/20261230-cligen-build-b4
snapshot=$PWD/$pk/20261230-cligen-build-b2/raw/portable/snapshot.json
kit=$PWD/target/b4-snotel
store=$PWD/$b4/raw/candidate
exe=$PWD/$src/target/release/cligen-build
mkdir -p target "$b4/raw"
CARGO_TARGET_DIR="$PWD/$src/target" cargo build --offline --release --locked --manifest-path "$src/Cargo.toml"
bash "$src/snotel/compile.sh" "$kit"
args=(--network snotel --snotel-kit "$kit" --snapshot "$snapshot" --store "$store" --json)
"$exe" plan "${args[@]}" > "$b4/raw/plan.json"
"$exe" build "${args[@]}" > "$b4/raw/candidate.json"
"$exe" build "${args[@]}" > "$b4/raw/repeat-build.json"
"$exe" verify "${args[@]}" > "$b4/raw/repeat-verify.json"
db="$store/$(jq -er .candidate.path "$b4/raw/candidate.json")"
```

Tool preparation patches a private copy of the existing Rust kernels,
runs their tests and freezes the executables, SQL, adapter and check
digests. The cold build screens the AWDB queues and readings, projects
the original observations, reconstructs temperature, derives sensor
support, fills precipitation, solar, wind and humidity and assembles
the database. Each stage has its own sandbox. All stages use ten Rayon
workers and one Polars thread per worker for Rust kernels. The DuckDB
recipes set their own thread counts with at most 4 GiB of spill per
process. The final summaries use serial floating-point reductions.

After an interruption, reuse the kit and repeat `build`. Check
`runs/<stage>-<attempt>/stage.log` on failure. Retrying assembly starts
with the verified station series. The temporary v1 and v2 files are
created and checked inside this attempt. The resulting standalone v3
file stays private. No release mapping changes.

### SNOTEL independent checks

The separate verifier requires Node 26 and read-only access to the
historical SNOTEL v3. Use a fresh directory and a new replay filename.
Strict B0 differences produce exit 6 and a report. The supplementary
check recalculates summaries directly from the historical hourly rows.
It requires exact agreement with that calculation and reports every
affected field against the historical aggregates. A successful replay
leaves the original B0 verdict in effect.

```bash
ref=$pk/20261230-snotel-porter/raw/snotel-climate-v3.duckdb
report=$b4/raw/audit
serial=$b4/raw/serial.duckdb
export PATH="$kit/tools:$PATH"
status=0
bash "$src/snotel/verify.sh" "$b4/raw/candidate.json" "$store" "$report" "$ref" || status=$?
case $status in
  0|6) ;;
  *) exit "$status" ;;
esac
bash "$src/snotel/reference.sh" "$ref" "$serial"
node "$src/snotel/reductions.mjs" "$report" "$db" "$ref" "$serial"
jq -e '.strict_b0 and .controls_match' "$report/comparison.json"
```

The last command deliberately returns nonzero on a strict difference.
See the [B4 evidence](../../docs/work-packages/20261230-cligen-build-b4/package.md)
for the comparison and publication status.

## B5 local release pair

Prepare the two kits as above from the same checkout. Both must use
the same DuckDB executable. Keep the B2 snapshot, kits and store in
separate directories. Use a fresh local filesystem that supports
hard links. Allow 64 GiB free for a clean pair in addition to the
inputs and toolchain. This includes the 10 GiB reserve.

```bash
src=research/cligen-build
cargo build --offline --locked --release --manifest-path "$src/Cargo.toml"
cli="$src/target/release/cligen-build"
args=(--all --snapshot "$snapshot" --store "$store" --ghcn-kit "$ghcn_kit"
      --snotel-kit "$snotel_kit" --rayon-workers 6 --json)
"$cli" plan "${args[@]}" >plan.json
jq -e '.status=="ok" and .resources.admissible' plan.json
"$cli" build "${args[@]}" >build.json
"$cli" build "${args[@]}" >repeat.json
"$cli" verify "${args[@]}" >verify.json
```

Passing both kits selects local publication. Use `--network snotel` or
`--network ghcn` in place of `--all` with both kits to update one entry
and preserve its sibling. Passing just the matching kit still selects
the older candidate-only command. The pair runs serially under one
writer lock. It verifies the shared B2 snapshot once per invocation.
Each network gets its own calendar and mask checks. The optional
`--rayon-workers` overrides the station kernels' Rayon defaults of 8
for GHCN and 10 for SNOTEL. A joint override must be between 1 and 8.
The GHCN initial screen has its own CPU pool. SQL and Polars retain
their recipe settings. A changed override selects new stage keys.

Read `current.json` **once** for both entries. Resolve each
`release_id` to `releases/<release_id>/climate.duckdb`. Both files
are immutable, read-only hard links to verified terminal objects.
Open them with DuckDB read-only. Make a separate writable copy before
any edit. Do not edit permissions or write next to the release.
If either build or release validation fails, the old pointer remains
current. After a successful change the transaction's `previous.json`
under `runs/` records the old mapping. An identical rerun rechecks
inputs, receipts and releases without a new transaction.

```bash
export PATH="$ghcn_kit/tools:$PATH"
jq -e '.results.ghcn' build.json >ghcn.json
jq -e '.results.snotel' build.json >snotel.json
bash "$src/paired/reader.sh" "$store/$(jq -r .files.ghcn build.json)" \
  "$store/$(jq -r .files.snotel build.json)" >reader.json
```

This is a private store. Local success grants no distribution
approval. Run external verification from the repository root with
the frozen reference databases available only to the verifier.
Use new audit directories. Retain the build JSON beside the audits.
For candidate-only runs, the two original CLI receipts are already
in the right format for `ghcn.json` and `snotel.json`.

```bash
pk=docs/work-packages
bash "$src/paired/audit.sh" ghcn ghcn.json "$store" "$ghcn_kit" ghcn-audit \
  "$pk/20261230-ghcn-rain-rebuild/raw/output/climate.duckdb" \
  "$pk/20261230-ghcn-multivariate/raw"
bash "$src/paired/audit.sh" snotel snotel.json "$store" "$snotel_kit" snotel-audit \
  "$pk/20261230-snotel-porter/raw/snotel-climate-v3.duckdb" serial.duckdb
```

For this snapshot the strict comparison reports the B3 and B4
differences. The wrapper requires the independent supplemental
checks to finish before writing `checked.sha256`. It never changes
the comparison result. To reproduce the B5 report, keep each run's
`ghcn.json`, `snotel.json` and both audit directories together. Run
`node research/cligen-build/paired/report.mjs "$solo_dir" "$pair_dir"`
from the repository root. This regression check requires independent
cold runs, distinct Rayon counts, the frozen table-level differences
and exact B4 serial results.

## B6 cleanup and recovery

A preview reads inputs, releases and stage inventories. On a paired
national store, use the **same** snapshot, two kits and worker setting
as the published build. Keep plans outside the store. The following
example uses a disposable store and the B5 worker setting.

```bash
common=(--snapshot "$snapshot" --store "$disposable_store"
        --ghcn-kit "$ghcn_kit" --snotel-kit "$snotel_kit"
        --rayon-workers 6 --json)
"$cli" clean --intermediates --all "${common[@]}" >preview.json
jq '.cleanup | {plan_id,bytes,stages:(.files|length)}' preview.json
```

Review the file list before applying a plan. Each entry identifies
the payload, reason, logical byte count, digest, receipt and member
paths with filesystem identities. The member paths are relative to
the object directory. Apply accepts **only** the ID. It recalculates
the list and checks retained inputs and releases under the writer lock.
Replacements with identical bytes, changed selections or a different
store require a new preview. A busy store refuses a preview or apply.

```bash
id=$(jq -er 'select(.status=="ok")|.cleanup.plan_id' preview.json)
"$cli" clean --intermediates --all --apply "$id" "${common[@]}" >applied.json
"$cli" build --all "${common[@]}" >repeat.json
"$cli" build --network ghcn --restore intake "${common[@]}" >restore.json
"$cli" verify --all "${common[@]}" >checked.json
```

To select one network, use the same `--network` on preview and
application in place of `--all`. The fixture accepts these cleanup
commands without kits or a Rayon override. Only the current
intermediate payloads are eligible. Active sibling dependencies,
assemblies, published files, receipts and inputs stay in place.
Unknown files outside the payload are ignored. Unknown contents
inside it fail verification. Do not edit a live store outside the CLI.

A sweep detaches each payload by rename after writing a retirement
marker. If interrupted, obtain a new preview. Detached residuals stay
in the private run directory for diagnosis. The CLI never sweeps
historic runs or unrelated work packages. Logical bytes removed can
exceed the volume's change in free space on APFS or a snapshot volume.

A verified paired rerun reports `retired` for pruned intermediates
and `reuse` for intact stages. To recreate a particular intermediate
with a retained receipt, use `--restore STAGE` as above. Only missing
parents and the requested intermediate run. The `restored` array
records successful reconstructions. Restores require identical payload
bytes. If an upstream writer produces different physical bytes, the
attempt stays separate and the old release remains usable. Build
into a fresh store and perform the external checks for a new lineage.
The fixed national adapter does not ingest edits to B2. The
station-level mutation benchmarks exercise the fixture graph.

### Repeat the B6 benchmark

From the checkout root supply the private B5 store and a new scratch
path. Use the pinned DuckDB CLI. This opt-in test kills its own child
process group after the first changed partition commits.

```bash
B6_RELEASES="$b5_store" B6_SCRATCH="$new_scratch" \
cargo test --release --manifest-path research/cligen-build/Cargo.toml \
  --locked --offline --test incremental -- --ignored
jq . "$new_scratch/measurements.json"
```

This test extracts four short source series groups from the published
files, checks the frozen clock, masks and identity, and runs each
changed fixture incrementally and in a fresh store. It compares
every affected row and both final logical signatures.
