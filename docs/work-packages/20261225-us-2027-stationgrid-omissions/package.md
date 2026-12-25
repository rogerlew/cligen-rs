# Historical values in the stationgrid

EXECUTED-COMPLETE · 25 December 2026 · fix/us-2027-stationgrid-omissions

Start from afd7cdc on the private preview. The notebook stack is absent
from main 329953b. Limit the change to the historical comparison in the
stationgrid. Check chart scale, line breaks, selected label, table, copy
codes, retained values and unrelated pages. Preserve all station data,
source bundles, agreement grades, downloads and generator behavior.

## Scope and verification

The operator selected the 643 station-months newly estimated under
the [positive-event rule](../20261225-us-2027-positive-events/package.md).
Use the release's sparse-month list, skipping any month still marked E.
Apply this only to the stationgrid's local copy of the five precipitation
series. The chart, scale, selected label and table share that copy.
A gap means that the release replaced a historical value. It does not
establish that the historical value was erroneous.

For a check independent of the sparse-month rule, use the review
catalog's previous and current flags. For all 208 records with an
archive, render the five precipitation fields and mean daily high in
Chromium. Expect a missing 2015 value exactly where the previous flag
was E and the current flag has changed. Compare each remaining cell
with its historical source and the last column with either the current
estimate or the retained historical value marked H. Check circle counts
and confirm that each original series is unchanged after rendering.

Across 14,976 cells, 3,215 historical values were omitted and 11,761
remained visible, including all 15 precipitation values from the three
Julys without positive events. Sonoma's July wet-day mean displays
a dash alongside B3.8's 2.28 mm. The archived version still displays
68.33 mm. At 1,440 and 390 pixels, only the affected comparison charts
changed in the screenshot sample. The seasonal panel, grade grid,
unaffected station and prior release matched their previous captures.

Use the [previous build inputs](../20261225-us-2027-positive-events/artifacts/replay.md)
and hash the sorted review tree as in that replay. Only app.js changed.
The [manifest digest](artifacts/manifest.sha256) covers 2,728 assets.
The release readback and comparison checks reproduced the previous
package's values byte for byte. All five download archives are unchanged.

For the manifest check use this package's digest in place of the prior
digest. Public builds matched on repeat. Public, staged, private review
and full builds passed the site and PRISM color checks. The full site
stayed on loopback. Page unit tests, Ruff, Node syntax, Prettier,
actionlint, cargo fmt, Clippy with warnings denied and cargo test passed
(256 passed, 10 ignored). No production crate changes or new observational data reads.

Chromium and axe passed at 1,366 and 390 pixels in all four builds.
Kept a rollback snapshot and updated the private tailnet preview on
port 8040. Verified all 2,728 assets over HTTPS and confirmed that
diagnostic paths remained unavailable. The 208-station check and all
16 screenshot comparisons matched the verified local build.
