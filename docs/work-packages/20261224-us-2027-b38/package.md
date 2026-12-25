# B3.8 · Estimate wet-day frequency and persistence together

Status: EXECUTED-COMPLETE · 2026-12-24

The operator requested a joint occurrence test following [B3.7](../20261224-us-2027-b37/artifacts/results.md).
Retain the B3.6 monthly depth methodology and B3.5 development baseline.
Use [B3 safeguards](../../specifications/SPEC-US-2027-B3.md). Work on
research/us-2027-b38 from 84c1bed. Main 329953b lacks the dependency
stack. Push only to the topic. No catalog, release, agreement cutoff,
production behavior or generator change.

1. Freeze the [joint test](artifacts/design.md) after calendar preflight.
2. Validate the equations, separate training and scoring geographically,
   reproduce both thresholds and compare monthly and annual behavior.
3. Publish the results in the notebook and decision log. Check previous
   pages, release identities, site builds, repository gates and roadmap.

Ran the [calendar preflight](artifacts/preflight.json) before fitting.
The receipt matches B3.7. Native date labels on the proleptic Gregorian
1991–2020 axis give 10,958 days. A10 Daymet retains February 29 and
omits eight leap December 31 dates (10,950 labels, 10,942 adjacent
pairs). Leap, gap and boundary fixtures passed. Require complete linked
gauge and native grid months before intersection. Consecutive pairs
belong to their second day. Use the exact B3 masks, ≥10 calendar-month
instances, ≥30 wet days, positive wet variance and ≥30 pairs per
previous state in each series. Require all twelve months for annual
summaries. Use only the two pinned fit summaries.

## Disposition

**Advance B3.8 to independent qualification.** The [development results](artifacts/results.md)
show a 5.80% drop in combined error above zero and 28.05% at ≥1 mm
against B3.5. Both thresholds passed before and after station rounding.
At ≥1 mm the error in mean precipitation per wet day fell 27.93%.
Above zero the average error barely moved and its 95th percentile
increased 6.76%. Annual depth bias grew from +11.51 to +12.21 mm above
zero even as mean absolute error decreased. Preserve these limits with
the positive result in Investigation 07 and Decision 15.

Keep B3.5 as the provisional development baseline. B3.8 has only
fold-specific corrections. No operational fit or station release
follows. All 111 geographically withheld candidates match PRISM normal
input identifiers in the [inventory audit](../20261224-us-2027-b1-b2/package.md).
Qualification needs field-specific evidence of exclusion from the
input products or a separate point network with documented histories,
and a frozen protocol. Preserve calibration, B5 evaluation and
confirmation records. We used only the development summaries for scoring.

## Verification

Design 871e5ab preceded results fe237a2 and notebook c89fef1.
Ran the [replay](artifacts/replay.md) on forest.

* Nineteen tests passed across six packages. Both aggregate reports
  reproduced byte for byte. A second solver reproduced both corrections
  and all 5,116 predictions across the two thresholds. Earlier scores
  matched B3.7. Separate daily recurrence verified annual expectations.
* Public builds were identical. Checks covered 41 public, 43 staged
  and 2,808 local-view assets with 2,765 station routes each. The station
  directory, catalog, prior data and both downloads matched B3.7.
  See [asset hashes](artifacts/staged.sha256) and the
  [staged tree digest](artifacts/staged-tree.sha256).
* Both staged and full loopback builds passed Chromium 147.0.7727.15
  checks at widths 1,366 and 390, including routes, navigation, error
  measures, station rounding, thresholds, annual bias and axe. Inspected
  the mobile layout and table. The full view stays private.
* Ruff checks and formatting passed on 15 Python files. Rust formatting,
  Clippy with warnings denied and Cargo tests passed with 256 tests and
  10 ignored. No production Rust function changed.

The topic awaits integration of its parent stack. Main remains at
329953b. No hosting or production change.
