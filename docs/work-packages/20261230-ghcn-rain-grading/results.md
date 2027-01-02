# How well do the completed months reproduce rain?

**Use screened daily totals for monthly depth and wet-day counts when they are available. Keep a separate assessment for peak intensity.** These are development scores on new masks within the best-covered five-year windows in 1996–2025. They do not establish skill on genuinely missing hours or establish long-term station eligibility.

## Withhold a whole month

We scored every hour of 10,147 originally complete calendar months after hiding all their hourly precipitation. This table reports mean absolute error across months. Each model has the same target dates. ERA5 fills the hidden hours directly. Storm uses the existing storm generator with ERA5 and neighboring gauges. Hybrid adds daily station totals where the alignment check passed and otherwise retains Storm.

| Station group | Months | Measure | ERA5 | Storm | Hybrid |
|---|---:|---|---:|---:|---:|
| Additional candidates | 5,593 | Monthly precipitation, mm | 24.095 | 26.963 | 5.755 |
| | | Wet days, count | 4.332 | 3.158 | 0.252 |
| | | Maximum hourly rate, mm/h | 6.029 | 7.359 | 4.719 |
| Reference | 4,554 | Monthly precipitation, mm | 24.193 | 27.410 | 3.079 |
| | | Wet days, count | 4.203 | 3.043 | 0.184 |
| | | Maximum hourly rate, mm/h | 6.450 | 7.294 | 4.554 |

The [completed-month table](artifacts/months.csv) also covers one- and seven-day outages. In those months all three methods copy the visible observations. Only complete original months with a full set of answers count. Peak here means the highest one-hour rate during that month. This test does not grade subhourly intensity.

## What the daily totals buy us

The [control breakdown](artifacts/controls.csv) separates months with all, some or no daily controls. Among additional candidates, 5,237 whole-month tests had daily controls every day. In those months, hybrid depth error averaged 4.65 mm. In the 201 without any, the hybrid reverted to the storm draw and averaged 30.09 mm of error versus 22.64 mm for ERA5. Errors in the two subsets can reflect differences in stations and seasons as well as available inputs. The paired Storm to Hybrid comparison above estimates the effect of adding controls on the same dates.

Daily and hourly measurements can originate at the same gauge. The hybrid tests a real operational scenario in which a station still reports a daily total after its hourly data disappear. It cannot validate rain depth when both streams disappear. The alignment check uses only visible days, including both neighbors. It detects gross date shifts and does not establish the exact observation cutoff. ERA5 can also incorporate information from the station network.

[Error on hidden hours and days](artifacts/hidden.csv) answers a different question. During whole-month outages at additional candidates, mean absolute error on the 6,713,419 known hours was 0.12564 mm for ERA5, 0.14094 for Storm and 0.13337 for Hybrid. The maximum hourly rate can improve even when the storm falls in the wrong hour. Direct hourly error still favors ERA5. Those hourly results include answers in incomplete months, which do not contribute monthly grades.

## Station grades

A grade measures the change in mean absolute error relative to ERA5 for each station and measure. Lower and higher require a difference greater than 10%. The boundary belongs to comparable. At least eight whole-month tests, three years and all four quarters are required. There is no composite pass or fail. These thresholds are practical comparison bands and supply no confidence guarantee.

| Hybrid on additional candidates | Lower error | Comparable | Higher error | Insufficient |
|---|---:|---:|---:|---:|
| Monthly precipitation | 410 | 3 | 9 | 234 |
| Wet days | 417 | 1 | 4 | 234 |
| Peak hourly rate | 245 | 64 | 113 | 234 |

Of 656 additional candidates, 422 have enough evidence. Among the 421 reference stations, 324 do. A station with insufficient evidence stays in the roster. For example, Grand Forks (USW00014916) had seven complete whole-month tests. Its hybrid monthly depth error averaged 7.91 mm against 20.29 mm for ERA5. It falls one month short of the minimum. The [roster](artifacts/roster.csv) includes 29 candidates without consecutive visible wet and dry training examples. They received no model output. The [sensitivity table](artifacts/grades.csv) reports both methods and three bands for both groups.

## Inspect one station

Open `raw/grading.duckdb` within this work package after replay. The grades table contains one row per station, method and measure. The columns `baseline` and `mae` are errors in the units of `measure`. The table `months` includes every scored outage duration. The table `sources` gives calibration by daily source, and `sites` gives the UTC hour range and local offset. A gap code of 30 indicates a calendar month.

```sql
SELECT station, measure, model, n, years, quarters, controlled_days,
       baseline, mae, label
FROM grades
WHERE station = 'USW00014916'
ORDER BY measure, model;
```
