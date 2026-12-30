# Daily concentration on held-out development years

**Carry the local depth-conditioned median forward.** It was more
accurate and less sensitive to the strongest year than MX.5P in this
short-record test. Keep the upper tail open. These results concern
daily α₀.₅ given rainfall depth, before shaping a synthetic storm.

## What the gauges show

The [inventory](artifacts/inventory.csv) has 172,044 station-days and
47,652,638 valid five-minute depths. Among 164,082 complete days,
110,097 were dry and 34,296 passed the warm wet screen. The remainder
had cold-risk (19,036) or missing (653) temperatures in wet hours.
There were 4,582 complete calendar months and 125 complete station-years.
The embargo precludes complete 2022 records. No missing depths were
filled. Removing the year-edge dates left 34,056 targets.

[Observed daily fractions](artifacts/daily.csv) decline from a median of
1.000 below 1 mm to 0.512 at 1–5 mm, 0.304 at 10–25 mm and 0.205 at
50 mm or above. In a [post-fit within-station check](artifacts/within_site.csv),
84 of 87 sites with at least 20 observations in each of the 1–5 and
10–25 mm groups had a lower median in the deeper group. The median
paired change was −0.188. This controls for site composition, with
seasonal differences still possible.

## Matched comparison

All four models scored the same 32,143 dates at 118 sites (94.4% of
targets). Only the direct models could score the other 1,913 dates at
31 sites. [All metrics](artifacts/metrics.csv) use equal day weights
except for the aggregate energy diagnostic. I₃₀ is twice the 30-minute
depth, in mm/h. Errors are mean absolute deviations of measurements
from forecast medians.

| Method | α error | I₃₀ error | I₃₀ error ≥25 mm | I₃₀ error ≥50 mm | Energy-weighted bias |
|---|---:|---:|---:|---:|---:|
| MX.5P | 0.2522 | 3.81 | 17.99 | 27.14 | +39.86% |
| Three-month network pool | 0.2611 | 4.46 | 22.69 | 40.70 | +66.15% |
| Network by depth | 0.1793 | 3.20 | 13.33 | 18.20 | −5.71% |
| Local by depth | 0.1604 | 2.78 | 11.82 | 16.82 | −5.17% |

Local reduced α error by 36.4% and I₃₀ error by 27.2% relative to MX.
It improved I₃₀ error in all four test years and at [112 of 118 sites](artifacts/stations.csv).
On the 3,000 days ≥25 mm the improvement was 34.3%, with 89 of 105
sites improving. Local assigned 21.42% probability on average to all
rain falling within 30 minutes. The observed frequency was 21.61%.

In the [omission test](artifacts/sensitivity.csv), 29,487 matched
days retained support after removing the strongest training year.
The mean absolute movement of the I₃₀ median was 1.030 mm/h for MX,
0.346 for Local and 0.157 for network Depth. On 2,742 heavy days
these became 4.655, 1.353 and 0.817. Local trades some stability for
higher accuracy. Removing a year also changes the wet-day statistics,
seasonal pool and sample size. This measures overall sensitivity.

## Where the models still miss

MX had lower α quantile loss for heavy days at both P90 (0.03848
versus 0.04105) and P99 (0.00565 versus 0.00626). An [exceedance check](artifacts/exceedances.csv)
after scoring shows that the frequency of misses alone would give
a different impression. For ≥25 mm, measurements exceeded Local P90
on 260 of 3,000 days (8.67%) and MX P90 on 156 (5.20%). At P99 the
counts were 40 and 52. Quantile loss also measures how far the
forecast missed. Avoid choosing the tail from exceedance counts alone.

With only three training years, 497 of 4,089 scored MX station-month-year
fits produced a converted `wi` above one. This is a sampler parameter.
It does not imply that generated fractions exceeded one. The repeated
sampler calls across full and reduced fits hit [retry limits](artifacts/warnings.txt)
58,308 times for gamma and 125 times for uniform proposals. These are
draw diagnostics, not numbers of failed days. We retained the return
values. A post-fit check on the 28,693 dates with `wi ≤ 1` also favors
Local (2.71 versus 3.66 mm/h). This restriction does not guarantee
zero retries. Short training windows disadvantage monthly maxima.
Longer histories could narrow the difference.

The energy comparison holds measured energy fixed and uses the
**mean** of each fitted intensity distribution. Using the median
instead would penalize a skewed but well-calibrated distribution.
Local's aggregate bias ranges from −0.05% to −12.14% across test years.
The input energy, wet-day frequency and depths are observed. This test
cannot establish annual erosivity or runoff under free generation.

## Next experiment

Compare continuous log-depth curves with these empirical bands. Keep
local pooling for the median and test stronger pooling for dispersion
and upper quantiles. Retain explicit probability at one. Test transfer
from hourly inputs separately. Before activation, use fresh stations
and longer records, then measure realized I₃₀, duration, energy and
erosivity in complete storm simulations. Keep the current station
contract and faithful generator in service during those experiments.
