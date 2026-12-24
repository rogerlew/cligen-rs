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
- [x] 2026-12-24 11:20 UTC — Rebuild the v1 controls and reproduce the frozen receipt.
- [x] 2026-12-24 11:30 UTC — Implement A4a-STOCH, verify both readers and compare all seven runs.
- [x] 2026-12-24 11:33 UTC — Complete the local gates and record the supplemental 200-year row-group check.
- [x] 2026-12-24 14:50 UTC — Scaffold [A4b-STOCH](../work-packages/20261224-a4b-stochastic-calibration/package.md) and verify synthetic calendar and unit controls.
- [x] 2026-12-24 15:18 UTC — Review development source masks, retain strict holds and freeze X1 exclusions.
- [x] 2026-12-24 15:20 UTC — Seal development fits before validation and freeze comparison before replication.
- [x] 2026-12-24 15:23 UTC — Repeat at Fish Springs and audit the six companions.
- [x] 2026-12-24 15:25 UTC — Reproduce both phases from private source snapshots and verify local gates.
- [x] 2026-12-24 15:36 UTC — Freeze [A4c-STOCH](../work-packages/20261224-a4c-stochastic-joint/package.md) and check calendar, fitted companion and A4a inputs.
- [x] 2026-12-24 15:38 UTC — Seal original and K10 runs before scoring and verify the donor stream.
- [x] 2026-12-24 15:43 UTC — Independently check diagnostics and reproduce A4c on the campaign worktree.
- [x] 2026-12-24 15:54 UTC — Freeze [A4d-STOCH](../work-packages/20261224-a4d-stochastic-evaluation/package.md) and the station-error criterion.
- [x] 2026-12-24 15:56 UTC — Review calendar and actual masks before replication.
- [x] 2026-12-24 15:59 UTC — Reproduce the paired matrix and diagnose the four rejected parents.
- [x] 2026-12-24 16:04 UTC — Verify the scientific hold and close the evaluation campaign.

The scientific evaluation is closed on hold. No production adoption
or downstream change follows from campaign completion.

## Surprises & Discoveries

The v2 row already carries one RH or vapor pressure deficit (VPD) pair.
The A3 reader requires mapped input provenance and interprets false
observation flags as masked source days. Continuous files use provenance 5
and count all days as generated. A4a and A4b already describe station work,
so use the STOCH suffix throughout this sequence.

For New Meadows, the existing generated daily dew point would give
RHmax above 100% before bounding on 9,784 of 11,322 days. Across the four
donors the fraction ranges from 19.0% to 86.4%. These are diagnostic
frequencies. They cannot establish a bias without independent observations.

The prepared Python checker represented cases as tuples in memory and
lists on disk. Normalizing cases to lists made the final comparison
type-consistent. The frozen control file remains unchanged.

The 1984 Explorer header says AN91d. Checking all seven native
grids resolved the sample at printed precision. The solar grid carries
an91/r2112 and the remaining fields carry an81 identifiers. The pilot
also exposed 14 reversed VPD days and one reversed temperature day.

Reconstructing tied donor temperatures from residuals can change
last-bit temperature equality. A3 pressure rounding can also collapse
distinct values. Keep pressure comparisons and the original donor
ordering separate.

Two A4a wind directions just above 360° cause four rejected
100-year parents across the two RNG families. Daily coverage can
also be sparse within an apparently complete GHCN-D inventory span.

## Decision Log

- 2026-12-24 — The operator set maximum increases in monthly station
  MAE of 0.5 °C per direct temperature target and 0.5 MJ/m²/day solar.
  Keep A4c unchanged. Defer the Tmin discrepancy investigation and
  any versioned database work to a broader station effort.
- 2026-12-24 — The operator authorized extending PR #10 for the
  complete campaign and leaving it unmerged. This supersedes the
  temporary instruction to keep the PR head at 6357c9f.


- 2026-12-24 — The operator specified a single campaign worktree
  and PR at the end. Continue locally on research/a4b-stoch-calibration
  from 6357c9f. Leave PR #10 unchanged pending operator review.
- 2026-12-24 — Preserve trajectories by consuming only completed A4a
  parent files. Use one independent PCG64 word per day for the New
  Meadows PRISM experiment. No generation changes to production.


- 2026-12-24 — Preserve S0 partition holds. The operator authorized
  X1 to reject reversed days with both adjacent lags. Apply this rule
  to both products, phases and periods before any fit. Preserve native
  grid identifiers by field. Use fresh unfloored gridMET via the
  isolated producer in the [replay record](../work-packages/20261224-a4b-stochastic-calibration/artifacts/replay.md).

