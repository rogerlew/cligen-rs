# B3.1 · What B4 can use

**Proceed with a provisional database and diagnostic views. Keep independent
uncertainty calibration and release qualification on hold.** B3 accounts
for every original record. It produces contemporary estimates at 2,672
locations. At 2,671 of them at least one monthly estimate has grade D.
An explorer needs to show these discrepancies at the field and month
level. No station-wide pass can be inferred from an average grade.

[Method and frozen gates](../../../specifications/SPEC-US-2027-B3.md) ·
[Replay](replay.md) · [Independent review](review.md) · [B1/B2 dependencies](../../20261224-us-2027-b1-b2/artifacts/sources.md)

## Development decision

The first pass assigns equal total mass to Daymet and the related
PRISM/gridMET family. For three available grids, the selected rain
masses are **37.5% PRISM, 12.5% gridMET, 50% Daymet**, compared with
25%, 25%, 50% initially. Pool wet counts, conditional moments and
transition denominators together. The effective contributions to conditional
amounts and transitions differ from those masses. Keep the original
temperature and solar masses. Use only PRISM for direct mean dew point.

[Decision](decision.json) on 42 geographic fit blocks, using the
prespecified composite of block mean absolute errors divided by field
scales. A lower score is better. Point measurements and grids use
identical eligible dates in each comparison. DJF, MAM, JJA and SON
temperature corrections exclude the entire scored block during training.

| Candidate | Scaled MAE before | After | Reduction | Blocks improved | Decision |
|---|---:|---:|---:|---:|---|
| Reduce gridMET rain mass, >0 mm | 0.5648 | 0.5048 | 10.61% | 40/42 | Use |
| Same change, ≥1 mm sensitivity | 0.6984 | 0.6380 | 8.64% | 40/42 | Passes sensitivity gate |
| Subtract half the seasonal midpoint bias | 0.3790 | 0.3763 | 0.71% | 29/42 | Reject below 2% |

No field breached the 5% MAE or 10% tail regression limit. Both rain
tests passed. Keep >0 mm as the primary rule. Use the bounded first-pass
temperature adjustment of −0.003 °C per metre of reported minus product
elevation, capped at ±0.6 °C. The fit comparison shows a mixed effect.
With family weights it reduces Tmax MAE from 0.313 to 0.301 °C and
increases Tmin MAE from 0.455 to 0.457 °C. No rule was changed after
examining catalog results.

## What could be compared

Of 298 fit candidates, 290 supplied at least one comparison. Requiring
ten complete matched instances of a month and adequate denominators
leaves 2,581 station-months at 249 sites for primary rain, 2,535 at
248 for the sensitivity, 3,073 at 288 for temperature and 485 at 41
for dew point. Solar has no comparable point measurement. Its source
spread cannot establish accuracy. No calibration, evaluation or reserved
confirmation point record entered these results.

[Scores](scores.csv) give physical units, pooled bias, pooled absolute
error, its 95th percentile and block-averaged MAE. The table below uses
the last metric. Temperature is °C, depth is mm, probabilities are
fractions. Historical period and wet threshold are unknown.

| Monthly statistic | 2015 | PRISM | gridMET | Daymet | Median | Equal | B3a | Selected |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Wet depth mean | 0.778 | 0.685 | 1.703 | 0.970 | 0.671 | 0.822 | 0.686 | 0.607 |
| Wet depth SD | 1.306 | 1.001 | 2.217 | 1.818 | 1.694 | 1.568 | 1.594 | 1.440 |
| Wet depth skew | 0.604 | 0.347 | 0.564 | 0.540 | 0.377 | 0.358 | 0.366 | 0.352 |
| Wet after wet | 0.0348 | 0.0438 | 0.1015 | 0.0393 | 0.0453 | 0.0591 | 0.0526 | 0.0441 |
| Wet after dry | 0.0199 | 0.0128 | 0.0344 | 0.0234 | 0.0139 | 0.0147 | 0.0143 | 0.0139 |
| Tmax mean | 0.444 | 0.340 | 0.319 | 0.401 | 0.297 | 0.295 | 0.301 | 0.301 |
| Tmin mean | 0.508 | 0.361 | 0.349 | 0.644 | 0.371 | 0.399 | 0.457 | 0.457 |
| Tmax SD | 0.210 | 0.109 | 0.350 | 0.287 | 0.225 | 0.218 | 0.230 | 0.230 |
| Tmin SD | 0.214 | 0.205 | 0.375 | 0.373 | 0.302 | 0.298 | 0.314 | 0.314 |
| Dew point | 0.632 | 0.217 | — | — | 0.217 | 0.217 | 0.217 | 0.217 |

