# A4 · How rainfall concentration varies around the median

**Use the two-sided model (Both) for the next validation.** It had the
lowest mean quantile loss on days with ≥25 mm, ≥50 mm and >100 mm.
It kept the A3 Blend median and probability of all rain falling within
30 minutes. This is a development result on the same USCRN gauges
used to design A3.

## The fraction narrows as daily depth increases

The [measured spread](artifacts/spread.csv) is P90 minus P10.
Subtracting the frozen conditional median from each observation
helps separate the spread from changes in typical concentration.

| Daily depth | Days | Observed α width | α residual width | I₃₀ residual width (mm/h) |
|---|---:|---:|---:|---:|
| 10 to <25 mm | 5,707 | 0.702 | 0.533 | 16.3 |
| 25 to <50 mm | 2,291 | 0.622 | 0.472 | 31.8 |
| 50 to 100 mm | 617 | 0.491 | 0.377 | 46.8 |
| >100 mm | 92 | 0.262 | 0.180 | 46.8 |

The fraction becomes more predictable at high depths. In rate units,
the two deepest groups have nearly the same residual width. The pattern
is consistent with a leveling off in rate uncertainty. These groups
pool different stations and storm types.

## Forecast performance

The [distribution score](artifacts/metrics.csv) averages nine quantile
losses in I₃₀ units. Lower is better. The last column uses measured
energy and predicted mean intensity on the 92 deepest days.

| Model | ≥25 mm | ≥50 mm | >100 mm | Bias >100 mm |
|---|---:|---:|---:|---:|
| A3 Blend | 2.501 | 3.658 | 4.614 | +27.6% |
| Taper | 2.469 | 3.523 | 3.665 | +3.0% |
| Fraction | 2.533 | 3.686 | 4.047 | +13.3% |
| Rate | 2.516 | 3.629 | 3.762 | +6.0% |
| Odds | 2.452 | 3.468 | 3.688 | +8.6% |
| Both | 2.443 | 3.441 | 3.601 | +12.4% |

Both reduced loss by 2.3%, 5.9% and 21.9% across the three thresholds.
[Paired site improvements](artifacts/stations.csv) occurred at 83 of
105, 59 of 75 and 38 of 39 stations respectively. The score improved
in all four held-out years for ≥25 mm and for >100 mm. On all 32,143
matched wet days loss fell from 0.579 to 0.573. All candidates leave
the distribution through 25 mm unchanged.

On days above 100 mm, the average width of the nominal 80% I₃₀
interval fell from 106.1 to 62.6 mm/h. Coverage fell from 95.7% to
89.1%. Eight observations were below P10 and two above P90. None
exceeded P99. Only four of nine such days in 2022 fell in the
interval. The small sample and variation between years limit any
claim about calibration. At ≥50 mm coverage was 83.4% across 709
days and P90 loss fell from 5.00 to 4.31 mm/h.

## Energy tradeoff

Taper came closest to zero aggregate bias above 100 mm. It also
had the best P99 loss there, but at ≥50 mm its P99 loss was 0.839
versus 0.811 for Both. At ≥25 mm its energy bias was −6.4% versus
−4.8% for Both. The two-sided model improved mean absolute
energy-weighted error above 100 mm by 22.2%. Its lower mean also
deepened underestimation in the 50–100 mm group from −5.8% to −8.0%.
Across all matched days bias moved from −3.3% to −5.8% even as mean
absolute energy-weighted error fell from 14.24 to 13.73 MJ mm/(ha h).

An unbiased network sum can mask compensation across depths.
Preserve Taper as a simple comparator and freeze Both before the next
test. Check longer independent subhourly records and hourly-only
transfer. Evaluate generated storm energy separately. This study holds
rainfall depths and observed energy fixed and makes no claim about
annual erosion in a generated climate.
