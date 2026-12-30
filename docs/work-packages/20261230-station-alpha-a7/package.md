# A7 · Forward validation of hourly transfer

**EXECUTED-COMPLETE** · [Interactive report](report.html) · [Station results](artifacts/stations.csv) · [Paired differences](artifacts/comparisons.csv)

Start `10fea0d8` on `feat/ghcn`. The operator authorized the
[frozen A6 plan](../20261230-station-alpha-a6/validation.md).
Keep A5 and production unchanged. Publish an offline follow-on report.

## Preflight protocol

Rebuild all 143 USCRN plus 16 Alabama-USRCRN gauges from the two
existing NOAA caches. Verify identity, position, clock and five-minute
precipitation and air minima against I2 in 2019–25. The Alabama
records were inventoried in I2 and classified outside its event study.
Use available local histories from 2006 through December 28, 2022.
Keep gaps, require all 288 rainfall bins per local day and all calendar
dates within complete months or years. Every UTC interval end refers
to the preceding five minutes. Use fixed standard time. Expect 7,304
local dates including five leap days per site through December 30,
2025. Check all 1,044,472 national dates against A5, including 908,562
complete days and 30,927 strict warm wet requests. Check external
counts separately and pin the whole inventory before model fitting.

Use the A1 strict thermal rule for training and test labels. For
sensitivity use just the last five-minute temperature in each wet
clock hour as a proxy for an hourly reading, retaining the >3 °C rule.
Change the local history only. Preserve strict donor, spread and
evaluation samples. Report changes in eligibility on both sides.
For the Alabama check count months and years with complete history
and use all complete warm wet training days per the USCRN rule.

Use the same state exclusions, depth knots and donor order policy as
A6. Sort training rows by station and date independently of requests,
keep A6's 118 station indices first and the 2006–18 calibration donors
in their original order. Exclude the target state even outside the
five groups. Use one vote per measured local day or 1/32 per analog.
Freeze inputs, scores, configuration and executable hashes before
forecasting and freeze predictions before scoring. Use 2,000 paired
station bootstrap samples (seed 20261230), reporting percentile
intervals on mean differences. Keep each gauge's entire sequence
together. Never treat the year panels or overlapping cohorts as
independent replicates.

## Pinned observations before forecasting

All 159 WBAN identities, UTC intervals, coordinates and offsets pass.
Rebuilt 2019–2025 five-minute rainfall arrays and hourly minima agree
exactly with I2. No position or offset exclusions. National rows match
A5. Alabama has 116,864 dates, 106,306 complete days and 30,897,019
valid bins. Each external site has at least 138 complete training
months and one complete calendar year. Training includes 184,114
strict warm wet days, or 186,911 with the hourly thermal proxy.

| Panel | Gauges | Training warm wet | Strict test | Proxy test |
|---|---:|---:|---:|---:|
| Primary | 25 | 26,418 | 5,021 | 5,110 |
| Replication | 118 | 131,210 | 25,906 | 26,517 |
| Alabama | 16 | 26,486 | 4,938 | 4,957 |

All sites map to published I0 coefficients. No transfer or MX
evaluation uses the additional test days from the hourly proxy.
Use monthly MX rates based on all complete months, including dry
months. Use A5's eligibility rule for both MX paths. Report the
practical comparison on the intersection. Keep empty cells visible.

## Results and decision

Carry Bounds forward for observed hourly records. Retain the regional
curve where local evidence is absent. The comparison fixes daily depth
and month and predicts the distribution of the wettest half-hour rate
(I₃₀). No test-day hourly profile enters a forecast. We withheld
2023-01-03 through 2025-12-30 from transfer development, leaving five
unused days between training and testing. A5 previously reported
national outcomes for these years. Alabama is a separate external check.

The table gives [mean absolute errors](artifacts/metrics.csv) of the
predicted median in mm/h on all strict warm wet days. The last column
is the regional error minus hourly error, with a paired 95% station
bootstrap interval. The national row combines the first two panels.

| Panel | Scored / candidates | Days | Regional | Bounds | Five-minute | Error saved |
|---|---:|---:|---:|---:|---:|---:|
| Primary | 25 / 25 | 5,021 | 2.524 | 2.368 | 2.333 | 0.156 [0.063, 0.257] |
| Replication | 116 / 118 | 25,906 | 2.708 | 2.463 | 2.451 | 0.244 [0.173, 0.318] |
| National | 141 / 143 | 30,927 | 2.678 | 2.448 | 2.432 | 0.230 [0.165, 0.298] |
| Alabama | 16 / 16 | 4,938 | 4.032 | 4.010 | 3.991 | 0.022 [−0.012, 0.054] |

Bounds recovered 81.5% of the primary improvement available with
five-minute history. It improved 20 gauges, tied three and lost two.
Equal weight per gauge gives 0.120 [0.056, 0.195] mm/h saved.
Nine-quantile loss fell from 0.544 to 0.515 mm/h. The five-minute
reference scored 0.509. Pulses scored 0.516 and uniform rain scored
0.747. Taper preserved the median and increased loss slightly. The
hourly temperature proxy changed national error by −0.001 mm/h.
The small difference from Region in Alabama remains uncertain.

Both MX.5P methods qualified on the same 35,442 dates. The measured
version uses rolling half-hour maxima. The practical version applies
the [I0 coefficient](artifacts/factors.csv) once to the hourly monthly
parameter. Both keep A5's monthly conversion and sampler.

