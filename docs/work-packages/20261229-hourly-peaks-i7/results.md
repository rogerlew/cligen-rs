# I7 · Recovering station parameters from hourly rain

**Retain Fullhart for supported station peak estimates. Advance the
I3 TimePk estimate to longer-record testing.** I3 reduced average
absolute peak error in the seven held U.S. states by 24.30% but increased
the magnitude of the signed bias. The [decision rules](package.md#decisions)
required improvement in absolute error without that tradeoff.

This is a short-record development analysis using the already evaluated
I6 panels. We used 2019–2025 where measured, within the intended 1996–2025
window. No station has 30 years of paired measurements. The experiment
did not produce station files or change CLIGEN or WEPP-Forest.

## Monthly maximum half-hour intensity

Each error compares a station's calendar-month mean of complete local
month maxima with the corresponding measured statistic. Each site
receives equal weight. Units are mm/h. The gain intervals resample
stations within each panel, conditional on these years.

| Panel | Sites | Station × month estimates | Fullhart MAE | I3 MAE | Gain (95% interval) | Bias, Fullhart → I3 |
|---|---:|---:|---:|---:|---:|---:|
| Held U.S. states | 21 | 182 | 1.581 | 1.197 | 24.30% (13.18–33.77) | −0.078 → −0.349 |
| Later U.S. years | 118 | 828 | 2.519 | 2.083 | 17.32% (12.74–22.05) | −0.204 → −0.202 |
| Germany, one minute | 23 | 180 | 2.122 | 1.242 | 41.48% (25.31–52.79) | −1.624 → −0.948 |
| Germany, five minutes | 23 | 180 | 2.049 | 1.169 | 42.95% (27.13–54.01) | −1.484 → −0.808 |

The primary pooled gain was 23.04%. Dropping one held state at a time
gave 21.28–29.57%. Dropping one local year gave 19.35–27.35%. Restricting
to the 148 estimates with at least three measured years gave a 22.15%
gain, with bias still worse (−0.427 versus −0.245 mm/h). The later U.S.
panel passed the bias rule by about 0.002 mm/h. Its three-year subset
also showed worse bias for I3. The German result covers 23 gauges in
one network and cannot establish global transfer.

The [monthly breakdown](artifacts/coordinates.csv) helps explain the
bias result. I3 had lower mean absolute error in each of the 12 calendar
months across the held sites. Fullhart overestimates in some cooler
months and underestimates in summer, so the signed errors partially
cancel. July included all 21 sites. The measured average was 26.46 mm/h,
Fullhart gave 24.73 and I3 gave 24.83. In December only nine sites
qualified. The corresponding values were 10.90, 13.23 and 12.36.
Site composition changes by month. A global multiplicative correction
would need separate validation.

## Relative time to peak

MAE averages absolute differences in cumulative probability over 12
coordinates. This measures recovery of the station distribution.
It cannot establish the time of an individual storm's peak.

| Panel | Uniform MAE | I3 MAE | Gain | Gain sharing ties | I3 90% coverage, earliest / shared |
|---|---:|---:|---:|---:|---:|
| Held U.S. states | 0.1512 | 0.0233 | 84.62% | 67.78% | 55.16% / 65.87% |
| Later U.S. years | 0.1503 | 0.0288 | 80.86% | 56.27% | 68.70% / 74.09% |
| Germany | 0.1000 | 0.0282 | 71.84% | 23.13% | 29.51% / 29.86% |

Uniform rain creates many tied 15-minute maxima. Choosing the earliest
one puts excess probability near the start of the event. Splitting
each event's unit weight among maximizing quarters reduced the primary
baseline error to 0.0532 and the I3 error to 0.0171. The paired 95%
gain intervals were 82.01–86.70% for earliest and 62.22–71.98% for
shared ties. Both rules passed. **The ensemble intervals fall short of their nominal coverage**,
especially in Germany. Coverage
already includes the final CDF coordinate, which is always one.

## Support

| Panel | Sites | Events for timing | Outside panel or boundary | Gaps | Excluded wet hours present | Eligible months | Dry months included |
|---|---:|---:|---:|---:|---:|---:|---:|
| Held U.S. states | 21 | 9,785 | 21 | 264 | 640 | 839 | 73 |
| Later U.S. years | 119 | 24,490 | 5,950 | 684 | 1,608 | 1,754 | 68 |
| Germany | 24 | 22,176 | 24 | 187 | 872 | 933 | 0 |

The final five columns count local year-months. The 50 outside-panel or
boundary months per later U.S. site include earlier years, the embargo
and the end of record. An incomplete look-ahead also rules a month out.
The liquid-event screen can select warmer months. Station US27516 has
timing events but no complete matched month. DE00183 falls on an I0
water cell. Its eight estimates remain in the German comparison with
uncorrected hourly maxima. Native and matched German results reuse
the same events. Germany contributes just one TimePk comparison
because the 15-minute totals are identical.

See the [inventory](artifacts/inventory.csv), [full metrics](artifacts/metrics.csv),
[paired intervals](artifacts/intervals.csv), [decisions](artifacts/decisions.csv),
[state and climate class estimates](artifacts/regions.csv) and
[year omissions](artifacts/omit.csv). Small groups are descriptive.
The bootstrap does not capture all geographic dependence or variability
outside the observed years.

## Verification and review

The Rust implementation regenerated all 14,451,456 multiple-pulse draws
and checked their summaries and first trajectories against I6. Ten-worker
inventory took 1.067 s. The comparison including reconstruction, scoring
and bootstrap took 3.610 s on ten workers and 10.555 s on one. Times
exclude builds, SQL and external hash checks. Both runs produced identical
[parameter bytes](artifacts/output.sha256) and aggregate reports.
The I0 regression replay reproduced the original outputs. Formatting,
Clippy with warnings denied and tests passed in both workspaces.

Independent reviewer `station_review` checked the changes against
`2cc4d2d`, including shared I0 lookup, calendars, timing, quantiles,
bootstrap, tests, replay and aggregate evidence. The reviewer reproduced
all ten gains from regional summaries, confirmed both dispositions and
found no blockers. The support and calibration cautions above reflect
that review. **EXECUTED-COMPLETE for short-record station testing.**
[Replay and attribution](package.md#replay-and-attribution).
