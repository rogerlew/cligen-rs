# US 2027 B3a and B3b

**EXECUTED-COMPLETE** · 2026-12-24 · Mixed evidence · Research only

**B4 can begin provisional work. Independent calibration remains on hold.**
[Findings](artifacts/results.md) · [Station summaries](artifacts/stations.csv) ·
[Reproduction and B4 handoff](artifacts/replay.md) · [Independent review](artifacts/review.md)

## Objective and scope

Build a complete first pass and test two targeted corrections under
[the frozen contract](../../specifications/SPEC-US-2027-B3.md) and
[living plan](../../exec-plans/20261224-us-2027-b3a-b3b.md). Preserve
[B1/B2](../20261224-us-2027-b1-b2/package.md) and its independence hold.
Use only the 298 fit candidates for development. No B4–B6, generator,
legacy or production changes.

## Calendar preflight

Ran [preflight](artifacts/preflight.py) before fitting. The [receipt](artifacts/preflight.json)
pins native_label_identity_v1 on 10,958 proleptic Gregorian dates in
[1991-01-01, 2021-01-01), no structural exclusions, and
[daymet_official_365_v1](../../specifications/a10-daymet-calendar-profile-v1.json)
under [SPEC-A10-CORPUS](../../specifications/SPEC-A10-CORPUS.md), 10,950
observations and eight missing leap-year December 31 labels. Keep
February 29. Test both window boundaries, full native months before
date intersection, gaps, 2020 cutoffs and complete years requiring all
12 complete months. No imputation.

## Execution and disposition

Executed in rogerlew/cligen-rs on research/us-2027-b3a-b3b, stacked on
46d8baf while [PR #11](https://github.com/rogerlew/cligen-rs/pull/11)
was open. Commit 33e8316 carries the operator's local roadmap and
handoff. Froze the prospective method and examples at 6b4ed69, then
specified the comparison details before fitting at c02a2cb. Pinned
[decisions](artifacts/decision.json) at d317c71 before grid application.

1. **Ran** the 298-key fit allowlist against B12-1. The [fit receipt](artifacts/fit_receipt.json)
   covers 48,589 matched endpoint rows in 42 blocks. Reweighting the
   rain tuple passed at both thresholds. Reject the seasonal temperature
   correction. The 76 calibration and 35 evaluation point series and
   all reserved confirmation evidence remained sealed.
2. **Ran** both passes on all exact filenames. The [coverage receipt](artifacts/coverage.json)
   accounts for all 2,621,220 monthly values and CDF bins plus separate
   scalar dispositions. The 12 candidate fields include 380,906 estimates,
   4,006 historical retentions and 13,248 unresolved slots. Preserve both
   grades. Of 2,765 keys, 92 remain unresolved under the conservative
   identity, terrain and 10 km separation screens.
3. **Static** version and replay contract for B4 and B6. Keep B1/B2
   dependencies and the A4d HOLD in force. These grades are descriptive.
   No calibrated intervals, independent validation or release authority.

## Gates

* Passed calendar checks and eight synthetic and access tests. The
  [independent review](artifacts/review.md) found a constant-depth
  numerical edge case. Its regression test passes after correction.
* Passed full replay from the pinned manifest. All consumed bytes were
  verified without scanning excluded data. Fit and catalog outputs matched
  byte for byte. All public summaries reproduced. The reviewer reproduced
  all block choices, weights, coverage and provisional grades.
* Passed `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`
  and `cargo test` (256 passed, 10 ignored, zero failed). No production
  functions changed. GitHub's current cligen-required check is required
  before integration once the parent has landed.
