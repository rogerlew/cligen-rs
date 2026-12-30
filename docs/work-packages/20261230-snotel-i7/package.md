# SNOTEL Dsb correction factors from I7

Base 3958b96d on feat/ghcn. Estimate one multiplier per Dsb station from the [SNOTEL climate archive](../20261230-snotel-climate/package.md). Keep the original file, all 513 published Fullhart coefficients, the hourly series and the station windows unchanged. Treat the estimates as a research extension to [I7](../20261229-hourly-peaks-i7/package.md).

## Before prediction

The [station inputs](artifacts/inputs.csv) pin the 26,387,959 consecutive local standard hours at 139 sites. Keep SNOTEL's own 1996–2025 limits, convert to UTC with its recorded offsets and use the 2019 UTC donor epoch when comparing events. The [preflight](../../../research/ghcn-rs/snotel/climate/i7/preflight.sql) requires the archived grades and values, including 195,294 filled air hours, no direct hourly precipitation and all 1,668 empty Dsb peak estimates. Count complete local months including leap days, requiring the next observed or reconstructed hour. Use the original complete-year masks unchanged.

Only for I7, round hourly depth to the original model's hundredths of a millimeter. Of 3,999,361 positive hours, 115 round to zero. Use six dry hours at both event edges and require both hourly temperature endpoints above 3 °C for each wet interval. This is a conservative liquid proxy. Disqualify a month when any wet hour, including look-ahead, belongs to a cold or censored event. Keep complete dry months. The [independent SQL mask](../../../research/ghcn-rs/snotel/climate/i7/support.sql) gives [9,015 eligible months](artifacts/support.csv), 7,043 with positive hourly peaks, 24–128 wet months per station. No pooled station fallback is needed.

## Estimator and gates

Use only the 31,818 frozen USCRN development storms. Reuse the existing 64-neighbor search with the seven-day time exclusion, seed 20261229, 256 draws and the multiple-pulse allocation. Assign rolling 30-minute windows to their start month on the five-minute grid. Follow I7 by averaging year-month maxima by calendar month in each member before taking the ensemble median. Estimate a station factor as the ratio of summed calendar-month estimates to summed hourly controls, weighting both by eligible year-month counts. A ratio of sums avoids dividing by dry or very small monthly peaks. Report the ensemble spread of pooled member ratios separately.

Apply this single station factor to the unrounded hourly peak climatology for each of the 12 months, retaining the separate liquid-only diagnostics. This extrapolates to mixed and frozen periods. Keep Fullhart provenance null on Dsb. Require serial and parallel equality, agreement of Rust and SQL masks, mass conservation, finite positive factors, no change to non-Dsb parameters or hourly data, and independent review before publishing.
