# U.S. hourly screening and holdouts

Work on one station or the nine development sites during edits. Both paths
run the same Rust code as the national build. Rust owns screening and
masking. Polars reads and writes Parquet. DuckDB publishes the databases
and runs the aggregate checks. This standalone crate keeps Polars out of
the CLIGEN build.

The [imputation work package](../../docs/work-packages/20261228-ghcnh-imputation/package.md)
defines the next stage. External comparisons require the
[fresh-agent protocol](../../docs/work-packages/20261228-ghcnh-imputation/benchmark-dispatch.md).
The commands below run only the existing archive workflow.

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
