# What the visible part of a storm tells us about a precipitation gap

**Use the adjacent observations as predictors. Keep C2 out of production.** They improve the typical estimate, particularly for a one-hour gap. The analogue model still assigns too little water to storms. The simpler correction C3 preserves pooled depth much better but misses important variation between stations and durations. No production reconstruction, station eligibility, archive or grade changed.

## What was held out

We used the [698-station confirmation sample](../20261230-ghcn-rain-confirm/package.md). Each station has its highest-coverage five-year window within 1996–2025, bounded by its accepted rain record. This tests retrospective gap filling at established stations. The sample favors relatively complete records. It does not establish performance during actual equipment failures or across 1980–2025.

We chose C2 at 349 development stations, then evaluated the locked candidates on fresh dates at 349 different stations, 256 with USC identifiers and 93 with USW identifiers. The two groups refer to the station ID prefixes. Each site supplies its own visible history, including later dates. Previously masked dates stayed unavailable in validation. The forecast inputs were ERA5 and nearby gauges. No trusted daily total was available to the models. The [protocol](package.md) gives the masking rules and the [replay](../../../research/ghcn-rs/rain-partial/replay.sh) reproduces the tests.

## Gaps within a local day

We scored 101,895 complete gaps covering 643,195 hidden hours. We also evaluated 100,510 dates with all 24 original reports. Errors are pooled mean absolute errors. Bias compares total reconstructed and reported depth **only in the hidden hours**. A completed day's peak can be correct because the highest rate was already visible.

| Method | Hidden hour (mm/h) | Gap depth (mm) | Completed daily peak (mm/h) | Depth bias |
|---|---:|---:|---:|---:|
| F0 · raw ERA5 | 0.1302 | 0.6039 | 0.2082 | −5.6% |
| F4 · calibrated gauge and ERA5 blend | 0.1372 | 0.6054 | 0.2503 | −2.2% |
| C0 · analogues matched on weather estimates alone | 0.1305 | 0.5933 | 0.2101 | −7.7% |
| C1 · C0 plus reports bordering the gap | 0.1202 | 0.5422 | 0.1964 | −17.8% |
| C2 · C1 plus rain elsewhere on the day | 0.1195 | 0.5361 | 0.1918 | −19.7% |
| C3 · adjust ERA5 using errors at the two edges | 0.1279 | 0.5872 | 0.1994 | −0.3% |
| C4 · mean of C2 and ERA5 | 0.1223 | 0.5495 | 0.1947 | −12.7% |

[All pooled counts and errors](artifacts/validation-context.csv) · [Network and gap duration](artifacts/validation-errors.csv) · [Development](artifacts/dev-ratios.csv) · [Validation](artifacts/validation-ratios.csv)

C1 accounted for 89% of the drop in gap-depth error from C0 to C2. C2 improved the completed daily peak further in both networks. For USW stations the additional improvement over C1 in hourly and gap-depth error was inconclusive. The largest relative gains over ERA5 came at one hour, where C2 cut absolute error by 25% in USC and 32% in USW while underestimating depth by 39% and 50%. The selection score gives equal weight to networks, durations and measures. Its 18.5% improvement over ERA5 gives more weight to these short gaps than the pooled hourly comparison does.

C2 reduced gap-depth error relative to ERA5 at 198 of 256 USC stations and 74 of 93 USW stations. Giving stations equal weight, the mean reduction was 0.065 mm in USC (95% interval 0.052–0.078) and 0.082 mm in USW (0.058–0.105). The [paired intervals](artifacts/validation-paired.csv) resample stations within each network 2,000 times, retaining each site's whole set of errors. Shared storms and shared predictors can correlate sites. Intervals do not account for that dependence or multiple comparisons.

## Where the water went

Of 84,537 dry gaps, C2 predicted measurable rain in 14,259 versus 11,762 for ERA5. Of 17,358 wet gaps, it missed 3,651 versus 5,516. A wet gap has positive depth. Although C2 generated more false wet gaps, they carried less total water. When at least one neighboring hour reported rain, C2 underestimated depth by 23.5%. With two dry neighbors it underestimated by 13.1%.

| Highest reported rate in gap | Gaps | Reported depth (mm) | C2 depth (mm) | Difference (mm) |
|---|---:|---:|---:|---:|
| Dry | 84,537 | 0 | 9,453 | +9,453 |
| Above 0 through 1 mm/h | 11,148 | 8,384 | 11,333 | +2,949 |
| Above 1 through 10 mm/h | 5,609 | 38,518 | 27,038 | −11,480 |
| Above 10 mm/h | 601 | 18,584 | 4,765 | −13,819 |

These [sums across gaps and sites](artifacts/validation-balance.csv) diagnose bias. They have no areal interpretation. The intensity classes use withheld reports for diagnosis only. Averaging 24 similar storms can dilute a burst when the example storms peak at different hours. The loss of **total** depth also shows that timing alone cannot explain the result.

**Suspect observation.** At Indian Springs, Nevada (USW00023141), the original 2011 GHCNh file reports 678.2, 675.6 and 678.2 mm at 17:56, 18:56 and 19:56 UTC on May 11. All three have quality code 5, report type FM15 and source 343. Together they account for 2,032 mm in one 12-hour block. All seven models estimated zero. We retained the block in the planned scores. Its date lacked 24 reports so it never contributed to the daily peak score.

In a [sensitivity check excluding just this block](artifacts/validation-sensitivity.csv), C2 bias was −17.1%, F0 −2.6%, F4 +1.0% and C3 +2.9%. C3 shifted from −3.7% to +16.0% in USW. Across the remaining 600 heavy gaps the mean reported maximum was 17.61 mm/h. C2 estimated 2.10, F0 2.87, C3 3.58 and F4 5.69 mm/h. Selecting cases by observed intensity accentuates underprediction. This comparison cannot establish the unconditional frequency of extremes.

## Midnight gaps

The primary schedule placed one gap in each nonoverlapping pair of dates selected for testing. After masking, 321 stations retained a total of 2,611 pairs of complete consecutive local dates. Across all 349 stations the median was six pairs and the maximum was 22, below the required 24 for every one of the 72,652 intended midnight gaps. C0–C2 therefore returned ERA5 for all of them. The [primary results](artifacts/validation-support.csv) measure fallback behavior there.

As a separate diagnostic, we left the within-day targets visible and scored the same 67,535 complete midnight gaps over 607,374 hidden hours and 133,036 complete dates. All stations then had sufficient two-day examples. C2 reduced gap-depth error from 0.7811 to 0.7159 mm and daily peak error from 0.1636 to 0.1554 mm/h. Depth bias worsened from −9.8% to −18.9%. The supplement reuses the same events and adds no independent cases. See [paired changes](artifacts/midnight-paired.csv) and [pooled results](artifacts/midnight-context.csv).

## Next test

Keep a valid station daily total as the first constraint when one exists. For unconstrained gaps, test a simple boundary correction like C3 on a locally calibrated depth estimate. Estimate the correction from visible pseudo-gaps, separating one-hour from longer gaps. Compare against unchanged F0, F4 and C3 on untouched records. Check bias by duration and network, false wet gaps and hidden maxima alongside typical error. Investigate the Indian Springs reports upstream before treating them as verified storm observations.
