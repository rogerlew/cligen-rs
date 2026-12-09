# A13M2 — Station-Available Predictor Transfer

Status: `EXECUTED-COMPLETE — STATION_AVAILABLE_PREDICTABILITY_SUPPORTED`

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

## Outcome

Exact-source execution and byte-identical replay completed from published
commit `9efa618abab8894e5369459b65c390ddf6f12bf3`. The reduced model passed
all gates using only location, regime, and monthly temperature normals. Median
and mean monthly-variance error ratios versus the regime median were `0.88964`
and `0.80630`; five of six regimes improved, and hash-half disagreement was
`0.20276` of held-out error. The cold regime was worse than its regime median,
so fresh generation retains explicit station, cohort, and regime guards.

Disposition: `STATION_AVAILABLE_PREDICTABILITY_SUPPORTED`. A separate fresh
generation package is authorized. Station schema revision, coefficient
publication, confirmation, production, and defaults remain unauthorized.
