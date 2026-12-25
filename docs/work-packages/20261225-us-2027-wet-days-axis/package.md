# Use a consistent wet-day axis across stations

Status EXECUTED-COMPLETE · 25 December 2026

Use 0–31 days for the right axis on the station normals precipitation
chart. Preserve the left axis, both series styles, table values and
temperature panel. Verify with wet, dry and retained-month examples on
desktop and mobile. This change affects only the display scale. No climate
estimates, grades, observations or underlying calculations are involved.
Author verification includes the repository gates and browser checks.

## Verification

The right axis spans the longest calendar month, including February and
months with retained 2015 values. Its four equal intervals share the
existing horizontal gridlines. Labels show the exact quarter steps of
7.75 days. Precipitation still scales to the station and period.

- Added browser checks for the right-axis labels on id106388 and the upper
  limit on az024702. Checked the SVG geometry at 1440 and 390 pixels on
  those stations, fl083470 and ms229079. Converting each marker center
  back to days matched its tooltip within the rounding of the displayed
  value. Compared the precipitation SVG group, the other tick and month
  labels, and table text against 820988f. All were unchanged.
- Compared desktop and mobile screenshots for the four stations. The
  wet-day curve stayed legible in the overlap and historical cases.
  Temperature panels, the Florida table and the station grid plot matched
  their previous screenshots byte for byte.
- Ran `node --check tools/pages/static/app.js` and
  `python3 -B -m unittest discover -s tools/pages`. Six tests passed.
- The [public and review builds](../20261225-us-2027-dew-point/artifacts/replay.md)
  passed tools/pages/check.py on 2,765 routes. The public repeat matched.
  Only app.js changed in the built site. Ran tools/pages/browser.py on both
  builds. Desktop, mobile, accessibility and exact route checks passed.
  The tailnet preview reproduced the local screenshots. Optional marker
  labels and hidden axis labels were explored only in comparison screenshots.
- Ran `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`
  and `cargo test`. The first test run was interrupted. The complete
  rerun passed with 256 passing and 10 ignored.
