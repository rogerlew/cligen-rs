# A13 Transferable Cyclic Temperature State ExecPlan

Status: active

## Purpose / Big Picture

Deliver a simple stochastic temperature extension whose parameters can be
computed for every U.S. CLIGEN station without observing the target station's
future annual sequence. First establish held-out predictability, then validate
generated weather, and only after those scientific gates pass revise the typed
station schema and publish a coefficient-bearing U.S. station collection.
Faithful CLIGEN remains byte-identical and unchanged.

## Progress

- [x] 2026-12-09: operator authorized the new strategy and conditional
  station-schema/database rollout.
- [x] 2026-12-09: freeze A13M0 cyclic representation, station-compatible
  predictors, held-out roles, estimators, and gates.
- [ ] Publish and execute A13M0 from exact `origin/main` source.
- [ ] If supported, freeze and execute fresh-generation validation.
- [ ] If generation passes, specify and implement the station-schema revision,
  conversion compatibility, coefficient builder, and full U.S. collection.
- [ ] Validate installation, provenance, faithful compatibility, and rollout.

## Surprises & Discoveries

- A11E15 established that transferred regime AR(1) persistence works on fresh
  burns, while A11E16 showed that one regime-median rank-one loading is unstable
  and damages cross-month coherence.
- A11E17 showed that the coherence penalty survives target-history resampling;
  development stations differ mainly in month-pair arrangement, not aggregate
  coherence strength.

## Decision Log

- Start a new A13 lineage rather than reopen the retired A11 rank-one law.
- Use two latent factors in a fixed cyclic Fourier basis so month-pair structure
  can vary without twelve unconstrained coefficients.
- Restrict predictors to information representable by the typed station model.
- Reserve `.par`/station-schema work until predictability and generation pass;
  legacy 83-record `.par` bytes remain a faithful compatibility input.

## Outcomes & Retrospective

Pending A13M0 execution.

## Context and Orientation

The first package is
`docs/work-packages/20261209-a13m0-cyclic-state-predictability/`. It consumes
the authenticated A10 corpus through A11E17's loader. A11E16 and A11E17 are
immutable predecessor evidence. The modern station surface is governed by
`docs/specifications/SPEC-STATION-DOCUMENT.md`; the legacy fixed-width input is
governed by `docs/specifications/SPEC-PAR.md`.

## Plan of Work

Milestone 1 computes noise-corrected monthly-temperature covariance targets,
fits only candidate-role models, and decides on untouched fit-validation
objects. Milestone 2, if authorized by Milestone 1, generates fresh faithful
controls and paired cyclic candidates using the already validated transferable
AR(1) persistence. Milestone 3, only after generation passes, versions the
station document, implements coefficient consumption and provenance, and
builds deterministic coefficients for every U.S. station database entry.

## Concrete Steps

From the repository root, validate and test the package, commit the scaffold,
push `main`, then run `analyze.py --execute --source-commit <published HEAD>`
with the pinned Python runtime. Preserve output hashes, rerun with `--replay`,
compare byte-identical scientific artifacts, review, run repository gates, and
reconcile the package, catalogs, roadmap, and this plan.

## Validation and Acceptance

A13M0 uses the frozen gates in
`docs/specifications/SPEC-A13-CYCLIC-STATE-PREDICTABILITY.md`. Later generation
must preserve monthly means exactly and pass annual dispersion, lag-one,
low-frequency, cross-month coherence, station, and cohort gates against
faithful. Schema rollout additionally requires legacy-input compatibility,
round-trip schema tests, complete station counts, deterministic coefficient
hashes, provenance, Cargo gates, coverage, and CRAP.

## Idempotence and Recovery

Analysis writes JSON through `.part` files and atomically replaces outputs.
Execute and replay are deterministic and safely repeatable. A failed scientific
gate is retained as evidence and does not trigger schema work. Never alter or
regenerate the existing station collection in place; a successful rollout uses
a new versioned collection and manifest.

## Artifacts and Notes

Every package retains its manifest, exact source identity, preflight, evidence,
decision, replay receipt, review, and test results. Large station collections
remain release assets outside the crate under SPEC-STATION-DB.

## Interfaces and Dependencies

A13M0 changes no runtime interface. Later milestones may revise the typed
station-document schema, generation-profile registry, provenance, station DB
manifest, CLI conversion, and generator extension seam. They must not alter
faithful-mode arithmetic or silently reinterpret legacy `.par` inputs.

## Revision Note

2026-12-09: initial plan created from the operator's instruction to proceed and,
if the strategy is functional, revise the station parameter schema and generate
coefficients for all U.S. climate stations.
