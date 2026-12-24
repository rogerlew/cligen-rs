# B3.3 · Monthly precipitation improves, but the wet-day mean still fails

**Keep B3.1 as the provisional reference.** B3.3 meets the aggregate
gain and block-count requirements at both thresholds. Neither threshold
meets every field safeguard. No new archive or station grade follows.

## Question and evidence

[Design frozen at 8f2e3e9](design.md) · [Scoring code](constraint.py) ·
[Aggregate errors](balance.json) · [Post hoc decomposition](diagnosis.json)

A direct split combined the occurrence estimates from B3.1 with smaller
wet-day amounts from PRISM and gridMET. At >0 mm the equal-block depth
bias changed from +0.065 to −0.128 mm per calendar day. B3.3 instead
divides the PRISM and gridMET depth per calendar day by the wet fraction
implied by B3.1 transitions. Their ratio gives the wet-day mean. Standard
deviation and skew come from the PRISM and gridMET mixture. The control
keeps B3.1 standard deviation and skew to isolate the constraint.

B3.3 is an experiment on already examined development data. It uses no
reserved observations. At >0 mm we compared 2,581 station-months at 249
sites. At ≥1 mm we compared 2,535 at 248 sites. Both comparisons span
42 fit blocks. At the higher threshold we omit precipitation below 1 mm.
Changing the threshold changes the population and the measured quantity.

## Results on common dates

Percentage changes are reductions in the seven-field scaled absolute
error against B3.1. Each block has equal weight. Negative values indicate
worse results. The blocks column counts improvements.

| Method | >0 mm gain | Blocks | ≥1 mm gain | Blocks |
|---|---:|---:|---:|---:|
| B3.2, exclude Daymet rain | −15.57% | 10 | +11.97% | 34 |
| Direct split | −8.09% | 13 | +0.69% | 28 |
| B3.3, constrained mean | +5.44% | 35 | +4.22% | 32 |
| Mean-only control | +3.33% | 33 | +0.32% | 23 |

At >0 mm, B3.3 reduced mean absolute error in daily precipitation
contribution from 0.1192 to 0.0814 mm/day and in wet-day SD from 1.4400
to 1.2641 mm. That depth error matches B3.2 by construction. The wet-day
mean error rose from 0.6065 to 0.6125 mm. Its pooled absolute-error
95th percentile increased from 1.88564 to 2.08284 mm, **10.46%** against
a 10% maximum. This measures errors in station-month means, not a storm
intensity percentile.

At ≥1 mm, mean absolute error increased **19.43%** for wet-day mean
(0.9177 to 1.0961 mm) and **5.94%** for skew (0.3324 to 0.3521). The
limit is 5%. Preserving B3.1 SD and skew leaves the wet-day mean failures
in place and yields too little overall improvement at ≥1 mm.

The original comparison uses empirical wet fractions where they were
available. Computing the stationary wet fraction and depth for every arm
instead gives B3.3 gains of 5.81% and 4.46%, with the same failed fields.
In balance.json, original and implied label these two comparisons.
Bias is prediction minus point and p95 pools absolute errors. Depth
units are mm per calendar day, wet mean and SD are mm per wet day,
probabilities are fractions, and skew is dimensionless.

## Why does the mean miss?

The following is exploratory. The exact mean error can be decomposed
into a depth term (grid minus observed daily contribution divided by
estimated wet fraction) and a frequency term (observed wet-day mean times
observed minus estimated frequency, divided by estimated frequency).
Both terms share a denominator. The split describes arithmetic and does
not attribute causality to a particular product.

| Wet-day definition | Excess wet frequency | Depth term | Frequency term | Mean bias |
|---|---:|---:|---:|---:|
| >0 mm | +0.88 percentage points | +0.054 mm | −0.294 mm | −0.240 mm |
| ≥1 mm | +2.59 percentage points | +0.028 mm | −1.056 mm | −1.028 mm |

Among the largest 5% of absolute errors B3.3 underestimated the wet-day
mean in 113 of 130 cases at >0 mm and 124 of 127 at ≥1 mm. Only five in
each set had implied frequencies below 10%. A correction confined to rare
wet days would miss most of these cases. Counts use station-months, so
repeated stations can contribute more than once.

## Which transition explains the excess wet days?

We examined this after scoring. The chance of rain after a wet day
was too high in 40 of 42 blocks above 0 mm and all 42 at ≥1 mm. Each
entry below is an equal-block average in percentage points. The first
two columns measure errors in conditional probabilities. The last three
add up to the wet frequency bias above, up to rounding.

| Threshold | Wet after wet bias | Wet after dry bias | From wet after wet | From wet after dry | Gauge residual |
|---|---:|---:|---:|---:|---:|
| >0 mm | +3.480 | −0.458 | +1.308 | −0.444 | +0.012 |
| ≥1 mm | +6.700 | +0.580 | +2.053 | +0.530 | +0.010 |

Starting from gauge transitions, substitute each estimated probability
in turn in the stationary wet fraction. Average each change across both
orders of substitution to share their interaction equally. The residual
is the gauge stationary fraction minus the counted gauge fraction.
The three contributions reconstruct each station-month's excess wet
frequency to within 1e−14. The repeated wet days are the main issue
in this blend. This diagnostic identifies no single source as the cause
and gives no independent evidence for changing a parameter.

## Precision and month boundaries

At full precision the stationary equation reproduces the targeted monthly
depth to within 6 × 10⁻¹⁴ mm. After formatting five parameters into B5
six-character columns and decoding numeric values through binary32, mean
absolute monthly residuals are 0.0084 and 0.0087 mm. No mean fell below
its threshold.

An uninterrupted wet/dry sequence carries the last day of a month into
the next. On a repeating Gregorian 1991–2020 calendar, the expected
annual depth after rounding differs from the target by an average absolute
0.197 mm at >0 mm (171 complete sites) and 0.194 mm at ≥1 mm (166 sites).
Mean absolute monthly deviations are 0.134 and 0.131 mm. The largest
monthly deviations are 2.95 and 2.82 mm. Only sites with twelve supported
monthly estimates enter this calculation. This checks the transition
model analytically. It does not measure a CLIGEN simulation, finite-run
variability or independent accuracy. The field failures already occur
before rounding and month propagation.
