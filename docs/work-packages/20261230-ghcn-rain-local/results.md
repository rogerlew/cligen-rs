# Local calibration improves C3 at individual stations

**Carry C5 forward for partial-day gaps without a trusted daily total.** It reduced the average station water imbalance by 13.9% relative to C3. It also improved the typical gap estimate, although by much less. Two limitations matter for climate reconstruction. C5 underestimated rain across midnight, particularly at USW stations, and did little to recover heavy bursts. No production settings, station grades or archives changed.

## How the calibration works

C3 starts with ERA5 rainfall. At each edge of a gap it computes how much rain the station measured above or below ERA5. It carries that difference into the gap, cutting its contribution in half with each hour of distance. Negative estimates become zero.

C5 adds one multiplier for each station and gap length. It simulates gaps in the visible history and compares the total the station actually measured with the total C3 would have supplied. It uses that ratio, shrunk toward one and bounded between 0.5 and 2, to scale only the missing hours. C5 preserves C3's hourly pattern and its wet or dry decisions. C6 also estimates how much of the edge correction to use. L0 tests calibration of ERA5 alone. The [protocol](package.md) defines the estimators and support requirements.

We held out fresh dates at 349 stations from the [earlier development group](../20261230-ghcn-rain-partial/results.md). These sites had contributed visible data to earlier studies. The test used their high-coverage five-year windows inside 1996–2025. The sample excludes the previous validation roster, including Indian Springs, by design. All 1,047 [station and duration fits](artifacts/fits.csv) had enough visible history. We therefore have no field evidence here for stations below the calibration minimum.

## Primary result

For each station, sum the differences between estimated and reported gap depths, take the absolute value, then divide by the number of hidden hours. This measures the net water error per missing hour. Average over stations so wet and dry sites get equal weight. Individual gaps can offset one another within a station. Report gap-level absolute error separately.

| Station ID prefix | Stations | C3 (mm/h) | C5 (mm/h) | Improved sites | Mean reduction, 95% interval (mm/h) |
|---|---:|---:|---:|---:|---:|
| USC | 256 | 0.02410 | 0.02141 | 139 | 0.00269 (0.00081–0.00474) |
| USW | 93 | 0.02200 | 0.01714 | 59 | 0.00486 (0.00196–0.00801) |
| Combined | 349 | 0.02354 | 0.02027 | 198 | 0.00327 (0.00170–0.00498) |

The [paired intervals](artifacts/paired.csv) use 2,000 draws with replacement within station groups. The combined draw keeps 256 USC and 93 USW stations. Shared storms and predictors can correlate sites, so the intervals may be narrow. These are unadjusted comparisons. [Station results](artifacts/stations.csv) show that C5's average imbalance was also lower than L0's. Its advantage over F4 or C6 on this particular metric was inconclusive.

## What changed during outages

The [pooled results](artifacts/summary.csv) cover 85,362 complete gaps, 630,381 hidden hours and 117,766 complete local dates. Hourly and daily peak errors are mean absolute errors in mm/h. Gap depth error is in mm. Bias compares total reconstructed and reported precipitation in the gaps alone.

| Method | Hourly error | Gap depth error | Daily peak error | Bias |
|---|---:|---:|---:|---:|
| F0 · raw ERA5 | 0.1304 | 0.7026 | 0.1952 | −6.19% |
| F4 · calibrated station and ERA5 blend | 0.1378 | 0.6991 | 0.2279 | −4.17% |
| L0 · locally scaled ERA5 | 0.1312 | 0.7024 | 0.1961 | −4.81% |
| C3 · boundary correction | 0.1301 | 0.6959 | 0.1905 | +0.19% |
| **C5 · locally scaled C3** | **0.1285** | **0.6827** | **0.1890** | **−2.48%** |
| C6 · fitted edge strength and scale | 0.1284 | 0.6805 | 0.1915 | −3.33% |

C5 reduced gap-depth error at 228 stations and in all [ten combinations of network, duration and midnight status](artifacts/errors.csv). It retained C3's 10,106 false wet gaps and 4,397 missed wet gaps. C6 gained 0.0022 mm on pooled gap error over C5, added 639 false wet gaps and increased daily peak error. That gives little reason to fit the extra parameter.

### Why total bias worsened

In C3 the excess rain within days largely offset a deficit across midnight. C5 removed most of the excess and deepened the deficit. The two [sets of gaps](artifacts/context.csv) are different events. Their comparison alone cannot establish a clock or reporting error.

| Local timing | Gaps | C3 bias | C5 bias |
|---|---:|---:|---:|
| Within day | 51,264 | +3.39% | +0.27% |
| Across midnight | 34,098 | −3.29% | −5.46% |

The largest concern was the 8,210 USW midnight gaps. Bias moved from −4.20% to −12.93%, even as mean station imbalance fell from 0.03069 to 0.02700 mm/h. In an exploratory [leave-one-station-out calculation](artifacts/omissions.csv), C5 bias ranged from −14.50% to −10.79%. No single station explains it. Across both groups, gaps with two dry borders accounted for about 1,262 of the 1,717 mm aggregate midnight shortfall. These sums describe the sample and have no areal interpretation.

### Heavy bursts

For the 730 gaps with a reported maximum over 10 mm/h the mean maximum was 17.87 mm/h. C3 estimated 3.83, C5 3.84 and F4 6.02 mm/h. Mean absolute error on those hidden maxima increased slightly from 14.226 to 14.243 mm/h with C5. Observed intensity defines this [diagnostic subset](artifacts/balance.csv) only. A daily peak outside the gap can be preserved perfectly while the reconstruction misses a burst inside it.

## Next test

Preserve a reliable station daily control wherever available. For unconstrained outages, test whether a local correction fitted to the same time of day reduces the midnight deficit. Use the same durations and compare against C3 and C5 on separate dates. Check the day and night rainfall totals independently before adopting a new rule. Keep evaluation of intense bursts separate.
