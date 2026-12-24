# A4b-STOCH decision, 24 December 2026

**Proceed to bounded A4c development with X1.** All six offline
companions preserve the eligible joint vectors, precipitation and lag
identity. Each covers 24 month and wet-state combinations. Keep the
products separate. The results support testing conditional resampling.
They do not demonstrate generator skill or hourly physical consistency.

## Source decisions and order of access

The [source freeze](freeze.md) preceded source access. All 366 New
Meadows dates and seven fields passed the [1984 check](sample.json).
The Explorer series name alone cannot identify every field's vintage.
The [qualification and exclusion decision](contract.md) preserves the
mixed native identifiers and two independently reproduced reversals.
No other campaign's reserved weather was opened. Fit and later periods
are distinct development records. The reserved confirmation manifests
were checked at metadata level only.

1. The operator authorized X1 after the initial screen. The S0 holds
   below remain. X1 excludes each reversed day and all touching pairs,
   with date and cause preserved. It retains no value from a rejected
   day. All native fields were present. The two contiguous Mt Wilson
   PRISM failures share one lost pair.
2. [Development fit review](dev-fit.json) at 2b553d5 preceded the
   [fit seal](dev-seal.json) at 1973d6b. Only then were the
   [later inputs](dev-temporal_validation.json) requested. The
   [comparison](dev-comparison.json) was frozen at 2bded8d.
3. [Fish Springs review](fish-fit.json) at af20117 preceded the
   [replication seal](fish-seal.json) at 505b946. The
   [later inputs](fish-temporal_validation.json) passed at 77e3395.
   The [replication comparison](fish-comparison.json) uses the
   development procedure without any parameter transfer or tuning.

Each fit spans 10,957 labels. All six validation partitions pass S0
with 3,653 of 3,653 eligible dates, 3,652 pairs, 120 complete months
and 10 complete years each. Every validation day has a supported
month and wet state. No lag crosses the split.

| Fit | S0 | X1 days | Pairs | Complete months / years | Smallest state (wet days, years) |
|---|---|---:|---:|---:|---|
| New Meadows PRISM | HOLD, 4 VPD | 10,953 | 10,948 | 356 / 27 | Aug 128, 28 |
| New Meadows gridMET | PASS | 10,957 | 10,956 | 360 / 30 | Jul 227, 29 |
| Mt Wilson PRISM | HOLD, 10 VPD | 10,947 | 10,937 | 352 / 26 | Aug 27, 10 |
| Mt Wilson gridMET | HOLD, 1 temperature | 10,956 | 10,954 | 359 / 29 | Jul 28, 16 |
| Fish Springs PRISM | PASS | 10,957 | 10,956 | 360 / 30 | Jul 117, 30 |
| Fish Springs gridMET | PASS | 10,957 | 10,956 | 360 / 30 | Jun 159, 29 |

Across 65,727 eligible fit rows the two clean builds matched exactly,
including both files' bytes. Read-back passed every mask, date, rank,
depth, lag, support and logical hash check. Maximum absolute errors in
normalized weather units were 4.55 × 10⁻¹³ for PRISM and 7.11 × 10⁻¹⁵
for gridMET. Every center is defined. No singleton or constant component
was observed. The [audit](audit.py) also changed synthetic validation
values and labels, repeated the actual fit path and rejected validation
receipts at the fitter. No fit changed.

## How much support is there?

In each paired column the first count is for fit and the second for
validation. The last column counts validation wet depths strictly below
and above the corresponding month's wet fit range.

| Product and site | Wet >0 | ≥1 mm | ≥10 mm | Solar ratio >1 | Below / above |
|---|---:|---:|---:|---:|---:|
| New Meadows PRISM | 3,548 / 1,254 | 2,606 / 961 | 558 / 137 | 9 / 0 | 1 / 3 |
| New Meadows gridMET | 5,181 / 1,351 | 3,587 / 1,059 | 401 / 161 | 137 / 54 | 0 / 9 |
| Mt Wilson PRISM | 1,920 / 470 | 1,556 / 392 | 696 / 170 | 13 / 1 | 1 / 2 |
| Mt Wilson gridMET | 1,882 / 449 | 1,451 / 367 | 662 / 163 | 0 / 0 | 0 / 3 |
| Fish Springs PRISM | 1,749 / 570 | 1,156 / 349 | 127 / 37 | 21 / 4 | 1 / 1 |
| Fish Springs gridMET | 2,388 / 643 | 1,454 / 420 | 87 / 32 | 0 / 0 | 0 / 2 |

