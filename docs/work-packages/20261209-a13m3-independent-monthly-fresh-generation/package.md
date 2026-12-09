# A13M3 — Independent Monthly Fresh Generation

Status: `SCAFFOLDED`

Date: 2026-12-09

Evidence mode: prospective fresh-burn development validation; confirmation sealed

Starting branch and push target: current `origin/main`, push `main`

## Objective

Determine whether station-predicted independent monthly persistent temperature
states improve fresh CLIGEN sequences without monthly-mean, coherence,
persistence, station, cohort, or regime regressions.

## Scope

Included: 20 development stations, 32 new burns, station-file predictors,
A13M2 coefficients, A11E14 regime persistence, 640 paired metrics, replay, and
closure. Excluded: station schema changes, collection publication,
confirmation, production, and defaults.

## Authority

- [SPEC-A13-INDEPENDENT-MONTHLY-FRESH-GENERATION](../../specifications/SPEC-A13-INDEPENDENT-MONTHLY-FRESH-GENERATION.md)
- A13M2 `STATION_AVAILABLE_PREDICTABILITY_SUPPORTED`
- operator's conditional all-U.S.-station objective

## Plan

Publish exact source, generate the fresh paired grid, replay from its bound
input bundle, review, run gates, and close.

## Data calendar and missingness preflight

Reauthenticate the 20 development objects at 5,844 axis / 5,840 observed rows
under SPEC-A10-CORPUS before generation. Confirmation remains sealed.

## Execution & dispatch

Execute locally from exact published `main`; build the locked release CLIGEN
binary and use the hash-pinned `us-2015/2026.07` station collection.

## Gates

All governing scientific, identity, replay, Cargo, diff, and link gates.
Coverage/CRAP is not triggered because production functions are unchanged.

## Exit criteria

Close validated, rejected, or exact integrity HOLD. Only validation authorizes
station schema and coefficient materialization.

## Artifacts

Manifest, executor/tests, replay-input bundle, coefficient bundle, preflight,
development evidence and decision, receipt, review, and tests.
