# Estimating the maximum half-hour rate anywhere in a storm

Development experiment on `feat/ghcn` at `d04413d`. Follow the
[clock investigation](../20261229-burst-intensity/results.md). The
operator prioritizes rate over time. Estimate Y, twice the maximum
rolling 30-minute depth anywhere in the event, in mm/h. No target hour,
burst label, measured peak time, timing loss or trajectory selection.
Keep I3, station parameters and generation unchanged.

## Preflight and fixed design

Use the [continuity development cohort](../20261229-storm-continuity/package.md).
The verified input has 2,761 original heavy wet pairs at 108 USCRN
gauges. Local hourly weather is complete for 2,701 pairs. Use the
original I2 35,016 UTC hours from 2019-01-01 to 2022-12-30 exclusive,
including leap day, original liquid screen and six-hour observed dry
margins. No monthly or annual estimates. Reuse the checked clock
transformation and masks. No other source, confirmation panel or
imputed value. Retain I3 on the other 29,057 development events.

Hold out the same state and 180-day blocks in 266 folds, with the
150 km spatial buffer and seven-day time embargo. Every version of a
storm stays in its original fold. Only original hourly inputs enter
held predictions. Compare four direct rate distributions.

| Model | Rain training | Weather adjustment |
|---|---|---|
| R0 | Original | None |
| R1 | Twelve five-minute alignments | None |
| R2 | Original | Original clock |
| R3 | Twelve five-minute alignments | Original clock |

Give every storm equal total training weight, preserving all shifted
versions of the original population, including lighter and isolated
ones. Let H be the wettest clock-hour depth expressed as an hourly
rate. A half-hour peak rate is at least H and cannot exceed twice
the largest sum of any two consecutive hours. The upper bound uses
the entire storm. Fit a conditional CDF for Y/H over [1,4] with
spacing 0.005. Fit ridge least squares on cumulative threshold indicators
for the nearest grid value. Use training means and population deviations,
clamp at four standard deviations and penalize mean squared error with
0.02 times squared slope norm. Use an unpenalized intercept for rain.
Pool adjacent decreasing CDF levels, clip to [0,1] and put any mass
above the event bound at that bound. Report inverse CDF quantiles.

Rain features use C0 morphology and the largest neighboring two-hour
sum relative to H. Add signed changes in temperature, dew point and
vapor pressure deficit across the two transitions around H, as in C1,
and interactions with the neighboring rain ratio and side. Regress
original-clock CDF residuals on the training weather with the same
penalty and no intercept. Missing weather returns the rain model
exactly. Never shift weather means or use the observation to choose
an alignment. Use the unprojected CDF in fitting the residual.

## Evaluation

Primary augmentation contrast R1 against R0. Repeat for R3 against
R2. Compare with frozen I3, C0 and C1 on identical original keys.
Use [I2](../20261229-hourly-peaks-i2/artifacts/evaluation.md) equal-site
peak CRPS, median MAE and bias, pooled scores, 90% interval coverage,
strict 28 mm/h exceedance Brier score and observed-tail bias. Report
both signs of errors exceeding 20 mm/h, including new misses and
recovery of the original 40 severe burst misses. Use paired 2,000
site and common UTC block resamples at seven and fourteen days and
state omissions. Require at least 5% lower equal-site CRPS with
positive lower 95% limit, no pooled reversal, no worse tail Brier or
absolute tail bias, and coverage error worsening by at most one
percentage point. Check MAE before recommending a point estimate.
Use development evidence only. A predicted rate alone cannot provide
an hourly or subhourly hyetograph.

## Replay and attribution

From the repository root use the verified
[continuity cache](../20261229-storm-continuity/package.md#replay-and-provenance)
under that package's `raw/verified`. Set `CONTINUITY_RUN` to the
absolute path of another verified run if needed. Rebuild from the
pinned national development archive and I3 and I4R outputs with

```sh
export CONTINUITY_RUN="$PWD/docs/work-packages/20261229-storm-continuity/raw/rate-input"
bash research/ghcn-rs/intensity/continuity/replay.sh "$CONTINUITY_RUN"
bash research/ghcn-rs/intensity/rate/replay.sh
```

With the cache available only the last command is needed. It creates
a new local output directory and accepts an optional new path. For
quick iterations after building, invoke

```sh
target/ghcn-rs/release/ghcn-storm-continuity "$CONTINUITY_RUN" "$out" --rate
```

Here `out` names a new directory. The standalone Rust research
binary uses the project’s I3 reconstruction, continuity folds,
bootstrap and clock transformations. Polars reads and writes Parquet.
DuckDB audits the original scores, bounds and fallback and prepares
the tables. NOAA USCRN supplies the measurements. Local weather is
derived from complete hourly averages as in
[I4R](../20261229-hourly-peaks-i4r/package.md). No new model dependency.

The full script verifies 236 I2 partitions, the I3 predictions and
the continuity cache. It reruns the original classifiers and compares
the Parquet, folds and bootstrap results byte for byte. It runs the
rate experiment with Rayon and a single worker and compares both to
the [output receipt](artifacts/output.sha256). The ignored
`rate.parquet` and JSON sidecar contain event keys, availability,
bounds, the median and 5th and 95th percentiles in mm/h, probability
above 28 mm/h and CRPS in mm/h. Quantiles come from the projected
distribution. The score uses the continuous measured value, without
rounding it to a training bin.

[Results and review](results.md)
