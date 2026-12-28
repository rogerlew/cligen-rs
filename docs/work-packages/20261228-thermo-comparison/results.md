# Blind temperature and humidity comparison

**Both external methods returned all 615 days across 18 stations.**
The frozen Rust system had the lowest MAE and RMSE on all three
daily fields. MICE had lower MAE than PHIGI. PHIGI had smaller
absolute bias than MICE. The input privileges differed, so these
results compare the systems as configured.

## Accuracy

Errors pooled by station-day in °C. Bias is prediction minus observation.
The humidity measure is mean daily dew point (Td) from direct hourly
station reports. The common external interface did not provide daily
relative humidity or an hourly temperature or humidity comparison.

| Field | System | MAE | RMSE | Bias |
|---|---|---:|---:|---:|
| Minimum temperature | Rust | 0.952 | 1.297 | +0.068 |
| | MICE | 3.961 | 5.264 | −0.993 |
| | PHIGI | 5.041 | 6.666 | +0.376 |
| Maximum temperature | Rust | 0.581 | 0.783 | −0.022 |
| | MICE | 4.195 | 5.530 | −1.199 |
| | PHIGI | 4.952 | 6.348 | +0.405 |
| Mean Td | Rust | 0.599 | 0.809 | +0.092 |
| | MICE | 3.994 | 5.226 | −0.760 |
| | PHIGI | 5.017 | 6.566 | +0.095 |

The [Rust aggregate](artifacts/native.json), [MICE receipt](artifacts/receipts/ceb967ab-07a0-421d-aa0f-0c8b68fd3d70.json)
and [PHIGI receipt](artifacts/receipts/e4bebc00-d672-4818-82cc-decf7761ecc8.json)
cover the same keys. The [case counts](artifacts/counts.csv) give 529
days with PRISM at 15 stations and 86 days outside coverage at three.
The comparison covers fully hidden local days in 2019–2021, including
only stations with direct Td and days meeting the simultaneous T, RH,
Td and rain reference requirements. It does not represent the full
41-site precipitation benchmark or partial-day gaps.

## Interpretation

Rust uses T14 where covered and T13 elsewhere. We applied the H13
rule to the existing H6 and H9 dew-point predictions from the joint
temperature and moisture holdout. The external systems received
masked daily station fields, metadata and ERA5 radiation, wind and
precipitation. Rust also had hourly station context, neighboring
stations and direct gridded air and moisture predictors. Those grids
can incorporate the target station. The magnitude of the accuracy
gap cannot be attributed to the imputation method alone.

Only the external runs were blind. The native models were developed
using these cases. The restricted external receipts support pooled
comparisons and do not provide paired uncertainty estimates.
No production settings changed.

## Timing

The independent station batches ran separately at a limit of ten
concurrent processes on Apple M4. Times are seconds, with a single
successful batch per method. Wall time includes launch, station I/O
and conversion. It excludes provisioning, identity checks and the
separate scoring process. Station p95 is the nearest-rank statistic,
the maximum of 18 durations.

| Method | Batch | Station median | Station p95 | Scoring |
|---|---:|---:|---:|---:|
| [MICE](artifacts/receipts/ceb967ab-07a0-421d-aa0f-0c8b68fd3d70.timing.json) | 15.258 | 7.639 | 8.290 | 0.368 |
| [PHIGI](artifacts/receipts/e4bebc00-d672-4818-82cc-decf7761ecc8.timing.json) | 18.323 | 9.093 | 9.794 | 0.352 |

The native scores use frozen predictions. Earlier ten-worker medians
were 0.938 s for T14 over 41 sites, 1.817 s for T13 over 50 sites
and 1.865 s for the ten-method moisture experiment over 47 sites.
Those [temperature](../20261228-ghcnh-imputation/artifacts/temperature-hybrid-timing.csv)
and [humidity](../20261228-humidity/artifacts/timing.csv) batches
are different workloads. They cannot establish an 18-site speedup.

## Isolation and verification

The [design](package.md) and MICE request were frozen at `a7a49aa`
and PHIGI registered at `0f45078`. Both requests pin the same
WEPPCLIFF 2.1.1 revision, runtime, cases, input hashes, scoring
code and seed. Synthetic checks preceded dispatch. The initial PHIGI
preflight failed and a fresh isolated check passed after completing
the runtime provisioning. Both real batches passed on the first run.

A separate one-use agent launched each registered request. Each
station ran without network, source repository, other station
directories, candidate forecasts or references. The independent
scorer checked full calendars, visible agreement, required fields and
every hidden key. The release gate validated the aggregate against
the request and a one-use scorer attestation. Only aggregate receipts
and timing records were released. Disposable external inputs, outputs
and environments were removed after validation.

The [offline replay](../../../research/ghcn-rs/README.md#daily-thermal-comparison)
reproduced the masked exports, key and forecast hashes and native
scores byte for byte. Root formatting, Clippy and tests passed
(256 passed, 10 ignored). Research formatting and release Clippy
passed with 62 tests. Synthetic checks rejected invalid metrics,
authentication failures, duplicate dates, missing dates and invalid
values, and accepted a clean replay.

Independent reviewer `humidity_review` confirmed that both public
receipt digests match the registered requests, that the only request
differences were method, run ID and invocation, and that counts, timing
and metric bounds reconcile. The public records cannot reconstruct
private predictions, one-use signatures or individual station times.
The reviewer found no outstanding discrepancies.
