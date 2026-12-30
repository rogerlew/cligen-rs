# GHCN hourly station eligibility sensitivity

IN PROGRESS · 2026-12-30 · feat/ghcn from 6fabf624

## Question and frozen checks

How many additional stations have useful records in the 1996–2025 climate window? Measure the opportunity before changing any eligibility rule. Keep the 202-station archive, site, masks, observations and model choices fixed. Read the [original screen](../20261226-ghcn/package.md) and the daily archive. Avoid reserved answers. Obtain independent numerical review under AGENTS.md.

Use Gregorian UTC interval starts from 1980-01-01 through 2025-12-31, 403,248 slots. The 1996 subset has 262,992 slots (10,958 dates). Reconstruct presence from the first and last accepted hour and internal gaps. Require 675,986,130 accepted temperature hours and 416,124,070 precipitation hours before clipping. Exercise leap dates, clipping across gaps, exact 30 and 90 day boundaries and noncoincident observations. A calendar window supplies no evidence of complete months or years. Do not impute any hours.

Cross the full and contemporary windows with intact and split records. Trim to accepted endpoints, split at gaps over 2,160 hours, require 87,660 accepted hours per variable, coverage ≥90% and ≤5% of the span missing in gaps ≥720 hours. Reproduce 202 and 401 joint stations with at least 87,660 hours of overlapping support. Separately count pairs still passing both screens on shared dates, and those with 87,660 simultaneous accepted hours there. Count unique IDs, compare gains and losses against the original list. Report spans separately from observations.

Count source 382 Z precipitation reports by station and year against 358,544,634. Check whether those IDs have qualifying temperature before considering any recoding. For daily controls use same-ID screened PRCP availability over qualifying temperature segments. Test the same thresholds in daily units with at least 3,653 accepted days. Calendar labels are a feasibility proxy only. The daily time of observation, gauge lineage and storm timing need separate validation. No promotion, grading or production changes.
