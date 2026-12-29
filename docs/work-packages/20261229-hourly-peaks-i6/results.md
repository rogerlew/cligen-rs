# I6 · How well do hourly storm reconstructions transfer?

**I3 passed the independent event-level test.** On 9,785 storms in seven
held U.S. states, the multiple-pulse ensemble reduced equal-site CRPS for
the rolling 30-minute peak from 2.778 to 0.548 mm/h, an 80.28% gain over
uniform rain. The paired 95% interval was 78.47–81.68%. The ensemble
also beat a single rectangular pulse per wet hour by 35.54% (29.09–42.52%).

Uniform rain is a weak baseline. It gives the lowest possible rolling
half-hour peak rate for the supplied hourly depths. The single-pulse
comparison helps distinguish the benefit of preserving within-hour
structure from simply concentrating the rain.

## Transfer results

CRPS scores the forecast distribution in mm/h. Lower is better.
Intervals use 2,000 paired site and seven-day block resamples.
The 56,451 reserved storms occur in three distinct panels. The common
U.S. subset and matched German measurements reuse events.

| Test | Sites | Events | Uniform | Single | Multiple | Gain over uniform (95% interval) | Pooled gain |
|---|---:|---:|---:|---:|---:|---:|---:|
| Held U.S. states | 21 | 9,785 | 2.778 | 0.850 | 0.548 | 80.28% (78.47–81.68) | 80.38% |
| U.S. 2023–2025 | 119 | 24,490 | 2.669 | 0.926 | 0.592 | 77.83% (76.81–78.83) | 77.71% |
| U.S. recurring sites | 116 | 24,199 | 2.698 | 0.930 | 0.596 | 77.91% (76.85–78.87) | 77.74% |
| Germany, one minute | 24 | 22,176 | 1.368 | 0.551 | 0.329 | 75.98% (75.00–76.87) | 76.01% |
| Germany, five minutes | 24 | 22,176 | 1.333 | 0.569 | 0.327 | 75.48% (74.45–76.40) | 75.52% |

All five [comparisons](artifacts/decisions.csv) passed the
[frozen project rules](package.md#scoring). Fourteen-day blocks
gave a spatial interval of 78.54–81.69%. Omitting any one held state
gave gains of 79.33–80.87%. See the [paired intervals](artifacts/intervals.csv)
and [all state estimates](artifacts/states.csv). State-level support is
limited, especially in Iowa with one gauge.

| Held state | Sites | Events | Equal-site CRPS gain |
|---|---:|---:|---:|
| Arizona | 4 | 1,038 | 82.30% |
| Florida | 3 | 2,362 | 82.22% |
| Iowa | 1 | 419 | 79.10% |
| Maine | 2 | 1,018 | 76.54% |
| Montana | 5 | 1,609 | 79.77% |
| Oregon | 4 | 2,037 | 73.27% |
| Virginia | 2 | 1,302 | 79.81% |

## Where the reconstruction misses

**Extreme peaks still run low.** Of the 9,785 spatial storms, 558
exceeded 28 mm/h at 18 sites. Their mean site bias improved from
−20.96 to −2.89 mm/h. The Brier score for this threshold across all
storms fell from 0.03148 to 0.00614. Single pulses had less absolute
conditional tail bias (+0.35 mm/h), but a worse Brier score (0.00822).
For the 945 storms with an hourly maximum of at least 10 mm, I3's
peak MAE was 3.61 mm/h and its nominal 90% interval covered 86.19%.

**Hourly boundaries matter.** If the measured rolling peak rate is
more than twice the largest fixed-hour rate, its half-hour window
must span two clock hours. These storms reveal a limitation of sampling
analog profiles from hourly data. The single-pulse diagnostic beat
multiple pulses on this subset even though multiple pulses won overall.

| Observed ratio > 2 | Events | Multiple-pulse CRPS | Single-pulse CRPS | Multiple-pulse bias (mm/h) | 90% coverage |
|---|---:|---:|---:|---:|---:|
| Held states | 1,204 | 1.517 | 1.432 | −2.11 | 77.93% |
| Later years | 2,734 | 1.668 | 1.572 | −2.32 | 77.35% |
| Germany, one minute | 4,320 | 0.698 | 0.506 | −0.95 | 57.07% |

This diagnostic requires the observed peak. It cannot select a model
from hourly rain. These panels are now used. A future attempt to detect
such cases needs fresh confirmation.

**Timing and coverage vary by network.** Mean absolute error against
the earliest maximizing start improved from 29.84 to 27.01 minutes on
held states, changed from 33.81 to 33.96 in later years, and worsened
from 39.53 to 41.85 in Germany. Overall 90% interval coverage was
93.35%, 93.07% and 81.31% respectively. The coverage rule measures
degradation relative to uniform rain, whose interval has zero width.
Passing it gives little assurance of absolute calibration. The
[full metrics](artifacts/metrics.csv) include nearest tied start,
wet duration, concentration, alignment, weak rain and pooled scores.

**Measurement resolution explains only part of the German difference.**
[Native one-minute peaks](artifacts/resolution.csv) exceeded the
five-minute estimates for 8,963 of 22,176 storms. The mean measured
peak rate fell by 0.0343 mm/h on aggregation and the largest loss was
3.80 mm/h. Three of 168 strict exceedances disappeared. Scoring the
same forecasts on five-minute measurements still gave only 80.60%
coverage. Median-forecast wet duration was short by 107.41 minutes on
average across sites on that grid. Instrument, reporting and storm
differences remain confounded.

## Decision

Advance the frozen I3 ensemble to separate station and WEPP-Forest
evaluations. The evidence supports probabilistic peak recovery on
complete, warm, measured hourly events under the I2 screens. It does
not establish global skill, exact timing, behavior on imputed rainfall,
a 30-year station normal or hydrologic accuracy. Keep Fullhart external
to generation. No production or station database changes.

## Verification and review

**EXECUTED-COMPLETE for event transfer.** Independent reviewer
`transfer_review` checked the numerical changes from `ebbdc6e`,
the I2 manifest, native and matched measurements, common-station
mapping, time blocks, exclusions, aggregate SQL and score gates.
The reviewer confirmed a clean pre-release review of all 24 lock
entries. Commit `ed2a91d` froze the protocol and the six prediction
hashes before release. The reviewer then ran the separate scorer,
recovered the primary gain independently from state summaries and
confirmed the limits on timing, coverage and downstream interpretation.
A fresh end-to-end replay reproduced all six aggregate receipts,
including the [score hashes](artifacts/scores.sha256). No blockers.

One-worker and ten-worker runs matched byte for byte. The Rust
prediction stages took 16.905 s and 5.317 s respectively. Scoring
including resampling took 4.320 s and 1.924 s. These times exclude
builds, staging, checksums and SQL verification. Other tests ran
concurrently. A full I3 replay reproduced its original receipts.
Formatting, Clippy with warnings denied and tests passed in both the
research and root workspaces. See [replay and attribution](package.md#replay-and-provenance).
