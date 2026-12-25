# What changed when we moved the window?

**Temperatures rose in all nine regions. The precipitation differences
vary by region.** B3.8 estimates 898.3 mm per year on 104.4 wet days
for the updated window. The same stations averaged 900.7 mm on 104.1
days in the earlier window. The Northeast gained 18.7 mm, including
almost two more wet days per year. The largest decline was in the South.

## Annual B3.8 station averages

The last four columns show 1996–2025 minus 1991–2020. Differences use
the [paired values](windows.json) before display rounding.

| Region | Sites | Earlier mm | Updated mm | Δ mm | Δ wet days | Δ high °C | Δ low °C |
|---|---:|---:|---:|---:|---:|---:|---:|
| All regions | 2397 | 900.7 | 898.3 | -2.40 | +0.30 | +0.19 | +0.17 |
| Northwest | 196 | 849.3 | 848.8 | -0.46 | +0.90 | +0.09 | +0.14 |
| West | 28 | 369.3 | 370.5 | +1.18 | -0.15 | +0.15 | +0.17 |
| Southwest | 235 | 373.8 | 367.8 | -6.02 | -0.58 | +0.17 | +0.19 |
| Northern Rockies and Plains | 350 | 495.4 | 490.3 | -5.12 | +0.09 | +0.21 | +0.15 |
| South | 453 | 989.6 | 978.6 | -11.03 | -0.38 | +0.24 | +0.15 |
| Upper Midwest | 321 | 865.6 | 858.0 | -7.56 | +0.14 | +0.26 | +0.19 |
| Ohio Valley | 341 | 1164.3 | 1171.5 | +7.20 | +0.76 | +0.19 | +0.16 |
| Southeast | 297 | 1329.2 | 1326.4 | -2.74 | +0.61 | +0.12 | +0.14 |
| Northeast | 176 | 1153.3 | 1172.0 | +18.70 | +1.96 | +0.16 | +0.27 |

The periods share 25 years. Each station has equal weight. Coverage favors
sites with sufficient wet days and consecutive pairs in all months. The
West has only 28 sites. The earlier comparison used 2,416 stations,
yielding 896.7 mm. Of those, 19 no longer qualify. Twelve others qualify
only for the updated window. Comparing the two full samples directly
would mix a change of station membership into the climate difference.
Historical 2015 inputs have varying observation periods. These results
alone cannot establish a trend or explain the earlier precipitation bias.

## Where the grids disagree

PRISM, gridMET and Daymet give annual precipitation differences of
−2.1, −3.3 and −5.6 mm at the matched sites. At the 11 withheld
Southeast locations, PRISM gives +1.7 mm while gridMET and Daymet
give −3.2 and −5.8 mm. Treat the sign of the small B3.8 difference
there (+0.5 mm) cautiously. Across the 92 matched withheld locations
all three grids show decreases. No reserved observations were used.

At the full matched sample, gridMET shows 7.7 fewer wet days while PRISM
and Daymet show 0.7 and 0.5 more. Interpret small differences in days
above zero carefully. These grids share inputs and B3.8 combines them.
The average of printed B3.8 monthly totals differs slightly from the
3:1 depth calculation. The largest absolute rounding difference across
estimated months was 0.066 mm.

## What the window covers

Each estimate uses 26–30 complete instances of the calendar month
after field-specific screening. GridMET cutoffs remove November and
December 2020 and 2022 from shared precipitation and temperature
calculations. We also removed both extrema on 33 added gridMET
station-days with inverted temperatures. Daymet keeps leap days and
omits December 31 in leap years. All 15 sites on tile 11392 used
29 years for each solar month after the 2025 service error.

The B3.8 fit stays fixed to the 1991–2020 development data. We recomputed
the split, terrain and grid discrepancy measures for the new window.
There are no local fit errors for this window. A grade change can reflect
different diagnostic availability. No independent validation or
uncertainty calibration follows.
