# Return to the station on the explorer map

Status EXECUTED-COMPLETE · 25 December 2026

Keep the current release when following All stations and center its marker
at maximum zoom. Show small adjacent names only at that zoom in the
explorer. Preserve the list, overlay controls, filters, marker styles,
station routes and separate Daymet investigation. For list-only Pacific
records show the station's list page. Author review for this bounded UI
change covers pointer, keyboard, zoom, desktop and phone images, routes,
the site builds and repository gates. No numerical model or grade
changes and no observation reads.

## Decisions and checks

The All stations link passes the station filename to the index. The index
validates the filename, restores the existing release URL and uses the same
projection as the markers. The explorer scrolls to the map, or to the
station list for records without a mapped position. All 2,757 mapped
stations remain available. At 8× the explorer lays out names in screen
pixels, reserving space around markers and controls. Give the returning
station first choice of position. Omit other names that would collide.
Names do not intercept clicks or drags. No changes to Daymet navigation.

- Checked the eight release routes in Chromium. Verified the returned
  marker against the center of the SVG view box and the selected version
  against its canonical URL. Checked overlay switches, resizing, panning,
  zoom out and back in, reset, marker selection, and rejection of repeated,
  unknown and wrong-case filenames.
- Compared screenshots at 1440 and 390 pixels against 586ebae. Included
  Annette, Seligman, New Meadows, Sonoma, Glen St. Mary, Puerto Rico,
  two crowded views and a list-only Pacific station. Sonoma exposed a
  placement conflict. Prioritizing the returning name kept it visible on
  both screens. Overview, station summary and Daymet map screenshots were
  unchanged.
- Ran `node --check` on both scripts, `python3 -B -m unittest discover -s tools/pages`
  (six passed), `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`
  and `cargo test` (256 passed, 10 ignored).
- Ran the [public and review builds](../20261225-us-2027-dew-point/artifacts/replay.md)
  with tools/pages/build.py and tools/pages/check.py. Both checked 2,765
  routes. The public repeat matched. Only app.js, map.js and atlas.css
  changed in the built sites.
- Confirmed unchanged marker positions, fills, strokes and land paths
  at 1×, 2× and 4× at both widths. A 2× desktop raster comparison had
  minor antialiasing differences with identical SVG geometry and styles.
- Ran tools/pages/browser.py against both builds. After interrupted
  runs, the full review suite passed. The public run passed desktop and
  completed the mobile and route checks in a separate invocation of the
  same tests. Accessibility checks passed. The test server logged client
  disconnects during navigation.
- Compared all three changed HTTPS assets and the complete preview tree
  with the reviewed build. Resumed the interrupted screenshot check on
  mobile. All 32 preview images matched the local screenshots exactly.
