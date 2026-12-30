# Q1 · Station monthly support

IN PROGRESS · 30 December 2026 · feat/ghcn from badea95f · independent numerical review required

Build descriptive evidence for the [combined explorer](../../specifications/SPEC-STATION-EXPLORER.md#q1-evidence). Consume the two read-only Q0 sources and the verified Q0 bundle. No new grades, predictions, validation scores or changes to published parameters.

## Preflight

Reran [Q0 preflight](../20261230-station-explorer-q0/artifacts/preflight.sql) with aliases g and s before computation. Exact matches for [axis and masks](../20261230-station-explorer-q0/artifacts/axis.csv), [leap and edge fixtures](../20261230-station-explorer-q0/artifacts/boundaries.csv) and schema. Use fixed-offset-start-v1, inclusive local station endpoints within [1996-01-01, 2026-01-01), 151,755,587 hours and no masking experiment. Unmarked hours are total less fills and supplemental hours. Use all 24 hours for complete local days. Require all days complete for the month of a peak and use both eligible adjacent dates for transitions. Use all in-span hours for sector and Q0 mask parity. No annualization.

Expect 10,248 profiles, 6,322,914 complete days, 4,657,480 accepted SNOTEL daily rain controls, one rejected pulse, 110 uniform residual dates and 8,084 adjusted direct hours at Porter Canyon. Test missing sensor history, zero denominators, partial days, transitions across months, and missing raw observations independent of masks. Verify native statistics and deterministic replay.
