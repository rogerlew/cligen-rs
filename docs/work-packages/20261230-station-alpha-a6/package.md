# A6 · Transfer from hourly records to daily half-hour concentration

Base `bd0352b8` on `feat/ghcn`. Development only. Hold validation
and its follow-on HTML report for a separate instruction. Do not
open any later evaluation weather or update the published archives.

## Freeze before fitting

Use only the 118 A1 development USCRN gauges. Rebuild training from
the NOAA 2006–2018 annual files for those gauges. Use 2006-01-01
through 2018-12-28 inclusive (4,745 local dates including three leap
days per station). Intervals end in UTC, shift back five minutes
before applying fixed standard time. Require 288 valid precipitation
bins per day, air above 3 °C in all twelve bins of every wet hour and
no borrowing from adjacent days. Gaps stay missing. A complete month
or year requires all dates. Compare the daily fixture to the matching
subset of A5's training-only table. Use the A1 development sample of
34,056 eligible targets, 2019–2022 with Jan 1–2 and Dec 30–31 excluded.
Only station, date and depth enter requests. Compare against measured
peak and energy after predictions are written. No 2023–25 test outcomes.

Assign whole states in alphabetical order round-robin to five groups.
For each group withhold its entire subhourly history from every donor,
prior and spread fit. Exclude ±7 local days when matching hourly
patterns to subhourly donors. All gauges in the group retain their
own hourly histories for the local fit. Fit the A4 error distribution
on other groups' 2013–18 predictions from their own 2006–12 fits,
with a year boundary buffer. Share that calibration among candidates.
This tests borrowing to stations with hourly histories. Other sites in
the same group are unavailable even as regional neighbors.

Compare the following using the A3 median and A4 two-sided spread.
Use three calendar months, the A2 depth weights and 16 nearest out-of-group
coordinates, with up to 16 contributing gauges backed by a 40-day
wider-network prior. Give this nonlocal
mixture 20 days of weight when local observations are available.

* Region uses the nonlocal curve alone. Native adds measured local
  five-minute peaks as a reference for the information loss.
* Uniform divides each historical hour evenly.
* Bounds transfers a donor's position between half the maximum hour
  and the largest adjacent two-hour sum, the physical limits of the
  half-hour depth given hourly amounts.
* Pulses transfers complete twelve-bin profiles, anchored on the
  first maximum hour and mapping wet-hour ranks on either side. Scale
  each profile to its target hourly mass. Preserve zeros and scan all
  rolling windows within the day.
* Blurred repeats Pulses after a centered three-hour smoother with
  weights ¼, ½, ¼ and reflected boundary mass. This stress experiment
  preserves the daily amount. It does not emulate any particular
  station imputation model.

For both transfer methods use the same 32 closest days in log total,
log maximum hour, log wet hour count, adjacent pair and six-hour shares,
and four surrounding hourly amounts relative to the peak hour. The
neighboring amounts are normalized by peak hour. Exclude the peak
itself from those four coordinates. Use equal member weights within
each day. Average the CDFs before estimating quantiles. The timing of
the future day is never supplied. Retain physical limits during the
historical transfer only. Simulated future days have no hourly inputs.

Prefer lower day-weighted absolute median I₃₀ error and mean loss
across the A4 nine quantiles, with station, year, ≥25, ≥50 and >100 mm
checks, endpoint frequency, interval coverage and fixed-energy bias.
Report costs of discarding subhourly inputs and of distorted timing.
Do not fit to the development scores. Check observed versus assembled
rain support separately in the existing GHCN v4 and SNOTEL v3 archives.
This is an inventory only. No station holdout scoring or generation.

## Pinned counts

Expect 1,347 earlier annual files. On the 559,910 training dates
the A5 training masks give 354 leap dates, 135,478,693 valid bins,
468,294 complete dates and 96,853 warm wet days. The separate A1
development file has 172,044 dates with 164,082 complete, 34,296 warm
wet, 118 leap dates and 34,056 requests after boundary exclusions.
The groups contain 42, 21, 15, 21 and 19 stations.

Pin GHCN to 213,529,709 hours, 8,898,006 local dates, 6,178 leap
dates and 8,895,961 complete dates at 1,077 sites. SNOTEL has
111,898,266 hours, 4,662,470 dates, 3,268 leap dates and 4,662,393
complete dates at 652 sites. Use the existing fixed local calendars
within 1996–2025. Require 24 valid assembled hours per day. For direct
rain require precipitation bit 8 clear in the fill mask throughout.
In GHCN this includes recovered and revised observations.
Use hourly air >3 °C in wet hours as a proxy for the A1 screen.
No new monthly or annual station parameters are estimated.

## Additional development experiment after the direct-hour comparison

Only five assembled SNOTEL warm wet dates have bit 8 clear for all
24 hours. This says little about the cumulative gauge. Across the
652 stations, 105,396,864 of 105,396,865 positive gauge states at
grade ≥2 are within 0.0001 tick of an integer multiple of 2.54 mm.
Before testing this route, count complete intervals separately from
direct readings. Require all 25 grade ≥2 states on the tick grid,
nondecreasing across the day, no Sep 30 resets, and the change
consistent with the assembled daily amount. Count these as potential
inputs only. The gauge and assembled total share sources.

