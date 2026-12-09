# A11E16 Regime Loading Transfer ExecPlan

Status: complete — `LOADING_NONDEPLOYABLE_RETIRE_THERMAL_CAMPAIGN`

## Purpose / Big Picture

Replace the last development-fitted parameter in the validated AR(1) thermal
law with the simplest candidate-fit-only estimator.

## Progress

- [x] 2026-12-08: freeze the role firewall, estimator, and gates.
- [x] 2026-12-08: publish exact source, execute, byte-replay, review, and close.

## Surprises & Discoveries

- Candidate-fit objects include the daily temperature spread and observed-day
  count needed to estimate monthly-mean sampling variance without a generated
  faithful control at each grid point.
- A11E12 ruled out a common deterioration-based normalization; it did not test
  candidate-fit residual-covariance transfer.

## Decision Log

- Use one regime estimator and no ordered fallback.
- Freeze a `0.25 °C` maximum component difference across deterministic halves.
- Require parameter MAE improvement and unchanged A11E15 climate gates.

## Outcomes & Retrospective

The candidate-fit loading improved zero-loading MAE only slightly and failed
the frozen stability bound in two regimes. More importantly, the complete
A11E15 fresh grid worsened cross-month correlation in every cohort. The
terminal result retires this thermal overlay campaign: transferred persistence
is supported, but no role-correct loading parameterization is supported.

## Context and Orientation

Package: `docs/work-packages/20261208-a11e16-regime-loading-transfer/`.
A11E14 supplies candidate-fit loading access, and A11E15 supplies the sealed
fresh evaluation grid and target-fit loadings used only for evaluation.

## Plan of Work

Authenticate candidate-fit calendars, fit residual-covariance regime
loadings, test deterministic halves, reconstruct the A11E15 candidates with
transferred phi and loading, score, replay, and reconcile the records.

## Concrete Steps

Commit and push the scaffold on `main`; execute `analyze.py --execute` against
that exact commit; preserve hashes; rerun with `--replay`; compare outputs;
run package and repository gates; review; close and push.

## Validation and Acceptance

Require exact source, 1,200 fit objects and six regimes, finite unique
eigenpairs, stability, loading MAE improvement, all downstream gates,
byte-identical replay, confirmation=false, and repository gates.

## Idempotence and Recovery

The analysis is read-only over authenticated inputs and atomically rewrites
deterministic JSON outputs. Execute and replay are safely repeatable.

## Artifacts and Notes

No new CLIGEN streams or external resources are used.

## Interfaces and Dependencies

No production or public interface changes. Python/NumPy operate over pinned
predecessor artifacts and the local authenticated observed corpus.

## Revision Note

2026-12-08: initial plan; exact-source execution, replay, gates, review, and
terminal campaign closure completed without contract revision.
