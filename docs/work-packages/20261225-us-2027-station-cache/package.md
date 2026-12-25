# Refresh station explorer assets after a deployment

Status EXECUTED-COMPLETE · 25 December 2026

Reproduce the stale explorer on a browser that visited the previous
build. Pin the explorer's scripts, styles and verified JSON requests
to the exact content used by the page. Keep station routes, styling,
grades, values, releases and integrity checks unchanged. No new server
configuration or scientific calculations.

## Cause and scope

Chromium reused a cached copy of app.js with zero transferred bytes
after the site changed. With the earlier script the station could show
the old numeric cutoffs and no checkbox, even with new data. On another
navigation, a mismatched digest correctly blocked the stale payload.

Keep the stable routes and version the two explorer entry pages' script
and stylesheet references by file digest. Request the catalog, comparisons
and local full records using their existing content digests and verify
the returned bytes as before. An open tab or cached HTML document still
needs a reload to pick up a new entry page. A fresh link can also use
the same three station parameters in a different order.

## Verification

Repeat the [disagreement build](../20261225-us-2027-disagreement-whiskers/package.md#replay).
The regression needs the retained pre-whiskers build at 398892b and
the new private build. It serves both in turn from a single loopback
origin. An optional third argument checks the private HTTPS preview.

```bash
python docs/work-packages/20261225-us-2027-station-cache/artifacts/transition.py \
  "$before_whiskers" "$work/review"
```

- Reproduced both stale code and mismatched resources locally. The new
  transition test passed the original URL after normal reload and a fresh
  navigation with the old assets cached. Checked all five versioned asset
  requests, omitted thresholds, default disclosure state and twelve bars.
- Ran `node --check tools/pages/static/app.js`, Ruff and
  `python3 -B -m unittest discover -s tools/pages` (six passed). Verified
  that the private test route intercepts a versioned JSON request.
- Ran build.py and check.py on 54 public and 2,735 review assets covering
  2,765 routes each. The repeat public build matched byte for byte.
  Only app.js and the two explorer entry pages changed in either build.
  Desktop and mobile screenshots matched the uncached 9bb32e0 preview.
  No grading, data or numerical changes requiring independent review.
- Ran `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`
  and `cargo test` (256 passed and ten ignored). No Rust code changed.
- Ran tools/pages/browser.py against both builds at 1366 and 390
  pixels. Both passed exact route and accessibility checks. One review
  server connection closed during navigation.
- On the private 8040 deployment, verified the HTTPS entry pages,
  script, styles, catalog, sample comparison, both New Meadows routes
  and the matching desktop and mobile screenshots.
