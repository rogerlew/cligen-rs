# A13M1 — Independent Monthly State Predictability

Status: `SCAFFOLDED`

Date: 2026-12-09

Evidence mode: role-separated observed predictability audit; confirmation sealed

Starting branch and push target: current `origin/main`, push `main`

## Objective

Determine whether twelve independent monthly interannual temperature
variances are representationally adequate and predictably transferable from
station-compatible climatology.

## Scope

Included: A13M0's exact 1,200/240 role surface and feature contract,
sampling-noise-corrected monthly variances, deterministic log-ridge fitting,
zero/global/regime comparators, hash-half stability, replay, and closure.
Excluded: off-diagonal covariance fitting, development and confirmation data,
new CLIGEN streams, schema changes, coefficient publication, and production.

## Authority

- [SPEC-A13-INDEPENDENT-MONTHLY-STATE](../../specifications/SPEC-A13-INDEPENDENT-MONTHLY-STATE.md)
- A13M0 negative closure and operator's continuing deployable-station objective

## Plan

1. Publish the frozen corrective source on `main`.
2. Authenticate inputs, execute the candidate-fit/validation audit, and replay.
3. Review, close, run repository gates, and open fresh generation only on pass.

## Data calendar and missingness preflight

Reuse and reauthenticate A13M0's `daymet_official_365_v1` fit-only preflight:
1,200 candidate-fit and 240 fit-validation objects at 10,958 axis / 10,950
observed rows, exact masks, complete eligible months/years, and no development
or confirmation access.

## Execution & dispatch

Execute locally from exact published `main` using pinned Python 3.12 and NumPy.

## Gates

- exact published source, dependencies, roles, calendar, and finite surfaces;
- all scientific gates in the governing specification;
- byte-identical replay and review without unresolved P0/P1;
- package unit tests, Cargo gates, `git diff --check`, and link validation.

Coverage/CRAP is not triggered because no production function changes.

## Exit criteria

Close supported, not supported, or exact integrity HOLD. Only a supported
decision authorizes fresh-generation validation.

## Artifacts

- `artifacts/execution-manifest-v1.json`, `analyze.py`, `test_analyze.py`.
- preflight, feature/target, evidence, decision, receipt, review, and tests.