- 2026-12-24 — Preserve the released 6.0.1 capability and sidecar
  fixtures. Development builds advertise the two generated profiles
  with probe v3. Release qualification is separate.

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

- 2026-12-24 — Use 1981–2010 for the pilot fit and 2011–2020 for
  temporal validation within the AN81d period. Start with New Meadows
  and Mt Wilson. After the procedure is frozen, repeat it at Fish
  Springs. All three sites are development evidence. Jeogla is outside
  the CONUS products.

## Outcomes & Retrospective

A4a established [continuous v2 interoperability](../specifications/SPEC-STOCHASTIC-PARQUET.md).
The [execution record](../work-packages/20261224-a4a-stochastic-parquet/artifacts/verification.md)
covers 47,480 days with unchanged weather, process counts and 17 existing
QC diagnostics. The generated RHmax cap applied on 20,561 days. This
describes the seven synthetic runs only.

A4b produced [six development companions](../work-packages/20261224-a4b-stochastic-calibration/artifacts/results.md)
with 65,727 eligible fit days. All 21,918 validation rows had supported
month and wet state. Twenty-three wet depths lay outside the historical
monthly range. Strict pressure exceedance on fresh New Meadows gridMET
was 85.1% in fit and 70.3% later. The historical Tmin floor moves
below-Tmin days to equality. Keep native extrema and explicit scalar
dew point. Start A4c with New Meadows PRISM and retain A4a controls.
No release, downstream qualification or skill decision.

The [A4c results](../work-packages/20261224-a4c-stochastic-joint/artifacts/results.md)
show a 17.23% zero minimum deficit frequency compared with PRISM's
17.30% and A4a's 86.42% implied by scalar TD. The primary comparison
improved all seven monthly mean errors against validation. The
station Tmin target error grew from 0.087 to 1.422 °C. Out-of-range
wet depths were 7.26% of simulated wet days versus 0.32% in validation.
Freeze independent roles and criteria for both objectives in A4d.
No results here authorize a production selector or a physical skill claim.

The [A4d evaluation](../work-packages/20261224-a4d-stochastic-evaluation/artifacts/results.md)
preserved 708,562 paired days across 32 completed scenarios.
Persistence improved against NASA POWER in all 12 groups, while all
12 missed the station gate and the external mean-error rule. Keep
the hold. The external product cannot establish independent point
humidity or radiation skill. Mt Wilson also produced 80 sampled
days with nonpositive implied endpoint pressure. No Forest or hourly
qualification. The next bounded technical decision concerns the
upper wind-direction limit for v2. No wind adjustment was applied.

## Context and Orientation

Run from the root of rogerlew/cligen-rs. The continuous generator in
`crates/cligen/src/daily.rs` couples temperature and dew point. It draws
radiation separately. `crates/cligen/src/runspec.rs` publishes continuous
v1 and selects v2 for mapped or explicitly requested generated input. The main seams are
`runspec/climate.rs`, `runspec/stochastic.rs`, `runspec/publication.rs`, `observed_parquet/humidity.rs`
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

**A4b-STOCH — calibration.** Execute the
[offline study](../specifications/SPEC-STOCHASTIC-CALIBRATION.md) to
fit a versioned station companion. Follow the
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
by field, cell, release, extraction method,
units and input hashes. The existing monthly PRISM normals used for
station localization cannot supply these daily relationships.

