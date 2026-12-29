# Heavy-storm diagnostics · I3 after I6

Base `3092daa` on `feat/ghcn`. The question concerns individual
events whose maximum fixed-clock hour exceeds 10 mm, with equality
excluded. This differs from grouping by the calendar-month average
of yearly hourly maxima in [I7](../20261229-hourly-peaks-i7/results.md).
Use already scored [I6](../20261229-hourly-peaks-i6/results.md) panels.
This is exploratory analysis after seeing the scores. No fitting,
new confirmation, changes to the generator, parameters or forecasts.

## Replay

Run `bash research/ghcn-rs/intensity/heavy/replay.sh` at repository
root with DuckDB CLI 2.0.1 and shasum. Optional arguments specify a new
run directory, an existing I6 run and an I3 run. Defaults use the local
I6 `raw/locked` and I3 `raw/run`. On a fresh workspace first reproduce
[I3](../20261229-hourly-peaks-i3/package.md#replay-and-representation)
and [I6](../20261229-hourly-peaks-i6/package.md#replay-and-provenance)
with I2 measurements. See the [NOAA USCRN and DWD attribution](../20261229-hourly-peaks-i2/package.md#source-rules-and-attribution).
German data © 2024 Deutscher Wetterdienst CDC, [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).
The new summaries derive from the filtered scores and hourly data.

The script checks 282 hourly inputs, metadata, development scores,
I6 forecast and score digests, then verifies the six tracked CSVs.
No native reference series are opened. The analysis reads fixed-hour
inputs, station metadata and frozen outputs. German scores use the native
one-minute target. The matched German grid and recurrent U.S. subset
would double count storms, so neither enters these tables.

## Reading the results

The signed error in mm/h is I3's ensemble median rolling half-hour rate
minus the gauge rate. We verify the median, direction of each miss outside
the 5–95% interval and all 256 draws per storm. Negative errors mean
underestimation. A storm here is a gauge event. Nearby gauges can share
weather systems. Results are event weighted except where stated.

- [Errors](artifacts/errors.csv) ranks by absolute error within each
  sample, breaking ties by event key. Drop the largest one, ceiling of
  1% or ceiling of 5% in either direction. This measures influence and
  provides no reason to discard extremes. `low20` and `high20` count
  errors strictly beyond −20 and +20 mm/h.
- [Patterns](artifacts/patterns.csv) uses `A` for the larger of the
  preceding and following hourly depths divided by H, the largest
  fixed-hour depth. Use its earliest occurrence for ties. Strong means
  strictly above 0.5. `R` gives the finer split, upper endpoints inclusive.
  `H` adds hourly intensity bands (10,20), [20,30), [30,∞). `Z` flags
  measured half-hour depth greater than H. This requires a window
  crossing an hour boundary, possibly elsewhere in the event. The other
  storms may also have crossed. This diagnostic uses the answer.
- [States](artifacts/states.csv), [sites](artifacts/sites.csv) and
  [within-site contrasts](artifacts/paired.csv) separate geographic
  composition from event mix. For the paired comparison require at
  least five events per group within a station. Each station gets one
  vote regardless of the number of storms. The combined U.S. rows
  describe the two test samples together, without population weighting.
- [Examples](artifacts/examples.csv) reports five extremes in each
  direction per panel. Dates use the earliest maximum fixed hour at
  I2's fixed local standard offset. `prob` is the fraction of draws
  meeting the boundary criterion.

## Accounting for the peak error

Let A be rolling 60-minute depth divided by H and C be twice the rolling
30-minute depth divided by rolling 60-minute depth. Then the peak rate
is H × A × C with H expressed as the fixed-hour rate. For forecast f
and observation o, partition the signed difference exactly as

```text
alignment     = H (Af − Ao) (Cf + Co) / 2
concentration = H (Cf − Co) (Af + Ao) / 2
```

Average these terms over all members tied at the median peak. Check
their sum against each frozen error. This symmetric split attributes
the product interaction equally. It cannot identify a unique physical
cause. A and C use event maxima that can occur at different times.

The donor frequency uses the original measured peak of each of the
64 distinct I3 neighbors relative to its own hourly maximum. The draw
frequency measures the reconstructed event against its own hourly
maximum. Resampling, wet-hour rank mapping and depth scaling all
intervene. The difference does not isolate a single algorithmic step.
See [findings](results.md).
