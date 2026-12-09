# A11E17 — Observed Monthly Coherence Distribution

Status: `EXECUTED-COMPLETE — COHERENCE_PENALTY_RESAMPLING_ROBUST`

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

## Outcome

Exact-source execution and byte-identical replay completed from published
commit `905ada1f1ea34f623ab35ec0e229b8fcf77e7beb`. Candidate-fit and held-out
fit-validation distributions were nearly identical. For record-length-matched
15-year histories, their median off-diagonal correlations were `0.06647` and
`0.06883`, and their median leading-eigenvalue fractions were `0.25631` and
`0.25896`. The 16-year development leading fraction was similarly `0.25896`,
but its seasonal arrangement differed: correlations at three- and four-month
separation were materially more positive, and 17 of 20 development matrices
were at or above the 99th percentile of distance from their regime median.

The station target is demonstrably a noisy proxy: a five-year moving-block
resample differs from its full 16-year correlation vector by median RMSE
`0.19668`. That uncertainty does not erase the paired A11E16 result. Across
1,000 shared-target resamples, the transferred-to-faithful error ratio had a
central 95% range of `1.12322`--`1.20048`; the unresampled ratio was `1.20161`.
The A11E15 target-fitted reference ranged `0.92698`--`1.01993`, so its small
apparent coherence gain is proxy-sensitive and not an out-of-sample result.

There is no resolved positive annual-dispersion/coherence tradeoff. The
all-stream Spearman association was `-0.22944`, the station-median value was
`-0.29474`, and the station-bootstrap central 95% range was
`-0.64010`--`0.12177`. A11E16 instead over-strengthened several longer
calendar-separation correlations: for six-month-separated months the median
correlation was `0.18436` versus `0.01993` observed and `-0.00507` faithful.

Disposition: `COHERENCE_PENALTY_RESAMPLING_ROBUST`. The result refines the
interpretation of A11E16 but does not change its terminal disposition or
authorize a successor, confirmation, production, or a default change.
