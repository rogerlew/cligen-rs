# QP3 acceptance · 31 December 2026

Base `757d4159` on `feat/ghcn`. Produce a private, repeatable local v1
distribution. Use the published B5 pair and [E2 catalog digest](../20261231-station-explorer-e2/artifacts/catalog.sha256).
Regenerate station metadata directly from B5. Require byte agreement with
the pinned Q0 roster and the same [observed counts](../20261231-quantized-parquet/artifacts/counts.csv),
[axis](../20261231-station-explorer-refresh/artifacts/axis.csv) and
[boundary cases](../20261231-station-explorer-refresh/artifacts/boundaries.csv).
Fixed local standard hour is UTC interval start plus the station offset.
Keep partial endpoints and 29 February. A complete month or year requires
all local hours. Preserve source availability separately from assembly.
Expect 1,077 GHCN and 652 SNOTEL sites, 13,560,476 dates, 325,427,975 hours.

Use the frozen QP1 bounded-linear algorithm, QP2 v1 reader and one Zstd 3
file per station. Verify source digests, clock, counts, all daily fields,
controls, masks, grades, decoded error budgets and protected invariants
before promotion. Compare two independent cold builds by every digest.
Require a verified warm no-op, isolated repair, negative tests and a
single-station fixture mutation. Record wall time, peak RSS, disk use,
complete catalog and file bytes against the QP0 exact and QP1 controls.
No uploads or changes to B5, E2, the generator or existing publications.
