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
- [x] 2026-12-09: publish, execute, byte-replay, and negatively close A13M0 as
  `CYCLIC_STATE_PREDICTABILITY_NOT_SUPPORTED`.
- [x] 2026-12-09: freeze the bounded A13M1 independent-month corrective.
- [x] 2026-12-09: publish and execute A13M1 from exact `origin/main` source.
- [x] 2026-12-09: publish, execute, replay, and support A13M1 on its full
  diagnostic predictor surface.
- [x] 2026-12-09: identify unavailable `.par` predictors and freeze A13M2 using
  only location, regime, and monthly temperature normals.
- [x] 2026-12-09: publish and execute A13M2 from exact `origin/main` source.
- [x] 2026-12-09: publish, execute, replay, and support A13M2 on the
  station-available predictor surface.
- [x] 2026-12-09: freeze A13M3 fresh CLIGEN generation with new burns,
  independent month seeds, transferred regime persistence, and regime guards.
- [x] 2026-12-09: publish, execute, and byte-replay A13M3 from exact
  `origin/main` source.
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
- A13M0 showed that a fixed two-harmonic rank-two surface is itself too
  restrictive: even its oracle missed the representation gate, while ridge
  transfer was stable but only marginally better than the regime median.
- A13M1's independent monthly variances passed all scientific gates, but its
  Daymet dispersion and persistence predictors do not exist in legacy station
  records. A reduced station-available surface is required before generation.
- A13M2 retained a material held-out advantage without unavailable predictors;
  cold stations require explicit downstream guards.
- A13M3 improved annual dispersion in 639 of 640 pairs and passed aggregate,
  station, and cohort gates, but arid-boundary and cold low-frequency regime
  guards failed. Schema revision and coefficient rollout remain blocked.

## Decision Log

- Start a new A13 lineage rather than reopen the retired A11 rank-one law.
- Use two latent factors in a fixed cyclic Fourier basis so month-pair structure
  can vary without twelve unconstrained coefficients.
- Restrict predictors to information representable by the typed station model.
- Reserve `.par`/station-schema work until predictability and generation pass;
  legacy 83-record `.par` bytes remain a faithful compatibility input.
- Test independent monthly persistent states next. This removes the shared
  cross-month covariance that failed both A11E16 and A13M0 while retaining the
  smallest mechanism capable of repairing interannual variance.

## Outcomes & Retrospective

A13M0 closed negatively. A13M1 established a supported independent-month
representation, and A13M2 established station-available transfer. A13M3
rejected the fresh candidate on two regime low-frequency guards, so schema
work remains unauthorized.

## Context and Orientation

The first package was
`docs/work-packages/20261209-a13m0-cyclic-state-predictability/`. It consumes
the authenticated A10 corpus through A11E17's loader. A11E16 and A11E17 are
immutable predecessor evidence. Its corrective successor is
`docs/work-packages/20261209-a13m1-independent-monthly-state/`. The modern station surface is governed by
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

2026-12-09: recorded A13M0's negative result and opened the simplest corrective,
independent monthly interannual states with no imposed cross-month covariance.

2026-12-09: recorded A13M1's supported result and added A13M2 after verifying
that the original diagnostic predictor vector could not be populated from all
legacy station files.

2026-12-09: recorded A13M2's supported reduced predictor and opened fresh
generation with explicit cold-regime protection.

2026-12-09: executed A13M3. Strong aggregate gains did not override failed
arid-boundary and cold low-frequency guards; schema and rollout remain blocked.
