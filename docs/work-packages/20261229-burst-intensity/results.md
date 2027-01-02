# How much of the missing peak is already in I3?

**Prioritize identifying when a burst crosses the hour.** For 29 of 40
severely underestimated bursts, I3 reconstructed at least one burst
that reached the observed peak. In the other 11, the strongest burst
averaged 4.21 mm/h below the observation. The median across all draws
missed those same 11 by 26.20 mm/h. Stronger profiles alone would leave
most of that gap.

This [development experiment](package.md) used the same 2,761 events
as the hourly classifiers. The reference is twice the maximum rolling
half-hour depth. A severe underestimate means that the forecast median
is more than 20 mm/h below this rate. One of the 41 severe misses
was connected rain. The other 40 were observed bursts at 22 sites.
All 40 reached the measured event maximum across the selected boundary.

## What better identification could change

For each storm, keep the draws whose burst status agrees with the gauge
and give them equal weight. This calculation uses the answer. It measures
the potential value of knowing whether a burst occurred. In ten events
with no matching draw, retain I3.

| Original cohort | I3 bias | C0 bias | C1 bias | Known status bias | Severe misses, I3 → known status |
|---|---:|---:|---:|---:|---:|
| All 2,761 pairs | −0.51 | −0.40 | −0.28 | +0.49 | 41 → 4 |
| All 494 bursts | −8.70 | −7.83 | −7.21 | −0.61 | 40 → 3 |
| 40 severely underestimated bursts | −27.20 | −22.50 | −21.52 | −8.20 | 40 → 3 |
| 29 with a burst reaching the measured peak | −27.58 | −22.32 | −21.35 | −6.18 | 29 → 1 |
| 11 with all bursts too weak | −26.20 | −22.99 | −21.96 | −13.53 | 11 → 2 |

Bias is the pooled mean of forecast minus observation in mm/h. Rows
overlap. C0 uses hourly rain and C1 adds temperature and humidity. On
the 40 severe burst misses, the mean I3 burst probability was 20.8%
and C1 assigned 45.5%. The observed peak exceeded the median burst
draw in 36 cases, the 95th percentile in 13 and the maximum in 11.
Checking all 64 donors left the same 11 shortfalls. Only one donor
reached the observation in seven of the other 29 events.

For example, US53974 recorded 83.4 mm/h. The ordinary median was 43.24,
the burst median 57.68 and the highest reconstructed rate 90.2. Only
one donor reached the observed rate. US03758 recorded 66.8 mm/h and
the strongest available trajectory reached 57.73. See the [individual
misses](artifacts/misses.csv).

Across all pairs the known-status calculation reduced pooled CRPS from
3.299 to 2.548 mm/h. It also produced two severe **overestimates** among
the original 40 severe burst misses. Total severe overestimates went
from 15 to 14. The status rule worsened CRPS on separated pairs.
The 40 cases were selected for extreme errors. Across the full set of
494 bursts, 55 observations exceeded the strongest reconstructed burst
draw and another ten had no burst draw. [Support and errors](artifacts/support.csv).

## Which storms does the clock hide?

A 30-minute offset removed all 41 original severe underestimates but
introduced 36 others. At five minutes 20 persisted and 19 appeared.
Across all twelve clocks there were 32–41 severe misses per clock,
involving 222 distinct storms. Ninety-five storms missed at just one
offset. None missed at more than six. Using every severe event and
offset as an anchor, 217 of 443 remained severe five minutes later,
36 after fifteen minutes and two after thirty. These are repeated
views of the same storms. The original heavy-pair screen remains fixed.

Two definitions help interpret this result.

- If the rolling half-hour depth exceeds the wettest clock-hour depth H,
  the measured peak must cross **some** hour boundary.
- The burst classifier further requires that a window crossing the
  **selected** pair exceed H with fewer than three dry five-minute
  bins separating rain in those two hours.

Of 443 severe misses over all offsets, 431 required a crossing and 421
met the selected burst rule. Among 2,148 storms observed in both
crossing-required and other configurations, average bias was −7.83
and +0.10 mm/h respectively, weighting each storm equally. The
difference was −7.93 mm/h after reselecting donors and −7.82 mm/h with
donors held fixed. Crossing-required configurations select smaller H
by construction (15.17 versus 20.19 mm). This comparison describes
sensitivity to aggregation and uses a quantity unavailable at prediction
time. It cannot establish a causal effect or justify an additive correction.

Across the 30,371 shifted queries, holding donor identities fixed gave a
mean absolute change of 4.33 mm/h from the original prediction. Reselecting
donors gave 4.77 mm/h. The two shifted predictions differed by 1.26 mm/h
on average. Reselection removed 94 severe misses and introduced 52.
Much of the sensitivity therefore persists with identical donors.

[Offset counts](artifacts/offsets.csv) · [Persistence](artifacts/persistence.csv) ·
[All anchors](artifacts/anchors.csv) · [Within-event contrasts](artifacts/within.csv) ·
[Fixed donors](artifacts/sensitivity.csv)

## Decision

Keep I3 unchanged. The next bounded test is to train the rain-only
classifier on several clock alignments per training storm, with total
weight one per storm and every version confined to the same training
fold. Score only the original hourly inputs of held storms against
C0 and C1. This would test whether exposure to shifted pairs improves
identification with measurements available at an ordinary hourly gauge.
The shifted reference traces must stay out of prediction. Obtain fresh
confirmation before adopting any change.

## Verification

Independent reviewer `continuity_review` checked the changes against
`6ce5378` and found no blockers. Independent DuckDB reconstruction
matched all 33,132 measured clock configurations, the original 706,816
sampled burst labels and the burst quantiles and known-status medians.
CRPS agreed within 4 × 10⁻¹⁴ mm/h. The interpretation above records
the reviewer's warning about conditioning on smaller hourly maxima.

The author reproduced the original C0–C5 file byte for byte and checked
all original donor lists and member summaries. Serial and parallel
Parquet, JSON and aggregate results were identical. With cached inputs
the Rust diagnostic took 1.87 seconds with ten threads and 6.71 seconds
with one. The full replay took 11.18 seconds with a warm build.
Formatting, Clippy with warnings denied and tests passed in the root
and research workspaces. **EXECUTED-COMPLETE for diagnostics.**
