# Keep precipitation visible in station normals

Status EXECUTED-COMPLETE · 25 December 2026

Draw wet days beneath precipitation with a lighter stroke and smaller open
squares. Preserve the primary series, historical dashes, temperatures, axes,
station grid and values. This is a presentation change, with no observed
data ingestion or model, grade or calculation changes. Use author review,
before and after screenshots at desktop and mobile sizes, a retained-month
case, browser checks, site build checks and the repository gates.

## Approach and verification

The wet-day series uses a 1.8-unit stroke and 6-unit open squares with
a 1.5-unit outline. The legend matches. Precipitation keeps its 3-unit
stroke and filled circles over the secondary line. The note identifies
historical months by dashes and H because wet-day squares are now open
throughout. Retained precipitation circles are still open.

- Chromium screenshots at 1440 and 390 pixels covered fl083470, id106388
  and ms229079 in 2027.b6.7 and az024702 in 2027.b6.2. Checked overlap,
  crossings and retained months. The precipitation line remains continuous
  across overlaps. Temperature screenshots for every case and the Florida
  station's grid plot and normals table matched the originals byte for byte.
- Added paint order, stroke and open marker assertions to tools/pages/browser.py.
  Checked historical precipitation markers separately from wet-day squares.
- Ran `node --check tools/pages/static/app.js` and
  `python3 -B -m unittest discover -s tools/pages` (six passed). Ran the
  [site build and check commands](../20261225-us-2027-dew-point/artifacts/replay.md)
  with public and staged review inputs. Both covered 2,765 routes. Public
  builds repeated exactly. Only app.js differed from the previous site.
- Ran `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`
  and `cargo test`. All passed with 256 tests passing and 10 ignored.
- Ran tools/pages/browser.py on public and review builds. Desktop, mobile,
  exact routes and accessibility passed in Chromium 147. The public test
  server logged a client disconnect. The suite completed with no page
  errors. The tailnet preview served the verified app.js and all eight
  station and viewport cases reproduced their local screenshots exactly.
