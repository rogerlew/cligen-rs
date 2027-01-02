# I4 · Prestorm conditions add little to the rainfall control

**Keep I3 multiple pulses.** Matching local temperature and moisture
improved the distribution of half-hour peaks in 34 of 36 states.
The gain was small. Adding nearby pressure changes provided no
detectable further benefit. Neither model reached the prespecified 5%
improvement. Keep the independent panels closed.

## Paired development results

All 31,818 storms from 118 gauges enter every score. CRPS is the
continuous ranked probability score of the rolling 30-minute rate.
Lower is better. Average events within each gauge, then weight gauges
equally. Intervals use 2,000 paired site and seven-day block resamples.

| Model | CRPS (mm/h) | Gain over I3 | 95% interval for gain | States improved |
|---|---:|---:|---:|---:|
| I3 rainfall | 0.58507 | — | — | — |
| Local temperature and moisture | 0.57844 | 1.13% | 0.72–1.56% | 34/36 |
| Local plus pressure | 0.57917 | 1.01% | 0.43–1.53% | 30/36 |

The [14-day intervals](artifacts/bootstrap.csv) were 0.70–1.54% for
local and 0.48–1.52% with pressure. Omitting [one state](artifacts/states.csv)
at a time left gains of 1.04–1.23% and 0.91–1.14% respectively.
Pooling events gave CRPS of 0.65507, 0.64773 and 0.64796 mm/h.
The [protocol](package.md) changes the sampling probabilities of I3's
rain analogs. It cannot supply a storm shape absent from the donor pool.

| Equal-site diagnostic | I3 | Local | Local plus pressure |
|---|---:|---:|---:|
| Peak MAE, mm/h | 0.8185 | 0.8093 | 0.8077 |
| Bias on observed peaks above 28 mm/h, mm/h | −1.761 | −1.757 | −1.759 |
| Exceedance Brier score | 0.00694 | 0.00685 | 0.00690 |
| 90% interval coverage | 92.73% | 92.65% | 92.42% |
| Earliest maximizing start MAE, min | 32.08 | 32.27 | 32.16 |
| Wet duration MAE, min | 14.61 | 14.56 | 14.49 |

The improvement nearly vanished for stronger storms. Among the 3,097
events with at least 10 mm in a clock hour, CRPS moved from 2.559
to 2.553 for local and 2.558 with pressure. Among the 3,720 measured
peaks exceeding twice the wettest clock-hour rate, pressure reduced
peak MAE from 2.20 to 2.18 mm/h but increased timing error from
38.56 to 39.73 minutes. These outcome-defined diagnostics cannot be
used to select a predictor at run time. See [all metrics](artifacts/metrics.csv).

## Did the pressure values help?

Of 48,108,390 valid paired five-minute temperature and humidity
observations, 3,998,198 hours had all twelve samples. The
[inventory](artifacts/inventory.csv) covers 35,016 clock hours per site.
Local predictors were available for 31,292 events. Pressure was
available for 28,167, including 440 without local conditions.

- 27,727 events at 100 sites had both inputs. On this common subset
  CRPS was 0.63241 for I3, 0.62532 for local and 0.62633 with pressure.
- 3,565 used the local fallback and 526 used rainfall alone.
  No additional fallbacks were necessary for sparse donor support.
- The [pressure search](artifacts/pressure.csv) found 321 links to
  284 possible sources. For events with both inputs the median source
  distance was 35.32 km. These are regional pressure changes. USCRN
  has no pressure field in the source product used here.

Adding pressure changed both donor eligibility and weights. On events
with both inputs the [effective donor count](artifacts/support.csv)
fell from 52.82 to 42.43 out of 64. A follow-up control kept exactly
the same available pressure donors but set all observed pressure
changes to zero. Across the full panel, using the actual values changed
CRPS from 0.57905 to 0.57917, a [gain of −0.021%](artifacts/contrast.csv)
with a [95% interval of −0.454% to +0.401%](artifacts/matched.csv).
This leaves the value of collocated pressure or another model unresolved.

## Verification and decision

The ten-worker Rust run took 2.642 s to prepare weather, 2.193 s to
reconstruct both ensembles and 1.298 s to score and bootstrap. These
timings exclude the I3 run, build, external checks and diagnostic reruns.
Serial and parallel files matched byte for byte. Withholding the entire
pressure channel reproduced local forecasts. Withholding local weather
reproduced I3. Both tests checked all stored member summaries and first
trajectories. I3 replay reproduced its original pinned results after
the shared code changes.

Independent reviewer `surface_review` checked the I4 diff against
`4ac87a3`, tests, replay, source selection and published aggregates.
The reviewer reproduced counts, state gains and sensitivity and found
no blockers. Clarified the three sampled hours and isolated the
pressure weights from donor attrition in the diagnostic above.
Formatting, Clippy with warnings denied and tests passed in both
workspaces. No production changes, ERA5 observations or reserved
answers entered the experiment.

**EXECUTED-COMPLETE.** Do not promote either prestorm model. The next
development question is whether cooling and moisture changes during
and immediately after rain identify short bursts better than conditions
before onset. Keep this retrospective test separate, preserve the same
hourly constraints and compare against I3 before adding ERA5.
