# B3.6 · Monthly totals improve, but wet days are still too frequent

The operator promoted B3.5 to the provisional development baseline
after its [earlier test](../../20261224-us-2027-b35/artifacts/results.md).
That decision leaves the 1.916% result and the 2% requirement on record.
**Keep B3.5 for development.** B3.6 passes above zero and fails at ≥1 mm.
Both released snapshots and the B3.1 agreement reference stay unchanged.

## Monthly calculation

For each station and calendar month, estimate precipitation from 75%
PRISM and 25% gridMET on matched dates. Daymet contributes no depth
to this total. Use the [B3.5 probabilities](../../20261224-us-2027-b35/artifacts/design.md)
for rain after wet and dry days. Daymet still influences these
probabilities and which dates qualify. Let q = P(W/D) divided by
1 − P(W/W) + P(W/D). For a month of length L, expected wet days
are L × q. The total divided by those wet days gives mm per wet day.
The total divided by L gives mm per calendar day.

A 30-day month with 80 mm from PRISM and 48 mm from gridMET has a
72 mm target. At six wet days that is 12 mm per wet day. At five
it is 14.4 mm. The total remains 72 mm. The primary test retains
B3.5 wet-day standard deviation and skew.

## Matched results

Each [quantity](monthly.json) is averaged within geographic block and
then equally over blocks. Calculate the ratio at each station-month
before averaging. Monthly depths and wet days use 1991–2020 mean calendar
month lengths. Above zero we used 2,581 station-months at 249 sites.
At ≥1 mm we used 2,535 at 248 sites, counting only qualifying amounts.
Both samples cover 42 development blocks.

| Definition | Monthly average | Gauge | B3.5 | B3.6 | B3.5 MAE | B3.6 MAE |
|---|---|---:|---:|---:|---:|---:|
| >0 mm | Total (mm) | 70.69 | 71.49 | 71.37 | 3.556 | 2.474 |
| >0 mm | Wet days | 8.33 | 8.46 | 8.46 | 0.548 | 0.548 |
| >0 mm | mm per wet day | 8.10 | 7.98 | 8.00 | 0.607 | 0.593 |
| ≥1 mm | Total (mm) | 70.66 | 72.39 | 71.09 | 3.779 | 2.494 |
| ≥1 mm | Wet days | 6.57 | 7.33 | 7.33 | 0.783 | 0.783 |
| ≥1 mm | mm per wet day | 10.13 | 9.29 | 9.15 | 0.918 | 1.055 |

Monthly total MAE fell 30.43% and 34.01%. Signed bias fell from
+0.80 to +0.68 mm and from +1.74 to +0.44 mm per month. The separate
[calendar breakdown](by_month.json) shows lower total MAE for all
twelve months at each threshold. It is descriptive and played no role
in the frozen tests. Index zero contains the pooled result, followed
by January through December. The three grids use their own measured
counts on the same dates. The models use expected counts.

At ≥1 mm, the estimate still has 0.76 excess wet days per month.
The reduced total is divided across the same excessive number of days.
Wet-day mean bias went from −0.83 to −0.98 mm. Mean absolute error
increased 14.99%, exceeding the 5% limit. The [frozen decision](design.md)
requires both thresholds and both precision checks.

| Comparison with B3.5 | >0 gain | Wins | ≥1 gain | Wins |
|---|---:|---:|---:|---:|
| B3.6 | 3.789% | 34 | 1.123% | 25 |
| After file rounding | 3.789% | 34 | 1.123% | 25 |
| Diagnostic with alternate SD and skew | 6.000% | 33 | 5.083% | 32 |
| Diagnostic after rounding | 5.999% | 33 | 5.083% | 32 |

Gains measure lower combined error on the seven [B3 fields](../../../specifications/SPEC-US-2027-B3.md).
Above zero, the largest wet-day mean errors grew 6.38% at the 95th
percentile, within the 10% limit. At ≥1 mm, B3.6 also missed the
2% combined minimum. Using PRISM and gridMET for SD and skew improved
SD error but added a 5.94% skew error increase at ≥1 mm. It did not
fix the wet-day mean failure. Rounding changed no decision.

## Annual implications

| Definition | Sites | Gauge mm | B3.5 mm | B3.6 mm | B3.5 MAE | B3.6 MAE |
|---|---:|---:|---:|---:|---:|---:|
| >0 mm | 171 | 924.15 | 935.66 | 936.35 | 31.04 | 20.75 |
| ≥1 mm | 166 | 916.28 | 940.37 | 925.44 | 35.05 | 20.40 |

The full-year subset covers 35 blocks with all twelve monthly estimates.
At >0 mm, annual bias **increased** from +11.51 to +12.19 mm even as
annual absolute error fell. Monthly results use a different set of
station-months. Annual estimates account for persistence between
months. The gauge reference uses observed monthly rates times mean
month lengths. The two thresholds cover different sites and amounts.
These are climatological expectations, not national totals, observed
complete years or generated storms.

## Verification and evidence limits

[Code](monthly.py) verifies each depth against the individual grids
and reproduces B3.5 scores. With each month in equilibrium, maximum
absolute monthly target error was below 6 × 10⁻¹⁴ mm before rounding
and 0.043 mm after fixed-column readback. No mean fell below its wet
threshold. Carrying wet probabilities across months after rounding gave
mean absolute monthly target deviations of 0.126 and 0.128 mm on the
complete sites. Day-by-day iteration reproduced the annual estimates.
See [replay](replay.md). Earlier experiments used these gauges, and
gauges can also inform the grids. Independent accuracy remains unknown.
