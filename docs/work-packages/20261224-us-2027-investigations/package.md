# Investigations index

EXECUTED-COMPLETE · 24 December 2026 · fix/us-2027-investigations-index

Build on 68e5d14, the deployed notebook. Main 329953b lacks the site.
Make all eight studies discoverable from the main navigation and from
each other. Preserve stable URLs, existing evidence, decision links,
maps and archives. Check navigation on desktop and mobile, including
the first and last studies and direct entry from a station.

## Changes

The primary link now opens investigations.html. Each entry explains
the study in a sentence or two. The introduction distinguishes the
study period from the newer normals shown in the explorer. One ordered
list in tools/pages/notebook.py supplies the index, page titles and
numbered links on each study. The current study has a visible indicator
and aria-current. Each number has a descriptive accessible name and
a title for pointer users. The links work without JavaScript.

## Verification

Use the [station chart build](../20261224-us-2027-station-charts/artifacts/replay.md)
with the existing comparisons and [review digest](artifacts/manifest.sha256).
Run tools/pages/browser.py in each mode, adding --full for the full site.
Follow Investigations from a station, select a study and use the numbered
links to move between studies. Return via All investigations.

Repeated public builds matched. Checked the 2,765 station routes in
each mode and the internal HTML links and decision anchors. Confirmed
the same 34 explorer screenshots as the prior preview, including both
map overlays, the list and station summaries. Tested widths of 320, 390,
1,024 and 1,440 pixels. No changes to scientific data, JavaScript,
release archives or production crates.

Page unit tests, Ruff, Node syntax, Prettier, actionlint, cargo fmt,
Clippy with warnings denied and cargo test passed (256 passed, 10 ignored).

Chromium and axe passed at 1,366 and 390 pixels on public, staged,
review and full builds. Kept a rollback snapshot, updated only the
private tailnet preview on port 8040 and checked all 2,727 assets over
HTTPS. The full diagnostics stayed on loopback.
Repeated the station-to-index and eight-study navigation checks over
HTTPS at all four widths with JavaScript enabled and disabled. All
index and study screenshots matched their local counterparts.