Preserve the six primary fits. As exploratory transfer checks, thin
Bounds to deterministic 20% and 80% subsets of days to test declining
local support. Also emulate an idealized cumulative gauge with 2.54 mm
steps and a deterministic starting phase per
station-day. Use only days with a positive increment, fit at tick
depth, and compare treating steps as exact hourly precipitation
(Ticks) with learning the conditional CDF of true donor fractions
from donors degraded in exactly the same way (Gauge). No within-hour
profile is reconstructed in Gauge. The tick record constrains donor
selection. Its increments reflect threshold crossings. Check
transfer on the same development targets, still at true daily depth.
This experiment isolates precision and loses sub-tick days. It cannot
test instrument drift, catch errors, snowfall, phase misclassification
or the actual SNOTEL reconstruction.

A third, sparse Gauge run caps local tick histories at 34 days per
site, the median consistent SNOTEL support from the inventory. Rank
by a deterministic permutation of station and date without using peak
or amount. Keep fewer if fewer exist. This isolates limited support.
Actual missingness can depend on storm properties. Preserve all preceding fits.

## Implementation and replay

Use the [A1 development fixture](../20261230-station-alpha-a1/package.md)
and the [A5 training cache](../20261230-station-alpha-a5/package.md).
The earlier reader selects only the annual files for A1 sites.
A6 never runs the A5 evaluator. The [calendar preflight](../../../research/ghcn-rs/intensity/a6/prepare.sql)
checks every reconstructed row against A5's earlier training rows.
The [inventory](artifacts/inventory.csv) includes complete months
and years. The native bins are unsigned little-endian hundredths of
mm for warm wet days in station-date order. The reader verifies each
sum and rolling maximum against the pinned days. Source bins only
enter donor profiles and the measured reference.

Run `bash research/ghcn-rs/intensity/a6/replay.sh` at repository root
using Rust 1.95 and DuckDB CLI 2.0.1 with the pinned archives from
[GHCN v4](../20261230-ghcn-rain-rebuild/package.md) and
[SNOTEL v3](../20261230-snotel-porter/package.md). The archive checks
use only read-only inventory queries. No station series or grades
are written. [Inputs](artifacts/inputs.sha256) and the
[forecast](artifacts/forecast.sha256) are pinned separately.
The primary comparison uses the first six rows of the candidate
list in [the Rust implementation](../../../research/ghcn-rs/src/bin/ghcn-alpha-a2/transfer.rs).
The later sensitivity fits preserve those predictions exactly.

The [five groups](artifacts/sites.csv) exclude whole states. For
calibration we fit on donor records through December 28, 2012 and
compute residuals at ≥12.5 mm from January 3, 2013 through December
28, 2018. For station medians, use the entire pre-2019 history from
the allowed gauges. Select 16 neighbors by geographic distance before
checking depth and seasonal support. US23583 has no usable local
training days and occupies one of those 16 places for US21514 and
US21515. The station pool can therefore have fewer than 16 contributors.
See [fold counts](artifacts/folds.csv).

Sort paired days by log depth with a deterministic permutation of
row number to break ties. Scan outward from target depth until the
log-depth term alone cannot improve the 32nd smallest squared distance.
Keep earlier encounters for tied distances. For Pulses, map the first
maximum then proportionally map the rank on either flank, rounding
to the nearest rank. If the donor has no corresponding flank use its
peak hour. Give each member 1/32 weight and apply triangular weights
in log depth within a factor of two. Thin20 and Thin80 use nested
deterministic subsets of 19,372 and 77,479 days. Gauge and Ticks have
72,194 positive increment days, Sparse has 3,968. The assigned
initial gauge offset is a deterministic phase from 0 to 253 hundredths
of mm. One station-day includes all its increments.

The [score script](../../../research/ghcn-rs/intensity/a6/score.sql)
repeats A5's units and nine quantiles. Use absolute median error in
mm/h and average pinball loss in mm/h. Fixed-energy bias compares
sums of measured five-minute energy times the forecast mean rate and
measured rate. Endpoint Brier scores use the exact one probability.
All 374,616 prediction rows passed support, bounds and quantile order
checks. No criteria were tuned on the later years.

## Verification

Workspace formatting, strict Clippy and tests passed. The research
builds passed formatting, strict Clippy and 21 release tests. The
A6 tests include pulse alignment across an hour boundary and dry
gaps, analytical bounds, gauge thresholds and exhaustive comparisons
of neighbor search. The replay reproduced all tables and the forecast
hash. Four Rayon workers produced byte-identical forecasts and fold
counts to the default worker pool. A release run took 8.9 seconds for
all eleven fits on the default pool and 17.4 seconds with four workers.
These times exclude fixture construction and the archive inventories.

Independent reviewer `expanded_review` checked tree `06659f0e` against
`bd0352b8`. All 96,853 warm wet bin sequences matched daily depths,
rolling peaks and physical bounds. Energy agreed within 2.85 × 10⁻¹⁴.
Independent Region, Native and Uniform knot checks across the five
groups matched medians and endpoint probabilities within 6 × 10⁻¹⁵.
The reviewer reproduced the fold counts, tick and sparse histories,
220 metric rows, 120 paired summaries, 1,298 site rows and both archive
inventories. The reviewer clarified the empty neighbor at US23583 and
the distinction between accepted unfilled and original GHCN readings.
The text above and in the results incorporates both findings. No open
review items.

**EXECUTED-COMPLETE for A6.** See the [development results](results.md)
and [A7 plan](validation.md). Stop before validation on the operator's
instruction. The next HTML report belongs to A7.
