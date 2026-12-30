# Fallback performance at new stations

**Use the gauge-assisted calibration (F4) as the leading candidate for whole-month outages.** Calibrated ERA5 alone (F6) is a useful option without gauges. For partial days, keep raw ERA5 in the comparison. Both calibrations lost accuracy on the reconstructed daily maximum during short outages.

This is a test of the fallback when no daily totals are supplied. It does not test or replace the separate daily constraint. F4 and F6 fit wet-day frequency, rainfall volume and within-day concentration from complete visible days at the target. F4 starts from a blend of hourly ERA5 and nearby gauges. F6 starts from hourly ERA5. F0 is raw ERA5 and F1 is the existing storm draw. The [previous experiment](../20261230-ghcn-rain-fallback/package.md) defines the frozen procedures.

## Whole-month outages

We withheld 7,083,792 known hours across 698 new stations. All four models produced estimates at every station. Originally complete months were available in the whole-month arm at 511 of 512 USC stations and 129 of 186 USW stations. Every method scored the same 6,053 months. USC and USW refer to NOAA station ID prefixes. They distinguish samples with different reporting histories. They do not identify a single instrument or certify the gauge.

| Group | Method | Monthly depth, mm | Wet days | Highest hourly rate, mm/h |
|---|---|---:|---:|---:|
| USC · 5,082 months | F0 | 23.31 | 3.46 | 6.49 |
| | F1 | 29.39 | 4.83 | 7.98 |
| | F4 | 20.31 | 2.85 | 5.13 |
| | F6 | 21.99 | 2.82 | 5.36 |
| USW · 971 months | F0 | 16.14 | 3.57 | 4.31 |
| | F1 | 20.65 | 3.34 | 7.30 |
| | F4 | 13.63 | 1.91 | 3.81 |
| | F6 | 14.86 | 1.95 | 3.77 |

These [mean absolute errors](artifacts/months.csv) weight each month equally. F6 beat both baselines on all three measures in both groups. F4 also beat both and had the lowest combined score in each group. The combined score sums the three errors divided by their respective F0 errors. F0 scores 3 by definition.

### What changed the recommendation

F6 was simpler and had a slight edge on a second period at the earlier stations. At these new sites, gauges contributed a repeatable improvement in depth. Giving each station equal weight, F4 reduced mean absolute depth error relative to F6 by 1.71 mm in USC (95% interval 1.19–2.22) and 1.82 mm in USW (0.80–2.95). F4 improved depth at 316 of 511 USC sites and 80 of 129 USW sites. Wet-day differences between F4 and F6 were inconclusive in both groups. Peak error favored F4 at USC sites and was inconclusive at USW sites.

The [paired intervals](artifacts/stations.csv) resample stations 2,000 times within each group. The error change is candidate minus reference. Negative means lower error. Each resampled station keeps all its observed months. The intervals describe variability between sampled stations and do not account for residual spatial correlation, shared storms or shared donors. There was no adjustment for multiple comparisons.

## Short outages

For the 1-, 6- and 12-hour masks the model retained the visible part of each day. The table compares absolute error in the completed day's maximum hourly rate in mm/h. Each cell gives F0 followed by F4. Scoring requires 24 original hours.

| Group | 1 hour | 6 hours | 12 hours |
|---|---:|---:|---:|
| USC | 0.045 / 0.055 | 0.225 / 0.274 | 0.450 / 0.523 |
| USW | 0.031 / 0.033 | 0.177 / 0.198 | 0.343 / 0.389 |

Raw ERA5 had lower error for that measure than either calibrated model in all six comparisons. The [hidden-hour and completed-day results](artifacts/outages.csv) are more mixed for depth. For example, F4 reduced 12-hour outage daily depth error from 0.847 to 0.816 mm in USW. A preserved observed peak can make the completed day's peak error zero even if the reconstructed hours are wrong. The hourly score counts only actually withheld answers.

Short blocks stay within local dates. They do not test outages across midnight. The calibration estimates a full-day pattern and uses only its missing slots. It does not condition the pattern on rainfall already observed earlier that day. Test that conditioning separately before combining short- and long-gap policies.

## Heavy storms and limits

In [months with an observed maximum above 10 mm/h](artifacts/peaks.csv), F4 underestimated the maximum by 7.80 mm/h on average in USC and by 8.33 mm/h in USW. F6 underestimated it by about 7.29 mm/h in both groups. The existing storm draw had smaller signed bias but larger absolute errors. Below or at 10 mm/h, raw ERA5 had the lowest absolute peak error in both groups. The peak split uses hidden outcomes for diagnosis only. It cannot choose a method in operation.

This evaluates calibration at new stations with historical hourly reports. Selecting the best-covered five-year window favors periods with enough data to train and score. It is not evidence for stations with no local history. ERA5 may share upstream observations with station reports. Even with a distinct grid cell and a 10 km buffer from the earlier roster, stations can share regional weather.
