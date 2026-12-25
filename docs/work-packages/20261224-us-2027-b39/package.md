# B3.9 · Can we test B3.8 independently?

Status: EXECUTED-COMPLETE · 2026-12-24

Follow [B3.8](../20261224-us-2027-b38/artifacts/results.md) on
research/us-2027-b39 from 625e2db. Main 329953b lacks the parent series.
Check whether we can identify independent precipitation evidence under
[the existing rules](../../specifications/SPEC-US-2027-EVIDENCE.md).
Use only provider metadata, literature and published project evidence.
Keep reserved observations, daily gauge files and raster values closed.
No scoring, model adjustment, release, production or hosting change.

1. Freeze the [screen and test protocol](artifacts/design.md).
2. Check public input rosters and a published alternative network.
   Record what each check establishes and what remains unknown.
3. Publish the finding in the notebook, verify, update the roadmap
   and record the evidence needed to qualify B3.8.

## Disposition

**Hold national qualification.** [Findings](artifacts/results.md) show
a possible PRISM input path for every withheld candidate. Dated,
nearby records support 101 of the 103 sampled daily matches.
The other eight of 111 candidates have historical normal matches.
The predictor period clarification changes the interpretation of
exposure. It leaves the window and all estimates unchanged.

The published Riesel network warrants a local check if station history
and upstream input questions can be resolved. Both coordinate sets
fall in one block containing three development sites. Keep the B3.8
fold excluding that block for a potential local test. No independent
weather was scored. No data request was sent. The [draft](artifacts/request.md)
asks for metadata only. Additional independent geographic coverage
would still be needed for national qualification. Preserve B3.5 and
both released archives.

## Verification

Freeze bd511f1 preceded the daily screen. The metadata identified
the older predictor period. Supplemental check fef054f preceded
the matches at 3cb2c87. Investigation 08 and Decision 16 are in 676f351.
The [replay](artifacts/replay.md) used metadata only for the scientific
analysis. The release dates matched B12-1 before and after collection.
No observed series or raster values
were analyzed. Daily preflight for a future test remains required.

* Four fixtures passed. Checked 54 PRISM inventories, reproducing
  the B1/B2 precipitation masks for all 409 candidates. A reverse
  join confirmed every sampled daily match set. Both JSON reports
  reproduced byte for byte, and all pinned source receipts matched.
* Both public builds matched. Verified 44 public, 46 staged and 2,811
  local-view assets with 2,765 routes per build. Compared the entire
  staged tree with B3.8. Only four earlier HTML pages changed and
  three investigation assets were added. Both downloads, existing
  station routes and previous study data remain identical. See
  [checksums](artifacts/staged.sha256) and [tree digest](artifacts/staged-tree.sha256).
* Staged and local tests passed in Chromium 147.0.7727.15 at widths
  1,366 and 390 including axe, links, both coordinate options and all
  15 table rows. Inspected mobile layout. Ruff checks and formatting
  passed on 16 files. Rust formatting, Clippy with warnings denied and
  Cargo tests passed with 256 tests and 10 ignored. No production Rust
  functions changed.
* The topic remains unmerged pending integration of its dependencies.
  Main still lacks the parent series. No hosted publication.
