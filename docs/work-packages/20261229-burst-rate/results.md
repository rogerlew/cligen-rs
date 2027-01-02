# Predicting the rate of the strongest half hour in a storm

**Carry R2 forward for independent rate validation.** It uses hourly
rain, temperature and humidity on the original clock. It estimates the
maximum half-hour rate anywhere in the storm. Moving the same peak to
a different hour carries no penalty. Training on shifted clocks gave
no consistent advantage.

## How much did the rate improve?

The [experiment](package.md) covered 2,761 development storms at 108
U.S. gauges with a clock hour above 10 mm and an adjacent wet hour.
Each gauge has equal weight below. MAE measures absolute error of the
predicted median. CRPS scores the distribution. Both are in mm/h.
The last columns count events with errors strictly larger than 20 mm/h.

| Estimate | MAE | CRPS | Bias | Severe low | Severe high |
|---|---:|---:|---:|---:|---:|
| I3 original analogs | 3.909 | 2.788 | −0.178 | 41 | 15 |
| C0 rain classifier | 3.865 | 2.733 | −0.114 | 28 | 16 |
| C1 weather classifier | 3.743 | 2.669 | +0.011 | 27 | 11 |
| R0 rain, original clock | 3.846 | 2.724 | +0.227 | 34 | 17 |
| R1 rain, shifted training | 3.882 | 2.741 | +0.511 | 36 | 15 |
| R2 weather, original clock | 3.560 | 2.542 | +0.159 | 22 | 11 |
| R3 weather, shifted training | 3.560 | 2.545 | +0.376 | 23 | 9 |

Compared with I3, R2 reduced MAE by **8.93%** (paired 95% interval
3.13% to 12.76%) and CRPS by **8.79%** (3.80% to 12.41%). Pooled
CRPS fell from 3.299 to 3.056 mm/h. For peaks above 28 mm/h, equal-site
bias improved from −1.80 to −1.13 mm/h. Exceedance Brier fell from
0.07459 to 0.06695, though its gain interval includes zero. The 90%
interval covered 89.88% compared with 88.70% under I3.

R2 passes the development screen against I3 and the direct rain model
R0. Adding weather to R0 improved CRPS by 6.67% (3.12% to 9.64%).
Against the previous weather classifier C1, R2 gained 4.73%
(0.84% to 8.13%), below the 5% criterion. The two weather models
also differ in interactions and rain predictors, so this comparison
cannot isolate the contribution of the loss function.

The primary augmentation comparison, R1 against R0, gave a CRPS
gain of −0.63% (−1.87% to +0.59%). R3 against R2 gave −0.09%
(−1.18% to +0.92%). R3 had slightly smaller pooled MAE, 4.30 versus
4.32 mm/h. R2 needs only the original training records, has smaller
absolute equal-site bias and makes one fewer severe underestimate.
Both weather candidates fell back exactly to their rain models on
the 60 events without complete local weather.

[Metrics](artifacts/metrics.csv) · [Paired intervals](artifacts/intervals.csv) ·
[State omissions](artifacts/omissions.csv). Fourteen-day resampling
gave the same primary decision. Dropping any one state from scoring
without refitting left a 7.45% to 9.13% R2 CRPS gain over I3.

## The strongest bursts still run low

The [original definition](../20261229-storm-continuity/package.md)
identifies 494 observed bursts across the selected clock boundary.
These labels are available only for diagnosis. Pooled MAE on these
events fell from 8.89 to 7.07 mm/h. Mean bias improved from −8.70
to −6.85 mm/h. The remaining shortfall increases with measured rate.

| Observed burst rate, mm/h | Events | Mean observed | I3 mean prediction | R2 mean prediction | Severe low, I3 → R2 |
|---|---:|---:|---:|---:|---:|
| 20 to <40 | 308 | 30.26 | 25.20 | 25.97 | 0 → 0 |
| 40 to <60 | 125 | 48.04 | 36.51 | 39.11 | 9 → 4 |
| 60 to <80 | 40 | 68.28 | 50.83 | 54.93 | 12 → 7 |
| 80 or higher | 21 | 99.85 | 71.26 | 80.41 | 19 → 10 |

R2 resolved 22 of the 40 original severe burst misses and the one
connected-rain miss. It introduced three new severe burst misses and
one separated-rain miss. It also removed seven severe overestimates
and introduced three. MAE rose from 3.87 to 3.88 on connected rain and
from 2.66 to 2.77 on separated rain.

The highest burst group spans only 12 gauges. Grouping by measured
rate selects unusually intense outcomes. These [rate bands](artifacts/rates.csv)
and [error counts](artifacts/errors.csv) describe what went wrong.
They cannot identify a correction that an hourly gauge could apply
in advance.

## Decision and scope

Keeping I3 unchanged outside this cohort reduces equal-site CRPS
across 31,818 events by 2.99% (0.58507 to 0.56756 mm/h). The evidence
supports targeted validation on fresh storms. It does not meet the
5% criterion for a general replacement. Retain I3 for trajectories.
R2 supplies a rate distribution, with no estimate of which half hour
realized that rate. No changes to generation, Fullhart or station
parameters. Test transfer with measurements available at the target
stations, particularly where instantaneous reports replace hourly means.

## Verification

Independent reviewer `continuity_review` examined the changes against
`d04413d`. The review checked fold isolation, physical bounds, CDF and
weather residual calculations, all 28 aggregate rows and all 108
bootstrap contrasts. No blockers. The reviewer confirmed the C1 and
all-event limitations above. The author checked exact original classifier
replay and identical serial and parallel outputs. On cached inputs the
Rust rate run took 0.86 seconds on ten threads and 1.68 seconds on one,
including I3 replay and resampling. The complete replay took 8.25 seconds
including an incremental build.

Formatting, Clippy with warnings denied and tests passed in both
workspaces. **EXECUTED-COMPLETE for development.**
