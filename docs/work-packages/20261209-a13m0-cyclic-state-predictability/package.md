# A13M0 — Cyclic State Predictability

Status: `SCAFFOLDED`

Date: 2026-12-09

Evidence mode: role-separated observed predictability audit; confirmation sealed

Starting branch and push target: current `origin/main`, push `main`

## Objective

Determine whether a rank-two cyclic monthly-temperature covariance can be
predicted on held-out stations from fields compatible with the typed station
parameter model, materially improving the failed A11E16 regime median.

## Scope

Included: 1,200 candidate-fit objects, 240 fit-validation objects, fixed cyclic
basis, rank-two covariance targets, deterministic ridge fitting, zero/global/
regime comparators, hash-half stability, calendar preflight, replay, and
closure. Excluded: development and confirmation objects, new CLIGEN streams,
station-schema changes, coefficient publication, production, and defaults.

## Authority

- [SPEC-A13-CYCLIC-STATE-PREDICTABILITY](../../specifications/SPEC-A13-CYCLIC-STATE-PREDICTABILITY.md)
- A11E16 terminal retirement of the regime-median rank-one loading
- A11E17 observed coherence and proxy-sensitivity diagnostic
- operator authorization for a new strategy and conditional station rollout

## Plan

1. Freeze roles, basis, predictors, estimators, and gates.
2. Publish exact source, authenticate inputs, execute, and byte-replay.
3. Review results, run repository gates, reconcile records, and either open a
   bounded fresh-generation successor or close the autonomous strategy.

## Data calendar and missingness preflight

Authenticate `daymet_official_365_v1` under SPEC-A10-CORPUS before analysis.
Require 1,200 candidate-fit and 240 fit-validation objects at 10,958 axis /
10,950 observed rows, exact masks, complete eligible months/years, and
confirmation=false.

## Execution & dispatch

Execute locally from the exact published `main` scaffold using pinned Python
3.12 and NumPy. No external service or scarce accelerator is used.

## Gates

- exact published source and dependency hashes;
- complete finite role, calendar, feature, target, and prediction surfaces;
- all scientific gates in the governing specification;
- byte-identical scientific replay and review without unresolved P0/P1;
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`;
- `git diff --check` and changed-document link validation.

Coverage/CRAP is not triggered because no production function changes.

## Exit criteria

Close `CYCLIC_STATE_PREDICTABILITY_SUPPORTED`,
`CYCLIC_STATE_PREDICTABILITY_NOT_SUPPORTED`, or an exact integrity HOLD. Only
the supported disposition authorizes a separate fresh-generation package.

## Artifacts

- `artifacts/execution-manifest-v1.json`, `analyze.py`, `test_analyze.py`.
- `artifacts/calendar-missingness-preflight-v1.json`.
- `artifacts/feature-target-v1.json`, `predictability-evidence-v1.json`, and
  `predictability-decision-v1.json`.
- `artifacts/execution-receipt-v1.json`, `review.md`, and `test-results.md`.
