# B3.8 · Regional precipitation and the promoted explorer

**The new stations put about the same annual precipitation as B3.2 on
13 fewer wet days.** The largest change from the original 2027 reference
is in the Northwest and West. These comparisons describe stations with
enough data to estimate every month. They are station averages, each
with one vote, and can differ from area averages.

| Annual measure | 2015 | PRISM | gridMET | Daymet | B3.1 | B3.2 | B3.8 |
|---|---:|---:|---:|---:|---:|---:|---:|
| Precipitation (mm) | 841.7 | 897.4 | 894.3 | 931.9 | 914.2 | 896.5 | 896.7 |
| Wet days | 97.3 | 110.9 | 133.6 | 98.5 | 107.5 | 116.6 | 103.9 |
| Mean daily high (°C) | 18.1 | 18.0 | 18.2 | 18.2 | 18.1 | 18.1 | 18.1 |
| Mean daily low (°C) | 5.0 | 5.3 | 5.3 | 5.3 | 5.3 | 5.3 | 5.3 |

B3.8 is 54.9 mm above the 2015 collection across 2,416 common sites.
The two collections differ in methods and time coverage. This difference
does not establish a trend. Complete-year selection underrepresents
some dry sites, particularly in California and Nevada. Only 30 West
sites support all twelve months. The earlier 2,617-site Daymet study
requires daily depths and does not require all five precipitation
parameters to pass every month.

| Region | Sites | 2015 mm | B3.8 mm |
|---|---:|---:|---:|
| Northeast | 176 | 1,096.2 | 1,153.3 |
| Northern Rockies and Plains | 350 | 459.2 | 495.4 |
| Northwest | 204 | 775.5 | 831.1 |
| Ohio Valley | 341 | 1,090.9 | 1,164.3 |
| South | 453 | 928.8 | 989.6 |
| Southeast | 297 | 1,254.8 | 1,329.2 |
| Southwest | 244 | 362.1 | 371.6 |
| Upper Midwest | 321 | 802.6 | 865.6 |
| West | 30 | 345.2 | 394.5 |

## What to watch

The nine regions all show higher annual precipitation than the 2015
collection. At the 93 complete withheld locations the PRISM average
is 849.8 mm, near gridMET at 848.1 mm, versus 887.5 mm from Daymet.
One regional comparison warrants caution. Across 11 Southwest locations
PRISM gives 272.5 mm versus 274.5 mm historically, gridMET 276.5 mm
and Daymet 325.2 mm. The sign reversal is small relative to the
Daymet difference. The website marks opposing directions against
2015 for review, without changing weights. No withheld gauge readings
enter these summaries. Input overlap limits claims of accuracy.
The West's one withheld site has no regional mean displayed.

[Regional data](normals.json) follow the [nine-region map](https://www.epa.gov/system/files/documents/2023-12/epa-454_r-23-007.pdf#page=31).
Index zero is annual, followed by January through December. Within each
period the arrays give precipitation in mm, wet days, high and low in
°C, in the listed source order. Each location uses the same grid masks
within each variable group. The 1991–2020 window includes 29 complete
instances in November and December on the main precipitation comparison
and 30 otherwise. The station estimates use printed parameters, stationary
wet fraction within month and mean Gregorian month lengths. The totals
are analytical. No storm generation or month-to-month carryover is
assumed. The earlier B3.8 test used a different sample and annual
recurrence. The [station summary](station_normals.json) contains twelve
monthly rows per resolved key with the same four measures, null for
historical fields.

## Snapshot

The [recipe](science.json) uses the operator-approved B3.8 estimator,
trained once on 42 development blocks for the positive threshold.
Multipliers on wet and dry antecedent odds were 0.909695 and 1.028861.
The local fit discrepancy uses predictions excluding the corresponding
block. The updated split check keeps those full-fit factors fixed.
Non-rain fields and the fixed agreement scale are unchanged.

All 2,765 keys have [grade records](revision.csv). The [archive](releases.json)
has 2,673 station files and corresponding documents. The 92 unresolved
records remain visible. Of 32,076 resolved station-months, 30,758
received estimates and 1,318 retained the historical rain tuple. The
three-grid requirement returned 656 additional months at 55 sites to
history, including 51 stations with only Daymet for precipitation.
The largest difference between target monthly depth and a rounded
file's implied depth was 0.076 mm. Compared to B3.1, 47 stations moved
toward A and 63 toward F, 2,562 kept the same A–F grade and 93 retained
E or U. Agreement is a screening measure. See [changes](comparison.json),
[project replay](project.json) and [reproduction](replay.md).
