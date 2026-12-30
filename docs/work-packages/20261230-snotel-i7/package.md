# SNOTEL Dsb correction factors from I7

Base 3958b96d on feat/ghcn. Estimate one multiplier per Dsb station from the [SNOTEL climate archive](../20261230-snotel-climate/package.md). Keep the original file, all 513 published Fullhart coefficients, the hourly series and the station windows unchanged. Treat the estimates as a research extension to [I7](../20261229-hourly-peaks-i7/package.md).

## Before prediction

The [station inputs](artifacts/inputs.csv) pin the 26,387,959 consecutive local standard hours at 139 sites. Keep SNOTEL's own 1996–2025 limits, convert to UTC with its recorded offsets and use the 2019 UTC donor epoch when comparing events. The [preflight](../../../research/ghcn-rs/snotel/climate/i7/preflight.sql) requires the archived grades and values, including 195,294 filled air hours, no direct hourly precipitation and all 1,668 empty Dsb peak estimates. Count complete local months including leap days, requiring the next observed or reconstructed hour. Use the original complete-year masks unchanged.

Only for I7, round hourly depth to the original model's hundredths of a millimeter. Of 3,999,361 positive hours, 115 round to zero. Use six dry hours at both event edges and require both hourly temperature endpoints above 3 °C for each wet interval. This is a conservative liquid proxy. Disqualify a month when any wet hour, including look-ahead, belongs to a cold or censored event. Keep complete dry months. The [independent SQL mask](../../../research/ghcn-rs/snotel/climate/i7/support.sql) gives [9,015 eligible months](artifacts/support.csv), 7,043 with positive hourly peaks, 24–128 wet months per station. No pooled station fallback is needed.

## Estimator and gates

Use only the 31,818 frozen USCRN development storms. Reuse the existing 64-neighbor search with the seven-day time exclusion, seed 20261229, 256 draws and the multiple-pulse allocation. Assign rolling 30-minute windows to their start month on the five-minute grid. Follow I7 by averaging year-month maxima by calendar month in each member before taking the ensemble median. Estimate a station factor as the ratio of summed calendar-month estimates to summed hourly controls, weighting both by eligible year-month counts. A ratio of sums avoids dividing by dry or very small monthly peaks. Report the ensemble spread of pooled member ratios separately.

Apply this single station factor to the unrounded hourly peak climatology for each of the 12 months, retaining the separate liquid-only diagnostics. This extrapolates to mixed and frozen periods. Keep Fullhart provenance null on Dsb. Require serial and parallel equality, agreement of Rust and SQL masks, mass conservation, finite positive factors, no change to non-Dsb parameters or hourly data, and independent review before publishing.

## Results

The [station factors](artifacts/factors.csv) range from **1.6177 to 2.0364**, with median **1.8422** and mean 1.8406. The [eight states](artifacts/states.csv) have medians from 1.7786 in Washington to 1.8971 in California. The 29,262 storms used for the eligible months are reconstructed from SNOTEL forcing. Zero Dsb stations have directly reported hourly PRCP.

The [785 station and calendar-month estimates](artifacts/months.csv) include 91 with zero mean fixed-hour maximum. The median station contributes five distinct calendar months, with a range of three to twelve. Hagans Meadow, California (508:CA:SNTL) has the only ratio over two. For example, its eligible August years average 2.4364 mm/h at the hourly resolution and the I7 half-hour estimate is 5.1122 mm/h. A 30-minute window can draw rain from both sides of an hourly boundary. We checked every calendar-month ensemble summary against twice the mean maximum adjacent-hour depth, including the forward hour.

Use `stations.mx30_factor` for the active multiplier. `stations.fullhart_factor` remains specific to the published table. `i7_factors.member_p05` and `member_p95` describe variability among pooled member ratios. They do not include uncertainty from imputation, phase, model bias, or the limited set of eligible seasons. The reported factor uses the monthly ensemble medians and is not a percentile of the pooled ratios. The original [I7 evaluation](../20261229-hourly-peaks-i7/results.md) found a negative bias in held US states. These station estimates have no independent subhourly validation at SNOTEL. In particular, a winter parameter inferred from summer storms does not establish the intensity of rain falling on snow.

### Access

Open `docs/work-packages/20261230-snotel-i7/raw/snotel-climate-i7.duckdb` read-only in DuckDB. The separate v1 file retains the original nulls.

```sql
SELECT station, name, state, mx30_factor, eligible, wet,
       calendar_months, member_p05, member_p95
FROM stations JOIN i7_factors USING (station)
ORDER BY station;

SELECT month, mx1_mm_h, mx30_mm_h, mx30_method
FROM monthly JOIN stations USING (station)
WHERE station = '508:CA:SNTL' ORDER BY month;
```

### Reproduction

Run `bash research/ghcn-rs/snotel/climate/i7/replay.sh` at repository root. The [script](../../../research/ghcn-rs/snotel/climate/i7/replay.sh) reads the original [climate database](../20261230-snotel-climate/package.md) and development donors from the I6 staging directory under `docs/work-packages/20261229-hourly-peaks-i6/raw/locked/stage`. Set `I6_STAGE` to use another verified copy. Only the roster of event counts and the development hourly and five-minute files enter the training library. No reserved precipitation or comparator answers enter this workflow.

The [Rust implementation](../../../research/ghcn-rs/src/bin/ghcn-snotel-i7.rs) uses I7's rainfall-only multi-pulse donor model. Keys use one million plus the numeric SNTL identifier, unique in this panel, and the event margin's UTC hour since 1980. The seven-day exclusion uses the 2019 donor epoch, including signed offsets for earlier storms. Donors and member selection remain fixed across thread counts. The second archive is a copy-on-write clone where supported. Other filesystems require space for a full copy. Replaying verifies an existing v2 instead of replacing it.

### Verification

The [checks](artifacts/checks.txt) passed. All 139 station factors use their own paired evidence. The serial and ten-worker runs produced byte-identical masks and parameter tables. Prediction took 1.78 seconds with ten workers and 7.21 seconds with one. The complete cached rebuild including both predictions, input verification, the copy-on-write database update and full hourly comparison took 44.53 seconds. All 111,898,266 hourly rows matched by position and full-row hash. All 6,156 original Fullhart peaks and every other monthly field matched v1. V2 now has all 7,824 peak estimates.

Formatting, Clippy with warnings denied on all targets and tests passed in the GHCN research crate and root workspace (395 passed, ten ignored). Independent reviewer `snotel_archive_review` verified the 118-site donor library, calendar and phase rules, ensemble aggregation, paired masks, all 139 ratios and all 1,668 newly populated peaks against the original daily maxima. The reviewer confirmed unchanged hourly signatures at all 652 sites, checked Hagans Meadow against adjacent-hour depths and highlighted the 44 stations with fewer than five distinct eligible calendar months. Treat the winter application at those sites especially cautiously.

**EXECUTED-COMPLETE**. Independent review of `3958b96d..55cfd240` found no blockers. The reviewer also verified the replay and independently matched all 4,662,394 daily control rows and 4,662,470 daily weather rows.
