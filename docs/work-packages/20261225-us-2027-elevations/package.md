# Apply reviewed station locations to the US 2027 preview

EXECUTED-COMPLETE · research/us-2027-station-locations · 25 December 2026

Build 2027.b6.5 from 2027.b6.4. Use the 79 reviewed US 2015 catalog
entries at their stored coordinates and heights. Recheck NED, offset
and grid support. Recalculate parameters and grades with the original
B3.8 weights, positive-event rule, agreement scale and thresholds.
No other station moves. Keep previous releases and routes intact.

Preflight the proleptic Gregorian 1996–2025 axis (10,958 labels) and
Daymet official 365 v1 (10,950 labels including leap days, excluding
eight leap Dec 31 dates). Run the leap, edge and missingness fixtures
before extraction. Require complete native field-months, then shared
support, no adjacency across gaps and at least 24 years. No station
observations, fitting or changes to the generator.

## Evidence and disposition

The [NOAA review](../20261225-us-2015-elevations/artifacts/offset-review.csv)
supplied heights for every reviewed site. Of 79, 68 changed elevation
and 65 changed coordinates, with 78 changing at least one field. Use the
published hundredth-degree catalog points, including the one unchanged
record. Leave the wider coordinate-offset inventory alone.

The [replay](artifacts/replay.md) first reproduces parameters, native
monthly summaries, comparison series and sparse support at the original
79 locations. It then uses the corrected headers, fresh NED tiles and
new weather samples where the point moved. There are 63 mainland moves
and two in Hawaii. Daymet supplied all 65 moved locations. PRISM and
gridMET cover the mainland moves. The gridMET permanent-data mask still
applies. The [input hashes](artifacts/grid_reads.json) and [location
records](artifacts/locations.json) identify the cells and valid-day
counts. Two complete calculations produced byte-identical output.

All 79 previously had F grades. [Station results](artifacts/changes.csv)
show 16 A, 14 B, 15 C, 9 D and 25 F. In 20 cases the reported height
still differs from the central NED pixel by at least 100 m, triggering
the original override. Terrain relief, rounding and station moves can
contribute to this difference. Five sites exceed the existing severe
flag share of 13/48 without the override. These are Bright Angel, Kitt
Peak, Kofa Mountains, Grant and Buffalo Bill Dam. Historical offset flags
remain at 35 sites. An offset alone does not trigger a severe flag.
Grades describe consistency among dependent estimates.

The [national counts](artifacts/coverage.json) include 45 F grades,
down from 99. There are 2,673 exports and 92 unresolved identities.
Across the 2,416 matched stations, equally weighted annual precipitation
for 1996–2025 went from 894.2291 to 893.7584 mm. The [comparison with
1991–2020](artifacts/windows.json) includes both the location revision
and changes in wet-day support. It cannot isolate a climate trend.
The sparse rule still supplies estimates in 643 months. Roosevelt in May
enters that group and Kofa Mountains in November leaves it.

## Verification

The [scope check](artifacts/check.py) compares both catalogs, all prior
monthly series at reviewed stations, the two station databases and the
parameter and metadata bytes for all 2,594 unaffected exports. All 2,686
other records match. All five earlier archives are byte-identical.
The [project replay](artifacts/project.json) covers six versions.
The [ten-year smoke runs](artifacts/smoke.sha256) produced 3,652 daily
records per reviewed station and repeated exactly. These runs check file
compatibility. They do not establish predictive accuracy.

Passed the two calendar preflights, ten model tests, five release tests,
four page tests, release readback, chart comparisons, PRISM colors,
Ruff, Prettier, Node syntax, actionlint, cargo fmt, Clippy with warnings
denied and cargo test (256 passed, 10 ignored). No production crate changes.
Public builds repeated exactly. See the [ExecPlan](../../exec-plans/20261225-us-2027-elevations.md).

## Private preview

Chromium and axe passed at 1,366 and 390 pixels on public, staged, review
and full builds. The full diagnostic build stayed on loopback. On forest,
exchanged the review tree on port 8040 with a retained rollback copy.
All 2,729 files matched the [manifest](artifacts/manifest.sha256) over
HTTPS. Five probes for diagnostic and unavailable data returned 404.
The live sparse-month check reproduced 3,215 omissions, 11,761 visible
values and 15 retained precipitation values at the 208 affected sites.
All 26 desktop and mobile captures matched the local build, including
Ottertail before and after, Bright Angel and the Sonoma historical gap.

The preview remains provisional. Hosted publication still depends on
integrating the earlier notebook branches. No public deployment or
production default changed.
