# Q1 · Station monthly support

EXECUTED-COMPLETE · 30 December 2026 · feat/ghcn from badea95f · independent numerical review required

Build descriptive evidence for the [combined explorer](../../specifications/SPEC-STATION-EXPLORER.md#q1-evidence). Consume the two read-only Q0 sources and the verified Q0 bundle. No new grades, predictions, validation scores or changes to published parameters.

## Preflight

Reran [Q0 preflight](../20261230-station-explorer-q0/artifacts/preflight.sql) with aliases g and s before computation. Exact matches for [axis and masks](../20261230-station-explorer-q0/artifacts/axis.csv), [leap and edge fixtures](../20261230-station-explorer-q0/artifacts/boundaries.csv) and schema. Use fixed-offset-start-v1, inclusive local station endpoints within [1996-01-01, 2026-01-01), 151,755,587 hours and no masking experiment. Unmarked hours are total less fills and supplemental hours. Use all 24 hours for complete local days. Require all days complete for the month of a peak and use both eligible adjacent dates for transitions. Use all in-span hours for sector and Q0 mask parity. No annualization.

Expect 10,248 profiles, 6,322,914 complete days, 4,657,480 accepted SNOTEL daily rain controls, one rejected pulse, 110 uniform residual dates and 8,084 adjusted direct hours at Porter Canyon. Test missing sensor history, zero denominators, partial days, transitions across months, and missing raw observations independent of masks. Verify native statistics and deterministic replay.
## Replay and output

Run `bash research/ghcn-rs/station-explorer/evidence/replay.sh` from the repository root with the verified [Q0 bundle](../20261230-station-explorer-q0/package.md) and its native archives. DuckDB 2.0.1 stages indices by station. Rust and Polars reconstruct the station axes from explicit indices and count contributing samples in parallel. Temporary data stays inside the ignored package tree. A separate clean rebuild completed in 25.72 seconds including source hashing. [Verification](artifacts/verification.txt) confirmed byte parity.

The [manifest](artifacts/manifest.json) describes the local `raw/bundle/` assets. See the [dictionary](../../../research/ghcn-rs/station-explorer/evidence/dictionary.json) and [counts by network and parameter](artifacts/summary.txt).

- `evidence.parquet` holds 21 quantities per profile for 215,208 rows. Each quantity includes its value, denominator, contributing years, retained inputs, fills, supplemental estimates, review counts, longest internal run and baseline where available. Wet frequency is wet days divided by complete days. For a transition, evaluate the previous complete date even across a month boundary, then count the current day's hours. The observed comparison has its own eligible pairs. Undefined observed rates remain null.
- `channels.parquet` contains all 61,488 station-month channels. `wind_sectors.parquet` preserves 174,216 bins. Both use the entire station span. The 5,651 hours on partial days are excluded from complete-day estimates.
- SNOTEL control grades use the daily record. On 4,657,480 days an accepted daily amount constrains the result. Hourly precipitation timing remains a separate question. The station profile records all 110 uniform residual dates at Porter Canyon. For a wet month use the earliest maximum hour on ties. Count dry complete months in peak support without attributing event timing to them.

Daylight coverage uses the SNOTEL archive flag or an approximate GHCN midpoint test using mean solar time and the declination convention from [daily.rs](../../../crates/cligen/src/daily.rs). They differ near sunrise and sunset. Do not use the coverage difference as evidence of model performance. Solar and wind have no published observed monthly baseline. Keep their raw support visible. No accuracy or letter grades are assigned.

## Verification and independent review

Repository and Q1 crate formatting, Clippy with warnings denied and Rust tests passed. Ran `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` in each workspace, with locked dependencies in Q1. The three Q1 tests cover fill runs, tied and dry peaks and polar daylight. Verified all six masks against daily counts and retained Q0 observed baselines. Root gates also cover [E0](../20261230-station-explorer-e0/package.md).

Independent reviewer snotel_archive_review checked the Q1 implementation through ba48addf. Independent queries covered 504 daily and conditional rain records, 72 peak records and 57 nonempty conditional fill runs across six stations. The reviewer identified missing direction-grade detail where speed and direction differ. The separate bearing grade counts now match all 7,824 SNOTEL wind cells, including 15,064 agency estimates and 11,428,568 verified reports. The reviewer verified the fix and found no remaining issues. E1 can use these records and Q2 can add applicable validation evidence.
