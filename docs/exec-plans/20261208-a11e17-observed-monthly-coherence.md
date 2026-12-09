# A11E17 Observed Monthly Coherence ExecPlan

Status: complete — `COHERENCE_PENALTY_RESAMPLING_ROBUST`

## Purpose / Big Picture

Determine whether A11E16's cross-month correlation penalty is large relative
to the distribution and sampling uncertainty of the historical Daymet monthly
temperature proxy, and test the proposed annual-dispersion/coherence tradeoff.

## Progress

- [x] 2026-12-08: freeze estimands, role firewall, resampling law, and
  interpretation limits.
- [x] 2026-12-08: publish corrected exact source, execute, byte-replay, review,
  and close.

## Surprises & Discoveries

- The 20 development targets are 16-year Daymet V4 R1 single-pixel histories
  at station locations, so their correlation matrices are proxies with both
  product and finite-history uncertainty.
- The initial exact-source pass ranked 16-year development correlations against
  30-year fit correlations. Their near-universal distance outliers mainly
  reflected record-length mismatch, so the frozen descriptive comparison was
  corrected to use both 15-year halves of every fit history.

## Decision Log

- Characterize all 1,440 fit-period objects, retaining candidate-fit and
  fit-validation roles separately.
- Use 2,400 candidate-fit and 480 fit-validation half histories for the primary
  record-length-matched comparison with 16-year development histories.
- Use deterministic early/late splits plus a five-year circular moving-block
  sensitivity analysis for the development histories.
- Reconstruct A11E15 and A11E16 from frozen replay inputs; do not generate new
  CLIGEN streams or access confirmation.

## Outcomes & Retrospective

The observed target is a noisy finite-history Daymet proxy, but paired target
resampling did not overturn the A11E16 coherence ranking. The transferred
loading over-strengthens longer-separation month correlations. No positive
annual-gain/coherence-penalty association was resolved, so the evidence does
not support an unavoidable tradeoff. A11E16 remains terminal because its
role-correct loading law is unstable and its coherence penalty is robust; this
diagnostic authorizes no successor.

## Context and Orientation

Package: `docs/work-packages/20261208-a11e17-observed-monthly-coherence/`.
A11E1/A11E14 authenticate observed monthly matrices. A11E15 supplies the
fresh faithful grid and target-fitted loading reference. A11E16 supplies the
transferred regime loading and frozen paired metrics.

## Plan of Work

Authenticate calendars before analysis, summarize observed coherence by role
and regime, quantify split-history disagreement, reconstruct the 640 streams,
run target-history resampling and tradeoff diagnostics, replay, and reconcile
the campaign record.

## Concrete Steps

Commit and push the scaffold on `main`; execute `analyze.py --execute` against
that exact commit using the pinned Python environment; preserve output hashes;
rerun with `--replay`; compare outputs; run package and repository gates;
review, close, commit, and push.

## Validation and Acceptance

Require exact source, expected object/calendar counts, complete finite
coherence vectors, frozen-metric agreement, deterministic resampling,
byte-identical replay, confirmation=false, and all repository gates.

## Idempotence and Recovery

The analysis reads authenticated local inputs and atomically replaces its JSON
outputs. Execute and replay are safely repeatable.

## Artifacts and Notes

No new CLIGEN streams or external resources are used. Generated evidence is
kept under the work package's `artifacts/` directory.

## Interfaces and Dependencies

No production or public interface changes. Python 3.11 and NumPy 2.3 operate
over pinned A11E predecessor artifacts and the local authenticated corpus.

## Revision Note

2026-12-08: initial diagnostic plan frozen from the operator's request to
understand observed monthly-coherence distributions and proxy uncertainty.
After the first exact-source pass, added a record-length-matched descriptive
reference; no disposition boundary or resampling rule changed.
