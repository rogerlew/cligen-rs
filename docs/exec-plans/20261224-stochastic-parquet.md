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
- [x] 2026-12-24 11:17 UTC — Select PRISM Daily for the first calibration study and gridMET for comparison.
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
- 2026-12-24 — Keep A4a's derived RH baseline. For A4b, prioritize
  PRISM Daily because it supplies precipitation, temperature, solar
  radiation, dew point and both VPD extrema on one grid. Use gridMET
  RH extrema as a separate comparator. VPD measures a deficit. Actual
  vapor pressure extrema would require another output contract.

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
offline, versioned station companion. Follow the
[daily source plan](#a4b-daily-calibration-sources) for PRISM and gridMET.
Freeze site and year splits, units, the source-to-Gregorian calendar
transform, expected axis and valid observation counts, leap-year and
window-boundary tests and mask eligibility before fitting. Require all
selected fields on each eligible day. Use complete observed months and
years for period statistics and never form lag pairs across missing days.
Keep confirmation data reserved. Repeat the fit to verify its parameters
and lineage. Report sample counts by month, wet state and amount.
Reject unsupported fits explicitly.

**A4c-STOCH — development.** Start with one conditional empirical
resampling experiment. Given season, generated wet state and amount,
and previous thermal and moisture state, select a historical residual
vector for daily mean temperature, diurnal range, solar transmissivity
and the selected moisture pair together. Reconstruct ordered, bounded
daily fields and a consistent dew point. Check that interpolated deficits
yield positive vapor pressure on the consumer's hourly temperature path
before qualifying the VPD method for Forest. Use a separate declared
random stream. Compare paired runs to A4a at the same station and burn.
Require identical precipitation, storm fields and original stream counts.
Verify deterministic replay and record every physical boundary adjustment.
Any change to precipitation generation needs a separate hypothesis.

**A4d-STOCH — evaluation.** Freeze thresholds and independent evaluation
roles before examining held-out values. Use replicated 30- and 100-year
runs. Measure wet/dry transitions, storm and amount distributions, wet
versus dry thermal range, radiation and moisture conditional on amount,
lagged dependence, saturation and compound hot-dry, warm-wet and cold-season
events. Evaluate VPD and RH against their respective source variables.
Compare methods on a shared quantity such as hourly vapor pressure using
the same temperature path and independent measurements. Evaluate
distributions against held-out climate across the full period. Simulated
days need no one-to-one match with historical dates. Require preserved
precipitation and improved joint behavior without material degradation
of marginal statistics. Qualify downstream snow and melt effects with
a compatible Forest reader before any hydrologic claim. Record promotion
or hold with the failed criterion and next bounded test.

## A4b daily calibration sources

Use CONUS PRISM Daily at 30 arcseconds (about 800 m) as the first
candidate. The [February 2026 PRISM dataset description](https://prism.oregonstate.edu/documents/PRISM_datasets.pdf#page=1)
documents daily solar coverage from 1 January 1981. Pin the daily series
(AN81d through 2020, AN91d thereafter), cell, release, extraction method,
units and input hashes. The existing monthly PRISM normals used for
station localization cannot supply these daily relationships.

| Role | PRISM Daily | gridMET comparison |
|---|---|---|
| Precipitation occurrence and amount | `ppt` in mm/day | Daily precipitation in mm |
| Temperature | `tmin`, `tmax` in °C | Daily Tmin, Tmax in °C |
| Solar radiation | Horizontal `soltotal` in MJ/m²/day | Daily horizontal radiation in the declared units |
| Moisture endpoints | `vpdmin`, `vpdmax` in hPa, multiply by 100 for Pa | RHmin, RHmax in percent |
| Scalar dew point | Preserve raw `tdmean` in °C | Retain the supplied daily dew point and its lineage |

Use [the A3 VPD mapping](../work-packages/20261223-a3-observed-parquet/artifacts/prism-vpd.yaml)
for PRISM and [the RH mapping](../work-packages/20261223-a3-observed-parquet/artifacts/gridmet.yaml)
for gridMET. Keep deficit extrema in Pa under `linear_vpd_v1` and RH
extrema under `melodist_h4_v1`. Each file carries one complete pair.
The scalar dew point remains available for legacy text. Use the
[declared solar conversion](../specifications/SPEC-OBSERVED-PARQUET.md#column-bindings)
at the climate boundary. Keep terrain-adjusted `solslope` out of the
horizontal radiation fit.

The [WEPPpy bulk contract](../observed-weather-flow.md#what-the-active-producers-supply)
currently supplies five PRISM fields. A4b needs both additional VPD
grids for the same cells and days. Verify those fields and units in
the input inventory before fitting. A five-field cache entry cannot
satisfy the seven-field request. Never fill the pair from `tdmean`.

Preserve the [PRISM day](https://prism.oregonstate.edu/documents/PRISM_datasets.pdf#page=13)
ending at 12:00 UTC on the labeled date. Document each product's time
window and spatial support before matching sites and periods. Where
windows differ, compare distributions within each product and restrict
event matching to compatible windows. Never shift dates by assumption.
PRISM can use minimum RH to guide solar interpolation. Check the
estimated solar–moisture relationship against independent station
measurements before claiming physical skill.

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
runtime model dependency. A4b needs a verified seven-field PRISM
inventory and separate gridMET inputs. This planning revision involves
no data acquisition or changes to WEPPpy or Forest.

Revision 2026-12-24 — Opened the four-stage plan and prepared A4a.

Revision 2026-12-24 — Replaced the provisional gridMET-first choice with
PRISM Daily as the first A4b candidate. Recorded acquisition, timing and
independent evaluation requirements. A4a stays unchanged.
