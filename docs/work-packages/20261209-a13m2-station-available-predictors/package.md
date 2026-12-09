# A13M2 — Station-Available Predictor Transfer

Status: `SCAFFOLDED`

Date: 2026-12-09

Evidence mode: role-separated observed predictability audit; confirmation sealed

Starting branch and push target: current `origin/main`, push `main`

## Objective

Repeat A13M1's independent-month transfer decision after removing predictors
that cannot be populated from every legacy U.S. station parameter file.

## Scope

Included: exact A13M1 roles, targets, estimators, gates, and evidence with a
reduced location/regime/monthly-normal feature vector. Excluded: development
and confirmation data, generation, station schema, coefficients, and runtime.

## Authority

- [SPEC-A13-STATION-AVAILABLE-PREDICTORS](../../specifications/SPEC-A13-STATION-AVAILABLE-PREDICTORS.md)
- A13M1 supported representation and deployment-surface finding
- operator objective to populate coefficients for all U.S. stations only after
  functional validation

## Plan

Publish exact source, execute and replay the reduced audit, review, close, and
open fresh generation only on pass.

## Data calendar and missingness preflight

Reauthenticate A13M1's fit-only `daymet_official_365_v1` surface: 1,200
candidate-fit and 240 fit-validation objects; no development or confirmation.

## Execution & dispatch

Execute locally from exact published `main` using pinned Python 3.12 and NumPy.

## Gates

A13M1's exact scientific thresholds, dependency and role identity,
byte-identical replay, review, package tests, Cargo gates, diff and link checks.
Coverage/CRAP is not triggered because production code is unchanged.

## Exit criteria

Close supported, not supported, or exact integrity HOLD. Only support opens
fresh-generation validation.

## Artifacts

Manifest, source/tests, preflight, feature/target, evidence, decision, receipt,
review, and test results.
