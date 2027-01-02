# How to test hourly storm reconstruction

Proposed experiments for the [shared reconstruction design](../package.md).
The immediate deliverable is a paired fixture. Preserve independent
measurements, then hide the within-hour structure and measure how much
can be recovered. A single plausible replay cannot establish skill.

## I1. Establish what an hourly record can identify

Build synthetic uniform, triangular, exponential, asymmetric and
multi-pulse events. Vary width, separation and clock phase. Include
the [three equal-depth examples](../package.md#why-start-with-the-event),
a one-hour storm, sustained rain, events spanning midnight and leap day,
a missing middle hour, a trace and records truncated at either end.

Aggregate each fine series to fixed hours. Verify exact volume, observed
zeros and cumulative export on read-back. Shift identical pulses relative
to the clock and tabulate changes in rolling and fixed maxima separately.
Compare events that give identical hourly inputs. A deterministic estimator
cannot recover their distinct histories from rainfall alone. Use this
experiment to check bounds and failure modes. Real gauges must establish
how frequently those cases occur.

## I2. Assemble independent measurements

- Begin with [USCRN five-minute precipitation][crn] in 2019–2025 as a
  temporal comparison beyond the USCRN period in [Fullhart][fullhart].
  Some sites overlap the original network. Reserve whole stations
  separately for spatial tests.
- Inventory [DWD one-minute precipitation][dwd] for an external German
  test. Confirm station moves, licensing, tipping or weighing increments,
  timestamp convention, quality flags and usable overlap before selection.
  Keep the native one-minute reference and also aggregate to five minutes
  to quantify reference-resolution effects. A German holdout alone cannot
  support global claims.
- Pair the target and hourly input from **the same gauge** over the same
  accepted intervals. Derive clock hours only after timestamp and
  accumulation checks. First test complete observed rain. Later evaluate
  real reporting conventions and imputed rain separately.

Before fitting, publish an inventory of dates, interval semantics, axis
length, accepted and excluded observations, phase, complete hours and
months, events, edge losses and withheld keys. Verify local clock offsets,
day and year rollover, leap dates and support on both sides of every
rolling window. Keep December and January in one event where appropriate.
Do not replace a missing interval with zero. Freeze rules for rolling
windows at month edges, mixed precipitation, quantization and peak ties.
Use a common support mask for all paired comparisons.

Split by station and region before fitting. Keep all fragments of one
storm in the same fold, including correlated neighboring observations
where a shared storm is identifiable. Reserve contiguous years and a
separate external network. Fit transformations on training records only.
Keep withheld subhourly values out of features, neighboring reports and
model selection. Audit ERA5 observation reuse. Record any unavoidable
overlap. The existing GHCNh confirmation partition stays sealed.

## I3–I5. Test the physical hypothesis incrementally

| Candidate | Information permitted | What a gain would establish |
|---|---|---|
| Uniform | Exact hourly amounts spread evenly | Minimum useful replay benchmark |
| Rain only | Hourly sequence, event depth and duration, adjacent wet and dry runs | Recoverable organization in the rainfall record |
| Surface | Rain plus prestorm moisture, temperature, dew point and pressure tendencies | Added information in local atmospheric evolution |
| Retrospective | Surface plus concurrent and following changes | Additional evidence available for historical replay |
| Atmosphere | Add ERA5 instability, moisture supply, ascent and storm motion in separate groups | Which physical predictors improve transfer |
| Terrain | Add terrain-relative wind and exposure where supported | Whether site forcing adds reproducible local skill |

Compare a single characteristic timescale with multiple pulses using
the same constraints and draws. Keep a rainfall-only fallback for missing
weather. Test fallbacks by withholding entire channels. Do not use a
Köppen class, site ID or the published coefficient as the target.
Fullhart I0 belongs only in the monthly comparison.

## I6–I7. Score the event and both consumers

| Scale | Paired reference | Primary checks |
|---|---|---|
| Event | Measured subhourly gauge | Rolling 30-minute rate, clock alignment, wet duration, peak timing and upper-tail bias |
| Distribution | Hidden storms grouped by site | Continuous ranked probability score for 30-minute peaks, interval coverage and width, reliability in the upper tail |
| Station | Measured monthly maxima and relative peak times | `MX .5 P` error against I0 on matched support, `TimePk` cumulative distribution error, years of support |
| Historical replay | WEPP-Forest driven by measured breakpoints | Event runoff depth, hourly outlet peak, eligible rolling direct peak, timing and sediment export |
| Generated climate | CLIGEN with parameters from measured fine records | Storm duration and peak distributions, seasonal extremes and erosivity across matched seeds |

For Forest, compare measured fine rain, the same rain collapsed to uniform
hours, and ensembles reconstructed from those hours. Regenerate each
forcing history and any downstream passes. Report burn severity separately.
A model driven by measured rain is a reference simulation. Field runoff
and sediment data are required to assess hydrologic accuracy directly.
The existing manual peak-flow campaign is outside this plan.

For station statistics, keep the 1996–2025 window and apply the same
eligibility rules to all methods. Label short matched records as
development comparisons. They cannot certify a 30-year normal.

Freeze practical improvement thresholds, draw count, independent test
sets and uncertainty calculation after the inventory and before fitting.
Compare methods on identical events with uncertainty grouped by station
and storm system. Report geographic and climatic breakdowns alongside
pooled scores. Check that the conclusion survives equal-site weighting.

**Decision rule.** Advance atmospheric predictors only when they beat
rain-only estimates on spatially independent events without degrading
tail behavior or calibration. Require a separate gain over uniform-hour
forcing for Forest and over I0 for station estimates. If skill is confined
to one setting, limit the claim to that setting. If timing remains
unresolved, report the range of plausible outcomes and keep the controls.

[crn]: https://www.ncei.noaa.gov/pub/data/uscrn/products/subhourly01/
[dwd]: https://opendata.dwd.de/climate_environment/CDC/observations_germany/climate/1_minute/precipitation/
[fullhart]: https://www.tucson.ars.ag.gov/unit/publications/PDFfiles/2549.pdf