The [monthly range audit](range.json) identifies the 23 out-of-range
wet depths. The seals give upper-rank counts, month/state support and
reconstruction errors. Month/state coverage cannot guarantee support
for arbitrary amounts or histories. In particular, Mt Wilson PRISM's
smallest validation wet cell has just three days.

Across all 72 site/product/month fit comparisons wet days have lower
mean solar energy and smaller diurnal range. The solar contrast holds
in all 72 later comparisons and the range contrast in 70. Wet depth
and solar energy correlate negatively in 72 fit and 66 later cells.
Midpoint residual lag-one correlation is positive in every fit and
later month. This supports retaining amount and prior weather as
experimental conditioning inputs, with uncertainty in rare contexts.

[Development](dev-monthly.jsonl) and [replication](fish-monthly.jsonl)
contain one record per product, site, role and month. Read arrays in the
comparison's columns order. Moisture is Pa for PRISM and percent for
gridMET. Quantiles are 5th, 50th and 95th. Joint counts use inclusive
paired lower and upper marginal tails within each state. Amount
correlations exclude rain itself. Raw lag correlations include rain.
Residual lags use the six [component](contract.py) positions with each
day centered by its own fit cell. Null denotes undefined statistics.
These summaries use all eligible daily rows and adjacent pairs.

## New Meadows endpoint test

Count strict pressure exceedance and exact pressure equality separately.
At Tmax both counts were zero in every case, including the floor
sensitivity. Native gridMET RHmax and PRISM deficits are never replaced.

| Product and period | TD < Tmin | Cold strict | Cold equal | Cold equal after floor |
|---|---:|---:|---:|---:|
| PRISM fit | 3,583 | 7,232 | 138 | 3,721 |
| PRISM later | 1,383 | 2,230 | 40 | 1,423 |
| gridMET fit | 1,631 | 9,326 | 0 | 1,631 |
| gridMET later | 1,086 | 2,567 | 0 | 1,086 |

For gridMET, 85.1% of fit days and 70.3% of later days strictly
exceed saturation at Tmin. Native RHmax reached 100% on 6,320 and
1,508 days respectively. The implied bounded RHmax exceeded native
RHmax on average by 5.82 and 7.18 percentage points. On 3,070 and
1,063 days respectively it reached 100% while native RHmax was lower.
This effect is present on fresh, unfloored weather. It rules out
attributing the A4a frequency to the generator alone from that count.

On a diagnostic copy, flooring TD at Tmin turns every below-Tmin
day into equality without increasing strict exceedance. Implied
RHmax then averages 100% and bias reaches 7.57 and 10.97 points.
Use the pressure counts for saturation. The raw audit field `cap`
counts bit-exact RH of 100 after binary64 multiplication and division.
At pressure equality this can fall one rounding step short. Treat
floor RHmax correlation as undefined because its tiny computed
variation is rounding noise. After replication the reporting code
set this correlation to null in both phases. Comparing all records
against a10c9a7 confirmed that only this field and the dependent
monthly checksums changed. Both fit seals remain unchanged.

For PRISM the implied cold/warm deficits have mean absolute errors
31.37 / 49.53 Pa in fit and 28.92 / 56.05 Pa later. The floor raises
these to 61.89 / 79.17 and 71.12 / 109.47 Pa. No New Meadows endpoint
implies nonpositive pressure from supplied VPD. Mt Wilson PRISM has
one cold and six warm failures during fit, none later. Fish Springs
has none. Preserve the native pairs with supplied scalar TD. Extremum
timing is unknown, so this diagnostic cannot certify an hourly path.

## A4c handoff

Start with New Meadows PRISM. Keep the original precipitation and
storm stream fixed, and use a separate random stream to select one
intact residual vector within supported month/state given depth and
previous weather. Compare gridMET separately. Require explicit handling
of amounts outside observed support, sparse histories, ratios above
one and nonpositive implied pressures. Do not silently discard or
clip them. In particular, hold Mt Wilson PRISM for any consumer
requiring positive endpoint pressure until that path is qualified.
No Forest qualification or production adoption follows. A4d needs
independent evidence beyond these exposed development records.

See [replay and retention](replay.md) for the companion paths, hashes,
source credits and commands.
