# Continuous climate v2 and joint daily weather

## Purpose / Big Picture

A continuous station run should provide daily precipitation and its storm
shape, temperature, solar radiation, wind, dew point and humidity in one
standalone Parquet file. First deliver an explicit baseline that preserves
the existing weather. Then test whether conditioning thermal, radiation and
moisture variables together with precipitation produces better weather.

## Progress

- [x] 2026-12-24 11:01 UTC — Inspect A3, profile and station contracts.
- [x] 2026-12-24 11:05 UTC — Prepare [A4a-STOCH](../work-packages/20261224-a4a-stochastic-parquet/package.md) and replay seven controls.
- [ ] 2026-12-24 — A4a-STOCH implementation and standalone readback.
- [ ] 2026-12-24 — A4b-STOCH calibration study.
- [ ] 2026-12-24 — A4c-STOCH experimental joint generator.
- [ ] 2026-12-24 — A4d-STOCH evaluation and disposition.

Unchecked dates record planning, with no scheduled execution.

## Surprises & Discoveries

The v2 row already carries one RH or vapor pressure deficit (VPD) pair.
The current reader requires mapped input provenance and interprets false
observation flags as masked source days. An entirely generated file
needs its own provenance. A4a and A4b already describe station work,
so use the STOCH suffix throughout this sequence.

For New Meadows, the existing generated daily dew point would give
RHmax above 100% before bounding on 9,784 of 11,322 days. Across the four
donors the fraction ranges from 19.0% to 86.4%. These are diagnostic
frequencies. They cannot establish a bias without independent observations.

## Decision Log

- 2026-12-24 — Preserve all original weather in A4a. Use A3's daily
  dew point conversion and explicit original-stream and K10 selectors.
  Keep the 23-field layout and separate the provenance families.
- 2026-12-24 — Include precipitation occurrence **and amount** in the
  first conditional model. Existing monthly station statistics alone
  do not identify the required dependence. Keep storm synthesis and
  precipitation generation fixed for the initial comparison.
- 2026-12-24 — Favor RH extrema for the first study. The alternate
  v2 fields are deficits in Pa. Actual vapor pressure extrema would
  require another output contract.

## Outcomes & Retrospective

Preparation produced a [draft contract](../specifications/SPEC-STOCHASTIC-PARQUET.md),
proposed runspecs, reference hashes and an executable comparison.
The current binary rejects both proposed selectors as expected.
No implementation, scientific promotion or downstream adoption is claimed.
Update this section at each package disposition.

## Context and Orientation

Run from the root of rogerlew/cligen-rs. The continuous generator in
`crates/cligen/src/daily.rs` couples temperature and dew point. It draws
radiation separately. `crates/cligen/src/runspec.rs` publishes continuous
v1 and selects the v2 path for mapped input. The main seams are
`runspec/climate.rs`, `runspec/publication.rs`, `observed_parquet/humidity.rs`
and `parquet_output/v2.rs` under `crates/cligen/src/`. Consult
[ADR-0001](../decisions/0001-source-code-authority-port.md),
[ADR-0002](../decisions/0002-quality-metrics-authority.md) and
[the coding standard](../standards/rust-scientific-coding-standard.md)
before editing the generator.

## Plan of Work

**A4a-STOCH — interoperability.** Finalize the proposed profiles and
test the current v1 controls before code. Run each proposed continuous
profile once per case, derive RH before text rounding and deliver the
staged file set. Read the Parquet file alone. Require complete generated
coverage, unchanged precipitation, daily fields and process counters,
accurate saturation counts and continued A3 rejection of forged inputs.

**A4b-STOCH — calibration.** Prepare a separate package to fit an
offline, versioned station companion. Start with the roles in the
[A3 gridMET example](../work-packages/20261223-a3-observed-parquet/artifacts/gridmet.yaml)
if authorized aligned data are available. Freeze site and year splits,
units, calendar transform, axis and observation counts, leap and boundary
tests and mask eligibility before fitting. Require joint valid daily
rows, complete observed periods for period statistics and no crossing of
missing days for lag pairs. Keep confirmation data reserved. Verify that
a repeated fit reproduces its parameters and lineage and report sample
support by month, wet state and amount. Reject unsupported fits explicitly.

**A4c-STOCH — development.** Start with one conditional empirical
resampling experiment. Given season, generated wet state and amount,
and previous thermal and moisture state, select a historical residual
vector for daily mean temperature, diurnal range, solar transmissivity
and humidity together. Reconstruct ordered, bounded daily fields and a
consistent dew point. Use a separate declared random stream. Compare
paired runs to A4a at the same station and burn. Require identical
precipitation, storm fields and original stream counts, plus deterministic
replay and a complete record of physical boundary adjustments. Any
change to precipitation generation needs a separate hypothesis.

**A4d-STOCH — evaluation.** Freeze thresholds and independent evaluation
roles before examining held-out values. Use replicated 30- and 100-year
runs. Measure wet/dry transitions, storm and amount distributions, wet
versus dry thermal range, radiation and RH conditional on amount, lagged
dependence, saturation and compound hot-dry, warm-wet and cold-season
events. Compare distributions with held-out climate, without requiring
simulated weather to match specific observed dates. Require preserved
precipitation and improved joint behavior without material degradation
of marginal statistics. Qualify downstream snow and melt effects with
a compatible Forest reader before any hydrologic claim. Record promotion
or hold with the failed criterion and next bounded test.

## Concrete Steps

For A4a execution start a new worktree at current `origin/main` on
`feat/stochastic-parquet-v2`. In its root run the
[control and candidate commands](../work-packages/20261224-a4a-stochastic-parquet/artifacts/verification.md#reproduce-from-the-repository-root).
The initial comparison must reproduce the committed receipt. The
candidate comparison must pass after implementation. Each later stage
gets a package, specification, frozen tests and recorded commands before
its experiment. The current dispatch covers only the roadmap and preparation.

## Validation and Acceptance

The [A4a verification matrix](../work-packages/20261224-a4a-stochastic-parquet/artifacts/verification.md#required-tests-for-implementation)
covers both streams, humidity boundaries, precipitation, identity and
failure recovery. Run all AGENTS gates for each package. Require current
`cligen-required` and resolved review threads before merging. Advance
scientific claims only as far as the independent evidence permits.

## Idempotence and Recovery

Controls run in isolated temporary directories. Preserve the frozen
receipt if replay differs and investigate inputs, version and toolchain.
Keep existing destinations intact on handled publication failure. Use
[A3 recovery](../specifications/SPEC-OBSERVED-PARQUET.md#publication-and-recovery)
for interrupted installs. Keep failed fits and evaluation evidence under
their original IDs. Never reuse a confirmation partition as development
data.

## Artifacts and Notes

[Package](../work-packages/20261224-a4a-stochastic-parquet/package.md) ·
[Control receipt](../work-packages/20261224-a4a-stochastic-parquet/artifacts/baseline.json) ·
[Comparison script](../work-packages/20261224-a4a-stochastic-parquet/artifacts/check.py)

## Interfaces and Dependencies

Use the existing [climate layout](../specifications/SPEC-CLI-PARQUET.md)
and [A3 daily humidity rules](../specifications/SPEC-OBSERVED-PARQUET.md#daily-humidity-in-cligen-rs).
The test oracle needs Python and PyArrow. A4a introduces no dataset or
runtime model dependency. Subsequent studies require a documented fit
artifact and independently eligible data. No WEPPpy or Forest changes
are included here.

Revision 2026-12-24 — Opened the four-stage plan and prepared A4a.
