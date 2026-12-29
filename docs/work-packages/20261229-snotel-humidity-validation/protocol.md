# R5 and R6 independent validation

Freeze on `feat/ghcn` from `40938f3`. Use the [humidity development rules](../20261229-snotel-humidity/package.md), including the exploratory S8 air review switch. Pin targets, inputs, forecasts and scoring code before a single evaluation of the sealed moisture answers. No optimization on validation labels.

## Samples

Use the [693-site temperature roster](../20261229-snotel-s8-validation/package.md). RH must overlap that station's actual temperature history. Only 47 sites with development RH may supply moisture residuals. Separate the following tests.

- Station transfer covers reserved sites through 2018.
- Joint transfer covers reserved sites in 2022–2025.
- Time transfer covers 2022–2025 at the original 47 humidity sites.
- New sensors cover 2022–2025 at development temperature sites without development RH.

Omit 2019–2021 targets due to the earlier SNOTEL pilot. Exclude every previously hidden temperature hour from the calendar, leaving those holes masked. Sample by RH and temperature availability alone. Use the v1 moisture sampler per eligible site-year with complete days, visible adjacent anchors and 1, 2, 5, 12, 23, 24 plus one of 72, 168 or 720 hours. Keep the first and last observed hours. Hide both moisture fields, their grades and source codes together, at all target sites simultaneously. Fit month-hour corrections only on visible hours through 2021. Visible neighbors and endpoints on either side remain available for retrospective reconstruction.

## Forecasts

Use identical targets for two conditions. With air available, every target has measured air temperature. For simultaneous outages hide the same temperature blocks before fitting any temperature or humidity corrections and rebuild air with the S8 no-native-control fallback. Use that fallback for background air holes in both conditions. It uses ERA5, eligible station residuals and available PRISM, with no native daily extrema. Recompute air review flags independently. Neither test establishes independence from upstream station use in gridded products.

Score R0 (raw ERA5 RH), R2 (grid blend), R4 (local calibration and endpoints), R5 (also peers), guarded R5 (R6 on flagged air) and R6 (grid blend and peers with no target humidity history). Check R6 against a separate evaluation with target moisture disabled. Preserve zero RH as a label but exclude it from calibration and anchors. Direct DPTP targets are diagnostic at one site only. R6 tests a station lacking humidity history, with local air history available.

## Decision

For each fold and air condition separately use equal-station MAE on positive verified RH in percentage points. Require complete coverage and strictly lower error than R0 and the corresponding simpler model, R4 for R5 and guarded R5, R2 for R6. Compare before rounding. Missing primary support cannot pass. Report decisions separately for the original R5 and the guarded policy used in the archive. Require all folds in a condition to pass for a blanket recommendation in that condition. A failed comparison still informs where each method helps.

Also report pooled MAE, bias, RMSE, 95th percentile, errors over 25 points, equal-site wins, changes with air removed, station and grade counts, zeros and inclusive verified scores, multiday gaps, Alaska, late starts, and direct dew point error. Report actual contemporaneous peer availability. This is an evaluation of fixed methods. Leave the development database and production outputs unchanged.
