# I4R results · Weather during and after rain

**Retain I3 multiple pulses.** Adding local weather during and after
rain improved the half-hour peak distribution score by 1.81% relative
to rainfall alone. Only about 0.7% was incremental to prestorm matching.
The retrospective model missed the 5% development target and did not
resolve peak timing. Keep the independent panels closed.

## What changed on the same storms?

All models scored the same 31,818 development events from 118 USCRN
gauges, including every fallback. Average events by gauge, then weight
gauges equally. Lower continuous ranked probability score (CRPS) and
mean absolute error (MAE) are better. Intervals are paired 95% bootstrap
limits using 2,000 resamples of sites and common seven-day UTC blocks.

| Model | CRPS (mm/h) | Gain over I3 | 95% interval | States improved |
|---|---:|---:|---:|---:|
| I3 rain | 0.58507 | — | — | — |
| Local temperature and moisture | 0.57447 | 1.81% | 1.05–2.57% | 33/36 |
| Local plus regional pressure | 0.57926 | 0.99% | 0.05–1.87% | 26/36 |

[Fourteen-day blocks](artifacts/bootstrap.csv) gave 1.03–2.56% for
local and 0.09–1.86% with pressure. Dropping [one state](artifacts/states.csv)
at a time gave gains of 1.72–1.92% and 0.87–1.16%. Pooled CRPS was
0.65507 for rainfall, 0.64352 for local and 0.64879 with pressure.

| Equal-site diagnostic | Rain | Local | Local plus pressure |
|---|---:|---:|---:|
| Peak MAE (mm/h) | 0.8185 | 0.8046 | 0.8084 |
| Bias on measured peaks above 28 mm/h (mm/h) | −1.761 | −1.721 | −1.784 |
| Exceedance Brier score | 0.00694 | 0.00677 | 0.00678 |
| Central 90% coverage | 92.73% | 92.41% | 91.57% |
| Earliest peak start MAE (min) | 32.08 | 32.19 | 32.96 |
| Error to nearest tied start (min) | 25.30 | 25.51 | 26.22 |
| Wet duration MAE (min) | 14.61 | 14.61 | 14.76 |

In the **3,097 storms reaching 10 mm in a clock hour**, local weather
reduced CRPS from 2.559 to 2.541 mm/h but peak MAE rose from 3.587 to
3.590 mm/h and timing error from 21.11 to 21.82 minutes. In the 3,720
events with a peak rate above twice the wettest clock-hour rate, local
weather reduced peak MAE from 2.202 to 2.174 mm/h. Timing error rose
from 38.56 to 40.36 minutes and coverage fell from 77.2% to 76.2%.
This latter subset requires the measured answer and cannot select a
method for an unseen storm. See [all metrics](artifacts/metrics.csv).

## How much did the new measurements contribute?

I4R inherits the I4 prestorm weights. To isolate the extra information,
we held the eligible donors fixed and zeroed the new changes. This keeps
the same missing observations, fallbacks and original weather features.

- Against [I4 local](../20261229-hourly-peaks-i4/results.md), the local
  gain was 0.686% (0.045–1.299%). Against the [matched prestorm
  control](artifacts/contrast.csv) the gain was 0.707%
  ([0.076–1.318%](artifacts/local-increment.csv)).
- For pressure the corresponding gains were −0.016% and 0.046%.
  [Both intervals](artifacts/pressure-increment.csv) include zero.
  The complete pressure strategy performed worse than retrospective
  local weather alone, with a gain interval of −1.41 to −0.26%.
  That comparison changes donor eligibility as well as pressure
  weighting. The station pressure proxy came from up to 100 km away.

The [weather inventory](artifacts/inventory.csv) found local coverage
for 31,215 events, usable pressure for 27,506 and both for 27,028.
Of the [final draws](artifacts/support.csv), 27,028 events used both
channels, 4,187 used local only and 603 used rain alone. No additional
fallbacks were triggered by sparse donors. For events with both channels
the mean effective donor count fell from 43.27 to 28.65 with pressure.

## Verification and disposition

The [protocol](package.md) fixes times from hourly rain. Independent SQL
recovered the clock anchors and checked every available prestorm feature
and pressure source against I4. Single- and ten-worker Rust outputs
matched byte for byte. Removing local weather reproduced I3. Removing
pressure reproduced local predictions. Flat changes preserved every
fallback level. Ten-worker preparation took 3.042 s, prediction 2.886 s
and scoring with paired uncertainty 1.555 s on this machine, excluding
builds, SQL checks and control runs. Other replay work ran concurrently.

Independent reviewer `retro_review` checked the changes against
`b6c3c38`, including eligibility, clocks, weights, tests, shared replay
code and paired intervals. The reviewer reproduced the inventory, state
gains and control contrasts with no blocking findings. Both workspaces
passed formatting, Clippy with warnings denied and tests. Full I3 and I4 replays reproduced the pinned results.

**EXECUTED-COMPLETE for development.** The reweighting tested here does
not establish what a different use of surface measurements could recover.
The next experiment is I5. Audit ERA5 timing, station assimilation and
coverage before testing atmospheric predictors against I3. No change
to station statistics, generation or WEPP-Forest.
