# B3.4 · Which grids contribute to wet-day persistence?

Status: SCAFFOLDED · 2026-12-24 · Development investigation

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
