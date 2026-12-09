# A11E15 Transferred AR(1) Fresh-Burn Validation ExecPlan

Status: complete — `TRANSFERRED_AR1_FRESH_BURN_VALIDATED`

## Purpose / Big Picture

Determine whether the candidate-fit regime persistence selected by A11E14
remains useful on entirely new stochastic identities.

## Progress

- [x] 2026-12-08: recover A11E13/A11E14 authority and freeze the package.
- [x] 2026-12-08: publish exact source, execute, byte-replay, review, and close.

## Surprises & Discoveries

- A11E14 transfers persistence only; the station loading remains a
  development-fitted research quantity and bounds the claim of this package.

## Decision Log

- Reuse A11E13 gates without relaxation.
- Refit the frozen A11E10 loading procedure on the fresh faithful controls.
- Use development corpus regimes, never panel strata, for phi assignment.

## Outcomes & Retrospective

The transferred regime persistence passed the unchanged overall, station, and
four-cohort gates on 640 fresh pairs. Annual dispersion improved in 639 pairs,
and exact replay closed the evidence chain. The result is deliberately not a
deployable parameterization because station loading remains fitted from target
development observations. The next scientific choice is a prospective loading
parameterization hypothesis, not an automatic implementation successor.

## Context and Orientation

Package: `docs/work-packages/20261208-a11e15-transferred-ar1-fresh-burn-validation/`.
A11E10 supplies the fresh-generation pattern, A11E13 the AR(1) transform, and
A11E14 the fixed regime medians.

## Plan of Work

Publish the frozen executor, generate 32 fresh faithful controls per station,
fit loadings before candidate construction, apply transferred AR(1) states,
score 640 pairs, replay from the compact bundle, and reconcile records.

## Concrete Steps

Commit and push the scaffold on `main`; run `execute.py --execute` against that
exact commit; preserve the outputs; rerun with `--replay`; compare hashes; run
the repository gates; record review and terminal disposition; commit and push.

## Validation and Acceptance

Require exact source identity, calendar preflight, disjoint identities,
complete finite outputs, zero-sum monthly tenths, overall and four-cohort
decisions, byte-identical replay, confirmation=false, and repository gates.

## Idempotence and Recovery

Generation uses `target/a11e15-runtime` and fails if it already exists. It is
removed in a `finally` block. Replay is deterministic and safely repeatable.

## Artifacts and Notes

The compact replay bundle is evidence and intentionally contains development
observations already authorized for this research role. Confirmation data is
never loaded.

## Interfaces and Dependencies

No production or public interface changes. Runtime dependencies are Python,
NumPy, Cargo, the station cache, and authenticated predecessor artifacts.

## Revision Note

2026-12-08: initial plan; exact-source execution, replay, gates, review, and
closure completed without contract revision.
