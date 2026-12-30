# What the reporting clock changes

[Matched WEPPCLIFF benchmark](results.md) · [Protocol and replay](package.md)

Using reported observation times extended daily controls to 268 stations. Forcing the extra daily totals improved depth estimates on longer gaps, but put too much rain in short gaps. **Weighting the correction by the fraction of hours missing is the candidate to validate next.** These are development results.

## Coverage

Of 1,496 stations with 20–<90% hourly coverage in their selected five-year records, 1,061 had at least one screened daily report. We matched all 1,564,473 reports to [NOAA station files](https://www.ncei.noaa.gov/pub/data/ghcn/daily/readme-by_station.txt) by station, date, amount and flags. NOAA supplies the observation time from station history. We used the [local reporting time](https://www.ncei.noaa.gov/pub/data/cdo/documentation/GHCND_documentation.pdf#page=3) as a proposed 24-hour cutoff. A 7 a.m. report covers the preceding day from 7 a.m. through the hour ending at 7 a.m. on the report date. Actual reading times and daylight saving transitions can differ.

- The [metadata](artifacts/metadata.csv) included 1,331,697 whole-hour non-midnight reports, 51,182 midnight reports, 103,119 fractional-hour reports and 78,475 blank times.
- D5 retained all 64 stations with aligned local calendar-day controls. Of the remaining stations, 880 had whole-hour candidates. Requiring 30 informative comparisons on visible data, at least 80% agreement and lower absolute error than midnight added 264 USC and four USW stations. Raising agreement to 95% left only nine additional stations.
- The [extra controls](artifacts/uptake.csv) applied in 141,221 windows. Another 16,932 totals were below rain already observed and were rejected. No accepted schedules overlapped. The extension reached 347,865 hidden measurements and 2,270,156 natural gaps counted in hours. Alongside D5 that raises coverage of hidden measurements from 3.75% to 17.31% and of natural missing hours from 0.78% to 8.54%. Natural gaps have no truth and contribute no score.

## Depth and timing

These [scores](artifacts/blocks.csv) cover all 38,622 complete partial outages at the 268 additional sites, including outages where the control could not apply. Daily peak errors use 53,434 fully observed local days touched by these outages. The gap amount is the sum over the withheld hours only. Bias is the percentage error in their pooled rainfall volume.

| Treatment of additional reports | Gap MAE (mm) | Volume bias | Hourly MAE (mm/h) | Daily peak MAE (mm/h) |
|---|---:|---:|---:|---:|
| D5, no extra reports | 0.635 | −3.07% | 0.1216 | 0.1863 |
| S5, fitted clock | 0.393 | +22.15% | 0.1261 | 0.1598 |
| O5, reported clock | 0.396 | +22.24% | 0.1266 | 0.1593 |
| O6, reported clock with 95% agreement | 0.632 | −2.86% | 0.1216 | 0.1858 |
| O7, reported clock with proportional weight | 0.509 | +3.08% | 0.1188 | 0.1637 |

O5 and S5 give similar results on these same sites. The [paired difference](artifacts/paired.csv) in mean station depth MAE was −0.0007 mm (95% interval −0.0166 to +0.0137). O5 improved on D5 at 227 of 268 sites but increased hourly MAE at 155. Even at the nine stricter sites, O6 had +7.8% volume bias. That subset is too small for a general conclusion.

## Why the length of the gap matters

O5 subtracts retained rain from the daily total. If a window is missing just one hour, the entire positive discrepancy goes into that hour. Negative discrepancies cannot reduce observed rain. This asymmetry can create extra rain when the daily total differs from the hourly sum for any reason, including observation timing, instrumentation or rounding. The comparison cannot separate those causes.

After seeing the short-gap errors, we tested O7. It adds a fraction of the O5 adjustment to D5. The fraction is the actual number of missing hours in that reporting window divided by 24, including natural gaps. It preserves observed rain and fully enforces the additional daily total only for a wholly missing window. All original D5 controls remain unchanged.

These are complete gaps with **at least one** newly constrained hour. A calendar-day outage can cross two reporting windows. Its scheduled duration can differ from the number of missing hours in either window.

| Hours hidden | Gaps | D5 depth MAE | O5 depth MAE | O7 depth MAE | O5 volume bias | O7 volume bias |
|---:|---:|---:|---:|---:|---:|---:|
| 1 | 4,951 | 0.124 | 0.318 | 0.135 | +176.7% | −9.2% |
| 6 | 10,775 | 0.608 | 0.306 | 0.508 | +23.3% | −4.1% |
| 12 | 12,069 | 0.999 | 0.426 | 0.684 | +14.4% | +0.7% |
| 24 | 6,563 | 1.734 | 0.614 | 0.952 | +8.5% | +3.2% |

For the one-hour gaps, [209 of 268 stations](artifacts/stations.csv) had positive O5 bias. The [ten largest overestimates](artifacts/excess.csv) accounted for 347 of 1,169 mm of net excess. Removing them still leaves 1,467 mm estimated against 645 mm measured. Originally dry hours received 902 mm overall. Rare extremes dominate the increase in squared error, but the excess volume is widespread.

## What the softer correction costs

O7 lowered partial-gap depth MAE at 252 of the 268 stations. The average station improvement was 0.125 mm (95% interval 0.110–0.141 from 2,000 station resamples within network). Nearby stations can share storms. O7 still lost to D5 on one-hour depth error and gave up some of O5's accuracy on longer outages.

Of 30,711 dry partial gaps, [4,560 received at least 0.1 mm](artifacts/occurrence.csv) with O7 versus 3,783 with D5. At 1 mm the counts were 989 versus 1,011. The extra small estimates matter for wet-day statistics. Before using O7 for normals, check wet-day frequency and storm separation on fresh records.

Across all 1,496 stations, O7 had +0.026% bias on complete partial outages. That near balance conceals a separate problem. Across **all** 2,565,562 known hidden hours, its [volume bias](artifacts/hourly.csv) was −18.15%. At the 268 additional stations the 9,659 known hours inside incomplete blocks alone held 19,428 mm of rain and O7 recovered only 6,387 mm. Their observed mean is unusually high. The missing hours in those blocks could have a different rain distribution. Keep these denominators separate when assessing station quality.
