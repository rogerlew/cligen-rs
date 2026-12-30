# Q2 · Reconstruction evidence

EXECUTED-COMPLETE · 2026-12-30 · feat/ghcn from b7c9ece5 · independent review passed

Implement [Q2](../../specifications/SPEC-STATION-EXPLORER.md#q2-validation-links) alongside E1. Use only existing aggregate validation receipts. No fitting, unmasking, holdout rescoring, grade thresholds or changes to weather values. [Pinned records](artifacts/receipts.sha256) precede route selection. Refer to the corresponding packages for decisions and limits.

## Calendar and eligibility

Reran the [Q0 preflight](../20261230-station-explorer-q0/artifacts/preflight.sql) with exact agreement on the axis, mask counts, layouts, leap days and boundary examples. Use fixed-offset-start-v1, inclusive local station endpoints in [1996-01-01, 2026-01-01). Retain 151,755,587 hours for inventory and only 151,749,936 on complete local dates for daily fields. Bind the Q1 bundle, both native archives and all 215,208 keys. Preserve the Q1 conditional sample, complete-month and year rules. No synthetic masks. Reject a wrong release or incompatible route. Test unmarked inputs, mixed methods, missing evidence, isolated daily controls, agency review, year boundaries and sparse sensor history.

## Decisions before extraction

Use reserved joint station and time folds where available. For GHCN match withheld targets and grid availability. Limit reported metrics to the tested component and measurement scale. Link mean extrema and their SDs to extrema tests with a separate dispersion warning. Do not assign precipitation amount error to occurrence, conditional moments, storm timing or intensity factors. Do not transfer a single Porter Canyon dew-point test to other stations. No evidence-based station ranking.

## Reproduction

With [Q0](../20261230-station-explorer-q0/package.md) and [Q1](../20261230-station-explorer-q1/package.md) built, run from the repository root with Rust and DuckDB 2.0.1.

```sh
bash research/ghcn-rs/station-explorer/validation/replay.sh
```

The [builder](../../../research/ghcn-rs/station-explorer/validation/src/main.rs) verifies the release, source checksums and frozen reports. DuckDB attaches both native archives read-only. The [route query](../../../research/ghcn-rs/station-explorer/validation/links.sql) reconstructs method use from eligible hourly and daily rows. The script stages the outputs privately, checks the exported data, compares counts with the [summary](artifacts/summary.txt) and either creates `raw/bundle` or compares it byte for byte with the existing bundle. The [manifest](artifacts/manifest.json) pins the two output assets. [E1](../20261230-station-explorer-e1/package.md) embeds the applicable subset in each station profile.

## Results

Nine frozen reports supplied 24 independent cohort results and 159,115 references across 215,208 monthly cells. A cell can contain multiple methods. Each result retains its own sample, period, measurement scale and limitations.

| Status | Cells | Interpretation |
| --- | ---: | --- |
| linked | 37,799 | The tested reconstruction component applies. |
| partial | 70,232 | Some evidence applies, with additional untested routes or transformations. |
| unavailable | 103,520 | No applicable independent result. |
| observed | 3,657 | The inputs require no tested fill. |

For example, December precipitation at 734:WA:SNTL uses P7 and P8. October wind at 727:MT:SNTL includes N2 and N4 plus an untested N7 start-up period. Porter Canyon has daily precipitation controls, but those controls cannot establish the accuracy of hourly storm timing. GHCN storm-v1 and W5G lack applicable independent results. Station peak intensity factors remain outside the tested scope. The counts describe evidence coverage. They do not estimate monthly error at any individual station. Q3 will decide whether grading is justified.

## Verification and independent review

Preflight 36d67333 and implementation b7d12434. Root `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` passed for Q2 and E1. The standalone validation crate also passed formatting, locked Clippy and test runs. Its scientific checks are in [SQL](../../../research/ghcn-rs/station-explorer/validation/check.sql). A wrong release and duplicate Q1 keys both stopped the build. The [production replay](artifacts/verification.txt) reproduced every byte.

Independent reviewer `snotel_archive_review` reviewed the changes from b7c9ece5 and verified the following corrections against native inputs.

- Current-day masks missed 159 GHCN transitions with a reconstructed preceding day. Carry the previous eligible day's fill state across month and year boundaries. Independent reconstruction agreed for all 4,848 transition cells.
- A rejected April 2022 pulse at 719:OR:SNTL suppressed two other eligible outages. Exclude only the rejected date and retain P8 evidence for the other dates, with a warning. The April cell now reports partial evidence.
- Add the PRISM reuse limitation to P8 and S8 and identify the F0 full-grid benchmark explicitly. The reviewer confirmed the corrected descriptions.

The reviewer also checked SNOTEL wind, humidity and P8 eligibility, all nine report hashes, every reference and all keys. No orphaned references, network mismatches or unresolved findings. The reviewed Parquet and JSON assets matched the production bundle byte for byte.
