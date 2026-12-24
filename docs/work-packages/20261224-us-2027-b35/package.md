# B3.5 · Omit gridMET only from rain after rain

Status: EXECUTED-COMPLETE · 2026-12-24 · Development experiment

The operator requested the bounded [B3.4 follow-up](../20261224-us-2027-b34/artifacts/results.md).
Use the [frozen design](artifacts/design.md) and [B3 safeguards](../../specifications/SPEC-US-2027-B3.md).
Branch research/us-2027-b35 from 6596b4c. Main 329953b still lacks the
parent packages. Push only the topic branch.

1. Replay calendar and missingness preflight, freeze the one change.
2. Test the algebra. Score both thresholds against fixed development
   gauges, check expected precipitation, replay and document results.
3. Update the notebook and decision log, verify previews and release
   integrity, run repository gates and reconcile roadmap and catalog.

Ran [preflight](artifacts/preflight.json) before scoring. Matched the
B3.4 receipt. Keep native date labels on the proleptic Gregorian axis,
1991-01-01 through 2020-12-31, 10,958 days. The A10 Daymet profile
retains February 29 and omits eight leap December 31 dates, leaving
10,950 labels and 10,942 adjacent pairs. Leap, missing-day and window
boundary fixtures passed. Require complete linked gauge and native grid
months before intersection. Only consecutive pairs count, assigned to
the second day. Keep existing ≥10 complete month instances, ≥30 wet
days, ≥30 pairs per prior state and positive wet-depth variance for
every input. Annual summaries require all twelve monthly estimates.
No raw data, reserved evidence, new station files or generator changes.

## Disposition

**Retain B3.1.** The [experiment](artifacts/results.md) improved the
main comparison by 4.877% above zero and 1.916% at ≥1 mm. The second
gain missed 2% on all three bases. The majority and field safeguards
passed throughout. Annual expected depth moved closer to the gauge
reference on average. These are analytical estimates for the development
sample, with no independent accuracy or generation claim.

The [block sensitivity check](artifacts/sensitivity.json) was added
after scoring to interpret the near miss. It did not change the
decision. At ≥1 mm only five of 42 overlapping subsets reached 2%.
Keep the evidence and the threshold. Independent validation requires
qualified point observations or documented exclusion evidence.

## Verification record

Ran the [replay](artifacts/replay.md) on forest. Freeze 975a7ff
preceded the scientific report 6ac97c6 and notebook 95f5e35.

* Ten numerical tests passed across the three related packages.
  Preflight, [scores](artifacts/continuation.json) and sensitivity
  output reproduced byte for byte. B3.1 scores matched B3.3 and the
  omission errors matched B3.4. A separate share calculation and
  daily recurrence reproduced primary gains to 1e−12 and annual
  expectations to 1e−9. The same development records underlie both.
* Two public builds matched exactly. Public, staged and private checks
  passed on 29, 31 and 2,796 assets respectively, with 2,765 station
  routes each. Both downloads, the station catalog, routes and previous
  station comparisons matched B6. See the [staged hashes](artifacts/staged.sha256)
  and [tree digest](artifacts/staged-tree.sha256).
* Chromium 147.0.7727.15 passed interaction and automated axe checks
  on staged and full previews at 1,366 and 390 pixels. Checked previous
  investigations, decision 11, both thresholds, scoring bases, field
  errors, annual tables and local links. Inspected the mobile layout.
* Ruff checks and formatting passed on 15 files. Rust formatting,
  Clippy with warnings denied and tests passed with 256 successes
  and 10 ignored. No production Rust functions changed.

Static review found that main lacks the parent stack. The topic stays
unmerged for review. The notebook is staged on forest. Main-only B6
hosting still depends on integration and the release workflow.
