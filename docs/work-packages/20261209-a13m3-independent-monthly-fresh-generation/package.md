# A13M3 — Independent Monthly Fresh Generation

Status: `EXECUTED-COMPLETE — INDEPENDENT_MONTHLY_FRESH_GENERATION_REJECTED`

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

## Outcome

Exact-source execution and byte-identical replay completed from published
commit `632cca70405fb191f9e703a54fd75722a12da909`. The candidate improved
annual-dispersion error to `0.29917` of faithful overall, and 639 of 640 pairs
improved. All stations and all four cohorts passed. Monthly means remained
exactly preserved.

The prospectively frozen regime guards rejected the candidate. Arid-boundary
annual low-frequency error was `1.36015` of faithful and cold was `1.08773`,
both above the `1.05` noninferiority limit. Four other regimes passed. The
result is not an integrity failure: all 640 pairs were present, every monthly
delta summed to exactly zero tenths, and the four scientific outputs replayed
byte-identically.

Disposition: `INDEPENDENT_MONTHLY_FRESH_GENERATION_REJECTED`. Station-schema
revision, all-station coefficient materialization, confirmation, production,
and defaults remain unauthorized.
