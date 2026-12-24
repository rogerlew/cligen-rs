# B3.3 · Can a monthly depth constraint reconcile occurrence and amount?

Status: SCAFFOLDED · 2026-12-24 · Development investigation

## Objective, scope and authority

The operator requested the monthly precipitation constraint investigation.
The direct split had a dry bias in earlier exploratory scoring. Compare the
constraint with B3.1, the B3.2 common-date alternative and the direct split.
Use the [frozen design](artifacts/design.md) and [B3 rules](../../specifications/SPEC-US-2027-B3.md).
Do not change the generator, grade reference, candidate archives, defaults
or B6 deployment. No calibration, evaluation, confirmation or new daily reads.

## Plan and execution

1. Freeze on research/us-2027-b33 in rogerlew/cligen-rs, based on 55d6432.
   Main 329953b lacks the required parent stack. Push only this topic.
2. Exercise hand fixtures, score both thresholds, check fixed columns and
   propagation across months, reproduce the aggregates and document failures.
3. Add the investigation and decision to the public notebook. Verify public
   and staged builds, browser interaction, release identity and package gates.

## Calendar and missingness preflight

Before fitting, reran B3 preflight and matched the [B6 receipt](artifacts/preflight.json)
byte for byte. Native-label identity on proleptic Gregorian 1991-01-01
through 2020-12-31 gives 10,958 labels. [A10 Daymet](../../specifications/SPEC-A10-CORPUS.md)
retains February 29 and omits eight leap-year December 31 dates (10,950 labels,
10,942 adjacent pairs). Leap, missing-day, end-window and adjacency fixtures
passed. Require complete native linked months before intersection and twelve
eligible months for annual diagnostics. Preserve masks, year bits, days and
B3 fit screens, including ≥10 instances of a month, 30 wet days and 30
pairs per prior state and positive variance. Counts are pinned in the design.

## Gates and exit

Run cargo fmt --check, cargo clippy --all-targets -- -D warnings, cargo test,
numerical tests and deterministic replay. Finish with a published investigation
even if the scientific result is negative. Passing development criteria would
support a subsequent qualification test only. Never change a release in place.