| Matched panel | Gauges | Days | Measured MX | Adjusted MX | Bounds | Wins over measured |
|---|---:|---:|---:|---:|---:|---:|
| Primary | 22 | 4,707 | 3.164 | 3.226 | 2.395 | 19 |
| National | 138 | 30,504 | 3.403 | 3.470 | 2.458 | 134 |
| Alabama | 16 | 4,938 | 5.342 | 5.436 | 4.010 | 16 |

Primary error relative to measured MX fell by 0.769 [0.517, 1.007]
mm/h. Nine-quantile loss fell from 0.761 to 0.519. National error
fell in each year, by 0.92, 1.08 and 0.83 mm/h. The long-history
restriction retained 25,185 days and lowered error from 3.592 to
2.623 mm/h. Holding measured five-minute energy fixed, the matched
national energy × intensity sum was 5.9% low for Bounds, 33.7% high
for measured MX and 34.8% high for adjusted MX.

### Limitations

- Eight primary days at four gauges exceeded 100 mm. Bounds lost to
  Region there (28.93 versus 24.66 mm/h). Across 87 such national
  days Bounds won (18.21 versus 20.75), though the equal-gauge
  interval includes zero. For 670 matched national days ≥50 mm,
  measured MX had lower P99 loss (0.591 versus 0.627) despite much
  higher median error (24.18 versus 14.10). Three years and spatially
  correlated events limit rare-storm conclusions.
- Treating 2.54 mm increments as exact hourly rainfall raised national
  error to 2.845 mm/h. Matching similarly quantized donors gave 2.525,
  rising to 2.647 at 34 days or fewer. Keep this route experimental.
  This simulation cannot verify SNOTEL or imputed rainfall timing.
- The next study should compare realized storm profiles, half-hour
  rates, duration, timing, energy and the probability of all rainfall
  within 30 minutes in 30- and 100-year generator runs. No generator,
  station database, input contract or grade changed here.

## Reproduction

Run `bash research/ghcn-rs/intensity/a7/replay.sh` at the repository
root. The original run used Rust 1.95.0, DuckDB CLI 2.0.1 and Node
26.0.0. The [replay](../../../research/ghcn-rs/intensity/a7/replay.sh)
uses existing ignored caches from [I0](../20261229-hourly-peaks/package.md)
(climate map), [I2](../20261229-hourly-peaks-i2/package.md) (recent NOAA
annual files and reference bins) and [A5](../20261230-station-alpha-a5/package.md)
(earlier annual files, metadata and reference calendar). It uses A6's
committed development groups. Keep raw data, Parquet and executables
out of Git. Node only assembles the offline presentation.

1. Verify [source and plan](artifacts/config.sha256), restore links,
   build the two release binaries and the Rust bootstrap tool, then
   reconstruct local days. [Binary hashes](artifacts/build.sha256)
   describe the original machine. Check the [calendar](artifacts/calendar.csv),
   [inventory](artifacts/inventory.csv) and [sites](artifacts/sites.csv).
2. Verify the [input manifest](artifacts/inputs.sha256), including
   the donor, query and masked MX inputs. Verify coefficients. Fit
   the frozen transfer and both monthly controls. Compare the
   [forecast hashes](artifacts/forecasts.sha256) before scoring.
3. Join observations, recompute all scores, resample paired gauges and
   extract the four measured examples. Check tables and HTML byte for
   byte. The replay writes into ignored `raw/` and preserves this report.

### Audit and review

The independent reviewer `expanded_review` examined numerical tree
`01b25e11` against `10fea0d8`. No blocking findings or evidence of
leakage. The reviewer reproduced 159 calendar and coefficient rows,
16 folds, 1,908 station-month support rows, 1,456 score rows, 70,450
paired station denominators and 2,604 comparisons including all four
bootstrap endpoints. Checks included all 40,896 Alabama reference
dates from 2019–25, 520 wet Troy days against NOAA source files and
all 26,312 national A5 measured MX inputs. A6 fold counts and forecast
bytes reproduced with the updated binary.

Two caveats are retained for interpretation.

- [Fold](artifacts/folds.csv) local and gauge counts include proxy-only
  dates. The inherited thin20 and thin80 counters do not select A7
  fits. [Support](artifacts/support.csv) uses strict training days
  repeated in three overlapping seasons. Count an exact depth knot
  twice for the bracketing check. The 0.1 mm endpoint is structurally
  fixed. Of 326 dates with neither adjacent knot directly supported,
  314 lacked any seasonal history and reproduced Region exactly.
  Ten other dates had one supported end.
- In the coarse simulation the frozen phase key uses a 5,000-day
  stride. Some adjacent gauges share starting keys on dates separated
  by 5,000 days in this extended record. Treat phases as deterministic
  scenarios. This affects only the instrument diagnostic. Retain the
  frozen calculation and use distinct site-date keys in any new study.

The same reviewer checked report trees `e0826526` and `88c2c2ca`.
Eight embedded downloads matched the CSVs, all 262,144 display values
agreed within rounding, and the four example arrays matched A5.
All 224 selectable paired comparisons had valid equal-gauge results.
We adopted the suggested exact SNOTEL denominator. No open findings.

Workspace format, strict Clippy and tests passed. Research formatting,
strict Clippy and 21 release tests passed. A clean numerical replay
reproduced the outputs with about 30 seconds for the transfer fit.
Offline Chromium checks at widths 1280, 768, 375 and 320 covered
resampling, depth, month, example selection, station search, sample
exclusions, weighting, downloads and local links. Compared chart
captures before and after adjusting the zero markers and the station
axis. No production code or prior report changed.
