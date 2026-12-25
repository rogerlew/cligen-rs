# B1 and B2 · US 2027 station evidence

**EXECUTED-HOLD-INDEPENDENCE** · 2026-12-24 · Mixed evidence

**B3 can start development on the fit subset. Independent calibration
remains on hold.** No point series has documented exclusion from all
predictors. The [findings and B3 handoff](artifacts/results.md) give
the coverage by field, terrain discrepancies and validation limits.

## Objective and scope

Determine which US 2015 locations support a 1991–2020 comparison and
which observations can independently calibrate uncertainty. Preserve
all 2,765 records and their reported values. No changes to collections,
production, distribution, generator or explorer. No fitting or weights.
Preserve [A4d-STOCH's HOLD](https://github.com/rogerlew/cligen-rs/blob/7056ce826c31092fd1785a0f6a35fff767a0f1ad/docs/work-packages/20261224-a4d-stochastic-evaluation/artifacts/results.md).
Its three development blocks cannot serve as withheld evidence.

## Authority and plan

The [ExecPlan](../../exec-plans/20261224-us-2027-b1-b2.md) coordinates
one package under [SPEC-US-2027-EVIDENCE](../../specifications/SPEC-US-2027-EVIDENCE.md),
[SPEC-STATION-DB](../../specifications/SPEC-STATION-DB.md) and
[SPEC-PAR](../../specifications/SPEC-PAR.md).

1. Freeze the source calendar, synthetic fixtures and spatial rules.
2. Reconcile archive, catalog, station histories and the WEPPpy 30 m
   NED mosaic. Use catalog coordinates and ±0.005° rounding scenarios.
3. Extract native cells and point series, record exclusions by date and
   field, and compare climate summaries only on fit sites.
4. Check leakage, audit input provenance, review independently and
   replay before deciding whether calibration is defensible.

## Data calendar and missingness preflight

**Ran before acquisition.** [Fixtures](artifacts/calendar_check.py) and
[receipt](artifacts/preflight.json) cover 1991-01-01 through 2020-12-31
inclusive, ending before 2021-01-01. The proleptic Gregorian axis has
10,958 dates. For native_label_identity_v1 all are possible and none
structurally masked. Under [SPEC-A10-CORPUS](../../specifications/SPEC-A10-CORPUS.md)
and [daymet_official_365_v1](../../specifications/a10-daymet-calendar-profile-v1.json),
Daymet has 10,950 expected observations, eight structural gaps and
10,942 adjacent pairs. Tests retained 2000-02-29 and 2001-01-01,
masked 2000-12-31 and confirmed both window boundaries. Require every
expected day of the month or year for each field, intersecting valid
precipitation, Tmin and Tmax for joint counts. Report civil coverage
separately. [Actual coverage](artifacts/fields.csv) reflects flags,
missing measurements, physical checks and declared vintage cutoffs.

## Execution and gates

Ran in rogerlew/cligen-rs from origin/main 329953b via roadmap commit
45288c5 on research/us-2027-b1-b2. One executor acquired and processed
the sources. A separate reviewer independently reconstructed the checks.
[Source lineage](artifacts/sources.md) combines static method and input
documentation with measured roster overlap. [Reproduction](artifacts/replay.md)
gives commands and the private snapshot checksum.

* Passed `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`
  and `cargo test` (256 passed, 10 ignored, zero failed). No production
  functions changed. Require current GitHub `cligen-required` before merge.
* Passed five [synthetic tests](artifacts/test_evidence.py), the calendar
  check, 10,908 Daymet lattice comparisons and [offline verification](artifacts/verification.json).
  All public CSV and JSON outputs and 21,842 private normalized files
  matched across two reconstructions. All 180 PRISM requests completed.
* [Independent review](artifacts/review.md) identified missing historical
  links and gaps in point-field coverage and replay instructions. Fixes
  passed recheck. No unresolved material finding.

## Exit criteria and disposition

[Inventory](artifacts/stations.csv) accounts for all 2,765 entries,
including eight unresolved Pacific locations. [Intersections](artifacts/common.csv)
give exact eligible coverage. [Partitions](artifacts/partitions.csv)
reserve 298 fit, 76 calibration and 35 evaluation candidates, with no
shared active station or sampled cell across roles. The remaining
2,356 entries retain reasons for exclusion.

The independence gate requires affirmative evidence of exclusion from
upstream products, adequate linked records and defensible locations.
All 111 withheld sites match the three PRISM primary normal input lists.
Only six have at least 24 complete shared years with linked observations.
A roster match cannot show daily assimilation. Keep scores reserved
and obtain station-excluded predictors or qualify an independent network
before calibrating. Do not relax screens or reuse reserved confirmation
data to increase counts.

## Handoff to B3a and B3b

The [2027 roadmap](../../ROADMAP.md#first-priority--2027-us-station-database)
calls for one development package. Use the [audit findings](artifacts/results.md)
and [replay instructions](artifacts/replay.md) to distinguish two populations.

* Develop and compare methods within the 298 fit candidates. Preserve the
  76 calibration and 35 evaluation candidates for their assigned purposes.
  Keep reserved observations, residuals and scores out of B3 development.
* Apply frozen rules to the full inventory using eligible predictors. Account
  for all 2,765 exact filename keys, including buffered, quarantined and
  unresolved entries. Record poor fits, retained values and unresolved fields
  separately. Preserve the original inputs, flags and geographic roles.

Record descriptive uncertainty and independent validation status separately.
The B1/B2 independence hold remains in force. B3 can complete the inventory
and test corrections without claiming calibrated intervals or revising A4d.
