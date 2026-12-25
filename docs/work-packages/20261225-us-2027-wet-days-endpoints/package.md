# Label only the endpoints of the wet-day axis

Status EXECUTED-COMPLETE · 25 December 2026

Keep the right axis at 0–31 days and show only its two endpoints.
Keep the gridlines, precipitation labels, curves, markers and table intact.
Author verification for this label-only refinement covers desktop and
mobile screenshots, browser tests, site builds and repository gates.
No observed inputs, climate estimates, grades or calculations change.

## Verification

- Checked fl083470, id106388 and ms229079 in 2027.b6.7 plus az024702
  in 2027.b6.2 at 1440 and 390 pixels. Compared the SVG groups and
  paths, month and left-axis labels, and monthly table text against
  aa4fa37. These were identical. Right-axis labels were exactly 0 and 31.
  The temperature screenshots for each case and the Florida station's
  table and grid screenshots matched the original pixels.
- Ran `node --check tools/pages/static/app.js` and
  `python3 -B -m unittest discover -s tools/pages`. Six tests passed.
  The [public and review builds](../20261225-us-2027-dew-point/artifacts/replay.md)
  passed tools/pages/check.py across 2,765 routes and the public build
  repeated exactly. Only app.js changed in the built sites.
- Updated tools/pages/browser.py to check the two endpoints and all five
  precipitation labels. Its desktop, mobile, exact route and accessibility
  checks passed on the review site. The live tailnet preview matched the
  verified local screenshots in all eight station and viewport cases.
- Ran `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`
  and `cargo test`. After an interrupted test run, the complete rerun
  passed with 256 tests passing and 10 ignored.
