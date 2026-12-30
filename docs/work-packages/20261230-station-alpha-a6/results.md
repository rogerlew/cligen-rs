# How much does hourly history recover?

**Advance Bounds for directly observed hourly rain.** It recovered 91%
of the improvement in mean absolute error obtained by adding local
five-minute history to a regional fit. Use the regional curve where
usable local records run out. Keep the coarse cumulative-gauge treatment
as a separate experimental path. The [next study](validation.md) is
paused before validation and its HTML report.

## Development results

Each column is mean absolute error of the conditional median 30-minute
rate in mm/h at measured daily depth. Each station-day counts once.
The same 118 USCRN stations and 34,056 development dates were used in
all rows. Depth thresholds overlap.

| Station history | All | ≥25 mm | ≥50 mm | >100 mm |
|---|---:|---:|---:|---:|
| Days | 34,056 | 3,184 | 751 | 96 |
| Regional donors only | 2.783 | 11.553 | 16.043 | 18.554 |
| Measured local five-minute peaks | 2.522 | 10.249 | 13.918 | 13.847 |
| **Hourly bounds transfer** | **2.545** | **10.364** | **14.227** | **15.324** |
| Hourly pulse transfer | 2.548 | 10.373 | 14.227 | 15.175 |
| Uniform within each hour | 3.030 | 11.792 | 15.965 | 16.308 |
| Pulses after smoothing hourly totals | 3.073 | 11.897 | 15.983 | 16.476 |
| Bounds with 80% of days | 2.560 | 10.445 | 14.400 | 15.831 |
| Bounds with 20% of days | 2.666 | 11.056 | 15.327 | 17.421 |
| Coarse increments treated as hourly rain | 2.893 | 10.481 | 14.139 | 13.956 |
| Coarse gauge matched to coarse donors | 2.620 | 10.460 | 14.352 | 15.825 |
| Same gauge fit, at most 34 days | 2.754 | 11.401 | 15.838 | 18.641 |

See the [full metrics](artifacts/metrics.csv), [station results](artifacts/stations.csv)
and [paired differences](artifacts/wins.csv). This comparison uses
training histories ending in 2018, five geographic groups and a separate
spread fit in each group. [A5](../20261230-station-alpha-a5/report.html)
used different years, gauges and information. Its MX.5P scores cannot be
subtracted from these results.

## Why the hourly record helps

Let M be the wettest clock-hour depth and B the largest sum of adjacent
clock hours within one day. The wettest half hour H must contain at
least M/2 because the two halves of the wettest hour total M. A rolling
window can cross one hour boundary, so H cannot exceed B. Uniform rain
attains the lower limit. Concentrating both adjacent amounts on either
side of their common boundary attains the upper limit.

For each historical wet day, find 32 similar days at other gauges.
For each donor transfer its measured position (H − M/2)/(B − M/2)
to the local interval. Pool those fractions, giving each historical
day the same total weight before depth and season weighting. The
station curve thereby learns a distribution of possible peak rates.
A future wet day needs only the station, month and depth.

Bounds and Pulses gave nearly indistinguishable results. Bounds only
needs donor summaries, while Pulses requires within-hour shapes.
The latter remains relevant to event replay. Compared with Region,
Bounds reduced mean absolute error at 97 of 118 stations and mean
nine-quantile loss at 94. One gauge, US23583, lacked warm wet training
days and used the regional fit on all 216 targets. Both metrics improved in
every year and geographic group when pooled within that panel.

The overall difference from measured local training was 0.023 mm/h.
Above 100 mm it rose to 1.48 mm/h and the recovered share of the
regional-to-measured gain fell to 69%. Bounds had +12.8% fixed-energy
bias there, compared with −2.8% overall. The 96 deepest days came
from only 39 gauges. Preserve that panel in the next study.

## Which local observations to use

[GHCN](artifacts/ghcn.csv) has 1,749,572 days with all 24
precipitation hours accepted and unfilled among 2,156,383 complete warm wet days. Of 1,077 stations, 1,058
have at least one such day and 1,041 have at least 20. This definition
checks the updated precipitation fill mask, including recovered and revised reports.
The temperature screen uses assembled hourly air. Thinning to 80% of
development days raised error by 0.015 mm/h. Thinning to 20% still
beat the regional curve. Actual recording gaps can be selective.

Use direct days for the local fit. The three-hour smoothing stress
test preserved every daily amount, yet moved fixed-energy bias to
−27.7% and raised mean absolute error above Region. It isolates a
risk from lost timing. It does not measure the actual bias of any
GHCN or SNOTEL imputation engine.

[SNOTEL](artifacts/snotel.csv) has 345,906 complete warm wet days.
Only five had fully direct hourly rain in the assembled archive.
[Cumulative readings](artifacts/gauge.csv) offer more information.
251,241 dates had all 25 usable endpoint readings on the 2.54 mm grid.
Of those, 31,368 had nondecreasing readings outside the reset boundary.
31,366 also matched the assembled daily depth within 0.001 mm. These
are potential timing records, with a median of 34 per station. Only
51 stations had 20 such days with at least 25 mm. These controls and
gauge readings are related, so agreement does not establish accuracy.

Treating gauge increments as exact inflow hurt overall skill, even
though it performed well on deep days. Matching to similarly quantized
donors reduced that problem. With at most 34 such days, the improvement
over the regional curve was only 1.0% overall and reversed slightly
above 100 mm. The short sample was selected without regard to rainfall.
Real gauge availability depends on depth. Keep Gauge and a regional
control separate in validation. Do not assign the skill of the full
hourly fit to mountain stations.
