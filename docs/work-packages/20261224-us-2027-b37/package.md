# B3.7 · Estimate wet-day frequency separately from persistence

Status: EXECUTED-COMPLETE · 2026-12-24

The operator requested an independent estimate of wet-day frequency
with B3.6 monthly totals and B3.5 persistence. Use the [design](artifacts/design.md)
and the [B3 safeguards](../../specifications/SPEC-US-2027-B3.md). Compare
against the operator-selected B3.5 development baseline. Keep the B3.1
release comparison, grade boundaries and existing snapshots unchanged.
Branch research/us-2027-b37 from 52db550. Main 329953b lacks the
required stack. Push only the topic branch.

1. Freeze the frequency source and equations before calculating the new
   transitions. Verify synthetic feasibility and identity fixtures.
2. Score both thresholds on the fixed fit support. Verify probabilities,
   wet-day counts and depth before and after rounding and across months.
3. Record the result and decision in the notebook. Verify the previews,
   release identity and repository gates. Update the catalog and roadmap.

Ran the [calendar and missingness preflight](artifacts/preflight.json)
before scoring. Matched B3.6 byte for byte. Use native date labels on
the 1991–2020 proleptic Gregorian axis of 10,958 days. A10 Daymet has
10,950 labels and 10,942 adjacent pairs. Retain leap February 29 and
omit eight leap December 31 dates. Leap, boundary and gap tests passed.
Require complete native grid and linked gauge months before intersecting
dates. Assign consecutive pairs to the second day. Require ≥10 eligible
instances per calendar month, ≥30 wet days, ≥30 pairs per prior state
and positive wet variance per series. Retain every B3 mask. Only sites
with all twelve estimates enter annual diagnostics.

## Disposition

**Keep B3.5 for development.** The [B3.7 comparison](artifacts/results.md)
increased combined error by 2.61% above zero and decreased it by 7.33%
at ≥1 mm. Both failed the wet-after-dry safeguards. No station-month
required clipping or exclusion. The [post hoc check](artifacts/diagnosis.json)
shows why fixing the count alone leaves error in the starts of wet
spells. It informed no parameter or decision. Further occurrence work
should test persistence and frequency jointly under a separate design.

## Verification

Ran the [replay checks](artifacts/replay.md) on forest. Design 0a36470
preceded results 56ace24 and notebook ff8c174.

* Sixteen tests passed across the related packages. Both aggregate
  reports reproduced exactly. The reference and earlier trial matched
  B3.6. Direct daily iteration reproduced annual expectations and
  separate scaled error calculations reproduced block wins and gains.
* Both public builds matched. Checks passed on 38 public, 40 staged
  and 2,805 private-view assets, each with 2,765 station routes.
  Both archives, catalog, earlier comparisons and monthly data matched
  B3.6. See [asset hashes](artifacts/staged.sha256) and the
  [complete staged digest](artifacts/staged-tree.sha256).
* Staged and full tests passed in Chromium 147.0.7727.15 at widths
  1,366 and 390, including all investigations, the worked example,
  both thresholds, precision controls and automated axe checks. Verified
  static links and inspected the mobile tables and controls.
* Formatting and Ruff passed on 15 Python files. Rust formatting and
  Clippy with warnings denied passed. Cargo test passed with 256 tests
  and 10 ignored. No production Rust function changed.

Static review found main still lacks the dependency stack. Keep the
topic unmerged pending integration. No change to B6 hosting prerequisites.
