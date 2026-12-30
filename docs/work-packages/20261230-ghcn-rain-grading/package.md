# Grading completed precipitation records

IN PROGRESS · 2026-12-30 · feat/ghcn

Development experiment across the [421 reference and 656 daily candidates](../20261230-ghcn-eligibility/package.md). Keep production eligibility and explorer unchanged. Do not read old reserved answers or the assembled climate database. Build new internal outages from the original reports. Existing station histories may overlap prior experiments. This evaluates reconstruction under retrospective data access.

## Design before scoring

Choose five consecutive calendar years per ID within 1996–2025 with the most complete hourly precipitation days inside the selected segment, breaking ties by accepted hours then latest year. Use Gregorian fixed local standard time (winter 2025), UTC interval starts from 1980 and only complete local dates inside station bounds. Account for leap years and partial edges. Keep the national rain filters and flagged-spike exclusions. Never extend the record for an outage. Select test months by calendar only. In each cycle of four months hide one full month, one seven-day interval and one single day. Use different phases across stations. Score only hours with known answers, daily quantities on complete days and monthly performance only on complete original months. Test masking, calendar and conservation and pin counts before fitting.

Run the frozen storm member with ERA5 and up to eight eligible development gauges 1–300 km away. Also apply a same-ID daily constraint, preserving direct hours and using the fully imputed path when control support fails. Assess daily alignment using only visible days. Never derive a predictor total from the hidden hours. Keep trace, assumed-zero and source dependencies explicit. Compare both routes with ERA5 for exactly the same masks. Save hidden answers outside the fitting process. Compare the completed month against the originally observed month for depth, wet-day count and peak hourly rate. Include hourly and daily errors separately. Measure coverage and score separately.

## Provisional decision

Grade each station and measure for whole-month loss on paired absolute errors against ERA5. Require at least eight completely observed test months spanning at least three years and all four calendar quarters. With fewer, report insufficient evidence. For each measure, classify lower error if its mean absolute error is below 90% of ERA5, higher above 110%, otherwise comparable. A tied zero is comparable. Report sensitivity at 5% and 20%. These development labels describe a comparison, not absolute suitability or confidence. Require independent review. No publication or change to station grades in the explorer.
