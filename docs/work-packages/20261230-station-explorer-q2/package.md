# Q2 · Reconstruction evidence

IN PROGRESS · 2026-12-30 · feat/ghcn from b7c9ece5 · independent review required

Implement [Q2](../../specifications/SPEC-STATION-EXPLORER.md#q2-validation-links) alongside E1. Use only existing aggregate validation receipts. No fitting, unmasking, holdout rescoring, grade thresholds or changes to weather values. [Pinned records](artifacts/receipts.sha256) precede route selection. Refer to the corresponding packages for decisions and limits.

## Calendar and eligibility

Reran the [Q0 preflight](../20261230-station-explorer-q0/artifacts/preflight.sql) with exact agreement on the axis, mask counts, layouts, leap days and boundary examples. Use fixed-offset-start-v1, inclusive local station endpoints in [1996-01-01, 2026-01-01). Retain 151,755,587 hours for inventory and only 151,749,936 on complete local dates for daily fields. Bind the Q1 bundle, both native archives and all 215,208 keys. Preserve the Q1 conditional sample, complete-month and year rules. No synthetic masks. Reject a wrong release or incompatible route. Test unmarked inputs, mixed methods, missing evidence, isolated daily controls, agency review, year boundaries and sparse sensor history.

## Decisions before extraction

Use reserved joint station and time folds where available. For GHCN match withheld targets and grid availability. Limit reported metrics to the tested component and measurement scale. Link mean extrema and their SDs to extrema tests with a separate dispersion warning. Do not assign precipitation amount error to occurrence, conditional moments, storm timing or intensity factors. Do not transfer a single Porter Canyon dew-point test to other stations. No evidence-based station ranking.
