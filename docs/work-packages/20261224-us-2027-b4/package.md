# US 2027 B4 · Provisional database and station explorer

SCAFFOLDED · 2026-12-24 · Research only

Use the [B4 contract](../../specifications/SPEC-US-2027-B4.md),
[agreement v1](../../specifications/SPEC-US-2027-AGREEMENT.md) and
[ExecPlan](../../exec-plans/20261224-us-2027-b4.md). Build the private
archive, verify the fixed grades on both passes and test two static
views. Preserve the independent calibration and A4d holds. No deployment.

## Preflight

Consume only B3 monthly outputs. No new observed data or daily extraction.
Recheck the B3 native calendar fixtures before indexing. The proleptic
Gregorian axis is 1991-01-01 through 2020-12-31 inclusive with 10,958
native dates. [Daymet](../../specifications/a10-daymet-calendar-profile-v1.json)
retains February 29 and lacks eight leap-year December 31 labels, leaving
10,950 dates under [SPEC-A10-CORPUS](../../specifications/SPEC-A10-CORPUS.md).
Preserve every complete native month before date intersection and require
all 12 months for a full year. Follow B3's complete-month and denominator
screens without interpreting the axis as observation coverage.
