# Grading completed precipitation records

EXECUTED-COMPLETE · 2026-12-30 · feat/ghcn

Development experiment across the [421 reference and 656 daily candidates](../20261230-ghcn-eligibility/package.md). Keep production eligibility and explorer unchanged. Do not read old reserved answers or the assembled climate database. Build new internal outages from the original reports. Existing station histories may overlap prior experiments. This evaluates reconstruction under retrospective data access.

## Design before scoring

Choose five consecutive calendar years per ID within 1996–2025 with the most complete hourly precipitation days inside the selected segment, breaking ties by accepted hours then latest year. Use Gregorian fixed local standard time (winter 2025), UTC interval starts from 1980 and only complete local dates inside station bounds. Account for leap years and partial edges. Keep the national rain filters and flagged-spike exclusions. Never extend the record for an outage. Select test months by calendar only. In each cycle of four months hide one full month, one seven-day interval and one single day. Use different phases across stations. Score only hours with known answers, daily quantities on complete days and monthly performance only on complete original months. Test masking, calendar and conservation and pin counts before fitting.

Run the frozen storm member with ERA5 and up to eight eligible development gauges 1–300 km away. Also apply a same-ID daily constraint, preserving direct hours and using the fully imputed path when control support fails. Assess daily alignment using only visible days. Never derive a predictor total from the hidden hours. Keep trace, assumed-zero and source dependencies explicit. Compare both routes with ERA5 for exactly the same masks. Save hidden answers outside the fitting process. Compare the completed month against the originally observed month for depth, wet-day count and peak hourly rate. Include hourly and daily errors separately. Measure coverage and score separately.

## Provisional decision

Grade each station and measure for whole-month loss on paired absolute errors against ERA5. Require at least eight completely observed test months spanning at least three years and all four calendar quarters. With fewer, report insufficient evidence. For each measure, classify lower error if its mean absolute error is below 90% of ERA5, higher above 110%, otherwise comparable. A tied zero is comparable. Report sensitivity at 5% and 20%. These development labels describe a comparison, not absolute suitability or confidence. Require independent review. No publication or change to station grades in the explorer.

## Calendar and control preflight

A mask-only pass before reconstruction found 18,454,560 slots with 18,384,248 accepted and 755,890 complete days in the hourly group. Daily candidates have 28,735,656 slots with 26,898,346 accepted and 1,094,107 complete days. Eighteen have no complete day. Select on presence before national spike review. Account separately for every subsequently excluded spike. Keep a complete local date only if its 24 slots fall inside the intersection of the candidate window and accepted rain span. Use a one-hour lead on ERA5 accumulated precipitation (interval end), including year boundaries.

Within each four-month cycle, phase by station and year. Hide a calendar month, days 10–16, day 15, or nothing. Rotate phase annually. Require all original dates and 24 hours per day for a monthly score. Hide all selected target hours before fitting. Use same-ID daily PRCP totals only with blank QC, blank or trace measurement flags and a reported source other than S, 2 or M. For each source require ≥30 informative visible days (either amount positive) with both adjacent days also visible. Require ≥80% same-day agreement within max(1 mm, 10% of reported daily depth) and smaller summed absolute error than either neighboring date. Never calibrate on test answers. Treat this as an alignment check, not proof of independent measurement. Scale only missing hours to residual depth, using ERA5 then donor timing then uniform weights if the storm draw is dry. Reject totals below retained rain. Preserve the storm draw when daily controls are unavailable. Keep forecasts without a usable storm fit separate.

## Execution

The first pass reserved 14,297,016 observations, left 30,985,575 visible and removed three of the originally accepted reports under the frozen spike policy. Mask all donors' artificial gaps as well. The Rust fitter reads only masked station reports, masked donor panels, aligned PRCP and ERA5. The scorer opens the answers after prediction. Weather windows selected for good coverage overrepresent well-observed periods. Grading is provisional, relative to ERA5 and limited to whole calendar month gaps. Code 30 denotes a calendar month of 28–31 days.

Use `bash research/ghcn-rs/rain-grading/replay.sh` with the frozen local acquisition inputs and both eligibility rosters. Reuse the prior national bindings and locked dependencies. The optional SQL cross-check in `score.sql` reads the same predictions independently and writes `results.parquet`. The routine Rust path avoids the large temporary join. Run the SQL scripts from this package's ignored `raw/` directory.

## Verification and review

Read the [results and limitations](results.md) before using `raw/grading.duckdb`. This file is a research scorecard. It has no authority over release eligibility. The primary contrast is for a whole month without hourly reports. The storm-only arm also lacks station daily totals. The hybrid arm uses aligned daily reports where available. The three quantities have separate grades. Hourly timing error remains a separate diagnostic.

The replay uses the Rust national screen and storm bindings, Polars Parquet and DuckDB. The local ERA5 cache contains 1,077 station slices with JSON sidecars, hashes and interval-start alignment. It comes from Copernicus ERA5 via Open-Meteo. The pre-existing local I0 timezone tool and the reader installed during national acquisition supply the two JavaScript dependencies. Raw inputs, test answers, grid caches, predictions and DuckDB remain ignored. Cached full replays took 34–65 seconds on this machine.

- The separate SQL scoring path agreed with Rust on all 1,849,976 complete station-days in the scored sample. It also checked that fitting preserved every visible amount. No model output was assigned to the 29 stations without training pairs.
- The Rust calendar, screen, accumulation-boundary and conservation tests passed. Research Clippy, rustfmt and the repository format, Clippy and test gates passed.
- Independent review by rain_grade_review of 3f127383..bb5f08df identified floating-point comparisons at exact wet-day ties. Commit 3f8c6c60 compares integer totals and exercises exact boundary fixtures. One 10% and two 20% Storm labels moved from lower to comparable. The reviewer independently matched all 30,436 months, 6,462 primary labels and 36 sensitivity rows after correction.
- The reviewer also found rounding in agreement counts near the daily tolerance. Commit d36f9d28 checks tenths of a millimeter exactly. This changed 61 station/source counts by a net 64 matches. No source decision changed. The replay reproduced the corrected grade table, all three original performance and roster CSVs, site inventory, mask counts and fit status byte for byte.
- Final disposition from rain_grade_review on d36f9d28 was APPROVE. All 47,190,216 calendar slots matched, including masking checks on 2,588,016 overlapping donor slots. Independent verification matched all 1,291 source records, six control diagnostics and six hidden-error rows. No open findings.
