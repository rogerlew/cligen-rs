# Combining daily and hourly temperature estimates

**Use T14 as the next hourly candidate where PRISM is available.**
Its halfway adjustment cut hourly mean absolute error from 1.191 to
1.151 °C and improved the daily score at 30 of 41 stations. The full
adjustment (T12) won the planned daily comparison by a small margin.
Compared with T14 it saved 0.0025 °C on the daily score but added
0.161 °C of error to temperature changes across midnight.

The [plan](temperature-hybrid-plan.json) fixed the rules after the
[original experiment](temperature-results.md) and before the hybrid run.
This is a follow-up on the same 2019–2021 development masks. PRISM can
include target station observations. Neither the model choice nor its
performance has been confirmed on independent outages. The series use
hourly sampled extrema. The storm model and production defaults are unchanged.

## What changed

T8 reconstructs the hourly curve using corrected ERA5, masked station
residuals, terrain, endpoints and PRISM. T9 estimates a local day's low
and high with daily predictive mean matching. The hybrid makes two
decisions using the masked series alone.

1. For an hour with real observations on both sides, use their mean.
   Exactly 722 of 723 covered hours labeled as one-hour masks were
   actually isolated. Their MAE fell from 0.629 to 0.538 °C.
2. When every hour of a complete local standard day is missing,
   map the day's T8 minimum and maximum to T9's pair and linearly
   interpolate all intermediate temperatures within that new range.
   Keep the original timing. A flat profile takes the target midpoint.
   T14 averages this adjusted curve with T8. T12 takes the full adjustment.
   Partially observed days and window fragments retain the original
   profile except for isolated gaps.

The predictor shares the spatial fit between T8 and T9. It runs T9
before inserting visible observations into the hourly curve. No step
uses hidden labels, artificial gap widths or values outside station
support. T12 uses T13 at the nine sites outside PRISM coverage.

## Matched results at the 41 PRISM sites

The primary score averages the station-level MAEs of Tmin and Tmax with
equal weight for each station. The hourly column pools 48,367 masked
hours. Midnight measures MAE of the signed change from 23 to 00 local
standard time over 2,096 pairs with truth at both hours and at least
one masked observation. All error columns are in °C. Wins count sites
with strictly lower daily score than T8.

| Method | Tmin | Tmax | Daily score | Wins | Hourly | Midnight | Freeze-thaw error |
|---|---:|---:|---:|---:|---:|---:|---:|
| T8 Original | 0.593 | 0.363 | 0.478 | — | 1.191 | 0.868 | 3.40% |
| T10 Isolated hours only | 0.589 | 0.361 | 0.475 | 26 | 1.189 | 0.862 | 3.37% |
| T11 Full-day adjustment only | 0.534 | 0.316 | 0.425 | 24 | 1.169 | 1.072 | 2.55% |
| T12 Both adjustments | **0.530** | **0.314** | **0.422** | 25 | 1.168 | 1.066 | **2.52%** |
| T14 Half-strength daily adjustment | 0.532 | 0.317 | 0.425 | **30** | **1.151** | 0.905 | 2.73% |

T12 beat T8 by 11.6% on the primary score but lost at 16 sites. T14
improved the same score by 11.1% and lost at 11. The midnight penalty
relative to T8 was 22.9% for T12 and 4.3% for T14. Daily rescaling
allows adjacent days to move independently. Use this diagnostic when
evaluating continuity on a fresh sample.

Among 3,412 eligible days, 1,493 had no visible observations. On those
days T8 scored 1.120/0.667 °C for pooled Tmin/Tmax. T12 matched T9 at
0.979/0.563 °C. T14 achieved 0.981/0.564 °C. For the same days hourly
MAE fell from 1.227 °C to 1.198 for T12 and 1.175 for T14.
The two hybrids agreed on partly visible days. Both retained the T10
timing of the daily extremes. T14 improved hourly MAE on the original
168-hour and 720-hour masks from 1.215 and 1.232 to 1.176 and 1.177 °C.

## Fallback and runtime

Outside coverage, T13 adds the same isolated-hour rule to hourly MICE
(T7). It improved daily error at eight of nine sites and tied at one.
Hourly MAE fell from 1.462 to 1.447 °C. Freeze-thaw disagreement rose
from 4.68% to 4.82%. Retain T6 as a check on freezing behavior, since
it achieved 3.69% there. T12 and T13 matched outside coverage. Across
all 50 stations T12 scored 0.468 °C on the daily measure and 1.213 °C
on 57,719 masked hours. T14 was evaluated only on the 41 covered sites.

| Method | Sites | One worker, s | Ten workers, s |
|---|---:|---:|---:|
| T8 | 41 | 1.957 | 0.854 |
| T10 | 41 | 1.960 | 0.870 |
| T11 | 41 | 2.331 | 0.933 |
| T12 | 50 | 3.544 | 1.184 |
| T13 | 50 | 6.651 | 1.817 |
| T14 | 41 | 2.378 | 0.938 |

The [timings](temperature-hybrid-timing.csv) cover one single-worker run
and the median of three ten-worker runs on the Apple M4. They include
sandbox launch, cached input checks, fitting and prediction output.
Compilation, acquisition, scoring and verification are excluded.
[Station scores and diagnostics](temperature-hybrid-score.csv) include
bias, RMSE, tails and gap lengths. [Paired comparisons](temperature-hybrid-summary.csv)
use T8 on covered stations, T7 outside and T13 across all stations.

## Verification and review

The [replay](../../../../research/ghcn-rs/README.md#temperature-hybrid)
compares prediction bytes between worker counts, validates the original
T6–T9 forecast digests, and checks the frozen preflight, [forecast
manifests](temperature-hybrid-forecasts.sha256), scores and derived
summaries. Independent reviewer `hybrid_review` examined the changes
against `cad3fd1`, including tests and replay. The reviewer checked
7,005 diagnostic rows, 17 paired summaries and 36 timing records and
verified the full-day, partial-day and outside-coverage identities.
Review was clean. The midnight tradeoff is reported above.
