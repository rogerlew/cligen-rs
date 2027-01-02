# B5 hourly Parquet export

This downstream Rust adapter reads an existing B5 pair and its lossless
E2 station partitions. Its separate Cargo workspace keeps the Parquet
writer and decoder out of the database builder's dependency graph.
The [data contract](../../../docs/specifications/SPEC-QUANTIZED-PARQUET.md)
defines v1. The [QP3 results](../../../docs/work-packages/20261231-quantized-parquet-qp3/package.md)
identify the accepted private release.

## Current local release

From the repository root, locate the catalog once per session.

```sh
store="$PWD/docs/work-packages/20261231-quantized-parquet-qp3/raw/distribution"
catalog="$store/$(jq -er .catalog "$store/current.json")"
file=$(jq -er '.stations[] | select(.station=="2170:NV:SNTL") | .path' "$catalog")
printf '%s\n' "$(dirname "$catalog")/$file"
```

Use [StationReader::open](../../../crates/cligen-hourly-parquet/README.md)
for files from this directory. Keep the catalog and its `stations/`
directory together. All release paths are relative. The catalog digest is
the release ID. Verify the catalog and file hashes before moving or using
a copy. The files share read-only inodes with the local object store.
Never change their permissions or edit them in place.

## Run from the repository root

Use the pinned Rust toolchain and cached dependencies, DuckDB CLI, jq
and shasum. First generate a fresh intake in a new private workspace.
The preflight reads B5, reruns calendar and original-report checks and
compares the roster with the pinned station metadata. Reuse the resulting
catalog for the same B5 pair.

```sh
set -eu
umask 077
pk="$PWD/docs/work-packages"
hp="$PWD/research/cligen-build/hourly"
mkdir -p "$pk/20261231-quantized-parquet-qp3/raw"
work=$(mktemp -d "$pk/20261231-quantized-parquet-qp3/raw/export.XXXXXXXX")
bash "$hp/preflight.sh" "$work/intake"
export CARGO_TARGET_DIR="$PWD/target/qp-bench"
cargo build --locked --release --manifest-path "$hp/Cargo.toml"
for action in plan build verify; do
  "$CARGO_TARGET_DIR/release/cligen-hourly-build" "$action" \
    --store "$work/distribution" --catalog "$work/intake/catalog.json" \
    --b5 "$pk/20261230-cligen-build-b5/raw/build" \
    --records "$pk/20261231-station-explorer-e2/raw/records" \
    > "$work/$action.json"
done
```

Use the same `--store` on restart. To verify the existing release, use
the `store` path above and the local `raw/intake/catalog.json`. Paths
must be separate from source trees. An empty directory or a store with
the matching ownership marker is accepted. No uploads occur.

- `plan` hashes inputs and checks object receipts, partition files and
  publication status without writing the store. It reports missing keys,
  reasons and free-space estimates in JSON. Inspect `fits` before a build.
- `build` takes an exclusive writer lock, checks cache hits by digest and
  reconstructs misses. The key covers one station's metadata and manifest,
  B5 file digest, schema, profile, encoder revision, shared source code,
  reader, dependency manifests and lock. The pinned E2 manifest transitively
  binds every yearly file and daily controls. The whole E2 catalog digest
  is checked separately, keeping other stations out of a partition key.
- Before committing an object, the writer flushes a private file, reopens
  it with the v1 reader and audits it against E2. A station directory
  contains the file, JSON receipt and receipt digest. Publication hard-links
  complete objects, verifies release membership and hashes, and atomically
  switches `current.json`. A prior valid pointer goes to `previous.json`.
  `publication_needed` describes the state before the action. A failed run
  leaves private staging or quarantined files in `work/`. They are never
  used as cache hits.
- `verify` repeats the full decoder and source checks and validates the
  active catalog, every release file and pointer. A subsequent `build`
  repairs damaged objects or missing links. A source digest mismatch
  requires restoring the pinned inputs. Only the recorded B5 and E2
  versions are accepted. A new upstream release requires refreshed pins
  and a new preflight.

The default `--threads` uses logical cores. `--memory-mib` defaults to
2,048 and estimates scheduling capacity at 128 MiB per worker. Leave
headroom for shared metadata, buffers and allocator overhead. This estimate does not impose
an RSS limit. The disk estimate includes 4 MiB per missing file, 16 MiB
for publication and `--reserve-mib` (default 10,240). The adapter checks
the reserve at station writes and publication. Existing releases stay
on disk. Allow additional room for compilation and any independent replay.
