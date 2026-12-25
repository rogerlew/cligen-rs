# Compare monthly parameters with reference disagreement

Status EXECUTED-COMPLETE · 25 December 2026

## Scope

Add optional capped black whiskers behind the B3.8 candidate on the private
parameter chart. The checkbox and the explanation below the monthly table
start closed independently. Remove numeric thresholds from the selected
cell note across versions. Preserve grades, source explanations, estimates,
series, marker conventions, seasonal charts and downloads. No roadmap item
or generator change. This is a display calculation on pinned summaries.
No daily observations or withheld records are inputs.

## Interpretation

Follow [SPEC-US-2027-B6](../../specifications/SPEC-US-2027-B6.md#disagreement-whiskers-on-b38-review-charts).
Translate the unrounded P10 and P90 cutoffs relative to the candidate's
actual discrepancy, converting differences to display units. A marker can
lie beyond a cap. Cap positions can be physically implausible as weather
values. They convey disagreement only. The percentage in the disclosure
counts reference scores less than or equal to the selected score. The
geometric center of the interval need not coincide with the median.

## Replay

Use the [dew-point review inputs](../20261225-us-2027-dew-point/artifacts/replay.md)
and the same Python environment with pandas, NumPy, PyArrow and Playwright.
Use a fresh private output directory outside the checkout. The staging
script copies seven summary files. The build verifies their digests and
reproduces the four published cutoffs for every field and month. The
2027.b6.3 series uses the explorer's corrected period scores.

```bash
root=$HOME/.local/share/cligen-rs
pkg=docs/work-packages/20261225-us-2027-disagreement-whiskers
work=$(mktemp -d "$root/whiskers.XXXXXX")
dew=$root/B310-1/dew-selection
bash "$pkg/artifacts/stage.sh" "$root" "$work/inputs"
args=(--packages "$dew/stage" --review "$dew/one/comparisons.json"
      --disagreement "$work/inputs")
python tools/pages/build.py "$work/review" "${args[@]}"
python tools/pages/check.py "$work/review" "${args[@]}"
python tools/pages/browser.py "$work/review"
python tools/pages/build.py "$work/public"
python tools/pages/check.py "$work/public"
python tools/pages/browser.py "$work/public"
```

## Independent review

Agent review_whiskers reviewed the working diff on 398892b, preview
app.js SHA-256 prefix 5a1fac0fdebf and private catalog prefix 1f685b20d39f.
The reviewer independently recomputed all eligible offsets and ranks using
the B4 DuckDB reference and the six release inputs. All 2,388,960 slots
matched including omissions. Graded counts for 2027.b6.2 through .7
were 377,626, 377,626, 380,804, 380,804, 377,325 and 377,313.
The reviewer checked seven station and release combinations in Chromium,
including all twelve fields, cap geometry, series visibility, mobile layout
and retained and single-source cases. No blocking findings.

The reviewer suggested clarifying the translated coordinates. The reading
now says “Whisker caps at” and reports the empirical percentage separately.
Kept the requested qualitative explanation of the middle and documented
the distinction from a median above. Subsequent spacing, cell note and
formatting edits left the reviewed catalog and all 2,673 private comparison
files byte-identical.

## Author verification

- Ran `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`
  and `cargo test` (256 passed, ten ignored on completed rerun).
  No production Rust functions changed.
- Ran `node --check tools/pages/static/app.js`, Ruff checks and
  `python3 -B -m unittest discover -s tools/pages` (six passed).
  Verified rejection of the private score option without a review bundle.
- Checked 54 public and 2,735 private assets, each with 2,765 routes.
  The public repeat matched byte for byte. A static asset check caught
  an intermediate build made before the cell note edit. Rebuilt from
  final sources and checked successfully twice. Compared the preview
  to the previous site after accounting for added comparison data and
  catalog digests. All estimates, grade assignments, source arrays and
  download archives matched.
- Compared New Meadows at 1440 and 390 pixels before and after. With
  the checkbox off, SVG markup and seasonal screenshots matched.
  Differences when the controls shifted the chart disappeared on
  recapture at identical screen coordinates. Verified the shorter note,
  checked chart and expanded explanation at both widths.
- Ran the browser suite with Chromium 147 at 1366 and 390 pixels
  on public and private builds. Both passed exact routes and axe
  checks. The review server logged a client disconnect during navigation.
  Covered independent disclosure and table state, default checkbox,
  candidate visibility, selected month, rank, omitted cases and
  absence of numeric cell thresholds.
- Verified the private 8040 preview against the checked build. The
  first verification rolled back when the server redirected the literal
  `/stations/index.html` URL to the root. Rechecked at the explorer's
  canonical `/stations/` route. Both HTML shells, script, CSS, catalog,
  sample comparison and desktop and mobile captures matched over HTTPS.
