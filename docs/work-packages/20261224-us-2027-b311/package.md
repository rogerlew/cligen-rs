# B3.11 · Choosing a climate for a recent fire

EXECUTED-COMPLETE · 24 December 2026 · [ExecPlan](../../exec-plans/20261224-us-2027-b311.md)

Replace the B3.8 selection grades with separate indicators for input
agreement, station location and terrain, data coverage and signed period
differences. Preserve research grades, both climate windows, released
station files, comparison lines, generator behavior and earlier experiments.
Base 9a58e21 on research/us-2027-b311 because origin/main 329953b lacks
the notebook stack. No observations, new fitting or validation claims.

Preflight both windows before sampling. The proleptic Gregorian axis has
10,958 labels per window. Daymet official 365 v1 retains leap days and
omits leap Dec 31, with 10,950 expected labels and 10,942 or 10,941
adjacent pairs respectively. Require complete native field-months before
intersection and no bridging. Keep B3.8 eligibility including 24 complete
instances of the month, precipitation denominator checks and 8 instances
per half with 10 per precipitation denominator. No annual aggregation.

Check Seligman October highs, a single source, unavailable splits,
retained and unresolved records, threshold ties, pre-existing codes,
time independence and both period identities. Verify the archive and site
boundaries, gates, keyboard, mobile, browser and served asset digests.

## Findings

The [two-window audit](artifacts/audit.json) reproduced all 377,626
updated scores and estimates exactly, and verified the printed fields of
both pinned releases. The first verification attempt compared printed
decimals with a bound for single-precision readback. The final check
uses the adapter's actual six-byte output for every estimate instead.
Two clean runs gave identical public evidence, input logs and review bundles.

Of 37,722 archived F cells, 18,537 exceeded the old limit solely due
to the split. That includes 4,736 single-product cases. Of the 32,986
multi-product F cells, 13,801 would fall below the F boundary without
the temporal component. October daily highs alone account for 437 of
565 F cells in that month and measure. These are descriptive checks
holding old boundaries fixed. They assign no cause to the shifts.

Use the [B3 field scales](../../specifications/SPEC-US-2027-B3.md#descriptive-flags)
as fixed descriptions of range. Across 31,452 current multi-grid daily
high comparisons, 13,574 exceeded 0.5 °C, 3,030 exceeded 1 °C and
376 exceeded 2 °C. Among 30,758 wet-day means the counts above 0.75,
1.5 and 3 mm were 28,057, 20,786 and 8,376. See the audit for each
field. A large range can reflect product definitions and shared inputs
can suppress differences. No field-specific error tolerance for a
particular fire or watershed has been validated. Avoid pooling these
bands into a station rank.

The current window has 2,409 fully estimated files, 263 mixed, one
historical only and 92 unresolved records. At both windows 35,124
estimated cells have only one grid. Shift evidence is unavailable for
70 estimated cells in the current period and 55 in the earlier one.
A single product can still show a shift. A narrow range does not
remove a location warning.

## Evidence format

The two CSV files contain only categories and year counts for 2,673
resolved stations in filename order. Each 144-character vector uses
parameter record order with January through December per field.
Direction uses plus, minus, equal or question mark for unavailable.
The 96-digit years field contains twelve two-digit matched counts per
group in precipitation, temperature, solar and dew-point order.
Banding precedes display rounding. Review-only files include six-decimal
magnitudes. The original chart bundle remains accepted without these
extra magnitudes. No daily series or point errors are exposed.

## Verification

Ran [the replay](artifacts/replay.md). The [readback](artifacts/readback.py)
verified 755,252 estimated cells across both windows, including 685,004
multi-grid comparisons. The previous comparison data, original grades,
estimated values, seasonal normals and four downloads matched. The
unresolved records carry no extra evidence. The old station grade,
screen, cell grade and reference remain in an expandable archive.
Decision 19 documents the change. B3.1 and B3.2 retain their original
research interfaces.

Public and repeated builds matched. The 49-asset public, 53-asset
staged, 2,726-asset private review and 2,818-asset full modes passed
their complete file allowlists and route checks. Chromium 147.0.7727.15
and axe passed at 1,366 and 390 pixels in all four modes after updating
the decision log fixture for entry 19. Ran the six model and evidence
tests, four pages tests, Ruff, Prettier, Node syntax, actionlint, cargo
fmt, Clippy with warnings denied and cargo test (256 passed, 10 ignored).
No production crate changes.

The previous private preview matched the seasonal manifest. Kept a
rollback copy and exchanged only the directory served over tailnet
port 8040. All 2,726 files matched the [manifest digest](artifacts/manifest.sha256)
over HTTPS. Checked missing private routes, the Seligman cell in both
windows at both widths, clipboard, all parameter tables and E/U cases.
No public deployment. Hosted publication remains a separate B6 step.
