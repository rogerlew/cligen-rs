# H11 regional humidity validation

**H11 lowered hourly relative humidity error during a continental PRISM
outage. The evidence fell just short of the threshold for strong support.**
The two policies gave identical results under normal coverage. During
outages, H10 retained a small advantage for dew point and daily means.
Keep H11 as the candidate for hourly RH and retain H10 as the comparison
for daily forcing. Production defaults remain unchanged.

The [plan](package.md), [implementation](artifacts/implementation.sha256)
and [forecasts](artifacts/forecasts.sha256) were frozen at `ba4a490`
before projection of station answers. H11 uses H9 on the continent and
H6 in Alaska and Hawaii. H10 selects H9 when PRISM is available and H6
elsewhere. They make different choices only in the continental outage
experiment. In that experiment both receive T13 air temperature, and
H9 runs without its daily PRISM correction.

## Primary comparison

The 48 fresh continental test stations supplied 66,596 hidden RH hours
in 2011–2013. Each station contributes equally to mean absolute error
(MAE). Differences are H11 minus H10. Negative values favor H11.
Intervals use 10,000 paired station bootstrap draws. RH is in percentage
points and dew point (Td) in °C. Daily values are means of 24 hours.

| Without PRISM | Sites | H10 | H11 | Difference (95% interval for hourly errors) | H11 wins |
|---|---:|---:|---:|---:|---:|
| Hourly RH | 48 | 5.7373 | 5.5566 | −0.1807 (−0.3362 to +0.0027) | 38 |
| Hourly Td | 43 | 1.0859 | 1.1089 | +0.0230 (−0.0184 to +0.0723) | 21 |
| Daily RH | 48 | 2.1593 | 2.2234 | +0.0640 | 24 |
| Daily Td | 43 | 0.4135 | 0.4393 | +0.0258 | 13 |

H11 passed the point criterion. The upper RH limit was +0.002656,
slightly above the prespecified zero cutoff. The median station change
was −0.2570 points. Several larger losses offset the many small gains.
The three largest losses occurred at California stations USW00003104
(+2.761), USW00023129 (+1.454) and USW00093225 (+0.632). All stations
remain in the comparison. Disagreement on RH ≥ 99% rose from 4.62%
to 4.70%. Daily scoring covered 4,317 RH days and 3,837 Td days.

## Comparing the routes

These [station means](artifacts/summary.csv) use the same station masks
for both continental runs. The two combined rows each include the same
16 supplemental sites once. Neither is an independent replication of
the 48-site primary test.

| Hourly RH MAE | Sites | H6 | H9 | H10 | H11 |
|---|---:|---:|---:|---:|---:|
| Continental with PRISM | 48 | 5.525 | 4.924 | 4.924 | 4.924 |
| Continental without PRISM | 48 | 5.737 | 5.557 | 5.737 | 5.557 |
| Alaska and Hawaii | 16 | 7.091 | 7.541 | 7.091 | 7.091 |
| Combined, normal coverage | 64 | 5.917 | 5.578 | 5.466 | 5.466 |
| Combined, PRISM withheld | 64 | 6.076 | 6.053 | 6.076 | 5.940 |

With normal coverage H11 matched H10 on all 89,286 RH hours and 81,921
reported Td hours. Combined hourly Td MAE was 1.0224 °C for both. With
PRISM withheld, H11 scored 1.1399 °C against 1.1232 °C for H10.
Only stations with a supported Td channel contribute to those means.

### Alaska and Hawaii

The national test split has no unused paired sites in these states.
The supplemental sample includes 11 Alaska and five Hawaii development
sites. Every new target previously supplied donor observations. Ten
other stations return from H10 on disjoint dates. These results support
continued evaluation of H6 in this region. They cannot establish transfer
to independent stations there.

| Supplemental group | Sites | H6 RH | H9 RH | H6 − H9 (95% interval) | H6 Td | H9 Td |
|---|---:|---:|---:|---:|---:|---:|
| New targets | 6 | 6.381 | 7.030 | −0.649 (−1.339 to −0.075) | 1.081 | 1.232 |
| Returning targets | 10 | 7.517 | 7.848 | −0.330 (−0.916 to +0.267) | 1.308 | 1.448 |
| All | 16 | 7.091 | 7.541 | −0.450 (−0.905 to −0.006) | 1.223 | 1.367 |

### Gap duration

These [diagnostics](artifacts/scores.csv) pool individual RH hours.
The continental comparison with PRISM withheld shows where H11 gained.
Alaska and Hawaii use H6 for both policies, so H9 is the alternative
there. The station mix differs by block width.

| Block | Continental hours | H10 | H11 | AK/HI hours | AK/HI H11 | AK/HI H9 |
|---|---:|---:|---:|---:|---:|---:|
| 1 h | 781 | 4.965 | 2.974 | 255 | 6.533 | 3.438 |
| 6 h | 2,535 | 5.526 | 4.461 | 891 | 6.731 | 5.132 |
| 24 h | 8,594 | 5.607 | 5.143 | 2,788 | 6.803 | 7.290 |
| 168 h | 21,604 | 5.708 | 5.794 | 8,011 | 7.283 | 7.912 |
| 720 h | 33,082 | 6.011 | 5.932 | 10,745 | 6.757 | 7.000 |

H9 had a large advantage for one- and six-hour gaps in both regions.
At 168 hours H6 had lower pooled error in both. H9 still had lower
continental error at 720 hours. These are descriptive comparisons.
No duration threshold was fitted.

## Scope, timing and review

This is retrospective reconstruction using surrounding station reports.
Published ERA5 and PRISM grids may contain withheld observations. Shared
donors and spatial correlation also limit interpretation of station
bootstrap intervals. A complete grid outage was simulated. Intermittent
missing PRISM days remain untested. Retire these station windows from
future humidity confirmation.

[Timing](artifacts/timing.csv) covers all four humidity outputs together,
including input checks and writes, on Apple M4. Median wall time over
three ten-worker runs was 2.644 s with normal coverage and 2.671 s
without PRISM. The corresponding air stages took 1.932 s and 2.700 s.
One worker took 9.285 s and 9.057 s for humidity. Acquisition, staging,
compilation and scoring are separate. An optimized H11-only deployment
could skip computing the unused branch. It has not been timed.

The independent reviewer `humidity_review` verified the blind receipts
and then reconciled all 105 summaries, 42 intervals and 448,684 routing
checks against `ba4a490`. No unresolved findings. The review prompted
automatic regeneration and verification of the cohort list during staging.
Formatting and Clippy passed. The root suite passed 256 tests with 10
ignored, the research suite passed 62 and the two trial binaries passed
19. Forecasts were identical with one and ten workers.
The [documented replay](../../../research/ghcn-rs/README.md#h11-validation)
rebuilt the stage with the cached grids, recompiled both binaries and
reproduced the forecast hashes, answer digest, routes, diagnostics and
summaries byte for byte.
