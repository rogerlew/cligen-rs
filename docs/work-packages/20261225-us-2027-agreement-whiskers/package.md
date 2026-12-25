# Orient whiskers toward stronger agreement

Status EXECUTED-COMPLETE · 25 December 2026

Invert the optional monthly whiskers around each candidate and reuse
the grade A and F colors at the upper and lower caps. Revise the label,
reading and collapsed explanation. Preserve the thin black stem, chart
series, underlying values, grades, score files, missing cases and release
archives. Independent review applies to the display calculation.

## Reading the chart

Reflect the stored discrepancy offsets about each candidate marker. The
whisker length stays the same in parameter units. Agreement increases
upward. The green cap includes equality in A. The red cap belongs
to D, with F strictly below it. Subtract the old empirical percentage
from 100 to count only stations with weaker agreement. Agreement does
not measure accuracy. See [the chart specification](../../specifications/SPEC-US-2027-B6.md#agreement-whiskers-on-b38-review-charts).

## Independent review

Agent review_whiskers checked the working diff on 46bc1dc, reviewed
app.js SHA-256 prefix 28bad8459517. All 2,271,498 graded cells in six
releases aligned with the inverted scale, including 138 ties at the
upper cap and 139 at the lower cap. The reviewer verified geometry,
computed grade colors, ranks, eligibility and visibility with Chromium
on nine station and release combinations. No blockers or outstanding
findings. Final edits kept P10–P90 on one line on mobile and shortened
the explanation. The calculation and SVG were unchanged.

## Author verification

- Followed the [private and public replay](../20261225-us-2027-disagreement-whiskers/package.md#replay)
  using the same seven summary inputs. No observation access. Checked
  2,765 routes, 2,735 private assets and 54 public assets. The repeated
  public build matched. Only app.js and the two HTML entry points changed
  from 46bc1dc in each site. All 2,673 comparison files matched.
- Ran `node --check tools/pages/static/app.js`, Ruff on browser.py,
  `python3 -B -m unittest discover -s tools/pages` (six passed),
  `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`
  and `cargo test` (256 passed and ten ignored). No Rust changes.
- Compared 1440 and 390 pixel screenshots before and after. The unchecked
  parameter plot, monthly table and seasonal chart were pixel-identical.
  Reviewed checked precipitation, temperature and expanded help. Verified
  the final label, cap colors, 18.8% weaker agreement and accessible
  disclosure at 1366 and 390 pixels. Also verified exact marker positions
  at both cap ties in 2027.b6.2 for September mean daily low at ak500352.par
  and January mean daily low at ak506586.par.
- Ran tools/pages/browser.py on the public and private sites.
  Public desktop and mobile passed. After the combined private run
  was interrupted during mobile checks, both viewports passed separately
  on the final build, including route validation and axe checks. A
  mobile request disconnected during navigation.
- Verified the 8040 HTTPS preview with the cache transition test
  and compared its desktop and mobile screenshots with the final build.