Several simple baselines outperform the selected method on individual
endpoints. PRISM has appreciably lower wet-depth SD and temperature SD
errors. Historical wet persistence has lower MAE than the new blend.
Keep the full comparisons visible. Gauge reuse upstream can favor
particular products. The comparisons cannot separate this from accuracy.

### Regressions and recurring problems

* [Block regressions](blocks.csv) show 6,211 of 18,067 primary rain
  endpoint comparisons worsened, including 1,088 wet means and 493
  wet-after-wet probabilities. The largest wet mean regression was
  0.734 mm. The ≥1 mm analysis worsened 4,511 of 17,745 comparisons.
  The rejected temperature trial worsened 2,781 of 6,146. Counts span
  correlated endpoints and months, not independent samples.
* [Stratified results](strata.csv) retain small groups. Selected wet-depth
  SD block MAE reaches 2.03 mm in summer versus 0.88 mm in winter.
  Wet-after-wet error is 5.65 percentage points in high relief versus
  4.34 in low relief, and 4.69 points with 10–23 matched instances versus
  4.06 with ≥24. Group composition differs.
* [Paired threshold sensitivity](sensitivity.csv) covers 31,325 catalog
  station-months. Moving to ≥1 mm lowers median wet frequency by 3.92
  percentage points and wet persistence by 4.46 points. Conditional mean
  rises by 1.17 mm. The ≥1 mm rule loses 89 eligible station-months.
* [Catalog patterns](patterns.csv) show D in 81.9% of usable summer
  wet-after-wet estimates versus 44.9% in winter. For solar means the
  corresponding fractions are 54.4% and 3.8%. For minimum temperature,
  D occurs in 31.4% at ≥100 m relief and 4.6% below it. The elevation
  flag itself contributes to this association.

## Coverage and flags

[Station summaries](stations.csv) and [monthly flags](flags.csv) preserve
both passes. Of 2,765 exact keys, **92 are unresolved**. There are 67
gross NOAA offsets alone, eight offsets with missing terrain, 14 identity
issues, two duplicate keys by station code and one header conflict.
The 10 km outer screen is a research assumption. Smaller offsets remain
visible. No stations were moved or merged. One additional location,
ak505076.par, retains historical values throughout for lack of grid support.

| Grade | B3a candidate slots | Selected candidate slots | Selected all slots |
|---|---:|---:|---:|
| A | 2,390 | 2,380 | 2,380 |
| B | 29,145 | 29,143 | 29,143 |
| C | 280,410 | 280,283 | 280,283 |
| D | 68,961 | 69,100 | 69,100 |
| E | 4,006 | 4,006 | 2,153,098 |
| U | 13,248 | 13,248 | 87,216 |
| Total | 398,160 | 398,160 | 2,621,220 |

The 12 candidate parameters have 380,906 estimates, including 38,184
from a single product, 508 from two and 342,214 from three. Of 4,006
historical retentions, 3,250 arise from inadequate rain denominators or
variance and 756 lack grid support. The other 67 records per station
cover half-hour intensity, the 12 time-to-peak bins, 64 wind rows and
calm. Preserve them as E or U. Scalar fields and interpolation metadata
are tracked separately. No unsupported directional or storm inference.

[Grade changes](changes.csv) include **995 improvements and 1,156
regressions**. Of these, 908 slots moved C to D and 769 D to C.
Skew worsened in 349 slots and improved in 198. A lower mean fit error
can coincide with increased split-record disagreement at other stations.
The acceptance test concerned block errors. It did not optimize grades.

## Descriptive uncertainty and limits

[Diagnostics](uncertainty.csv) keep missing values explicit. At eligible
sites, the median adjusted grid range is 2.45 mm for wet mean and 10.21
percentage points for wet persistence. Median absolute differences between
1991–2005 and 2006–2020 are 0.83 mm and 4.13 points. Temperature terrain
adjustments have median magnitude 0.020 °C and 95th percentile 0.229 °C.
A zero terrain adjustment in other fields means no correction was applied.
It does not establish zero terrain sensitivity. For local placement retain
the B1 NED range, elevation offsets and history spans. They do not identify
an unknown historical gauge location. Split differences combine sampling
variation and possible climate change.

These diagnostics have no calibrated coverage probability. A requires
local fit support, so withheld sites cannot earn it here. A B grade can
reflect product agreement without a point comparison. Neither grade
certifies independence. The B1/B2 [dependency audit](../../20261224-us-2027-b1-b2/artifacts/sources.md)
still applies. Seek documented predictor exclusions or a separately
qualified network before independent calibration. Preserve both geographic
roles and the A4d HOLD. No simulation or release claim follows from B3.
