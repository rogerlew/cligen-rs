# B1 and B2 · US 2027 station evidence

SCAFFOLDED · 2026-12-24 · Mixed evidence

## Objective and scope

Determine which legacy locations and fields can support comparison over
1991–2020 and which measurements can independently calibrate uncertainty.
Preserve all 2,765 rows. No corrections, weights, generator, explorer,
distribution or production changes. Retain A4d-STOCH's HOLD at 7056ce8
(PR #10). Its three development sites cannot confirm later work.

## Authority and plan

Follow [the plan](../../exec-plans/20261224-us-2027-b1-b2.md),
[SPEC-US-2027-EVIDENCE](../../specifications/SPEC-US-2027-EVIDENCE.md),
SPEC-STATION-DB, SPEC-PAR and SPEC-A10-CORPUS. Freeze fixtures, crosswalk
the collection, extract terrain and weather, publish counts and reserve
geographic roles. Review independently and replay before disposition.

## Data calendar and missingness preflight

Run artifacts/calendar_check.py before acquisition. See
[receipt](artifacts/preflight.json) for the half-open 1991-01-01 through
2021-01-01 window, leap and boundary fixtures and mask rules. A complete
Gregorian source offers 10,958 dates. Daymet offers 10,950 plus eight
structural gaps. Report actual field masks separately.

## Execution and gates

rogerlew/cligen-rs from origin/main 329953b via roadmap commit 45288c5.
Push only research/us-2027-b1-b2. Require cargo fmt --check,
cargo clippy --all-targets -- -D warnings, cargo test and a current
cligen-required check for integration. No production functions.
Require manifest identity, exhaustive dispositions, native geometry,
accounted missingness, leakage checks and repeatable summaries.
Hold independent calibration if observed provenance or coverage fails.
Evidence and replay tools live under artifacts/.
