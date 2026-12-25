# Show the full reference range for monthly agreement

Status EXECUTED-COMPLETE · 25 December 2026

Use the actual P0 and P100 of the same frozen B3.1 field-month sample
as the grades. Keep all four cutoffs as interior ticks. Preserve the
foreground stems, grade colors, ranking, actual candidate position,
checked-state controls, exclusions and source series. No observation
access or changes to the estimator. Independent numerical review applies.

## Method and interpretation

Follow [the agreement whisker specification](../../specifications/SPEC-US-2027-B6.md#agreement-whiskers-on-b38-review-charts).
Add one private catalog row of minimum score, maximum score and unit
scale per field and month. The lowest discrepancy corresponds to maximum
agreement. Extend both ends from the old cap positions, retaining those
positions as grade ticks. Keep the existing rank and grade calculations.

The full reference range can compress the weather series and put the
lower cap below zero for precipitation. These positions describe agreement,
not physical amounts. The hint explains why markers can fall outside the
reference range. The checkbox keeps the requested wording without the
percentile suffix.

## Independent review

Agent review_whiskers checked the working diff on 4af277f against the
B4 reference, app.js SHA-256 prefix 5f3af6693d53 and catalog prefix
3ffad452bcbc. All 144 ranges had strictly ordered extrema and cutoffs.
The reviewer verified all 2,271,498 graded positions and checked 1,986
rendered whiskers across 17 station and release cases, including exact
ties and markers outside both ends. The four short ticks can crowd
together on mobile temperature charts. Retained the true scale and the
monthly grade table. No blockers or unresolved findings.

## Author verification

- Used the [whisker replay](../20261225-us-2027-disagreement-whiskers/package.md#replay)
  on the same seven summary inputs. Checked 54 public and 2,735 private
  assets and 2,765 routes per build. The public repeat matched. Verified
  that removing the new range rows recovers the deployed catalog. All
  2,673 comparison files and the release archives remained byte-identical.
- Ran Node syntax checks, Ruff, six page unit tests, `cargo fmt --check`,
  `cargo clippy --all-targets -- -D warnings` and `cargo test` (256 passed,
  ten ignored). No Rust changes.
- Compared New Meadows at 1440 and 390 pixels. The shorter checkbox fits
  one mobile line. With the overlay off, chart and table screenshots
  matched at identical positions. Seasonal screenshots also matched.
  Reviewed enabled precipitation, temperature and expanded help.
- Tested both caps and every interior cutoff against exact ties in the
  1991–2020 snapshot on desktop and mobile. A first test used the ordinal
  of each whisker as the month, which failed for a station missing May and
  June. Matching by month confirmed July was at the lower cap as expected.
  The production renderer already preserved month indices.
- Verified HTTPS on the private preview with the cache transition test
  and compared both widths to the checked build.

- Browser route and accessibility tests passed on desktop and mobile for
  both builds. After interrupted public runs, ran the mobile explorer and
  notebook checks separately. Both passed. The test server logged client
  disconnects during navigation.

### Exact tie fixtures

For release 2027.b6.2, enable the whiskers and compare the candidate
marker center to each named horizontal line in the same month. Chromium
matched each vertical coordinate within 0.0001 SVG units.

| Line | Station | Parameter | Month | Grade |
|---|---|---|---|---|
| Strongest reference | id102942.par | wd | Sep | A |
| A/B | ak500352.par | tmin | Sep | A |
| B/C | al010505.par | wd | Dec | B |
| C/D | al017304.par | p_sd | Feb | C |
| D/F | ak506586.par | tmin | Jan | D |
| Weakest reference | az021353.par | ww | Jul | F |
