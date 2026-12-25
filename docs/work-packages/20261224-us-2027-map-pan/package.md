# Station map panning

EXECUTED-COMPLETE · 24 December 2026 · fix/us-2027-map-pan

Start from the deployed station explorer at 95070d4. Main lacks that
stack. At 1× the previous map ignored drags and clamped both coordinates
to zero. Chromium drew an outline when the pointer focused the map.

Allow dragging and arrow keys at 1× in the shared atlas. Limit travel
to half the map width and height so any point can move to the center.
Keep the existing bounds when zoomed in. Reset restores the centered
map. A drag of at least six pixels prevents station selection even if
it ends where it started. Keep the keyboard focus ring. A single finger
on the map pans it. Swipe outside the map to scroll the page.

## Verification

Follow the [station chart build](../20261224-us-2027-station-charts/artifacts/replay.md)
with the existing comparison bundle and this [review digest](artifacts/manifest.sha256).
Run the [annual precipitation checks](../20261224-us-2027-precip-map/package.md#verification)
and tools/pages/browser.py on each build. The browser test starts
on Seligman, drags away and back, checks pointer and keyboard focus,
pans with an arrow key, resets the extent, then drags at 2×.

On both overlays, tested single-finger drags, marker taps, release
outside the map and reset in Chromium with touch emulation at 390 and
1,440 pixels. Compared map and list screenshots at 320, 390, 1,024
and 1,440 pixels and station summaries at 390 and 1,440 pixels.
All matched the prior preview. Only app.js, map.js and atlas.css
changed in the review build. Public builds matched on repeat.

Passed the parameter, monthly comparison and color checks, page unit
tests, Ruff, Node syntax, Prettier, actionlint, cargo fmt, Clippy with
warnings denied and cargo test (256 passed, 10 ignored). No production
crate changes or new observation reads.

Chromium and axe passed at 1,366 and 390 pixels in all four builds.
Also checked dragging and reset on the Daymet page. Saved the prior
site and replaced only the private preview on port 8040. Verified all
2,726 assets over HTTPS, repeated pointer and touch checks and matched
all 34 screenshots byte for byte against the previous deployment.
