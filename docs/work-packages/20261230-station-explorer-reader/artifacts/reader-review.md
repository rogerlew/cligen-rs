# What a first-time reader needs to know

A fresh agent (fresh_reader) reviewed the combined explorer at `3801ac1b` without the development conversation. It followed the directory and station views on desktop and mobile, sampled seven station records and checked the vocabulary and missing comparisons across 854 profiles. This table groups its findings by the question a reader needs to answer. The fixes are in `3dd0bc54`.

| Reader question | Terms and distinctions | Where the site answers it |
| --- | --- | --- |
| Which number describes the finished record? | Assembled, Observed baseline, Unfilled %, raw, adjusted, filled, missing, zero, dash | The station matrix labels the selected value. The Guide works through the two samples and the hourly denominator at Porter Canyon. |
| Can a station have daily observations and no hourly observations? | Daily controls, accepted totals, control grades, hourly support, absent sensors, externally supplied series | The Guide uses Annie Springs to separate a known daily amount from reconstructed timing. Methods explains how each network uses controls. |
| Which reports count? | Whole years, partial years, station dates, UTC offset, interval start, hours, days, transitions, sample size | The Guide separates the summary from monthly evidence, using Aberdeen to illustrate the year boundary. |
| How do I find a station again? | Network symbols, coordinate order, distance, Fit results, Unfilled hours filter, coincident markers, paging, All stations, browser Back | Guide, Find a station. |
| What do the identifiers mean? | NOAA, GHCN hourly, GHCNh, NRCS, SNOTEL, AWDB, agency station IDs, climate classes, archive versions | About introduces the networks. The Guide decodes the climate classes. Methods identifies the sources and versions. |
| How do I read the plots and statistics? | Chart axes, wind direction and compass sectors, outer ring, sample counts, mean, standard deviation, skew, wet-day conditions and probabilities, relative humidity, percentage points, dew point and MJ/m² | Guide, Years and charts and Measures. Methods describes monthly calculations and which samples qualify. |
| Was a short peak measured? | One-hour and 30-minute intensity, Fullhart multiplier, I7 fit months and percentiles | Methods explains the correction and why the diagnostic percentiles cannot bound a local event. The station view links to this explanation. |
| How were missing hours filled? | GHCN storm, temperature, humidity, wind and solar routes. SNOTEL P8/P7, S8, R5/R6, N2/N4/N7, L3/L5. PRISM, ERA5 and auxiliary sensor codes | Station codes link to the appropriate network and measure in Methods. A model directory lists both networks together. |
| How much should I trust this value? | Observed, linked, partial and unavailable evidence, held-out observations, pooled versus station results, mean absolute error, cohort overlap | The validation section explains what was tested and where evidence applies. Hourly coverage and validation results answer separate questions. |

## Second read

The same reviewer revisited the three pages in Chromium, checked mobile layout, followed the Porter Canyon comparison and checked Annie Springs daily controls. The remaining question concerned S4. Methods now identifies S4 as the earlier SNOTEL temperature model used for comparison and explains the daily versus hourly tradeoff using the [S8 validation results](../../20261229-snotel-s8-validation/package.md). The final browser checks ran after that edit.
