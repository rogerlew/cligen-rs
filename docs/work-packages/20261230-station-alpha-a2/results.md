# A2 results · Regional pooling improves the daily median

**Carry Region forward as the development candidate.** It combines
local observations with a seasonal distribution from the 16 nearest
other gauges, backed by the rest of the network. The comparison covers
four held-out years in turn within the 2019–2022 USCRN development set.
It uses measured daily rainfall depths and five-minute reference peaks.

## Matched daily predictions

[Scores](artifacts/metrics.csv) are mean absolute errors of predicted
medians in fraction or mm/h. All rows use the same 32,143 warm wet
days, including 3,000 ≥25 mm and 709 ≥50 mm.

| Method | α error | I₃₀ error | I₃₀ error ≥25 mm | I₃₀ error ≥50 mm |
|---|---:|---:|---:|---:|
| MX.5P | 0.2522 | 3.814 | 17.99 | 27.14 |
| A1 Local bands | 0.1604 | 2.775 | 11.82 | 16.82 |
| Smooth, national prior | 0.1593 | 2.775 | 11.76 | 16.72 |
| Region | 0.1516 | 2.591 | 10.91 | 15.88 |

Smoothing alone barely changed intensity error. Geographic pooling
reduced it by 6.6% relative to A1 Local and 32.1% relative to MX.
Region beat Local in all four years, on [106 of 118 sites](artifacts/stations.csv)
and on 80 of the 105 sites with heavy rain. On all 34,056 eligible
dates including those without MX, Region scored 2.578 versus 2.762
for Local. The [short-record limitations of MX](../20261230-station-alpha-a1/results.md)
still apply. It uses measured monthly half-hour maxima, with the
original sampler's retry-limit returns retained.

[Removing the strongest training year](artifacts/sensitivity.csv)
moved the I₃₀ median by 0.305 mm/h on average for Region versus 0.346
for Local and 1.030 for MX across 29,487 matched dates. On 2,742
heavy days the corresponding changes were 1.481, 1.353 and 4.655.
The regional adjustment improved overall stability but gave up some
heavy-day stability relative to A1.

## Dispersion and endpoint probability

Tail and Wide hold Region's median and endpoint mass fixed. On the
3,000 heavy days, quantile losses in α units were as follows. Lower
values indicate better predictions.

| Method | P90 loss | P99 loss | Above P90 | Above P99 |
|---|---:|---:|---:|---:|
| MX.5P | 0.03848 | 0.00565 | 156 | 52 |
| A1 Local | 0.04105 | 0.00626 | 260 | 40 |
| Region | 0.03689 | 0.00591 | 222 | 15 |
| Tail, stronger regional prior | 0.03804 | 0.00606 | 212 | 14 |
| Wide, national shape | 0.04215 | 0.00625 | 227 | 13 |

Region improved P90 loss over MX for ≥25 mm. MX retained lower P99
loss there and lower P90 and P99 losses for ≥50 mm. Only 0.5% of
heavy days exceeded Region's P99. More pooling did not improve either
heavy-day tail loss. The tail is still a development question.

Region assigned 21.74% probability on average to all rain falling
within 30 minutes, compared with 21.61% observed. Brier score improved
from 0.07863 for Local to 0.07285. [Reliability by probability](artifacts/reliability.csv)
shows residual errors. For example, the 928 cases with predictions
between 80% and 90% averaged 86.7% predicted and 98.5% observed.
Very small rain amounts reflect the gauge increment.

## Heavy rainfall and energy

The aggregate fixed-energy bias improved from −5.17% for Local to
−2.02% for Region. On days ≥25 mm, Region's +0.19% hides opposing
errors. [Separating depth ranges](artifacts/energy.csv) shows why.

| Daily rain | Days | Share of observed energy × I₃₀ | Region bias |
|---|---:|---:|---:|
| <25 mm | 29,143 | 24.6% | −8.8% |
| 25 to <50 mm | 2,291 | 35.1% | −7.4% |
| 50 to 100 mm | 617 | 28.9% | −5.3% |
| >100 mm | 92 | 11.4% | +37.4% |

Among all 34,056 targets, 96 exceeded the last knot and none fell below
the first. For the 92 matched dates above 100 mm, I₃₀ MAE rose from
19.25 for Local to 20.69 for Region. Holding α fixed above 100 mm makes
the corresponding intensity grow in proportion to depth. Test that
endpoint assumption on additional data before changing it. These sums
use measured energy and predicted mean I₃₀. They cannot establish the
erosivity of generated storms.

## Next step

Freeze Region for an hourly transfer experiment. Hide the five-minute
information at the target site, estimate station curves from hourly
totals plus subhourly donors, and quantify how much of the measured-data
advantage survives. Report the >100 mm cases separately. Reserve
independent stations and longer records for confirmation before
activation of the [native contract](../../specifications/SPEC-STATION-ALPHA.md).
