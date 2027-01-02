# GHCN hourly station eligibility sensitivity

EXECUTED-COMPLETE · 2026-12-30 · feat/ghcn from 6fabf624

## Question and frozen checks

How many additional stations have useful records in the 1996–2025 climate window? Measure the opportunity before changing any eligibility rule. Keep the 202-station archive, site, masks, observations and model choices fixed. Read the [original screen](../20261226-ghcn/package.md) and the daily archive. Avoid reserved answers. Obtain independent numerical review under AGENTS.md.

Use Gregorian UTC interval starts from 1980-01-01 through 2025-12-31, 403,248 slots. The 1996 subset has 262,992 slots (10,958 dates). Reconstruct presence from the first and last accepted hour and internal gaps. Require 675,986,130 accepted temperature hours and 416,124,070 precipitation hours before clipping. Exercise leap dates, clipping across gaps, exact 30 and 90 day boundaries and noncoincident observations. A calendar window supplies no evidence of complete months or years. Do not impute any hours.

Cross the full and contemporary windows with intact and split records. Trim to accepted endpoints, split at gaps over 2,160 hours, require 87,660 accepted hours per variable, coverage ≥90% and ≤5% of the span missing in gaps ≥720 hours. Reproduce 202 and 401 joint stations with at least 87,660 hours of overlapping support. Separately count pairs still passing both screens on shared dates, and those with 87,660 simultaneous accepted hours there. Count unique IDs, compare gains and losses against the original list. Report spans separately from observations.

Count source 382 Z precipitation reports by station and year against 358,544,634. Check whether those IDs have qualifying temperature before considering any recoding. For daily controls use same-ID screened PRCP availability over qualifying temperature segments. Test the same thresholds in daily units with at least 3,653 accepted days. Calendar labels are a feasibility proxy only. The daily time of observation, gauge lineage and storm timing need separate validation. No promotion, grading or production changes.

## Results and disposition

[Screen](artifacts/screen.csv) reproduced all 202 historical IDs. Clipping to 1996–2025 and splitting yielded 421, all passing both additional checks. Relative to 401 segmented across 1980–2025 this gains 21 and loses USW00003866. The [656 additional daily candidates](artifacts/daily.csv) had 74.35% median hourly coverage over the selected daily intervals. Of their 6,100,766 accepted days, 4,567,351 use [source W](artifacts/daily-sources.csv), a WBAN/ASOS summary from Integrated Surface Data per the [NOAA daily documentation](https://www.ncei.noaa.gov/pub/data/ghcn/daily/readme.txt). Check agreement and dependence before using daily totals.

The [Z sensitivity](artifacts/zeros.csv) adds support only to absent slots for top-of-hour non-airport 382 Z reports with blank QC, shifted back one hour. The [hourly codebook](https://www.ncei.noaa.gov/oa/global-historical-climatology-network/hourly/doc/ghcnh_DOCUMENTATION.pdf) describes a legacy assumption about unreported amounts. Of 11 affected temperature candidates, six newly pass the paired screen and four of those already have daily controls. Leave Z excluded.

Run `bash docs/work-packages/20261230-ghcn-eligibility/replay.sh` with the local national DuckDB CLI on PATH. The second run (54 s) reproduced the four tracked CSV hashes and both local rosters exactly. Rust fixture tests, format, Clippy and repository tests passed. Independent review by coverage_review of 6fabf624..0a113d7d recomputed the masks, overlap, paired counts, daily and Z sensitivities and reconciled the daily source count. Clean, no findings. Continue with [completed precipitation holdouts](../20261230-ghcn-rain-grading/package.md).
