# A8 · Realized storms, design locked before generation

Base `e1b0918f` on `feat/ghcn`. Keep the [A7 fit](../20261230-station-alpha-a7/package.md),
production generator, contracts and databases unchanged. This is a research
experiment. A daily CLIGEN row specifies duration D, relative peak time t
and peak/mean ratio r. It does not uniquely specify a hyetograph. Test one
explicit reconstruction for both methods. Do not infer WEPP output.

## Two paired experiments

1. Use A7 strict warm days on the common measured and adjusted MX masks
   (30,504 national, 4,938 external). Supply observed depth, month and
   station. Keep training through 2022-12-28 and A7's state exclusions.
   Draw 64 realizations per day for Bounds (midpoint stratified ranks)
   and both MX inputs (sequential CLIGEN wet_day_duration and storm_block,
   one k7 stream per method and station, no melt). Share peak times.
   Score measured five-minute concentrations, kinetic energy, their product,
   wet span, wet minutes and timing. Define relative timing by the first
   maximum bin midpoint relative to the first through last wet bins.
   Report tiny (<1 mm), ≥25, ≥50 and >100 mm, days with ≥60 dry minutes
   between wet bins, panels and leave-one-test-year-out sensitivity.
   Primary comparisons use mean absolute errors of predictive medians
   and bias in summed energy × I30 from ensemble means. Report station
   wins and paired gauge bootstrap uncertainty. These dates have been
   studied before. No new blind claim.
2. Use all A7 gauges matching GHCN v4 WBAN and position within 0.01°
   (22 primary, 104 replication, 16 Alabama). Use their reconstructed
   monthly weather and hourly MX.5P × Fullhart. These retrospective
   inputs include test years. Run full mode 5 with no interpolation,
   2001 start, burns 0, 131071, 262147. Run 30 and 100 years separately,
   checking exact prefix identity. Pair all daily weather, use a separate
   reproducible uniform rank for Bounds per station, burn and date.
   Change profiles only for positive rain with generated Tmin >3°C.
   Retain other rows intact, count them and report warm-only annual
   sums and maxima, duration, phase selection and timing. Include zero
   years. Compare horizons, burns, stations, heavy rain and endpoint
   frequency. Assess stability, not century return levels. Never add
   counts across nested runs. The synthetic and observed phase screens
   differ and the short observed record cannot validate return periods.

## Realization

Estimate a common TimePk CDF in 12 equal intervals from the first maximum
hour midpoint in the wet-hour span of each strict A7 training day, with
one count per interval as smoothing. No validation timing enters the CDF.
Use type II (154.94 mm/h) as a common stress limit, not a regional
classification. Preserve legacy duration, peak ratio and time. For both
branches fit a continuous two-sided exponential. On each limb the rate
is peak × exp(−k x) where x runs from zero at the apex to one at the
edge. Solve r = k/(1−exp(−k)). The maximum rolling fraction for window w
is (1−exp(−k min(w/D,1)))/(1−exp(−k)). Check it against integrated bins.

For Bounds evaluate the A7 inverse CDF at depth rounded to the nearest
0.01 mm (minimum one unit). Preserve unrounded volume. Use the single
draw for both duration and peak. Start at r=3.99 and invert the fraction
at w=0.5 h for duration. Use exactly 0.5 h at one. If D exceeds 24 h,
hold D at 24 and solve for r. Apply the 1.01 ratio floor and type II
ceiling, lengthening D if even the floor would exceed the ceiling.
Report binding constraints and lost concentration. Do not tune after
seeing results. Preserve a zero-rate exterior and integrate on a fixed
five-minute grid starting at the storm origin. Use rolling six-bin I30
and Brown–Foster energy on that grid for both branches and observations.
Report continuous I30 separately. Check volume to 1e−8 mm or tighter,
finite nonnegative rates, valid timing and rolling limits, and exact
prefix identity. Compare annual maxima and energy without promotion
based on pooled sums alone. A mismatch in duration, energy, endpoint
frequency or tails must remain visible even if central intensity improves.
