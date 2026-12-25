# Station comparison charts and grade references

Status EXECUTED-COMPLETE · 24 December 2026

Restore the monthly source comparison for private review of both B3.8
windows. Make each agreement cell easy to cite on all versions. Build
on d3c29ca on research/us-2027-station-charts because origin/main
329953b lacks the B3.10 notebook. Keep all releases, model, generator
and public data boundaries unchanged.

Ran the B3a and B3.10 preflight receipts and four calendar/model tests
before reading grids. Each proleptic Gregorian axis has 10,958 dates.
Daymet official 365 v1 keeps leap days and omits leap Dec 31, leaving
10,950 labels and 10,942 consecutive pairs in 1991–2020 or 10,941 in
1996–2025. Require complete native field-months before intersection,
no bridging gaps and the existing B3.8 support mask for every comparison.
Use no annual aggregation or point observations.

Check both sets of samples, grade references, archive parity, ordinary
and private site boundaries, keyboard, phone and desktop access, then
run repository gates and verify the private preview.

## Results

The explicit private review mode adds 2,673 digest-checked station
files to the 53-file staged site. Each station loads its own comparison
when opened. The dashed line is the 2015 collection with an unknown
period. The three unadjusted source lines use the selected window.
B3.8 uses the printed candidate, with gaps where the historical value
was retained. For example, dew point has only one direct source, PRISM.
Showing a grid for comparison does not imply it contributed to that
estimate. The 92 unresolved records have no comparison file.

The [readback](artifacts/values.json) matched all 384,912 historical
parameters and all eligible earlier grid values against the B3 monthly
catalog to six decimals. Verified both candidate masks and both sets
of printed parameters. Matched three-grid wet-day mean and average daily
highs and lows against the archived regional inputs for both windows.
The baseline replay verified 2,673 station files. The updated parameter
table, native arrays and input digests matched B3.10 byte for byte.
No further validation claim follows from source agreement.

Right-click on a grade or a monthly comparison value copies the
station, field, month, version and displayed agreement grade. A copy
button and keyboard shortcut offer the same reference. On clipboard
failure the text remains selected for manual copying.

## Verification

Ran the [replay](artifacts/replay.md) with Chromium 147.0.7727.15 at
1,366 and 390 pixels. Both repeated public builds matched. Public,
staged, private review and local full sites passed all route checks,
clipboard tests, keyboard navigation and axe checks. Fixed a narrow
screen overflow on the earlier minimum-temperature table and verified
all twelve fields. Rejected an unpinned input, missing packages and
combining full and review modes. Four pages and four model tests,
Ruff, Prettier, Node syntax and actionlint passed. Cargo fmt, Clippy
with warnings denied and cargo test passed with 256 tests and 10 ignored.
No production crate changes.

Verified the previous private preview against the B3.10 manifest,
kept a rollback copy and exchanged the served directory on port 8040.
All 2,726 HTTPS assets matched the [review manifest digest](artifacts/manifest.sha256).
The full diagnostics, grid access log, source bundle and unresolved
station comparison returned 404. Live browser checks passed on both
windows at both widths. All four release downloads remained identical.
Hosted publication stays separate.
