# I3 results · Rainfall-only reconstruction

**Use the multiple-pulse analog as the rainfall-only control for I4.**
With equal weight per gauge it cut the continuous ranked probability
score (CRPS) of the half-hour peak by 78.09% relative to uniform
forcing. It reduced absolute peak-rate error by 69.35%. Peak timing
remained uncertain. These are development results from 31,818 warm-rain
events at 118 USCRN sites, leaving each state out in turn.

The [protocol](package.md) compares two ways to reuse a similar storm
from elsewhere. One represents each wet hour with a rectangular pulse of
a common width. The other preserves multiple bursts. Both use exactly
the same donor draws and hourly amounts. Uniform rain gives the lowest
physically possible half-hour peak under the hourly constraints, so
improving over it alone is a modest test. Multiple pulses also lowered
CRPS by 36.09% relative to a single width.

## Magnitude, calibration and timing

Equal-site results from the [score table](artifacts/metrics.csv).
The target is twice the wettest rolling 30-minute depth, in mm/h.
Positive bias means overprediction. Point metrics use ensemble medians.

| Metric | Uniform | Single width | Multiple pulses |
|---|---:|---:|---:|
| CRPS, mm/h | 2.671 | 0.915 | 0.585 |
| Peak MAE, mm/h | 2.671 | 1.103 | 0.818 |
| Peak bias, mm/h | −2.671 | +0.607 | −0.024 |
| Central 90% coverage | 1.2% | 61.7% | 92.7% |
| Mean interval width, mm/h | 0 | 1.74 | 3.26 |
| Brier score above 28 mm/h | 0.03216 | 0.00958 | 0.00694 |
| Bias above observed 28 mm/h, mm/h | −19.39 | +1.58 | −1.76 |
| Earliest peak start MAE, min | 33.72 | 31.00 | 32.08 |
| Distance to nearest maximizing start, min | 28.07 | 25.20 | 25.30 |
| Wet duration MAE, min | 185.41 | 14.41 | 14.61 |
| Concentration MAE, 2 P30 / P60 | 0.667 | 0.214 | 0.159 |
| Clock alignment MAE, P60 / H60 | 0.134 | 0.095 | 0.085 |

The [frozen threshold](artifacts/threshold.json) leaves 1,588 observed
exceedances at 89 sites. Single width had slightly lower absolute tail
bias and timing error. Its intervals missed too often. Multiple pulses
gave the best distribution score and exceedance probabilities. Keep
single width as a timing and tail diagnostic.

The 13,106 events with a maximum clock-hour depth at or below 1 mm
had 97.2% coverage under multiple pulses. Quantized light rain can
produce many ties. For the 3,097 events reaching at least 10 mm in a
clock hour, coverage was 89.9% and peak MAE fell from 12.90 to 3.59
mm/h. Even there the mean absolute timing error was 21 minutes.

## How much of the gain transfers across development sites?

- [Seven-day paired bootstrap](artifacts/bootstrap.csv) with 2,000
  replicates gave a 95% interval of 77.15–78.96% improvement over
  uniform. Fourteen-day blocks gave 77.13–78.99%. The seven-day
  interval against single width was 33.18–38.85%.
- Pooled CRPS fell from 2.959 to 0.655 mm/h. All [36 states](artifacts/states.csv)
  improved in equal-site CRPS, with state gains from 67.3% to 81.0%.
  Omitting each state in turn left 77.96–78.54% improvement. Some
  states have only one site. Earliest timing improved in 30 states.
- These figures measure development transfer under state, 150 km and
  seven-day exclusions. They do not establish independent spatial,
  temporal or German performance. Bootstrap intervals condition on the
  fitted donor predictions. The data lack shared storm identifiers.

## Where the hourly record loses information

[Identical hourly totals](artifacts/ambiguity.csv) occurred in 1,071
repeated sequences covering 14,087 events. Of those sequences, 851
had different measured half-hour peaks and 1,021 had different earliest
maximizing starts. The largest observed spread in peak rate within
one sequence was 9.2 mm/h. These counts depend on the gauge resolution.

The [rolling hour](artifacts/clock.csv) beat the wettest clock hour
in 15,875 events. In 3,720 events (11.69%) the half-hour rate exceeded
twice the highest clock-hour rate. Those peaks necessarily crossed an
hour boundary. A cap of two would exclude them. Across this subset
multiple pulses underestimated the peak by 2.68 mm/h on average with
75.1% coverage, pooling events. Among its 417 events above 28 mm/h the
pooled bias reached −10.25 mm/h. Single width had lower peak MAE in
this subset but higher timing error. This is an outcome-defined
diagnostic. It cannot select a model at prediction time.

For I4, test whether prestorm surface conditions help distinguish
compact bursts from sustained rain at similar hourly depth. Keep the
same rainfall baseline, folds, draws and fallback on missing weather.
Check boundary-crossing peaks and timing alongside the frozen metrics.
Reserve retrospective temperature and moisture changes for a separate
comparison. No evidence yet supports a deterministic breakpoint series,
a new station correction or a claim about runoff or erosion.

## Verification and disposition

| Release stage | 10 workers | 1 worker |
|---|---:|---:|
| Select eligible analogs | 0.946 s | 4.146 s |
| Reconstruct both ensembles | 2.083 s | 5.567 s |
| Score and bootstrap | 0.884 s | 1.485 s |
| Total | 3.913 s | 11.198 s |

Times include Rust file I/O and exclude building, staging, external
checks and sensitivity reruns. Serial and parallel outputs matched
byte for byte. All 16,290,816 sampled trajectories passed hourly volume
checks. DuckDB verified 2,036,352 donor assignments and read back both
first trajectories per event. Reversing all Alaska development profiles
within each hour in scratch changed none of Alaska's 6,019 forecast
records and changed at least one summary or first trajectory for 23,876
other events. This tests isolation of within-hour timing information.

Independent reviewer `rain_review` checked I3 against `f6edff1` and
the frozen I2 evaluation. The reviewer identified a potential counter
collision between bootstrap and tie-ranking streams. Assigned distinct
high bits to the random streams and reran the benchmark. The reviewer
verified the fix, reproduced the aggregate gains and state sensitivity,
and checked the isolation control. No open blockers. Both workspaces
passed formatting, Clippy with warnings denied and tests, including
seven I3 tests covering calendar boundaries, allocation, exhaustive
minute windows, geography, draw streams, CRPS and bootstrap weights.

**EXECUTED-COMPLETE for development.** No reserved outcomes were used.
The independent advancement gates remain open. No production code,
Fullhart adjustment, station file or Forest run changed.
