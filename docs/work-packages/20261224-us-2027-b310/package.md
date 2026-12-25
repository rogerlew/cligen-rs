# B3.10 · Updated 30-year normals

Status EXECUTED-COMPLETE · 24 December 2026

The operator chose 1996–2025 for current conditions. Preserve the
1991–2020 model as the comparison baseline. Continue the promotion
stack from c458cbe on research/us-2027-b310 since main 329953b lacks it.
Use the original sites and grid cells, no reserved observations, no
refit and no replacement of the earlier archives. Apply the frozen
B3.8 recipe to the shifted period. Check coverage and regional differences
on common sites before deciding whether to stage a new candidate.
Keep prior forecasts of uncertainty and all fit results period-specific.

Preflight the calendar and missingness before acquisition, verify the
2021–2025 inputs, test against the old period, compare the matched
regional normals, document limitations and run repository gates.

## Disposition

Adopt 1996–2025 for the provisional current explorer, version
[2027.b6.3](artifacts/releases.json), revision 4. Retain the earlier
three snapshots, the fixed 1991–2020 development fit and the existing
default generator. The two B3.8 versions use the same weights, station
metadata, support thresholds, original columns and rounding adapter.
Decision 18 explains the shift. No assessment on withheld observations
or new accuracy claim.

The [paired comparison](artifacts/results.md) uses 2,397 sites.
Average precipitation declined 2.4 mm, with larger changes in opposite
directions in the South and Northeast. Average daily highs and lows
increased in all nine regions. The comparison can underrepresent dry
areas. The windows share 25 years and do not establish a trend.

## Evidence

Ran the [calendar fixtures](artifacts/preflight.json) before acquisition.
The Gregorian axis has 10,958 dates. Daymet has 10,950 native days
and 10,941 consecutive pairs. Require complete native field-months
before intersection. Never bridge omitted dates. Preserve 1996–2020
inputs from B12-1. Verified 2021–2025 extensions for [PRISM](artifacts/prism.json),
[gridMET](artifacts/gridmet.json) and [Daymet](artifacts/daymet.json)
against the audited cells. The Daymet solar outage on tile 11392 cost
one year of solar data at 15 sites. GridMET vintage cutoffs and inverted
extrema reduce support in some months. See the [source digests](artifacts/inputs.json).

The [control](artifacts/replay-control.txt) reproduced all 2,673 B3.8
parameter files on the old axis. Two fresh runs matched through export
and regional aggregation. Across 2,765 records, [coverage](artifacts/coverage.json)
includes 377,626 estimates, 7,286 retained monthly fields and 13,248
unresolved fields at the original 92 excluded sites. Historical rain
retention totals 1,318 station-months in each window. Membership changed
for 98 station-months. The grade comparison is descriptive because the
new grades have no local observation errors.

The [monthly readback](artifacts/readback.json) verified both B3.8
versions against the printed files. All four [project replays](artifacts/project.json)
reproduced CLI results from parameter and station documents after the
selector echo adjustment. Earlier pins and archive bytes matched.
See [commands](artifacts/replay.md) and the [site hashes](artifacts/staged.sha256).

## Verification and preview

Ran four calendar and model tests, four pages tests and five release tests.
Both 49-file summary builds matched. The staged 53-file and loopback
2,818-file sites passed all 2,765 routes. Chromium 147.0.7727.15 at 1,366
and 390 pixels passed navigation, version selection, numerical fixtures,
downloads and axe checks. Corrected a case-sensitive test for an uppercase
heading. Reran an interrupted combined browser job in separate sessions.
Browsers closed some in-flight loopback connections during navigation.
The complete reruns and all direct HTTPS checks passed.

Ruff checks and formatting passed for 32 files. Actionlint, cargo fmt
--check, cargo clippy --all-targets -- -D warnings and cargo test passed
(256 passed, 10 ignored). No production functions changed.

The existing Tailscale Serve path on forest is
`~/.local/share/cligen-rs/B38-summary/staged`. Exchanged verified
directories there without changing the service configuration. The earlier
preview is preserved alongside it at `snapshot-2027.b6.2`. All 53
canonical HTTPS assets matched the manifest and private routes returned
404. Confirmed live station and regional views at both widths, all 12
New Meadows parameters, the earlier B3.8 link and four downloads.
Leave public deployment and merge pending reviewed integration of the stack.
