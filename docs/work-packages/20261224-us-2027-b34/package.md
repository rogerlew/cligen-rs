# B3.4 · Which grids contribute to wet-day persistence?

Status: EXECUTED-COMPLETE · 2026-12-24 · Development investigation

The operator requested a source comparison after [B3.3](../20261224-us-2027-b33/artifacts/results.md).
Follow the [design](artifacts/design.md), [B3](../../specifications/SPEC-US-2027-B3.md)
and [notebook contract](../../specifications/SPEC-US-2027-B6.md).
Work on research/us-2027-b34 from 248a5dc because origin/main 329953b
lacks the parent packages. Push only this topic. No new weights, field
selection, releases, grade changes or generator work.

1. Reproduce calendar and missingness preflight and freeze the design.
2. Verify pooling with hand fixtures. Diagnose the two transitions from
   pinned fit summaries, reconcile with B3.3 and replay the aggregates.
3. Extend the notebook and chronology. Check both previews, release
   identity, Rust gates, roadmap, catalog and terminal evidence.

Ran the B3 [preflight](artifacts/preflight.json) before analysis and
matched B3.3 byte for byte. Keep native labels on the 1991–2020 proleptic
Gregorian axis of 10,958 days. A10 Daymet has 10,950 labels including
February 29 and excluding eight leap December 31 dates, with 10,942
consecutive pairs. Tested leap, gap and boundary fixtures. Require each
native grid and the linked gauge month complete before intersection,
assign actual adjacent pairs to the second day and never bridge gaps.
Keep B3's ≥10 eligible instances, positive variance, ≥30 wet days and
≥30 pairs per previous state for each contributor. No annual estimates.

## Disposition

[Results](artifacts/results.md) show that removing Daymet from P(W/W)
increased mean absolute error above zero and decreased it at ≥1 mm.
The criterion for a disproportionate contribution held only at ≥1 mm.
Removing gridMET improved P(W/W) at both thresholds but worsened
P(W/D) above zero. Preserve B3.1 as provisional. This diagnosis of the
existing blend gives no independent validation and makes no claim about
the distribution of amounts on wet days.

One station-month had identical P(W/W) across grids. We retained it,
computed all omission results and bounded its contribution. The public
report uses outward rounding and suppresses the single unallocated
residual. The frozen criterion used the full-precision lower bound.

## Verification

Ran the [replay](artifacts/replay.md) on forest. The design c81ce50
preceded the new source decomposition 5116719 and notebook 4493d3f.

* All four fixture tests passed, including 5,000 direct integer count
  comparisons. Every one of 10,232 rows matched B6 masks, point values,
  support and B3.1 estimates. Reconstructed pools met the 1e−10
  tolerance. B3 scores and B3.3 transition bias checks passed.
  Repeated [aggregate output](artifacts/persistence.json) was identical.
* Two public builds were byte-identical. The public, staged and private
  builds passed checks for 26, 28 and 2,793 assets, respectively, with
  all 2,765 station routes. Verified unchanged B6 data, catalog, station
  links and both downloads. See the [asset hashes](artifacts/staged.sha256)
  and [tree hash](artifacts/staged-tree.sha256).
* Chromium 147.0.7727.15 passed both staged and full tests at 1,366
  and 390 pixels, including all seven measures, links to decision 10
  and automated axe checks. Manually inspected desktop and phone layouts.
  Ruff checks and formatting passed on 14 files.
* Rust formatting and Clippy with warnings denied passed. Cargo test
  passed 256 tests with 10 ignored. No production Rust functions changed.

Static review found the dependency stack still absent from main.
The changes remain unmerged on research/us-2027-b34. The retained
staged notebook is available for review. B6 hosted deployment still
depends on integration and its main-only release workflow.
