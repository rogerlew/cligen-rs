# B3.7 · Frequency and persistence need to agree

**Retain B3.5 for development.** B3.7 matched its chosen monthly
targets. It worsened overall error above zero and missed the safeguard
for rain after dry days at both thresholds. All 5,116 station-months
gave valid probabilities and amounts, including after station formatting.

## What we tested

The [frozen design](design.md) retains monthly precipitation from
B3.6 (75% PRISM, 25% gridMET on common dates). It uses the fraction
of PRISM days meeting each threshold as the target wet fraction q.
PRISM had the lowest wet-frequency mean absolute error (MAE) of the
three individual grids in the [earlier comparisons](../../20261224-us-2027-b3a-b3b/artifacts/scores.csv).
Its rank was unchanged in all 42 leave-one-block-out checks at both
thresholds. These overlapping subsets are descriptive.

B3.5 supplies w, the probability of rain after a wet day, and the
wet-day SD and skew. In a stationary month the flow from wet to dry
equals the flow from dry to wet. If d is the chance of rain after a
dry day, then q(1−w) = (1−q)d. We used d = q(1−w)/(1−q). For
L calendar days and monthly depth T, expected wet days are Lq and mean
wet-day precipitation is T/(Lq). No target was clipped or dropped.

## Development results

The [calculations](frequency_test.py) weight 42 geographic blocks equally
after averaging within blocks. We used 2,581 station-months at 249 sites
above zero and 2,535 at 248 sites at ≥1 mm. The latter excludes smaller
amounts. Support differs between thresholds. The table reports changes
in MAE against B3.5. Positive changes indicate larger errors.

| Measure | >0 mm | ≥1 mm |
|---|---:|---:|
| Wet after dry | +24.62% | +29.15% |
| Wet frequency | +23.00% | −33.01% |
| Mean on wet days | +13.66% | −12.00% |
| Depth per calendar day | −30.43% | −34.05% |
| Wet after wet, wet-day SD and skew | Unchanged | Unchanged |
| Seven-field scaled error | +2.61% | −7.33% |
| Blocks improving | 20 of 42 | 35 of 42 |

Above zero, PRISM frequency error was 2.216 percentage points compared
with 1.802 for B3.5. The change made wet days too frequent. Errors in
wet after dry, wet fraction and mean amount exceeded both the 5% average
and 10% tail limits. At ≥1 mm the corresponding frequency errors were
1.720 and 2.568 points. Only wet after dry breached the limits, with
its MAE growing from 1.063 to 1.373 points and the pooled 95th percentile
of absolute errors growing 29.34%. The combined improvement there could
not override a failed field. Rounding changed neither decision.

| Definition | Average quantity | Gauges | B3.5 | B3.6 | B3.7 |
|---|---|---:|---:|---:|---:|
| >0 mm | Monthly depth (mm) | 70.69 | 71.49 | 71.37 | 71.37 |
| >0 mm | Wet days per month | 8.33 | 8.46 | 8.46 | 8.80 |
| >0 mm | mm per wet day | 8.10 | 7.98 | 8.00 | 7.65 |
| ≥1 mm | Monthly depth (mm) | 70.66 | 72.39 | 71.09 | 71.09 |
| ≥1 mm | Wet days per month | 6.57 | 7.33 | 7.33 | 7.03 |
| ≥1 mm | mm per wet day | 10.13 | 9.29 | 9.15 | 9.47 |

Changing only the frequency relative to B3.6 explains the difference
in wet-day means. At ≥1 mm the MAE fell from 1.055 to 0.808 mm. Above
zero it rose from 0.593 to 0.689 mm. Each station-month ratio was
computed before averaging. [Scores](frequency.json) use probability
fractions, not percentage points.

## Why wet after dry got worse

[Post hoc decomposition](diagnose.py) · [Aggregate results](diagnosis.json)

Write d as the product of the wet-day odds q/(1−q) and 1−w.
Starting at the gauge values, substitute the model inputs one at a
time. Average each change over both substitution orders to share their
interaction. The residual is the difference between d reconstructed
from gauge statistics and the measured gauge transition. Monthly
boundaries and missing pairs can make these differ. The signed terms
below add up to the model bias, with rounding. They do not divide up MAE.

| Definition | From frequency | From persistence | Residual | Bias in wet after dry |
|---|---:|---:|---:|---:|
| >0 mm | +1.829 | −1.043 | −0.011 | +0.775 pp |
| ≥1 mm | +1.583 | −2.046 | −0.009 | −0.472 pp |

If rain continues too often, fewer new wet spells can start for a
given wet-day count. At ≥1 mm, substituting even the gauge wet fraction
while keeping B3.5 persistence gives wet-after-dry MAE of 1.965 points.
Using both gauge inputs gives 0.137 points. The frequency overestimate
partly cancels the persistence error. These are arithmetic diagnostics,
not deployable estimates or evidence of causation by one grid.

## Precision, annual expectations and limitations

Monthly stationary targets agreed within 4 × 10⁻¹⁵ wet days and
6 × 10⁻¹⁴ mm. After fixed-column output and binary32 readback the
largest differences stayed below 0.0035 days and 0.047 mm. When rain
probabilities carry over between months the mean absolute monthly
differences after rounding were below 0.015 days and 0.15 mm.
These are deviations from targets, separate from errors against gauges.

| Definition | Sites | Measure per year | Gauges | B3.5 | B3.7 |
|---|---:|---|---:|---:|---:|
| >0 mm | 171 | Wet days | 108.44 | 109.62 | 113.91 |
| >0 mm | 171 | Depth (mm) | 924.15 | 935.66 | 936.36 |
| ≥1 mm | 166 | Wet days | 85.59 | 94.59 | 90.72 |
| ≥1 mm | 166 | Qualifying depth (mm) | 916.28 | 940.37 | 925.41 |

Only sites with twelve monthly estimates entered the annual comparison,
covering 35 blocks in each case. We propagated the probabilities through
the repeating 1991–2020 calendar and checked with daily iteration.
Gauge estimates multiply observed monthly rates by mean month lengths.
These are analytical expectations. They do not represent complete
observed years, a generator simulation or national averages. Repeated
development use and possible shared inputs preclude independent accuracy
claims. [Replay instructions](replay.md).
