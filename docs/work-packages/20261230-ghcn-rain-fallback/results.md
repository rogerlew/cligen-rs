# Fallback when both station precipitation feeds disappear

**Keep F4 as the tested candidate for monthly station statistics, with F6 as the simpler alternative to confirm.** The largest improvement came from calibrating the frequency of wet days and how concentrated the rain is within each day. The extra benefit of neighboring gauges varied across sites. Neither version used a station daily precipitation total.

## Validation on separate dates

The main comparison uses 4,685 completely hidden months at 600 of the 656 additional stations. Every original hour was known. We refit each method on visible observations within a separate period at the same station. No test dates at that station overlap its development window. This tests the calibration procedure, not transfer of fitted coefficients to another station. All seven candidates had identical test months. Values below are mean absolute errors. Smaller is better.

| Input and method | Monthly depth, mm | Wet days | Highest hourly rate, mm/h |
|---|---:|---:|---:|
| F0 · ERA5 | 24.74 | 4.45 | 5.65 |
| F1 · Existing storm draw | 26.54 | 3.18 | 7.13 |
| F2 · Average ERA5 and nearby gauges | 25.87 | 8.61 | 5.85 |
| F3 · Calibrate wet days and depth | 19.90 | 1.97 | 5.99 |
| F4 · F3 with calibrated hourly concentration | **19.90** | **1.97** | **4.77** |
| F5 · F3 with storm timing | 19.90 | 1.97 | 5.05 |
| F6 · Calibrate ERA5 alone | 19.75 | 1.86 | 4.78 |

[Development](artifacts/dev-months.csv) and [validation](artifacts/validation-months.csv) tables include the signed biases and the separate reference cohort. F4 had the lowest combined development error by less than 0.000003 on a scale where ERA5 scores 3. F6 had slightly lower combined validation error in both cohorts. In the reference cohort, F4 had lower depth error than F6, 19.96 versus 20.52 mm. The results provide little reason to expect a consistent benefit from adding gauges.

F4 lowered station mean error relative to raw ERA5 at [411 of 600 stations for depth, 553 for wet days and 416 for peak rate](artifacts/validation-stations.csv). Those counts weight each station equally. The table above weights each month equally. All comparisons use the same stations within each metric.

## What causes the difference?

**Drizzle and volume.** The uncalibrated blend marked 8.48 extra days wet per month and added 11.46 mm on average. Either input can introduce a small amount on an otherwise dry day. F3 uses fully visible days to estimate a local cutoff and rescale retained rainfall. Average bias fell to −0.13 wet day and +1.29 mm.

**Concentration.** F4 raises hourly weights to a fitted power and renormalizes them. This keeps F3's daily totals during full-day outages. The fitted power targets the ratio of summed daily maxima to summed daily depth in the visible record. It reduced peak error from 5.99 to 4.77 mm/h. It cannot place a burst in an hour where both predictors report zero.

**Timing.** During the month masks, [hourly error](artifacts/validation-hidden.csv) averaged 0.13555 mm for ERA5, 0.15135 for the storm draw, 0.13014 for F3 and 0.13681 for F4. F4 improved the peak magnitudes and lost a little hourly accuracy relative to ERA5. These scores include known hours in incomplete months and exclude hours with no observed answer.

## Where it still misses

The [peak split](artifacts/validation-peaks.csv) uses the highest observed hourly amount in each month. In the 1,566 additional-station months above 10 mm/h, F4 underestimated the peak by 7.68 mm/h on average, compared with 13.17 for ERA5 and 4.69 for the storm draw. Its absolute peak error was lower than both. In the other 3,119 months it overestimated peaks by 1.06 mm/h and raw ERA5 had lower absolute peak error. This is a retrospective diagnosis. The true peak cannot select the fallback at prediction time.

We identified [182 months at 65 additional stations](artifacts/validation-unavailable.csv) with no daily total passing the previous alignment screen. F4 reduced errors in all three monthly measures relative to ERA5 and the storm draw. F6 did slightly better on this subset, averaging 19.18 mm, 1.95 days and 3.80 mm/h. This small subset combines unavailable sources and failed alignment. A disqualified daily feed can still have reports.

The experiment simulates missing precipitation at sites with historical observations. It does not validate transfer to stations with no historical rain, loss of the entire regional gauge network or subhourly peaks. Twenty-five candidates lacked enough visible wet and dry pairs for F1, and none supplied an entirely observed test month. Their limited hourly results appear separately. The [validation roster](artifacts/validation-roster.csv) also accounts for fitted stations without usable whole months.

Keep the existing daily-control route where it works. Before replacing the fallback, test F4 and F6 on independent station histories and on partial days with known hourly amounts. Maintain separate measures for rainfall volume, burst magnitude and timing. The original archive and grades remain unchanged.
