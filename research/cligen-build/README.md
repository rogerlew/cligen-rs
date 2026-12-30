# cligen-build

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
  release. There is no deletion command in B1.

The scheduler defaults to available CPUs, 1 GiB shared memory, 256 MiB
scratch and a 10 GiB free-space reserve. Use `--threads`, `--memory-bytes`,
`--scratch-bytes` and `--reserve-bytes` to change these limits. Each active
job reserves 128 MiB memory and 8 MiB scratch with one DuckDB thread,
64 MiB database buffer limit and no spill. These are fixture allowances.
They govern admission, not process-wide OS quotas. Each partition reserves
1 MiB for Parquet or 8 MiB for DuckDB. Publication reserves another copy.

The [build contract](../../docs/specifications/SPEC-CLIGEN-BUILD.md)
defines the input and output schemas. This fixture only tests data movement,
dependency tracking and publication. Scientific kernels and production
builds follow in B3–B5.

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
synthetic inputs. B3 and B4 implement the scientific consumers.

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
