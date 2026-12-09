# A11E17 — Observed Monthly Coherence Distribution

Status: `SCAFFOLDED`

Date: 2026-12-08

Evidence mode: role-separated observed diagnostic; confirmation sealed

Starting branch and push target: current `origin/main`, push `main`

## Objective

Compare historical monthly-temperature coherence across observed roles and
regimes, quantify the uncertainty of the short development proxy, and test
whether A11E16's annual-dispersion gains trade systematically against
cross-month coherence.

## Scope

Included: 1,440 fit-period Daymet objects, their 2,880 15-year half histories,
20 development objects, early/late-history comparisons, deterministic
moving-block target resampling, frozen A11E15/A11E16 reconstruction, and paired
tradeoff diagnostics.
Excluded: new CLIGEN generation, new loading estimators, changed scientific
gates, confirmation, public integration, production, and defaults.

## Authority

- [SPEC-A11-OBSERVED-MONTHLY-COHERENCE](../../specifications/SPEC-A11-OBSERVED-MONTHLY-COHERENCE.md)
- operator direction to understand observed coherence distributions and the
  station-monthly proxy before interpreting A11E16
- A11E16 terminal campaign disposition, retained without modification

## Plan

1. Freeze coherence estimands, role firewall, resampling, and interpretations.
2. Publish exact source, authenticate inputs, execute, and byte-replay.
3. Review results, run repository gates, reconcile records, and close.

## Data calendar and missingness preflight

Revalidate `daymet_official_365_v1` before scientific analysis. Require 1,440
fit-period objects at 10,958 axis / 10,950 observed rows and 20 development
objects at 5,844 axis / 5,840 observed rows. Preserve A11E1 mask-based
month/year eligibility, leap-year masks, inclusive bounds, role counts, and
confirmation=false.

## Gates

- exact published source and dependency hashes;
- calendar preflight before coherence or resampling analysis;
- finite 66-pair correlation vectors, complete role/regime counts, and a
  record-length-matched 15-year-half reference for 16-year development data;
- complete 640-row A11E15/A11E16 reconstruction matching frozen metrics;
- deterministic 1,000-replicate resampling and station tradeoff diagnostics;
- byte-identical replay, review, repository gates, links, and diff check.

Coverage/CRAP is not triggered unless production functions under `crates/`
change.

## Exit criteria

Close with the observed distribution, proxy-sensitivity classification, and
tradeoff association. Integrity failure is a HOLD. No result from this package
alone authorizes a campaign successor.

## Artifacts

- `artifacts/execution-manifest-v1.json`, `analyze.py`, `test_analyze.py`.
- `artifacts/calendar-missingness-preflight-v1.json`.
- `artifacts/coherence-distribution-v1.json`.
- `artifacts/proxy-sensitivity-v1.json` and `coherence-decision-v1.json`.
- `artifacts/execution-receipt-v1.json`, `review.md`, and `test-results.md`.
