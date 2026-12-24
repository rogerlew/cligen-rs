# B3.5 · Better persistence, insufficient gain at 1 mm

**Keep B3.1 provisional.** Above 0 mm, excluding gridMET only from
the probability of another wet day passed every development check.
At ≥1 mm, the main comparison improved by 1.916%, short of the
[fixed 2% requirement](design.md). Both definitions were required.
No field breached a safeguard. No releases, grades or weights changed.

## Comparison

We left PRISM and Daymet at relative starting masses 3:4 for rain after
a wet day, with effective shares proportional to their counts of eligible
pairs starting wet. We kept the same dates, rain after dry days, wet-day
mean, standard deviation and skew. If w and d are the probabilities
after a wet and a dry day respectively, the expected wet fraction is
d/(1−w+d). Multiplying by the mean on wet days gives depth per calendar
day. The gauge targets remain observed rates.

We compared seven fields on 42 development blocks. For each field we
averaged absolute errors within each block, averaged the blocks equally,
then applied the fixed [B3 scales](../../../specifications/SPEC-US-2027-B3.md).
A gain means the average of these seven scaled errors decreased.
Above zero, the sample contains 2,581 station-months at 249 sites.
At ≥1 mm it contains 2,535 at 248 sites and omits subthreshold amounts.

| Comparison with B3.1 | >0 gain | Blocks improved | ≥1 gain | Blocks improved |
|---|---:|---:|---:|---:|
| Both use transitions | 4.877% | 37 | 1.916% | 36 |
| Original empirical B3.1 diagnostics | 4.501% | 35 | 1.666% | 34 |
| Both after fixed-column readback | 4.876% | 37 | 1.914% | 36 |

The primary comparison derives both wet fractions from transitions.
The second compares against the actual B3.1 grid mixture's counted wet
frequency and daily depth, as in the earlier scoring. The third applies
six-character station formatting and binary32 decoding to both models.
All six comparisons passed the block and individual error limits.
Only the ≥1 mm combined gains missed the minimum.

## What changed in the primary comparison?

Mean absolute errors in the two probability rows are percentage points.
Depth errors are mm per calendar day. Values are rounded for display.

| Field | >0 B3.1 | >0 B3.5 | ≥1 B3.1 | ≥1 B3.5 |
|---|---:|---:|---:|---:|
| Wet after wet | 4.413 | 3.767 | 6.906 | 6.596 |
| Wet frequency | 1.936 | 1.802 | 2.669 | 2.568 |
| Daily depth | 0.12205 | 0.11695 | 0.12537 | 0.12427 |

At ≥1 mm the improvements were smaller for all three measures. Daily
depth error fell just 0.87% and was 1.38% higher when compared with
the empirical baseline. The other four fields did not change.
[Full scores](continuation.json) report probabilities as fractions,
signed bias as estimate minus gauge, and pooled 95th percentiles of
absolute station-month errors. The limits on increases were 5% for
mean absolute error and 10% for the 95th percentile.

## Annual consequences

We propagated wet-day probabilities through the repeating 1991–2020
calendar, carrying each month's last day into the next. The comparison
uses only sites with twelve eligible monthly estimates, covering 35 blocks
at either threshold. Each block has equal weight. The gauge reference
multiplies observed monthly rates by mean calendar month lengths. Different
months can represent different years, so these are climatological estimates.

| Definition | Sites | Measure per year | Gauges | B3.1 | B3.5 |
|---|---:|---|---:|---:|---:|
| >0 mm | 171 | Wet days | 108.44 | 111.55 | 109.62 |
| >0 mm | 171 | Depth (mm) | 924.15 | 952.60 | 935.66 |
| ≥1 mm | 166 | Wet days | 85.59 | 95.13 | 94.59 |
| ≥1 mm | 166 | Qualifying depth (mm) | 916.28 | 946.64 | 940.37 |

Expected annual depth fell at 170 of 171 sites above zero and 143
of 166 sites at ≥1 mm. Average absolute annual depth error fell from
35.37 to 31.04 mm and 36.95 to 35.05 mm respectively. The two samples
differ. These are analytical expectations on fit sites, with no claim
about a generator simulation, national precipitation or a climate trend.

## Robustness and interpretation

A [separate calculation](verify.py) solved directly for effective
shares, recomputed the primary scores and stepped day by day through
the calendar. It agreed with the [primary implementation](continuation.py).
After scoring we also [omitted each block in turn](sensitivity.json)
without fitting or changing the rule. All 42 subsets improved at both
thresholds. At >0 mm all 42 reached 2%. At ≥1 mm only five did.
The subsets overlap and do not estimate the probability of success.

B3.4 had already identified this comparison using these development
sites. Shared gauge inputs, repeated exploration and support restrictions
preclude independent validation. Preserve the result and the threshold.
Further evidence requires a separate scientific hypothesis or qualified
independent observations. The existing B5 evaluation is outside this test.
