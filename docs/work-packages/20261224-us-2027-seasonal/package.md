# Station seasonal controls and series visibility

Status EXECUTED-COMPLETE · 24 December 2026

Continue from the station chart preview 11bf3f1 on
research/us-2027-seasonal. The dependency stack is absent from
origin/main 329953b. Pair seasonal measures, distinguish retained
monthly history, make the comparison legend interactive and round
the parameter table. Preserve copy references, station data, public
build boundaries and all four downloads.

Test a complete station (id106388.par), four retained precipitation
months (az024702.par), all precipitation retained (ak500352.par),
all measures retained (ak505076.par), and unresolved identity
(pi914229.par). Verify desktop and phone widths, keyboard controls,
accessibility, clipboard, archive parity and repository gates.

## Display decisions

Use a left precipitation axis and a right wet-day axis. Compare daily
highs and lows on the same temperature scale. Each tab retains its two
annual indicators while the other tab is active. A dash means fewer
than twelve estimated months for that indicator. Arrow keys, Home and
End switch between available tabs.

In the private review, use the existing 2015 comparison values for
retained months. Derive wet days from the two transition probabilities
and the mean month length as in B3.8. Multiply by wet-day mean for
precipitation. Use open markers and thin dashed segments adjacent to
historical points, with H in the seasonal table. The 2015 period
is unknown. Annual normals still exclude history. No daily data,
new weights, generator changes or new source access.

The comparison chart keeps the same scale and all table columns when
lines are hidden. A gray struck-through label and the pressed state
indicate visibility. Preserve these choices across field and month
changes within a station. Round the parameter table to two places
at display time. Keep precision in the plot and copied grade codes
unchanged.

## Verification and replay

Ran the [station chart replay](../20261224-us-2027-station-charts/artifacts/replay.md)
site checks using the existing pinned private comparison bundle and
B3.10 stage. Use fresh build directories and this package's
[manifest digest](artifacts/manifest.sha256) for the review check.
Only app.js and atlas.css changed among 2,726 private review assets.
Both 49-file public builds matched. The 53-file staged and 2,818-file
full builds passed their allowlists. B3.10 readback and comparison
counts matched their previous receipts.

From this package, with the review directory and extracted stage as
arguments, run the [seasonal readback](artifacts/readback.cjs).

```bash
node artifacts/readback.cjs "$review" "$stage"
```

Verified 128,304 seasonal values per window across 2,673 stations
against the printed parameters to within 0.000051 display units.
Each period includes 1,318 retained months for each precipitation
measure and 12 for each temperature measure. The 92 unresolved
records remain outside these comparisons.

Chromium 147.0.7727.15 at 1,366 and 390 pixels passed browser and axe
checks in all four modes, including the tab and series controls,
history markers, decimal formatting and clipboard references.
Four pages tests, Ruff, Node syntax, Prettier and actionlint passed.
Cargo fmt, Clippy with warnings denied and cargo test passed with
256 tests and 10 ignored. No production crate changes.

Verified the earlier private preview against 11bf3f1, retained a
rollback copy and exchanged the served directory on port 8040.
All 2,726 HTTPS assets matched. Live checks covered both periods
at both widths on the complete, partly retained and fully retained
fixtures, including all twelve parameter tables and clipboard codes.
The private archive and unresolved comparison routes returned 404.
