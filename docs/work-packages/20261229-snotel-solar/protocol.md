# SNOTEL shortwave development

Start at `583f3398` on `feat/ghcn`. Use the same 534 S8 development stations and air windows as wind. Keep reserved stations and post-2021 targets out of the experiment. This is a development benchmark.

## Clock and support

Compare the 212 source receipts and screen counts before fitting. Take hourly SRADV::1 and SWINV::1 in W/m² with accepted grades V, C, E, unique agreeing readings and 0–1500 inclusive. Require no simultaneous channels. Shift AWDB interval ends by `period − 87649` to local hour starts since 1980. Expect 36 records, 3,009,695 observed hours and 555,564 internal gaps in hours. Retain every accepted observation. Use 404 nearest ERA5 cells from 1996 through 2021 plus the first ten UTC timestamps of 2022. Match the end of each local interval using its fixed offset. Test leap days and both boundaries.

Reconstruct only between first and last accepted hours. Separately model S8 air windows with no in-window solar record. Never treat those estimates as sensor gap fills. No monthly or yearly completeness assumptions. Use only full 24-hour local days for energy totals.

## Test

Mask by availability and station-date hash, before fitting. Per year try widths 72, 168 or 720, then 24, 23, 12, 5, 2 and 1 hours. Require at least six readings per day and one reading in the hidden interval. Separate target days, stay within the record and mask all sites simultaneously. Include natural missing hours inside blocks, score only recorded targets. Save the key separately. Freeze predictions and scoring before opening answers.

- L0 uses ERA5. L1 adjusts from the same local hour on comparable days within two weeks of the date across ±3 years. L2 also uses nearby visible residuals. L3 adds contemporary peer information to the local estimate. No explicit terrain model.
- L4 uses contemporary peer residuals without target history. L5 also uses regional calibration by light and clearness. For both, predict the full air window using only target location, clock, grid and other stations' visible observations. Exclude self, colocated cells and peers within 25 km. Compare with L0 on identical hidden targets. Donors exclude gross faults. Do not feed fills back into predictors.
- For verified readings with a positive 15-day same-hour ERA5 maximum, compute MAE and RMSE in W/m² within each station and weight stations equally. Require complete forecasts. Separately for interior (L1–L3) and unmeasured (L4–L5), require both scores to beat L0, then minimize the sum of ratios to L0, breaking ties by lower model number. Otherwise retain L0. Report all-hour, daylight, bias, extremes, region, availability of peers, width, station wins, flags and complete hidden days. No primary exclusions for sensor faults. Refit on all available observations after selection.
