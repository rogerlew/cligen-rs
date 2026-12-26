# Temperature verification

Ran on staged tree 879c34c against da07f91. From the campaign root

```sh
cargo test --lib hourly -- --nocapture
cargo test --lib isolated_day
cargo test --lib --no-run
# Use the unit binary printed by the last command, for this run
/usr/bin/time -f 'wall=%e s peak_rss=%M KiB' \
  target/debug/deps/cligen-9994838eb63a16c7 century_air --ignored --nocapture
```

The focused and isolated tests ran via that same binary. Both mappings
matched every H1 reference value within 3.801403636316536e−13 °C,
including the first and last day, dry and masked samples, tied extrema,
both directions of boundary anchors and the year-end cold front. The
first low and high were exact on every day and no sample escaped its
bounds. The independent isolated-day solution agreed to 5e−12 °C.
Flat targets were constant. A flat donor for a nonconstant target and
overflowing donor span failed. Missing columns named both role and column.

The synthetic 1901–2000 inclusive Gregorian benchmark has 36,525
unmasked dates and 876,600 slots. No external observations. Timed
target formation and solve on a single thread in the unoptimized test
build on Xeon E5-2697 v2. Author run 1.281 s, 1.32 s wall, 41,088 KiB
maximum RSS for the test process. Reviewer wall 2.49 s and identical
peak RSS. This is an algorithm cost check excluding Parquet I/O,
generation and publication. No extrapolation to deployment throughput.

Use one pass over validated donors to form targets. Successive constrained
coordinate minima use the updated left neighbor. The final closed
interval projection fixes anchors even if floating arithmetic would
round the stretched maximum. This avoids fitting or choosing endpoints
against validation data. All tests use the full unbroken axis.
