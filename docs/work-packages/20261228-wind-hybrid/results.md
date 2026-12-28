# W4 and W5 wind outage results

**Use W5G as the next candidate for independent station validation.**
It retains W4's short-gap interpolation and limits when calibration can
declare calm. In the second experiment it reduced speed MAE from 1.227 to
1.131 m/s. Its vector RMSE advantage was small and uncertain. It still
missed 34,940 of 40,343 calms. Retain W4 as the simpler control.

These are retrospective development comparisons at the same 169 aviation
stations during the 2019–2021 pilot. The two schedules have disjoint
scoring keys. The second pass has less training data, so compare arms
**within each pass**. [Protocol and selection rules](package.md).
No production change. The earlier [spatial hold](../20261228-wind/results.md)
remains in effect. Unmeasured hillslopes lack the station history used here.

## First schedule

[Scores](artifacts/scores.csv) · [Paired contrasts](artifacts/contrasts.csv) ·
[Outage coverage](artifacts/coverage.csv) · [Actual gaps](artifacts/support.csv)

| Model | Short speed MAE | Short vector RMSE | All speed MAE | All vector RMSE |
|---|---:|---:|---:|---:|
| W2 station departures | 1.251 | 2.296 | 1.238 | 2.265 |
| TIME linear interpolation | 1.113 | 2.314 | 2.224 | 5.765 |
| W4 hybrid | 1.062 | 2.050 | 1.212 | 2.232 |
| W5 calibrated hybrid | 1.021 | 2.037 | 1.140 | 2.224 |

Errors in m/s. Short includes 90,262 eligible hours in scheduled 1 and
6 h blocks. All includes 652,915 eligible hours over five durations.
W4 improved short speed MAE at every site versus W2. The paired difference
was −0.189 m/s (95% regional interval −0.238 to −0.158). Relative to
TIME, the short speed difference was −0.051 m/s (−0.082 to +0.009).
W4 uses TIME alone for actual one-hour gaps. Some scheduled one-hour
gaps are adjacent to existing missing hours. This accounts for the small
difference from TIME on that schedule. W4 equals W2 beyond six hours.

W5 nearly eliminated mean signed speed bias, reducing it from −0.255 to
−0.004 m/s. Estimated calm frequency moved from 0.80% to 7.12% against
7.59% observed. Yet W5 misclassified 8.99% of hours, up from 7.59%.
It issued 27,693 false calm alarms. Direction coverage dropped from
99.94% to 96.61%. W5 failed both safeguards. Its smaller angular error
among issued bearings does not establish better directional skill.

## Second schedule

[Scores](artifacts/guard/scores.csv) · [Paired contrasts](artifacts/guard/contrasts.csv) ·
[Outage coverage](artifacts/guard/coverage.csv) · [Actual gaps](artifacts/guard/support.csv)

Of 526,081 scorable hours, 73,744 belonged to short blocks. The W5G
calm check uses visible station history in 0.5 m/s W2 speed bins.
It reverts to W4 for a new calm without majority support or if W5 would
undo a W4 calm. This is a threshold on the decision to issue a calm.

| Metric | W2 | W4 | W5 | W5G |
|---|---:|---:|---:|---:|
| Short speed MAE, m/s | 1.251 | 1.064 | 1.021 | 1.019 |
| All speed MAE, m/s | 1.253 | 1.227 | 1.149 | 1.131 |
| Vector RMSE, m/s | 2.293 | 2.260 | 2.253 | 2.246 |
| Speed bias, m/s | −0.293 | −0.275 | −0.008 | +0.057 |
| Upper-decile bias, m/s | −1.921 | −1.859 | −0.824 | −0.822 |
| Upper-decile MAE, m/s | 2.179 | 2.119 | 1.528 | 1.527 |
| Calm frequency (7.61% observed) | 0.75% | 0.79% | 7.13% | 1.84% |
| Mean absolute station calm-frequency error, percentage points | 6.87 | 6.83 | 0.96 | 5.77 |
| Calm classification error | 7.66% | 7.61% | 8.99% | 7.42% |
| Correct calm calls | 1,869 | 2,119 | 15,213 | 5,403 |
| False calm alarms | 2,116 | 2,083 | 22,565 | 4,388 |
| Direction coverage | 99.96% | 99.94% | 96.63% | 99.40% |

W5G passed the development criteria against W4. Speed MAE fell 7.8%,
improving at 122 of 169 stations. The paired change was −0.096 m/s
(−0.150 to −0.068). Vector RMSE changed by −0.014 m/s (−0.064 to
+0.014). W5G favors accurate speed and classification over matching the
frequency of exact zeroes. W5 remains the better frequency match. Neither
model resolves calm timing well enough to claim reliable calm detection.

## Interpreting the scores

Aggregate by station first, weighting stations equally. Counts pool
hours. Compare speed below 0.5 m/s with reported zero speed. The upper
decile uses each site's discrete 90th percentile before new masking,
including ties. That threshold is private to scoring. Report folded
angular error and bearing coverage where observed speed is at least
2 m/s. Score abstentions as zero vectors. Use the same 2,000 paired
HUC2 bootstrap draws as the [earlier study](../20261228-wind/results.md)
with a new seed. The intervals account for geographic clustering within
this pilot, with only 16 regions represented.

The station map assumes a stable relationship over visible history and
uses information on both sides of gaps. The outage mix deliberately
emphasizes short blocks. The results do not establish real-time skill,
transfer to earlier instrument eras or skill for speed-only or
direction-only losses. Observation heights remain uncertain. ERA5 may
itself have used these stations.

## Performance and verification

| Release batch | Ten workers | Compute including frame construction | One worker |
|---|---:|---:|---:|
| [First schedule, four arms](artifacts/timings.csv) | 1.060 s | 0.124 s | 1.746 s |
| [Second schedule, five arms](artifacts/guard/timings.csv) | 1.136 s | 0.143 s | 2.231 s |

Wall time inside the binary includes loading, computing and writing.
The compute column is for ten workers. Parquet writes consumed 0.648
and 0.753 s respectively. A full offline replay took 12.48 s including
staging, incremental build, wind tests, both worker counts, scoring and
hash checks. This excludes the upstream W0–W3 build.

Independent reviewer `wind_hybrid_review` checked ee62438 plus the
W4/W5 and W5G working changes. No numerical or leakage blockers.
The reviewer reproduced W4 weights and aggregate scores, verified
training exclusions, and separately reconstructed calibration at six
sites and the W5G decisions at six sites with many new calm predictions.
The original W5 failures remain documented. Both workspaces passed
formatting, Clippy with warnings denied and tests. The clean replay
reproduced inputs, forecasts and summaries. All forecast files matched
byte for byte between one and ten workers.
