# Large errors cluster around rain split across clock hours

**I3 does not consistently underestimate storms above 10 mm/h.**
Across the two U.S. tests the ensemble median ran low in 1,691 of
3,215 events (52.6%), high in 1,479 and exactly matched 45. Mean
error was −0.69 mm/h, median error −0.33 and mean absolute error
4.40. Giving all 122 gauges equal weight reduced mean error to −0.13.
A near-zero mean can hide substantial errors in either direction.

We selected on the largest measured fixed hour, strictly above 10 mm.
All errors below are forecast minus measured rolling 30-minute peak
rate in mm/h. These are exploratory diagnostics on the frozen I6
forecasts. [Definitions and replay](package.md).

## How much do extreme misses matter?

| Test | Events | Mean error | Median error | Exclude worst 1% | Exclude worst 5% | Errors below −20 / above +20 |
|---|---:|---:|---:|---:|---:|---:|
| Held states | 935 | −0.94 | −0.42 | −0.65 | −0.33 | 14 / 1 |
| Later U.S. years | 2,280 | −0.59 | −0.18 | −0.26 | +0.03 | 49 / 6 |
| Combined U.S. | 3,215 | −0.69 | −0.33 | −0.39 | −0.07 | 63 / 7 |
| Germany, native | 436 | −1.81 | −1.27 | −1.54 | −1.01 | 9 / 0 |

Removing the single largest U.S. miss barely changes the mean (−0.67).
Of the 161 largest absolute errors, 121 were low. Those 161 contributed
24.3% of all absolute error. The negative tail matters for runoff and
erosion applications, so these events stay in the benchmark. The German
pattern extends further into ordinary events. All 24 German gauges had
negative mean error. [Influence diagnostics](artifacts/errors.csv).

## An hourly clue

Compare the wetter of the two hours immediately adjacent to the earliest
maximum hour with half that maximum. This uses information available at
reconstruction time. The split was chosen during exploration.

| U.S. peak hour H | Adjacent ≤ H/2, count | Mean error | Adjacent > H/2, count | Mean error |
|---|---:|---:|---:|---:|
| 10 < H < 20 | 1,701 | +0.11 | 526 | −1.55 |
| 20 ≤ H < 30 | 517 | −0.68 | 111 | −7.04 |
| H ≥ 30 | 293 | −0.41 | 67 | −4.99 |
| All | 2,511 | −0.11 | 704 | −2.74 |

The 704 events with a strong neighbor accounted for 50 of the 63 large
underestimates. Their mean absolute error was 6.67 compared with 3.77
in the other group. Yet only 379 of 704 (53.8%) missed low. A universal
boost even in this subgroup would raise many already high forecasts.
See [patterns](artifacts/patterns.csv) for finer splits.

The difference persists within stations. Of 50 U.S. gauges with at
least five events in each group, 42 had lower mean signed errors in
the strong-neighbor group. The paired difference averaged −2.86 mm/h.
This held at 9 of 9 eligible spatial sites and 33 of 41 temporal sites.
Germany had just five eligible sites for this comparison.
[Paired results](artifacts/paired.csv) and [station details](artifacts/sites.csv).

## Why crossing the boundary matters

If the measured half-hour depth exceeds the largest clock-hour depth,
the maximizing window must cross a clock boundary. The reverse need
not hold. In 593 U.S. storms meeting this condition, mean error was
−8.94 and median error −6.43. The remaining 2,622 averaged +1.18.
**62 of 63 underestimates exceeding 20 mm/h required a crossing.**
This test selects on measured outcomes. Its large conditional error
alone does not prove a faulty model.

Two further diagnostics support investigating timing and continuity.

1. The condition occurred in 18.44% of U.S. measurements, 15.47% of
   selected donor events averaged over queries and 12.09% of simulated
   draws. The gap persisted in both test panels. For strong neighbors,
   those rates were 29.26%, 22.21% and 22.61%. Much of that group's
   discrepancy was already present in the analog pool. For weaker
   neighbors the rates were 15.41%, 13.58% and 9.14%.
2. The [exact peak decomposition](package.md#accounting-for-the-peak-error)
   splits the −8.94 into −5.74 from missing the uplift of rolling
   60-minute depth over the largest fixed hour and −3.20 from missing
   concentration within the rolling hour. Among those 593 storms,
   255 observations exceeded the ensemble 95th percentile and 98
   exceeded every draw.

For example, on August 4, 2025, Georgia station US63856 recorded
36.4 and 39.1 mm in consecutive hours. A rolling half hour captured
68.9 mm, giving 137.8 mm/h. I3's median was 71.62 and its highest
draw 118.07. Rain near the end of one hour and the beginning of the
next can create an intense peak while preserving both hourly totals.
[Examples in both directions](artifacts/examples.csv).

## Geography

Florida averaged −1.39 mm/h (541 events at three stations), Georgia
−1.53 (235 at four) and Texas −1.53 (234 at eight). Virginia averaged
+0.20 (149 at two), North Carolina −0.08 (123 at three) and Oklahoma
+0.05 (113 at four). Of 122 U.S. gauges, 69 had negative mean errors,
including 38 of the 52 with at least 20 events. These samples mix
different years and weather regimes. The [state table](artifacts/states.csv)
does not establish a regional adjustment.

**Next test.** Keep I3 unchanged. Shift the aggregation clock on the
same measured storms and compare adjacent-hour pairs with similar depths
but different observed continuity. Track the last and first wet minutes
across the common boundary in the selected donor and the reconstruction.
This could distinguish analog selection from profile remapping and
unresolved subhourly timing. Use fresh measurements for confirmation.

## Review and disposition

Independent reviewer `heavy_review` checked the numerical work against
`3092daa`, including the strict threshold, score units, draw ranks,
decomposition, two-sided trimming and within-site contrasts. The reviewer
reproduced the combined errors and paired counts from site summaries
and found no blockers. The author verified the replay against all six
receipts. Formatting, Clippy with warnings denied and tests passed for
the root and research workspaces. **EXECUTED-COMPLETE for diagnostics.**
No correction, new model or change to previous decisions.
