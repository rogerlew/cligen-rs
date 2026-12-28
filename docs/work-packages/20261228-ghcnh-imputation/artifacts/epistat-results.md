# Epistat MICE on hourly precipitation

2026-12-28 · Development evidence · [Replay instructions](../../../../research/ghcn-rs/README.md#epistat-precipitation-evaluation)

**Keep the existing storm model.** Nearby gauges and ERA5 improved
hourly RMSE at 38 of 41 stations. Adding PRISM improved it again at 31.
Even so, the lowest-MAE MICE estimate recovered only 1,455.5 of the
3,609.4 mm summed across withheld station-hours. Missing most of the
rain is costly for runoff modeling, even when a prediction is close
to zero on the many dry hours.

## Planned three-way test

All three [planned configurations](epistat-plan.json) used exactly the
same 48,261 accepted hidden hours. There were 2,549 wet hours, defined
as precipitation above zero. The table scores the mean of 16 completed
series. Bias is estimated minus measured precipitation, divided by total
measured precipitation. The decision threshold was at least eight wet
draws. Brier score is mean squared error of the wet probability.

| Inputs | MAE (mm) | RMSE (mm) | Volume bias | Precision | Recall | Brier |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Station only | 0.08644 | 0.63236 | −79.1% | 66.1% | 1.5% | 0.05005 |
| Station + gauges + ERA5 | 0.07453 | 0.59414 | −66.7% | 89.6% | 18.3% | 0.03691 |
| Add PRISM | 0.07147 | 0.57253 | −59.7% | 85.8% | 24.6% | 0.03379 |

[Paired station errors](epistat-pairs.csv) show that adding PRISM reduced
Brier score at 40 sites and MAE at 32. Only 40 sites had any wet target
hours, so recall is undefined at one site. The [hourly scores](epistat-score.csv)
also show the first draw from every fit. With PRISM its MAE was 0.07848 mm,
RMSE 0.63488 mm and total rain 1,445.5 mm. Averaging draws improved point
errors but left the large volume deficit.

## Why the volume deficit matters

The original designs used wet indicators from the immediately preceding
and following hours when visible. Both indicators are usually available
when fitting. Inside a long gap neither is available. We centered the
indicators at the station wet rate and used zero for missing context.
At a dry station this is close to the value for two dry neighbors. A
nonlinear regression at average inputs need not yield the average response.

We registered a [follow-up](epistat-sensitivity.json) after seeing the
deficit and repeated each run without those two indicators. The same
seed, features other than the indicators, masks and scoring rules applied.
These results are exploratory.

| Inputs without adjacent rain | MAE (mm) | RMSE (mm) | Volume bias | Precision | Recall | Brier |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Station only | 0.14383 | 0.65742 | +9.4% | 27.0% | 0.8% | 0.05073 |
| Station + gauges + ERA5 | 0.08736 | 0.57945 | +4.4% | 72.6% | 49.3% | 0.02958 |
| Add PRISM | 0.08434 | 0.56652 | +8.4% | 72.1% | 52.1% | 0.02815 |

- In the [seven- and thirty-day masks](epistat-blocks.csv), the gauge and
  ERA5 model without adjacent rain recovered 2,831.4 of 2,788.0 mm and
  hit 930 wet hours. With adjacent rain it recovered 791.2 mm and hit
  294. Removing that context raised one-hour-gap MAE from 0.117 to 0.137 mm.
- With PRISM, omitting the indicators raised hits from 627 to 1,328
  and false wet hours from 104 to 513. It reduced the number of missed
  complete wet spells from 688 to 540 of 808. The [event report](epistat-events.csv)
  excludes runs cut by mask boundaries from complete-spell counts.
- The existing [corrected-fraction PRISM model](prism-results.md) scored
  0.07607 mm MAE, 0.52494 mm RMSE, +3.8% volume bias and 52.6% recall.
  It missed 562 complete spells but produced only 32 false complete
  spells against 123 for MICE without adjacent rain. The latter improved
  RMSE at only seven sites and Brier score at two.

## Fit and evaluation boundary

The [source register](source-register.md) identifies the pinned Rust
dependency. We used [van Buuren and Groothuis-Oudshoorn (2011)](https://doi.org/10.18637/jss.v045.i03)
as the statistical reference. This experiment specifies its own
precipitation model. No external comparator was invoked or inspected.

Each station had 26,304 UTC hour starts from 2019-01-01 08:00 through
2022-01-01 07:00 including leap day, within both observation records.
We read only masked inputs in the prediction sandbox. There were 1,019,056
visible rain observations, 48,261 accepted hidden measurements and
11,147 natural gaps. The scorer verified the original station-hour digest
and excluded the natural gaps, retaining dry cases and partial grid days.
This retrospective experiment trains on visible hours throughout the
window. It makes no independent validation or complete-year claim.

We used three sweeps per chain. The first step imputes missing air
temperature by predictive mean matching (PMM), then wet occurrence by
logistic regression. Each predicts the other. After the final sweep,
each chain uses a separate PMM fit on log positive station depths with
its completed temperatures. Donors are visible wet hours only. We use five
nearest donors in the predicted-mean metric. Dry draws contribute zero.
The conditional depth fit has only one incomplete column. It uses one
pass. The first 64 bits of the SHA-256 of `epistat-hourly-v1/STATION`
seed each station. Depth chains add one through 16 to that seed.

Common predictors include annual and daily harmonics. The second
configuration adds hourly ERA5 temperature and precipitation, inverse
distance squared gauge precipitation, wet fraction and gauge availability.
The annual network supplies up to eight eligible nearby masked gauges.
For the third, daily PRISM enters as a log-transformed predictor in all
three regressions. Grid days end at noon UTC. We did not force a match
to the daily total. PRISM may incorporate the target gauge. This limits
what the improvement can establish about independent skill.

## Wall time and checks

[Timing trials](epistat-timing.csv) on the Apple M4 include sandbox
startup, input validation, fitting, 16 draws, forecast publication and
hourly scoring. The one-worker column is a single run. The ten-worker
column is the median of three runs. All times cover 41 stations.
Acquisition, compilation, replay comparisons, event diagnostics and
gap-length reports are outside the clock.

| Inputs | One worker | Ten workers | Ten workers without adjacent rain |
| --- | ---: | ---: | ---: |
| Station only | 12.602 s | 2.905 s | 2.403 s |
| Station + gauges + ERA5 | 24.047 s | 5.737 s | 4.950 s |
| Add PRISM | 25.596 s | 6.162 s | 5.243 s |

Scoring alone took about 15–16 ms at ten workers. These are local
development timings. The [earlier timed systems](hourly-comparison.md#timed-comparison)
used different predictor sets, process boundaries or station counts.

Each run matched all six [forecast digests](epistat-forecasts.sha256)
and reproduced the scored outputs. The previous PRISM replay passed
unchanged. Independent reviewer `epistat_review` reviewed the worktree
based on `355a6cd`, independently reconstructed the pooled results from
station and gap summaries, and checked the paired comparisons.
The reviewer requested an explicit depth-row alignment check. We added
it for every chain and tested rejection of reversed gap order. The reviewer
verified the fix and found no outstanding issues.
The reviewer also verified all 24 timing rows. Part of the single-worker
run overlapped development checks. Treat that run as a reproducibility
check and the three ten-worker runs as the main timing evidence. Root
formatting, Clippy and tests passed, as did the locked release research
checks. The [implementation hashes](epistat-implementation.sha256)
include the dependency lockfile and replay inputs.