| Role | PRISM Daily | gridMET comparison |
|---|---|---|
| Precipitation occurrence and amount | `ppt` in mm/day | Daily precipitation in mm |
| Temperature | `tmin`, `tmax` in °C | Daily Tmin, Tmax in °C |
| Solar radiation | Horizontal `soltotal` in MJ/m²/day | Daily horizontal radiation in the declared units |
| Moisture endpoints | `vpdmin`, `vpdmax` in hPa, multiply by 100 for Pa | RHmin, RHmax in percent |
| Scalar dew point | Preserve raw `tdmean` in °C | Retain the unfloored derived value and its lineage |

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
ending at 12:00 UTC on the labeled date.
[gridMET](https://www.climatologylab.org/gridmet.html) nominally uses
a 07:00 UTC boundary and incorporates PRISM anomalies for some
variables. Treat it as a separate comparator. Document both products'
time windows and spatial support before matching sites and periods. Where
windows differ, compare distributions within each product and restrict
event matching to compatible windows. Never shift dates by assumption.
PRISM can use minimum RH to guide solar interpolation. Check the
estimated solar–moisture relationship against independent station
measurements before claiming physical skill.

## Concrete Steps

Use the [A4d replay](../work-packages/20261224-a4d-stochastic-evaluation/artifacts/replay.md)
for the final evaluation. Preserve the pinned program and history.
Validate the input masks before running. Keep all failed cases and
require exact source and replay matches. No reserved data access.

For A4c use the [sealed replay](../work-packages/20261224-a4c-stochastic-joint/artifacts/replay.md)
with the private A4b-X1 snapshot. Use unique output directories.
Compare the source, process, candidate, selection and quality digests
before using an experimental case. Keep outputs private.

For A4b replay use the [snapshot protocol](../work-packages/20261224-a4b-stochastic-calibration/artifacts/replay.md).
The research branch started at 329953b. Reproduce the [synthetic checks](../work-packages/20261224-a4b-stochastic-calibration/package.md#execution),
then follow the [source audit](../work-packages/20261224-a4b-stochastic-calibration/artifacts/sources.md)
for a seven-field New Meadows sample. Record actual source identities,
counts and gaps before any fit. Preserve the fit hashes before evaluating
the later years. Apply the frozen procedure separately at Fish Springs.

For A4a replay use the
[control and candidate commands](../work-packages/20261224-a4a-stochastic-parquet/artifacts/verification.md#reproduce-from-the-repository-root).
The initial comparison must reproduce the committed receipt. The
candidate comparison must pass after implementation. Each later stage
gets a package, specification, frozen tests and recorded commands before
its experiment. The A4a dispatch ends with the interoperability baseline.

## Validation and Acceptance

A4b requires the [calibration gates](../specifications/SPEC-STOCHASTIC-CALIBRATION.md#acceptance).
A4c requires the [frozen experiment gates](../specifications/SPEC-STOCHASTIC-JOINT.md)
and explicit reporting of out-of-range depths. A4d must keep all A4b
and A4c pilot data outside independent confirmation.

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

[A4d freeze](../work-packages/20261224-a4d-stochastic-evaluation/artifacts/freeze.md) ·
[A4d decision](../work-packages/20261224-a4d-stochastic-evaluation/artifacts/decision.json) ·
[A4d tables](../work-packages/20261224-a4d-stochastic-evaluation/artifacts/tables.md)


[A4c comparison](../work-packages/20261224-a4c-stochastic-joint/artifacts/quality.json) ·
[A4b pilot](../work-packages/20261224-a4b-stochastic-calibration/artifacts/pilot.json) ·
[Synthetic receipt](../work-packages/20261224-a4b-stochastic-calibration/artifacts/synthetic.json) ·
[A4a package](../work-packages/20261224-a4a-stochastic-parquet/package.md) ·
[Control receipt](../work-packages/20261224-a4a-stochastic-parquet/artifacts/baseline.json) ·
[Comparison script](../work-packages/20261224-a4a-stochastic-parquet/artifacts/check.py)

## Interfaces and Dependencies

Use the existing [climate layout](../specifications/SPEC-CLI-PARQUET.md)
and [A3 daily humidity rules](../specifications/SPEC-OBSERVED-PARQUET.md#daily-humidity-in-cligen-rs).
The test oracle needs Python and PyArrow. A4a introduces no dataset or
runtime model dependency. A4b uses a verified seven-field PRISM
inventory and separate gridMET inputs. WEPPpy and Forest are unchanged.

Revision 2026-12-24 — Opened the four-stage plan and prepared A4a.

Revision 2026-12-24 — Replaced the provisional gridMET-first choice with
PRISM Daily as the first A4b candidate. Recorded acquisition, timing and
independent evaluation requirements. A4a stays unchanged.

Revision 2026-12-24 — Executed A4a and retained the PRISM-first A4b plan.

Revision 2026-12-24 — Scaffolded A4b with separate product roles, a
bounded date and site design, and executable synthetic preflight tests.
Real source qualification and calibration remain open.

Revision 2026-12-24 — Executed A4b. Recorded the operator-approved
X1 handling, preserved strict holds, validated the replication and
bounded the A4c handoff. All pilot weather is exposed development data.

Revision 2026-12-24 — Executed A4c locally in the campaign worktree.
Recorded the PRISM and station-target tradeoff, frozen generator
controls and pending independent evaluation.

Revision 2026-12-24 — Closed A4d on scientific hold with the
station criterion and the full rejection record. Present A4b through
A4d together for operator review. Defer database attribution.
