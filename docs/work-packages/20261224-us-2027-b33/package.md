# B3.3 · Can a monthly depth constraint reconcile occurrence and amount?

Status: EXECUTED-COMPLETE · 2026-12-24 · Development investigation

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

## Gates and exit criteria

Run cargo fmt --check, cargo clippy --all-targets -- -D warnings, cargo test,
numerical tests and deterministic replay. Finish with a published investigation
even if the scientific result is negative. Passing development criteria would
support a subsequent qualification test only. Never change a release in place.

## Disposition

**Reject B3.3 for promotion.** The [results](artifacts/results.md) show
5.44% and 4.22% lower combined error at the two thresholds. At >0 mm
the upper tail of absolute wet-day mean errors breached the limit.
At ≥1 mm average absolute errors for mean and skew breached their limits.
The mean-only comparison also failed. Keep B3.1 provisional. Do not change
either release, the agreement grades or the generator.

The [follow-up arithmetic](artifacts/diagnosis.json) explains why
matching monthly precipitation alone is insufficient. Rain after wet days
was too frequent across all 42 blocks at ≥1 mm. This finding concerns
the blend and cannot isolate Daymet. Any subsequent hypothesis about
persistence needs a separate design. The fit sample is reused and the
calendar propagation is analytical. No independent accuracy claim follows.

## Verification record

Ran the [replay commands](artifacts/replay.md) on forest. Design 8f2e3e9
preceded scoring 84737fb, extended diagnostics 80b3887 and the notebook
437bd3f. The diagnostics were exploratory and did not change the frozen
comparison. The only scientific input was the pinned B6 fit summary.

* Three numerical tests passed. Preflight, scoring and final diagnostics
  reproduced byte for byte. Block wins, errors and safeguard failures
  agreed with the B3 scorer. Ruff and formatting passed on 15 files.
* Two public builds were identical. The public, staged and local builds
  passed checks for 23, 25 and 2,790 assets respectively, including 2,765
  station routes in each. Both downloads, station routes, catalog and
  comparison data matched B6. See the [staged digests](artifacts/staged.sha256)
  and [complete tree digest](artifacts/staged-tree.sha256).
* Chromium 147.0.7727.15 passed route, interaction and automated axe checks
  on staged and full builds at widths 1,366 and 390. This included the
  threshold, field error and method controls and decision 09.
* Rust format, Clippy with warnings denied and tests passed with 256
  successes and 10 ignored tests. No production Rust functions changed.

Static review of the dependency stack found main at 329953b without
the B6 parent. The investigation stays on research/us-2027-b33 until the
parent lands. The verified preview is available for review. The existing
B6 main-only deployment prerequisites still apply.
