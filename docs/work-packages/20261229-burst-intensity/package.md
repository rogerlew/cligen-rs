# Burst intensity and sensitivity to the observation clock

Development diagnostic on `feat/ghcn` from `6ce5378`. Follow the
[continuity experiment](../20261229-storm-continuity/results.md).
Keep I3 and C0–C5 frozen. Use only the verified development run. No new
inputs, confirmation data, weather interpolation or production changes.

## Preflight and comparisons

Pin the original 2,761 heavy wet pairs at 108 sites. The 494 observed
bursts include 40 I3 underestimates strictly greater than 20 mm/h.
The other severe underestimate occurred on connected rain. Report
these groups separately. Preserve the original earliest peak and
neighbor tie rules and fifteen-minute separation rule. Reuse the
[I2 development masks](../20261229-hourly-peaks-i2/package.md) and
[I3 donor restrictions](../20261229-hourly-peaks-i3/package.md).
The 35,016 UTC hours from 2019-01-01 include leap day and stop before
2022-12-30. Padded event spans lie in [43,34967). No calendar filling,
monthly inference or annual parameters.

1. On the original clock, compare the whole-event peak with the
   distribution among I3 burst draws. Check actual versus median, 95th
   percentile and maximum. Keep the full 64-donor maximum as a check
   on the 256 resampled members. Count how many distinct donors can
   reach the observation. Compare the shared-boundary peak to the
   whole-event peak. Record C0 and C1 estimates on the original clock.
2. As an outcome-informed diagnostic, give equal mass to draws with
   the observed burst status. For an empty subset retain I3. Compare
   medians and CRPS with I3. This isolates the effect of perfect binary
   identification under the current within-class weights. It is neither
   a deployable predictor nor an optimum over arbitrary weights.
3. Reaggregate the same measured rain at all twelve five-minute clock
   offsets, holding the original cohort fixed. Use complete intervals
   inside the six-hour dry margins. Preserve event membership, total
   and rolling peak. Use six zero slots on each side of the wet core as
   feature padding only. Keep the original event key and original span
   for resampling and donor exclusions. Hold the hourly donor library
   fixed and rerun I3 nearest-neighbor selection on each new hourly
   query. Repeat with the original 64 donors in their original order
   to isolate the effect of changing the query during reconstruction.
   Require exact unshifted donor identity and I3 replay. Weather changes
   cannot be realigned from hourly means, so C0 and C1 stay on the
   original clock.

Report pooled paired diagnostics, including the prevalence and persistence
of severe misses, changes to the maximum hour and the observed burst
label. Distinguish new misses from retained misses. An event can leave
the wet-pair or heavy subset. Do not count offsets as independent storms
or choose a preferred offset after scoring. Selecting the original worst
misses induces regression to the mean. Check all events and each offset
as an anchor before attributing changes to clock placement.

## Replay

From the repository root, use the verified NOAA USCRN development
cache from the [continuity replay](../20261229-storm-continuity/package.md#replay-and-provenance).
The default input is that package's `raw/verified`. To regenerate it
in a new directory, run the two commands below with a new path.

```sh
export CONTINUITY_RUN="$PWD/docs/work-packages/20261229-storm-continuity/raw/new-run"
bash research/ghcn-rs/intensity/continuity/replay.sh "$CONTINUITY_RUN"
bash research/ghcn-rs/intensity/burst/replay.sh
```

The last command alone suffices with an existing cache. It checks the
I2 partitions, I3 donor, draw and score files, derived input hashes and
the C0–C5 receipt. It reruns the original classifier to check byte
identity, then runs `ghcn-storm-continuity INPUT OUTPUT --burst` in
parallel and serial. Rust and Polars handle all reconstruction and
scoring. DuckDB checks the original predictions and produces the tables.
The default output is a fresh directory under this package's ignored
`raw/`. The optional first argument overrides this path.

Each row of `clock.parquet` represents one event and offset in minutes
past UTC. The JSON sidecar and [digest](artifacts/output.sha256) pin the
output. Peak magnitudes are integers in 1/36,000 mm/h, `h100` is depth
in 0.01 mm and CRPS is in mm/h. Missing burst quantiles or donor maxima
mean empty support. The maximum across all draws is always defined.
Use inverse empirical CDF quantiles. The oracle matches burst versus all
other statuses, including dry neighbors. The fixed-donor sensitivity
uses the unshifted donor IDs and the same counter for each draw. Both
arms use I3's whole-state exclusion, 150 km buffer and seven-day embargo.

[Findings and independent review](results.md)
