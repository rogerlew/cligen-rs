# B3.8 · Joint occurrence correction passes development

**Advance B3.8 to qualification.** All four [frozen comparisons](design.md)
passed. Keep B3.5 as the operator-selected baseline while B3.8 awaits
independent testing. Neither existing archive nor the grading scale
changes. No operational coefficients were fitted.

## What improved?

Against B3.5, combined error fell 5.80% above zero (32 of 42 blocks)
and 28.05% at ≥1 mm (40 of 42). After writing and reading station fields
the gains were 5.79% and 28.05% with the same block counts. No endpoint
crossed the 5% average or 10% tail regression limits. Both definitions
met the 2% overall minimum and strict majority rule.

| Field | >0 mm MAE change | ≥1 mm MAE change | >0 mm p95 change | ≥1 mm p95 change |
|---|---:|---:|---:|---:|
| Rain after rain | −7.38% | −48.52% | −12.62% | −38.49% |
| Rain after dry | −4.06% | −6.81% | +0.81% | −13.28% |
| Wet-day frequency | −2.64% | −51.67% | −4.15% | −49.92% |
| Wet-day mean | −0.15% | −27.93% | +6.76% | −25.16% |
| Depth per calendar day | −30.43% | −34.05% | −26.61% | −29.18% |
| Wet-day SD and skew | Unchanged | Unchanged | Unchanged | Unchanged |

Negative values indicate smaller errors. MAE averages absolute errors
within each block then weights blocks equally. The 95th percentile pools
absolute errors of station-month estimates. At >0 mm the wet-day mean
MAE barely moved (0.6065 to 0.6056 mm). Its p95 grew from 1.886 to
2.013 mm. At ≥1 mm its MAE fell from 0.918 to 0.661 mm and signed bias
went from −0.833 to +0.098 mm. The averages mask substantial local errors.

## How we estimated occurrence

B3.7 held persistence fixed. Reducing the number of wet days then made
new spells start too rarely at ≥1 mm. B3.8 changes both probabilities.
It starts from B3.5. For each held-out block we used the other 41
development blocks to estimate two multipliers on the odds of rain.

* Adjust wet after wet to match the training gauge average for rain
  continuing. This shortened wet spells at both thresholds.
* Given that adjustment, shift wet after dry to match the training
  gauge average wet fraction. This allows the number of spells to
  change along with their length.

Each fold uses one pair of numbers for all stations and months in
the omitted block. The median multipliers across folds were 0.909 and
1.029 above zero, and 0.758 and 0.958 at ≥1 mm, in wet then dry order.
These describe the experiment and are not a fitted deployment recipe.

Let W and D denote the resulting probabilities after wet and dry days.
For L days, the expected wet count is L × D/(1 − W + D). The B3.6
total is 75% PRISM and 25% gridMET on the matched dates. Dividing by
the expected count gives the mean amount per wet day. Each calculation
precedes averaging. Daymet still influences the starting probabilities,
date support, wet-day SD and skew.

## What came from the occurrence adjustment?

[Separate arithmetic check](check_joint.py) · [Post hoc comparison](contrast.json)

B3.6 and B3.8 use the same target depth and the same SD and skew. Against
B3.6, changing occurrence and recomputing wet-day mean reduced combined
error by 2.09% above zero (28 blocks improved) and 27.23% at ≥1 mm
(41 improved). Relative to the B3.5 score, moving to B3.6 accounts for
3.79 and 1.12 percentage points of improvement. The remaining changes
account for 2.01 and 26.93 points. This is a sequential comparison on
the same sample, not a causal attribution. It did not set the decision.

## Annual precipitation and wet days

| Definition | Sites | Measure per year | Gauges | B3.5 | B3.8 |
|---|---:|---|---:|---:|---:|
| >0 mm | 171 | Wet days | 108.44 | 109.62 | 107.94 |
| >0 mm | 171 | Depth (mm) | 924.15 | 935.66 | 936.36 |
| ≥1 mm | 166 | Wet days | 85.59 | 94.59 | 85.02 |
| ≥1 mm | 166 | Qualifying depth (mm) | 916.28 | 940.37 | 925.47 |

Above zero, annual depth MAE fell from 31.04 to 20.75 mm, while the
average overestimate increased from 11.51 to 12.21 mm. At ≥1 mm the
MAE fell from 35.05 to 20.41 mm. Correcting occurrence cannot by
itself remove bias in the target monthly precipitation. The two
thresholds describe different totals and samples.

These are analytical expectations for 35 blocks with all twelve
monthly estimates at the included sites. Gauge values multiply monthly
rates by mean Gregorian month lengths. The model carries wet probability
from month to month through the repeating 1991–2020 calendar. After
fixed-column readback stationary monthly deviations from target were
below 0.003 wet days and 0.050 mm. With carryover the mean absolute
deviations were below 0.013 days and 0.11 mm. This is not a simulation.

## What the evidence supports

The [scores](joint.json) cover 2,581 station-months at 249 sites above
zero and 2,535 at 248 sites at ≥1 mm. All predictions use geographically
held-out data for scoring. Only other fit blocks supply the correction
for a given block. The near-zero overall wet-frequency bias is expected
because we targeted the training average and the training folds overlap.
It cannot establish independent accuracy. The same development sample
informed earlier hypotheses and gauges may also contribute to the grids.
The next step is qualification with independent evidence and a separate
frozen protocol. No calibration, evaluation or confirmation records were
used. [Reproduction](replay.md).
