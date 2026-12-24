# A4d-STOCH — Replicated evaluation of joint daily weather

**SCAFFOLDED · 2026-12-24 · Scientific gate**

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
