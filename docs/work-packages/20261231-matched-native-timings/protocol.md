# Matched native timing protocol

Use feat/ghcn 8c1a12be and the existing development comparisons only.
Time Rust predictions for the exact sites and station-days behind each
accepted batch. Keep all original masked inputs and donor pools. Restrict
target prediction and daily output to the selected stations. Preserve the
original models and their intermediate computations. Count required peer
preparation, disk reads, process launch, hourly predictions, daily
aggregation and writes. Exclude staging, compilation, scoring and checks
of the resulting daily files. No external executable or new holdout.

| Batch | Targets | Days | Outputs |
|---|---:|---:|---|
| GHCN temperature and dew point | 18 | 615 | T14 or T13 extrema and H13 mean Td |
| GHCN solar | 7 | 239 | S2 energy |
| GHCN dense wind | 11 | 546 | W5G speed and eligible bearing |
| GHCN sparse wind | 40 | 1,485 | W5G speed and eligible bearing |
| SNOTEL temperature | 156 | 21,324 | S8 extrema without hidden controls |
| SNOTEL solar | 24 | 3,232 | L3 interval-start energy |
| SNOTEL wind | 77 | 11,410 | N2 speed and eligible bearing |

Use the original fixed local dates, each with 24 distinct hours, including
leap dates. Require exact station and date identities, unique complete
output and agreement with frozen daily predictions within 1e-9 in their
published units, including angular wrap. Check original hashes and counts
before measurement. One warm-up then five serial wall-time trials with
cached inputs on Apple M4. Use up to ten Rayon workers for GHCN, four
for SNOTEL as in its development study, one Polars thread. Publish the
median only when every trial passes. Keep unmatched times separate.
