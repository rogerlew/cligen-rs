# Distinguish single-source estimates from agreement

## Purpose / Big Picture
A single weather grid can provide a climate estimate but cannot demonstrate
agreement between sources. Count only comparisons.

## Progress
- [x] 2026-12-25. Reviewed the current catalog and completed preflight.
- [x] 2026-12-25 15:16 UTC. Verified all grid inputs, reran the NOAA comparison and reproduced native summaries.
- [x] 2026-12-25 15:29 UTC. Reproduced the estimates and compared every displayed grade.
- [x] 2026-12-25 15:31 UTC. Independent review by review_native passed without findings.
- [x] 2026-12-25 15:32 UTC. Verified all 2,730 files and 34 captures on port 8040.

## Surprises & Discoveries
All 51 resolved Daymet-only stations showed A following the location review in 2027.b6.5.

## Decision Log
Use S for a single source and reserve U for unresolved identities and locations.
The operator selected all three for agreement and the blend. Apply
25% PRISM, 25% gridMET specific humidity and 50% Daymet vapor pressure
where all three are available. The existing weights performed worse
than PRISM alone at the 41 development gauges. Keep that limitation
visible. Integrated main 7eb856c for independent review before deployment.

## Outcomes & Retrospective
The provisional 2027.b6.6 preview restores precipitation at 55 sites and
dew point at 51. All 7,420 single-source estimates stay outside the
warning rate. Prior snapshots replay unchanged. See the package for
coverage exceptions, generator diagnostics and independent review.

## Context and Orientation
Start from preview 87b60e8 including main 57a9216. Use tools/pages for
grading and display and tools/us2027_b310 for monthly inputs.

## Plan of Work
Audit the source counts and coverage rules. Add regression tests, regenerate
evidence and verify the site with desktop and mobile browsers.

## Concrete Steps
See docs/work-packages/20261225-us-2027-single-source/package.md.

## Validation and Acceptance
Reproduce source counts, reconcile every denominator and compare archived
routes and downloads. Run Rust and notebook checks.

## Idempotence and Recovery
Stage builds in separate private directories. Retain the previous preview.

## Artifacts and Notes
Keep grid samples outside Git. Commit aggregate checks and replay steps.

## Interfaces and Dependencies
Use the previous package environment, audited daily caches and receipts.

Revision after the operator requested the full native window. The
precipitation-only control showed 660 newly eligible months at 55 sites.
Deferred deployment until the dew-point comparison was available. Verified
the full Daymet vapor-pressure field in the cached responses, extracted
PRISM and acquired the ten missing gridMET RH and 30 specific-humidity
files under B310-1/single-source/dew. The NOAA comparison uses only the
298 original development identities. No new gauges or fit coefficients.
