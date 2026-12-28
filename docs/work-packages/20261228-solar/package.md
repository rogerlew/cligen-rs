# Hourly global solar radiation

Development on feat/ghcn from f935a3d. Compare methods for filling a
measured solar channel. Leave the generator, external comparisons, weather
defaults, independent periods and national forcing policy alone. No DEM,
horizon calculations or explicit shade corrections. A repeating site
effect could have multiple causes.

## Design before scoring

The GHCNh extract lacks radiation. Match the 29 USCRN stations among the
47 joint humidity development targets by WBAN, location and time. Use
[NOAA hourly02](https://www.ncei.noaa.gov/pub/data/uscrn/products/hourly02/README.txt)
fields 14 and 15, average global radiation in W/m² with good flag 0
and a nonnegative reading. Preserve high accepted readings and report
site sensitivity. Use Copernicus ERA5 shortwave via Open-Meteo nearest
0.25° cell. Both timestamp the **end** of an hour. Move back one hour
to the UTC interval start. Hold the previous Gregorian 26,304-hour
window [2019-01-01 08Z, 2022-01-01 08Z) including leap day. Check
every timestamp, location and original development block. Pin accepted
counts and masked inputs before fitting. Use only interior holes between
the first and last visible measurements. Never use reserved answers.

Compare raw ERA5 (S0), a seasonal same-hour station residual correction
(S1), that correction plus decaying adjacent residuals (S2), Epistat MICE
predictive mean matching (S3), and a matched MICE fit adding station
history (S4). Include a simple combination of S2 and S4 (S5).
Use bidirectional offline context, leaving the current row out of
history even for training. Same-hour history pools nearby calendar
dates including other years. Report the incremental effect of history
separately. No selection based on an assumption about MICE.

Primary criterion is hourly MAE during daylight, defined by an independent
ERA5 seasonal hour envelope above 20 W/m². Also compare RMSE, signed
bias, pooled and per-station results, short and extended gaps, dark
hours, and daily energy on entirely hidden 24-hour local standard days.
Use only accepted cases for hourly scores. No annual or monthly totals.
Check single and multiworker equality, runtime, exact observation
preservation, support, missingness and independent review. These
stations and masks are development evidence only.

## Frozen fixture and methods

[Preflight](artifacts/preflight.csv) found 758,284 accepted hours on
762,816 rows. Both endpoints are visible at every site. All 32,161
original masked hours are accepted. Use the maximum grid value at the
same UTC hour within ±7 days of the date across the full window (including
adjacent years at boundaries) as light proxy. S1 uses visible residuals
at the same hour within ±14 days of each 365-day anniversary in the window,
downweighting dissimilar ERA5 values, with four zero-residual pseudo
observations. S2 mixes the S1 correction with the nearest visible
ERA5 residual on each side up to three hours away (weights 0.45, 0.2, 0.08 by
distance). S3 uses station PMM on radiation with ERA5, light proxy and
both adjacent ERA5 values. S4 adds the S1 correction as a covariate.
Use a shared per-site seed, 16 draws averaged and three iterations.
S5 averages S2 and S4. All corrected arms predict zero when the grid
envelope is zero. This proxy is not a measured day/night classification.

## Disposition

EXECUTED-COMPLETE for development. See [results and review](results.md)
and [replay](../../../research/ghcn-rs/README.md#solar-development-experiment).
Retain S2 for a future independent test at previously unused USCRN sites.
Keep sites without solar observations on a separate forcing track.
