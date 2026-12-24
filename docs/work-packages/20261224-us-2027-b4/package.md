# US 2027 B4 · Provisional database and station explorer

**EXECUTED-COMPLETE** · 2026-12-24 · Mixed evidence · Research only

[Findings and B5 handoff](artifacts/results.md) · [Preview and replay](artifacts/replay.md) ·
[Independent review](artifacts/review.md)

## Objective and authority

Use the [B4 contract](../../specifications/SPEC-US-2027-B4.md),
[agreement v1](../../specifications/SPEC-US-2027-AGREEMENT.md) and
[ExecPlan](../../exec-plans/20261224-us-2027-b4.md). Build the private
archive, verify the fixed grades on both passes and test two static
views. Preserve the independent calibration and A4d holds. No deployment.

## Preflight

Consume only B3 monthly outputs. No new observed data or daily extraction.
Ran the [B3 calendar and digest preflight](artifacts/preflight.json) before indexing. The proleptic
Gregorian axis is 1991-01-01 through 2020-12-31 inclusive with 10,958
native dates. [Daymet](../../specifications/a10-daymet-calendar-profile-v1.json)
retains February 29 and lacks eight leap-year December 31 labels, leaving
10,950 dates under [SPEC-A10-CORPUS](../../specifications/SPEC-A10-CORPUS.md).
Preserve every complete native month before date intersection and require
all 12 months for a full year. Follow B3's complete-month and denominator
screens without interpreting the axis as observation coverage.

## Execution

Executed in rogerlew/cligen-rs on research/us-2027-b4. Stacked on
ceb97eb because origin/main did not contain B3. The operator handoff,
including both fixed grade references, landed first on the topic branch
at d145d27. Contract and fixture commit dcfe1f7 preceded implementation.
Use one B4-only PR once the parent is integrated. Leave integration to
operator review after a current cligen-required check.

1. Ran the [archive builder](../../../tools/pages/archive.py) against
   verified B3-1/catalog bytes and pinned public metadata. No direct
   point series, raw weather or confirmation reads. Store all parameters,
   file-unit dictionaries, weights, grid support, warnings, exclusions,
   nullable diagnostics and both passes. Keep station documents in
   b4-research-1 form because the operational v1 adapter requires a
   different lineage.
2. Ran the [fixed reference verification](artifacts/verification.json).
   Retained grades for all 2,765 exact keys and 398,160 primary slots.
   No change in eligible evidence. Reproduced 55 station promotions,
   75 demotions, 2,542 unchanged grades and 93 unchanged E/U outcomes.
3. Built a loopback-only full explorer and separate Pages-compatible
   [summary build](../../../tools/pages/build.py). Public data stop at
   committed metadata, categorical summaries and national aggregates.
   Live WEPPcloud integration and publication remain deferred.

## Gates and disposition

* Passed all boundary, eligibility, future improvement and invalid-input
  tests. Independent review and [replay](artifacts/replay.json) matched
  the data across all 16 tables. Each physical archive has its own digest.
* All exact links and [site comparisons](artifacts/parity.log) passed.
  Both site exports matched repeat builds byte for byte. Chromium desktop
  and touch tests with axe passed in both modes after review corrections.
  Follow-up checks cover the expanded Methods guide and keyboard focus
  after navigation to Methods and National changes. The guide illustrates
  how the station warning rate differs from the monthly agreement grade.
* Passed `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`
  and `cargo test` (256 passed, 10 ignored, zero failures). Python quality
  checks passed. No production functions changed.

B5 can plan geographic transfer tests. Agreement is descriptive. Neither
independence nor calibrated coverage is established. Preserve the 76
calibration and 35 evaluation point records for their assigned roles.
Do not change A4d-STOCH thresholds or production defaults.
