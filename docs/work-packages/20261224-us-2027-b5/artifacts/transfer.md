# Geographic transfer · mixed evidence

**The selected rain weights improve the seven-field average in every
scored block. They fail the wet-day skew safeguard in all four tests.**
Keep both passes visible. All 35 evaluation identifiers match PRISM
normal input lists. Geographic separation provides a transfer check
only. It cannot demonstrate independent prediction or interval coverage.

[Protocol](../../../specifications/SPEC-US-2027-B5.md) · [Access](access.md) ·
[Coverage](eligibility.csv) · [Physical errors](errors.csv) · [Decisions](gates.json)

## Who contributed

Among 35 candidates in six blocks, 26 stations in five blocks supplied
246 eligible station-months for rain. The ≥1 mm comparison retained
240. Of 420 possible months, 129 lacked ten complete matched years.
An additional 45 (>0 mm) or 51 (≥1 mm) failed the rain event or variance
screen. Temperature pairs contributed 326 months from 31 stations and
five blocks. Dew point supplied only 59 months from five stations in two
blocks. The sixth block contributed no eligible endpoint. No point
radiation, wind rose, storm or half-hour intensity test was available.
The 2015 reference period and rain threshold remain unknown.

Each comparison uses the same observed statistic on complete linked
months. Archived targets retain their full eligible grid history.
Common-date estimates recalculate the frozen algorithm on the observation
dates only. Changes between those comparisons can reflect record selection
and sample size. Neither comparison recovers missing dry days.

## Did the rain revision transfer?

Scores average absolute error in B3 screening units equally over endpoints
and blocks. Gains compare selected with first. All tests improved in
5/5 blocks and cleared 2% overall. No pooled p95 rose over 10%.

| Wet rule | Support | First | Selected | Gain | Skew block MAE change |
|---|---|---:|---:|---:|---:|
| >0 mm | Archive | 0.8485 | 0.7651 | 9.82% | +5.18% |
| >0 mm | Common dates | 0.7146 | 0.6642 | 7.05% | +5.62% |
| ≥1 mm | Archive | 0.8777 | 0.7993 | 8.93% | +7.46% |
| ≥1 mm | Common dates | 0.7509 | 0.7048 | 6.15% | +5.05% |

The skew result is sensitive to geographic weighting. One contributing
block has just one eligible rain month and receives one fifth of the
weight. Pooled primary archive skew MAE fell from 0.376 to 0.363 while
equal-block MAE rose from 0.512 to 0.539. The central region and spring both
showed higher block MAE. Across all months, 95 of 246 individual skew errors
increased. Keep this regression even though the pooled result improved.

## Absolute errors by field

Equal-block MAE. Depth in mm, temperatures in °C, skew dimensionless,
probabilities as fractions and wet contribution in mm per calendar day.
The 2015 column compares the stored historical target with the same
point statistic. Temperature and dew point rules stayed fixed.

| Monthly field | 2015 | Archive B3a | Archive B3.1 | Common B3a | Common B3.1 |
|---|---:|---:|---:|---:|---:|
| Wet mean | 1.160 | 1.365 | 1.158 | 0.853 | 0.781 |
| Wet SD | 1.550 | 2.290 | 2.075 | 1.350 | 1.166 |
| Wet skew | 0.620 | 0.512 | 0.539 | 0.548 | 0.579 |
| Wet after wet | 0.0449 | 0.0769 | 0.0656 | 0.0729 | 0.0661 |
| Wet after dry | 0.0185 | 0.0131 | 0.0123 | 0.0118 | 0.0113 |
| Wet fraction | — | 0.0266 | 0.0214 | 0.0239 | 0.0202 |
| Wet contribution | — | 0.260 | 0.252 | 0.257 | 0.246 |
| Mean high | 0.450 | 0.351 | 0.351 | 0.228 | 0.228 |
| Mean low | 0.487 | 0.559 | 0.559 | 0.517 | 0.517 |
| High SD | 0.221 | 0.242 | 0.242 | 0.216 | 0.216 |
| Low SD | 0.203 | 0.302 | 0.302 | 0.277 | 0.277 |
| Dew point | withheld | withheld | withheld | withheld | withheld |

Dew point has only two contributing blocks. Its pooled MAE decreased
from 0.592 °C in 2015 to 0.349 °C for the selected archive.

Selected archived wet persistence exceeds the point value by 3.24
percentage points on average, rising to 6.27 at ≥1 mm on the sensitivity
sample. Its primary absolute error exceeds 2015 in 151 of 246 months.
Wet SD bias is −1.34 mm. Pooled SD MAE reaches 2.24 mm in summer versus
1.29 in winter. Minimum temperature MAE reaches 0.75 °C in the west,
0.43 centrally and 0.53 in the east. It is 0.72 °C at high relief
and 0.57 °C at lower relief. All regional rain samples span just one or
two blocks. Differences can reflect station mix and observation coverage.

## Do the letter grades track error?

[Grade bands](gradient.csv) use only the ten comparable primary fields
and equal station weights within each band. Both passes show an increasing
mean scaled absolute error. For selected station grades A/B, C and D/F,
the means are 0.363, 0.461 and 0.490. The first band has only six stations
in two blocks. For monthly letters they are 0.327, 0.421 and 0.620.
[Individual letters](grade_errors.csv) can depart from this ordering.
The same station can contribute to several monthly bands.

Of [748 selected D/F monthly cells](poor.csv), 412 had grid spread as
the largest score component and 336 had the period shift. Only 273
also had an original D warning. Minimum temperatures contributed 155
of 326 comparable cells to D/F. Wet persistence had 50 of 246, with
a mean scaled D/F error of 1.19. Relief, season and field mix differ
across bands. A letter cannot substitute for an uncertainty estimate.

The error table includes pooled bias (estimate minus observation), MAE,
linear p95 absolute error, block MAE and paired improvements and regressions.
Blank metric cells denote unavailable or withheld summaries. Block rows
retain counts only. Show block MAE only overall for ≥3 blocks. Omit
individual maximum regression magnitudes. To protect sparse groups, an additional group is
suppressed when a single small cell could otherwise be derived by subtraction.
All estimates and full small-group results stay in the private run.
