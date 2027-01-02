# Q0 · Combined station archive interface

EXECUTED-COMPLETE · 2026-12-30 · feat/ghcn from b4cfaafd · numerical adapter, independent review required

Implement [Q0](../../specifications/SPEC-STATION-EXPLORER.md#q0-read-model) from the [explorer plan](../../exec-plans/20261230-station-explorer.md). Keep both DuckDB archives immutable. Deliver a reusable read model, versioned catalog, monthly profiles, year-month support, mask and field dictionary and manifest. Defer grading, new support metrics and UI to Q1–Q3 and E0–E4.

## Calendar and missingness preflight

Ran [preflight.sql](artifacts/preflight.sql) in DuckDB 2.0.1 with the two read-only archives attached as g and s. Normalization `fixed-offset-start-v1` uses Gregorian UTC hour starts plus each station's integer offset, with inclusive local endpoints in [1996-01-01, 2026-01-01). Retain station limits. [Axis](artifacts/axis.csv) pins hours by network and per-channel fill/outside counts from daily data. Unmarked forcing hours equal the total less those two disjoint counts. This does not measure raw availability. Temperature and rain have no outside hours. Review may overlap. No synthetic masking.

Verified each station's native day count, unique dates, exact first and last day lengths, and 24-hour eligibility for daily precipitation. [Boundary examples](artifacts/boundaries.csv) include the first single-hour date and last 15-hour date of USW00014732, 2000 and 2024 leap days, and the full endpoints of 308:AZ:SNTL. GHCN has 1,136 leap dates and 375 partial dates. SNOTEL has 3,268 leap dates and 77 partial dates. Require complete days in the local calendar month for peak support and every calendar day complete for whole-year counts. Preserve partial hours, native complete-observation baselines and variable masks separately. No extrapolation or holdout scoring.

Freeze [relation layouts](artifacts/schema.csv) before implementing adapters. Test missing relations, bad versions, duplicate identities, timestamps and masks, inventory, monthly parity, deterministic replay and staging failure. Run repository and builder gates and obtain independent numerical review.

## Replay

Run from the repository root with Rust, the locked builder crate, DuckDB 2.0.1 and the existing [GHCN](../20261229-station-national/package.md) and [SNOTEL](../20261230-snotel-porter/package.md) archives.

```sh
bash research/ghcn-rs/station-explorer/verify.sh
```

The [verifier](../../../research/ghcn-rs/station-explorer/verify.sh) runs the preflight, tests deliberately damaged copies, then builds or compares the ignored `raw/bundle/` directory against a fresh extraction. The [manifest](artifacts/manifest.json) records binary and archive SHA-256 hashes for this machine. Byte replay assumes the same binary and input files. For a different toolchain or rebuilt databases use a fresh destination. The [logical signatures](artifacts/sources.csv) bind source receipts and station metadata independently of file layout.

```sh
pk=docs/work-packages
export PATH="$PWD/$pk/20261226-ghcn/raw/hourly/national/bin:$PATH"
export CARGO_TARGET_DIR="$PWD/target/ghcn-rs"
cargo run --locked --release --manifest-path research/ghcn-rs/station-explorer/Cargo.toml -- \
  "$pk/20261229-station-national/raw/database/climate.duckdb" \
  "$pk/20261230-snotel-porter/raw/snotel-climate-v3.duckdb" \
  "$pk/20261230-station-explorer-q0/raw/new-bundle"
```

Q1 can attach the source paths as `g` and `s` read-only and load [views.sql](../../../research/ghcn-rs/station-explorer/views.sql). Use `q0_hourly` and `q0_daily` for on-demand scans. Network-only fields are null on the other network. E0 can use the catalog without loading station data. The archive projections retain all full-record values. Monthly and baseline counts use signed 64-bit integers in Parquet to avoid implicit conversion to floating point. No hourly database is copied into the bundle.

## Results and independent review

Ran the [verification suite](artifacts/verification.txt). The merged inventory includes 854 stations, 10,248 monthly rows, 10,248 observed baseline rows, 207,869 year-months and 17,526 station-years. Scanned all 151,755,587 hours. The time check requires contiguous physical ordering within a station, consistent with the source contracts. The release build took 15.5 seconds locally including input hashing, excluding compilation. Repeated builds were byte-identical. All six damaged cases were rejected without publication.

Repository and builder checks passed with `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test`. The builder used locked dependencies. Three unit tests cover the field registry, path handling and failure isolation.

Independent reviewer snotel_archive_review reviewed b4cfaafd through the implementation in 8153b985 and the final bundle. All native summary values and asset digests matched. Daily peak recomputation agreed within 1e-10 mm/h. The reviewer also verified 1,349 station-months across five stations and requested explicit wording on raw availability. The spec and preflight now distinguish raw input from unmarked forcing. Porter Canyon retains 85,270 direct reports, including 8,084 adjusted hours, leaving 77,186 unmarked rain hours. Final disposition clean. Q1 and E0 may start independently.
