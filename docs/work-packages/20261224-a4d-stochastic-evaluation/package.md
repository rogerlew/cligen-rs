# A4d-STOCH — Replicated evaluation of joint daily weather

**EXECUTED-HOLD-PROMOTION · 2026-12-24 · Scientific gate**

[Decision and limitations](artifacts/results.md) ·
[Score tables](artifacts/tables.md) · [Reproduction](artifacts/replay.md)

32 of 36 requested cases completed twice. All 708,562 paired days
preserved protected values. Every group missed at least one station
limit. Preserve the scientific hold and unchanged A4c candidate.
The operator authorized extending #10 at campaign close without merging.

[ExecPlan](../../exec-plans/20261224-stochastic-parquet.md) ·
[Frozen candidate](../../specifications/SPEC-STOCHASTIC-JOINT.md) ·
[Evaluation freeze](artifacts/freeze.md)

## Objective and authority

Evaluate A4c unchanged against A4a at New Meadows, Mt Wilson and Fish
Springs. Use the station file and the PRISM X1 companion belonging to
each donor. Keep the operator's station criterion separate from
weather skill. No production integration, mechanism change, Tmin cause
investigation, correction, new station parameters, database revision,
WEPPpy or Forest changes. Follow ADR-0002. No reserved confirmation data.

## Execution

Use rogerlew/cligen-rs, existing campaign worktree and local
research/a4b-stoch-calibration from 954450f. No push or PR changes
during the campaign. Leave #10 unchanged for operator review.
Freeze the design, check observational calendars and masks, preflight
the frozen candidate, run paired simulations, audit and score. Retain
weather and daily rows privately. Report partial failures explicitly.
A single failure prevents promotion.

## Calendar and missingness

Follow the role-specific [preflight design](artifacts/freeze.md).
Use complete periods for period statistics. Verify date axes, actual
availability, accepted rows, leap days, gaps, window edges and lag
counts before simulation. No generator sees held-out measurement values.

## Gates

Require identical protected daily bytes, parent process and deterministic
replay. Run cargo fmt --check, cargo clippy --all-targets -- -D warnings
and cargo test. Validate receipts and recompute the decision. No new
runtime CLI surface or production functions.
