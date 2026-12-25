# Verification and disposition · 24 December 2026

Ran from research/us-2027-b5a-b6 with the [replay commands](replay.md).
Method freeze 7eb49ab, science be53818, release engineering 32c9e71,
notebook and independent numerical checks bfebc28. Review here is a
local code and evidence audit. No external scientific review or
independent calibration is claimed.

| Boundary | Result |
|---|---|
| Source calendar | B3 preflight compared byte for byte before fit or application. Counts and missing-day fixtures in [receipt](preflight.json). |
| Access | Exact B3 digest matches on the 1,490 fit and 10,920 application paths. No calibration, evaluation, confirmation or B5 transfer reads. B5 transport identity comes from the pinned input index only. |
| Science | Three private builds compared byte for byte. Matched baseline predictions and point targets identical to B3.1. Recomputed 42 block scores and both tail summaries by pivoting private fit errors independently of the decision function. Reconstructed all 61,789 eligible rain tuples across both thresholds using component central moments and effective weights. |
| Grading | Recomputed every baseline station grade, denominator and heatmap against B4. Preserved 398,160 slots per pass. Original reference cuts unchanged. |
| Releases | Three builds matched including SQLite, 5,346 .par and 5,346 .station.json files across two versions, manifests and deterministic gzip archives. Extracted members compared against source bytes. CLIGEN decoded all 144 slots per file, WEPPpy decoded all six exposed arrays and read both catalogs. |
| Project | Five unit tests including both 30-year project replays, document runs with only the selector echo normalized, separate synthetic localization, stale and missing artifacts, explicit upgrade, wrong version and case. [Digests](project.json). |
| Website | 19 public assets reproduced exactly without access to private data. 21 staged assets verified against the approved bundles. [File digests](site.json). Full 2,786-file loopback build passed DuckDB parity for 398,160 rows. No private route in either distributable site. Corrupt staging failed on the first mismatched archive. |
| Interaction | Chromium 147.0.7727.15, Playwright and axe on staged and full sites at 390 and 1,366 px. Map and keyboard navigation, study filters, linked station upgrades, changed grades, exact routes, bad queries, both downloads and the eight-entry decision log. No external runtime requests in the tests. Checked both archives separately by HTTP byte comparison. |
| Tooling | Rust formatting, clippy with warnings denied, cargo test (256 passed, 10 ignored), Ruff checks and formatting, actionlint 1.7.9 and git diff --check passed. No production crate functions changed. |
| External | origin/main 329953b does not contain the B5 stack. PR 11 is open. No overlapping main PR, release tag, deployment, runner activation, Pages setting or production change. GitHub reports has_pages false and zero registered repo runners. No current main PR check can be claimed. |

## Review findings and fixes

* B4-private slots contain two historical passes only. Keep B3.2 grade
  checking outside that decoder. The new view links separately to the old
  station, with no silent switch to another archive.
* CLIGEN echoes the selected station input in the CLI header. Require
  identical output on like-for-like replay. In the separate cross-format
  test normalize the exact document selector once, preserving all weather.
* Pin notebook evidence links to commit 32c9e71 so a later edit cannot
  silently change the cited results. Show the full discrepancy and error
  tradeoff on the site and keep failed candidates provisional.
* Verify downloads against committed digests before attachment. A public
  site-only build labels unavailable downloads explicitly. Never stage the
  archive directory, project executable, fit data or private research site.
* Release work remains on hold for integration, runner isolation,
  Pages activation, deployment from main and hosted readback. No change
  to either scientific hold. Use the [publication procedure](replay.md#main-only-publication).
