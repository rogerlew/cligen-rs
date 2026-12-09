# A11E15 — Transferred AR(1) Fresh-Burn Validation

Status: `SCAFFOLDED`

Date: 2026-12-08

Evidence mode: prospective fresh-burn development validation; confirmation sealed

Starting branch and push target: current `origin/main`, push `main`

## Objective

Test whether A11E14's regime-median AR(1) persistence result survives fresh
faithful burns and independent thermal innovations across four cohorts.

## Scope

Included: 20 development stations, 32 new burns, new thermal seeds, fresh
station-loading fits, 640 paired scores, overall and cohort gates, calendar
preflight, replay, review, and closure. Excluded: loading transfer, target-fit
phi, confirmation, public integration, production, and defaults.

## Authority

- [SPEC-A11-TRANSFERRED-AR1-FRESH-BURN-VALIDATION](../../specifications/SPEC-A11-TRANSFERRED-AR1-FRESH-BURN-VALIDATION.md)
- A11E14 `REGIME_PHI_TRANSFER_SUPPORTED`
- operator instruction to execute the authorized successor

## Plan

1. Freeze the fresh identities, persistence law, and gates.
2. Publish exact source to `origin/main`, execute 640 fresh pairs, and replay.
3. Review, run repository gates, reconcile campaign records, and close.

## Data calendar and missingness preflight

Repeat the SPEC-A10-CORPUS development preflight before generation and require
20 objects at 5,844 axis / 5,840 observed rows with exact masks and
confirmation=false.

## Gates

- fresh burn/state identities disjoint from A11E8 and A11E10;
- authenticated regime medians and development regime mapping;
- exact zero-sum rendered tenths and complete 20x32 grid;
- overall plus four-cohort decisions and station bound;
- byte-identical replay and SHA-256 chain;
- review without unresolved P0/P1;
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`;
- `git diff --check` and changed-document link validation.

Coverage/CRAP is not triggered unless production functions under `crates/`
change.

## Exit criteria

Close validated, rejected, or on an exact integrity HOLD. No outcome directly
authorizes confirmation or production.

## Artifacts

- `artifacts/execution-manifest-v1.json`, `execute.py`, `test_execute.py`.
- `artifacts/review.md` — pending exact-source execution.
