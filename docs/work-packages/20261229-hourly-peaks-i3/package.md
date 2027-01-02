# I3 · What can hourly rain tell us about a storm?

Base `f6edff1` on `feat/ghcn`. This development experiment compares uniform
rain against two rainfall-only controls under the [I2 scoring rules](../20261229-hourly-peaks-i2/artifacts/evaluation.md).
No weather features, holdout reference or generation changes. An
out-of-state development gain can nominate a control for I4. It cannot
pass the independent spatial gate.

## Preflight and validation design

Require exactly the 236 hashed I2 `dev` files. The 118 USCRN gauges
cover 36 states, 31,818 events, 591,043 padded hour positions and
159,075 wet hours. The [I2 calendar and masks](../20261229-hourly-peaks-i2/package.md)
apply unchanged. Offsets are hour starts since 2019-01-01 UTC, through
the end-exclusive development cutoff at hour 35,016. Keep the 2020
leap day. Each trajectory includes six observed dry hours on either
side. Keep gaps between events unknown. No inference about monthly or
annual completeness or extrapolation beyond the event.

Leave one entire state out. Remove all training sites within 150 km of
any development site in that state. Exclude donors whose padded intervals
overlap the target interval extended seven days in either direction.
There are no storm system IDs. This conservative time buffer reduces
shared-system leakage without asserting independence. State, position
and time only control eligibility, keys and resampling. Never use
temporal, spatial, external or GHCNh confirmation records.

## Fixed candidates before fitting

1. **Uniform** divides each hour evenly. Repeat the same member 256 times.
2. **Single width** samples a whole donor event and uses one characteristic
   width, the mean number of wet five-minute bins per wet donor hour,
   rounded to the nearest bin. In each wet hour place one rectangular
   pulse of that width as close as possible to the matched donor hour's
   rainfall centroid, constrained to that hour.
3. **Multiple pulses** uses the same draws but retains each matched donor
   hour's complete twelve-bin profile, scaled to the supplied hourly depth.
   This is the primary candidate. The single-width model tests the effect
   of simplifying the donor profile.

Rank eligible storms by squared Euclidean distance in a fixed feature
space. Use natural logs of maximum hourly depth, total depth, wet hours
and elapsed hours. Add the largest 3-, 6- and 24-hour shares, longest
wet run divided by wet hours, and the six neighboring hourly depths at
lags ±1, ±2 and ±3 divided by maximum hourly depth around its earliest
occurrence. Use unweighted coordinates. Break ties by a stable shuffled
donor key. Select uniformly with replacement among the nearest 64.
Map wet hours in order on either side of the earliest maximum by
proportional wet-hour rank anchored on that maximum. One donor drives the
whole trajectory. When lengths differ this can skip or reuse donor
hours. An unmatched flank uses the peak hour. All records have complete
rain. Fail on an insufficient training pool.

Use 256 draws keyed by seed 20261229, WBAN, padded start and member.
Preserve exact hourly volume in 360,000 ticks/mm. Use cumulative integer
rounding within each hour and a constant minute rate within each
five-minute bin. Use every possible minute start for rolling windows.
With piecewise constant bins the rolling depth is linear between
five-minute boundaries, so the first maximizing boundary gives the
earliest maximum. Verify against exhaustive minute scans.

## Evaluation

Freeze the pooled empirical development I30 95th percentile before
scoring. Use strict exceedance. Never use the threshold for fitting.
Keep predictor selection independent of answer data and score serialized
forecasts in a separate invocation. Use the empirical median for point
metrics including earliest peak start, number of wet minutes, alignment
and concentration. Report mean signed error as forecast minus observed,
MAE, inclusive central 90% coverage, width and Brier score. Compare
the point timing estimate to every actual maximizing five-minute start
as well as to the earliest one.

Follow the frozen paired bootstrap, both block lengths and leave-one-state
sensitivity for CRPS gains against uniform. Show state and intensity
breakdowns. Use first wet UTC hour for block membership. Keep observed
tail metrics conditional on events exceeding the threshold. Sites with
no such events do not enter the equal-site conditional mean. Report
strata separately when gauge discretization can dominate small amounts.
No claim about atmospheric, Forest or station benefits.

## Replay and representation

From the repository root with the [I2 cache](../20261229-hourly-peaks-i2/package.md#replay)
available, run the following command.

```sh
bash research/ghcn-rs/intensity/i3/replay.sh
```

Optional arguments are a new run directory and the I2 fixture path.
The [script](../../../research/ghcn-rs/intensity/i3/replay.sh) stages
only `hourly/dev` and `reference/dev`, verifies every digest, checks
the [threshold](artifacts/threshold.json) and runs the standalone
[Rust binary](../../../research/ghcn-rs/src/bin/ghcn-storm-rain.rs)
in three processes. All data files and Parquet sidecars stay in
ignored `raw/`. The [output hashes](artifacts/outputs.sha256) identify
the exact development run.

- `index` uses only hourly files and station information. The key is
  numeric WBAN shifted left 32 bits plus padded start hour. Ordered
  `neighbors.parquet` rows contain the 64 donor row indices, zero-based.
- `predict` validates all donor exclusions and loads development profiles
  for reuse as training observations across folds. No target profile
  enters its prediction. After seed XOR, the SplitMix64 finalizer mixes
  the key for tie-breaking. For each draw shift the key eight bits,
  append the zero-based member and set bit 62 before seed XOR. The
  high six output bits index a donor. Bootstrap counters instead use bit
  63 with separate site and time streams per replicate.
- `draws.parquet` stores each member's single then multiple pulse
  summaries, each comprising rolling 30- and 60-minute depths, earliest
  peak minute and wet minutes. Depth is in 1/72,000 mm per five-minute
  bin, numerically equal to the constant minute depth in 1/360,000 mm
  ticks. The `first` column retains both full trajectories for member
  zero, including dry margins. Regenerate any other trajectory from
  the key, donor list and I2 training profiles. Uniform needs only the
  hourly series.
- `score` reads the pinned forecasts and development observations.
  `scores.parquet` contains per-event diagnostics. `h100`, `p30_100`
  and `p60_100` are observed depths in 0.01 mm. Peak errors and
  interval widths are mm/h. Timing and wet duration errors are minutes.
  The [SQL audit](../../../research/ghcn-rs/intensity/i3/report.sql)
  independently checks donor geography, time, serialized allocation
  and score keys. An [isolation test](../../../research/ghcn-rs/intensity/i3/isolation.sh)
  changes only Alaska's within-hour training profiles in a scratch copy
  and checks the effects by fold. See [results](results.md).
