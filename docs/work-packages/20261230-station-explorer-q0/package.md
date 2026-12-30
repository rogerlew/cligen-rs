# Q0 · Combined station archive interface

IN PROGRESS · 2026-12-30 · feat/ghcn from b4cfaafd · numerical adapter, independent review required

Implement [Q0](../../specifications/SPEC-STATION-EXPLORER.md#q0-read-model) from the [explorer plan](../../exec-plans/20261230-station-explorer.md). Keep both DuckDB archives immutable. Deliver a reusable read model, versioned catalog, monthly profiles, year-month support, mask and field dictionary and manifest. Defer grading, new support metrics and UI to Q1–Q3 and E0–E4.

## Calendar and missingness preflight

Ran [preflight.sql](artifacts/preflight.sql) in DuckDB 2.0.1 with the two read-only archives attached as g and s. Normalization `fixed-offset-start-v1` uses Gregorian UTC hour starts plus each station's integer offset, with inclusive local endpoints in [1996-01-01, 2026-01-01). Retain station limits. [Axis](artifacts/axis.csv) pins hours by network and per-channel fill/outside counts from daily data. Observed support is total less those two disjoint counts. Temperature and rain have no outside hours. Review may overlap. No synthetic masking.

Verified each station's native day count, unique dates, exact first and last day lengths, and 24-hour eligibility for daily precipitation. [Boundary examples](artifacts/boundaries.csv) include the first single-hour date and last 15-hour date of USW00014732, 2000 and 2024 leap days, and the full endpoints of 308:AZ:SNTL. GHCN has 1,136 leap dates and 375 partial dates. SNOTEL has 3,268 leap dates and 77 partial dates. Require complete days in the local calendar month for peak support and every calendar day complete for whole-year counts. Preserve partial hours, native complete-observation baselines and variable masks separately. No extrapolation or holdout scoring.

Freeze [relation layouts](artifacts/schema.csv) before implementing adapters. Test missing relations, bad versions, duplicate identities, timestamps and masks, inventory, monthly parity, deterministic replay and staging failure. Run repository and builder gates and obtain independent numerical review.
