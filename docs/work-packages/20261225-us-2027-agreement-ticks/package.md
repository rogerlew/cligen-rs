# Bring agreement whiskers forward and mark the B and D boundaries

Status EXECUTED-COMPLETE · 25 December 2026

Draw the optional whiskers over the station series. Add short B and D
ticks at the existing B/C and C/D thresholds. Match each vertical stem to
its monthly agreement cell. Keep the A and F caps,
marker styles, candidate values, grades and unchecked chart intact.
Use the pinned reference already in the catalog. Independent review is
required for the two new display positions.

## Review and verification

- Independent reviewer review_whiskers checked the working diff on
  85313c and app.js SHA-256 prefix 60384268835c. The 144 field-month
  cutoff rows matched the B4 reference and all 2,271,498 graded positions
  matched within 1e−11 display units. The 140 P30 ties earned B and 139
  P70 ties earned C. Chromium checks of 1,708 whiskers across 15 cases
  covered all six releases and all grades. No blockers. The one-pixel C
  stem is faint against white. Kept the requested grade color, with the
  letter and cell available in the agreement table.
- Ran the [whisker replay](../20261225-us-2027-disagreement-whiskers/package.md#replay)
  with the same seven summaries. Both builds checked all 2,765 routes.
  Public repeat matched. Ran desktop and mobile browser checks with the
  new ticks, then retested the colored stems, exact boundary ties and
  accessibility on both widths. Confirmed unchanged plots when disabled
  and checked enabled screenshots at 1440 and 390 pixels.
- Ran Node syntax checks, Ruff, the six page unit tests,
  `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and
  `cargo test` (256 passed, ten ignored). No Rust changes.
- The operator requested the full reference range during these checks.
  Kept this intermediate build local and carried the colors and ticks
  into the full-range refinement.
