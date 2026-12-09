# A11E16 — Regime Loading Transfer

Status: `SCAFFOLDED`

Date: 2026-12-08

Evidence mode: role-separated loading transfer feasibility; confirmation sealed

Starting branch and push target: current `origin/main`, push `main`

## Objective

Determine whether A11E15’s target-fitted thermal loading can be replaced by a
stable regime loading estimated only from candidate-fit observations.

## Scope

Included: candidate-fit residual covariance, one loading per regime,
deterministic half-sample stability, loading MAE, A11E15 fresh-grid downstream
evaluation, replay, review, and closure. Excluded: regression, nearest donors,
new CLIGEN streams, confirmation, public integration, production, and defaults.

## Authority

- [SPEC-A11-REGIME-LOADING-TRANSFER](../../specifications/SPEC-A11-REGIME-LOADING-TRANSFER.md)
- A11E15 `TRANSFERRED_AR1_FRESH_BURN_VALIDATED`
- operator instruction to proceed with the established successor

## Plan

1. Freeze the candidate-fit estimator, stability threshold, and decisions.
2. Publish exact source, execute and replay the A11E15 grid.
3. Review, run repository gates, reconcile campaign records, and close.

## Data calendar and missingness preflight

Authenticate the SPEC-A10-CORPUS candidate-fit calendar before fitting and
require 1,200 objects at 10,958 axis / 10,950 observed rows, 200 per regime,
mask-based eligibility, and confirmation=false.

## Gates

- exact candidate-fit/development role firewall and dependency hashes;
- deterministic residual-covariance, eigenpair, and half-sample tests;
- loading MAE improvement over zero plus complete 640-pair downstream gates;
- overall, station, and all four cohort decisions;
- byte-identical replay, review, repository gates, links, and diff check.

Coverage/CRAP is not triggered unless production functions under `crates/`
change.

## Exit criteria

Close supported, retire the thermal campaign, or exact integrity HOLD.

## Artifacts

- `artifacts/execution-manifest-v1.json`, `analyze.py`, `test_analyze.py`.
- `artifacts/review.md` — pending exact-source execution.
