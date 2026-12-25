# Annual precipitation map

EXECUTED-COMPLETE · 24 December 2026 · research/us-2027-precip-map

Extend the B3.8 index at f5d3f8a. The notebook stack is absent from
origin/main 329953b. Keep station agreement as the initial view. Use
the PRISM color scale from FSWEPP2 for annual station precipitation.
Preserve existing marker geometry, list navigation, grades, station
pages and downloads. Compare screenshots at the same viewports before
and after, verify both windows and confirm the private preview.

## Data and display

Use the existing B3.8 station summaries for both periods. In the private
review, compute the annual figure during the build for records with
retained months so the map needs no per-station fetches. Use the same
wet-day fraction, mean month lengths and retained 2015 parameters as
the seasonal chart. H identifies totals including retained months. Their
period is unknown. Other builds show no total when a month is missing.
The two earlier experiments have no B3.8 station summaries and keep
their original maps.

Use the 19 nonnegative bins of PRISM_PPT_LEGEND_BINS in FSWEPP2
ui/public/js/components/rockclim-control.js at c0fe47499406955afc547827cdae8d02ccada432.
The scale uses station precipitation, with no sampling of PRISM rasters.
The colorbar uses millimeters and shows a subset of lower bounds for
legibility. Hover a band for the full interval. Missing totals use
gray. Agreement filters still apply.

## Verification

Follow the [station chart build](../20261224-us-2027-station-charts/artifacts/replay.md)
using the existing comparison bundle, staged releases, and this
[review digest](artifacts/manifest.sha256). Run the [color and value check](artifacts/verify.cjs)
on each site from the repository root.

```bash
pkg=docs/work-packages/20261224-us-2027-precip-map
legend=/workdir/fswepp2/api/prism_data/prism_ppt_us_30s_2020_avg_30y/legend_color_map.md
for mode in public staged review full; do
    node "$pkg/artifacts/verify.cjs" "$dest/$mode" "$legend"
done
```

| Period | All estimated | Include historical months in review | Unresolved |
|---|---:|---:|---:|
| 1996–2025 | 2,409 | 264 | 92 |
| 1991–2020 | 2,416 | 257 | 92 |

All 2,765 records in each period matched the station summary and palette
in each mode. Eight records stay list only. Compared all 2,757 rendered
marker colors for both periods and tested clicks at Rye Patch Dam.
The current and earlier totals were 206.5 and 211.7 mm respectively.
Checked every breakpoint and just below it. Compared screenshots of
the agreement map, legend and station list at widths 320, 390, 1,024
and 1,440. These matched the original pixels after correcting the
header height. The agreement map also matched after a tab round trip.
Rye Patch Dam summaries matched on phone and desktop.

Public builds matched on repeat. The public, staged and full catalogs
matched the previous versions byte for byte. Review added only the
necessary annual figures to the catalog. All four archives and monthly
comparison payloads matched. Passed the seasonal and parameter
readbacks, page unit tests, Ruff, Prettier, Node syntax, actionlint,
cargo fmt, Clippy with warnings denied and cargo test (256 passed,
10 ignored). No production crate changes or new observations.

Chromium and axe passed at 1,366 and 390 pixels in all four modes.
Kept a rollback snapshot, updated only the private tailnet preview on
port 8040, checked 2,726 served assets and repeated the screenshot,
marker and station navigation checks over HTTPS. No public deployment.
