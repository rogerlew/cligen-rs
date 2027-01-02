# Should C5 depend on the local start hour?

**Keep C5 as the reference for unconstrained partial days.** Matching similar hours reduced the pooled midnight shortfall, but it also introduced a within-day shortfall. Across stations the improvement in water balance was negligible. The main test at USW stations could not distinguish an improvement from a regression.

## What changed

C5 uses one depth multiplier per station and duration. C7 estimates it from examples starting within two hours of the gap's local start time, giving more weight to closer hours. At 23:00 the five hours are 21:00 through 01:00 local standard time. C8 uses only 23:00 in this example. Both estimates shrink toward C5, and both preserve the existing rainfall timing. No candidate sees a station daily total.

The [protocol](package.md) reserved separate dates at 349 previously studied stations, 256 USC and 93 USW by station ID prefix. These dates could have contributed to earlier fits. All previous masks remained missing and all models were refit on the same remaining history. Of 91,421 scheduled gaps, C7 had enough local examples for 89,332 and C8 for 89,395. The rest used C5. [Coverage](artifacts/fits.csv) was lowest for one-hour gaps at USW stations.

## The main test

The preceding [C5 evaluation](../20261230-ghcn-rain-local/results.md) found a 12.93% shortfall for USW gaps crossing midnight. On 8,166 such gaps here, the deficit was only 1.11%. Both the events and the visible training history changed. Comparing C7 against the old 12.93% would overstate the benefit.

| Group | Gaps | C5 bias | C7 bias | C8 bias |
|---|---:|---:|---:|---:|
| USW across midnight | 8,166 | −1.11% | +0.44% | +0.42% |
| USW within day | 12,455 | +1.84% | −1.13% | −1.30% |
| USC across midnight | 25,886 | −5.38% | −2.58% | −2.43% |
| USC within day | 38,911 | −0.23% | −2.34% | −2.28% |

Bias is the percent difference between estimated and measured depth summed over the missing hours. C7 reduced absolute USW midnight bias by 0.67 percentage points. The [paired 95% interval](artifacts/bias.csv) for C7 minus C5 extended from −2.61 to +3.38 points. We resampled whole stations within each network 2,000 times, recalculating the pooled depth ratio for each draw. The intervals describe variation across stations. Shared storms and predictors may correlate sites.

The small USW midnight average hides two opposing errors. For six-hour gaps C7 reduced underestimation from 10.97% to 8.82%. For twelve-hour gaps it increased overestimation from 3.22% to 4.51%. [Removing one USW station at a time](artifacts/omissions.csv) let either model's overall midnight bias change sign. The evidence does not support a general midnight adjustment.

## What changed across the two timing groups

Across both groups, C7 increased estimated rain in crossing gaps by 828 mm and reduced estimated rain in within-day gaps by 771 mm. These are sums across distinct events and sites. The algorithm scales each gap independently. It imposes no transfer or mass constraint between dates.

| Timing | Gaps | C5 bias | C7 bias | C5 gap MAE | C7 gap MAE |
|---|---:|---:|---:|---:|---:|
| Across midnight | 34,052 | −4.69% | −2.09% | 0.769 mm | 0.775 mm |
| Within day | 51,366 | +0.09% | −2.15% | 0.594 mm | 0.587 mm |

The [timing groups](artifacts/context.csv) contain different storms. A gap that stays within a date can include nighttime hours. Midnight crossings alone cannot identify a physical time-of-day effect. The [start-hour table](artifacts/start-hour.csv) and [duration scores](artifacts/errors.csv) preserve the distinction.

## Other outcomes

Across 85,418 complete gaps and 630,433 hidden hours, C7 lowered pooled gap depth MAE from 0.6636 to 0.6622 mm. Average station water imbalance moved from 0.01943 to 0.01942 mm per hidden hour. Just 176 of 349 stations improved on imbalance. The [paired station intervals](artifacts/paired.csv) include zero for imbalance, hourly error, gap depth error and completed daily peak error.

C5, C7 and C8 all produced 9,935 false wet gaps and missed 4,266 wet gaps. For the 687 gaps with an observed maximum above 10 mm/h, the mean reported maximum was 18.08 mm/h. C5 estimated 4.22, C7 4.25 and C8 4.24 mm/h. Clock calibration does little for [heavy bursts](artifacts/summary.csv).

Retain the existing preference for a reliable station daily total. For gaps without that constraint, keep C5 ahead of either clock adjustment. The next useful check is how well daily controls and the fallback work together on records with less complete coverage. No model default, station grade or climate archive changed.
