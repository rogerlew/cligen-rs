# Direct half-hour rainfall fractions

**Proposed for native generation.** This draft defines the station input
and calibration target. The [station-alpha study](../work-packages/20261230-station-alpha-a8/package.md#decision)
closed at A8 after testing the Bounds sampler on measured days and
generated storms. The native interface remains a proposal.
[Station document v1](SPEC-STATION-DOCUMENT.md), [faithful generation](SPEC-FAITHFUL-GENERATION.md)
and [climate v4](SPEC-STATION-CLIMATE.md) retain their existing behavior.

## What a station supplies

For each eligible liquid rainfall period with depth `D > 0` mm, compute

`α₀.₅ = max(rolling 30-minute depth within the period) / D = I₃₀ × 0.5 h / D`.

Here `I₃₀` is the maximum **30-minute average** rate in mm/h. A 20 mm
storm with 8 mm in its wettest half hour has α₀.₅ = 0.4 and I₃₀ = 16 mm/h.
Its instantaneous peak rate is a separate quantity. Include the edges
of the period by treating rain outside it as zero for this calculation.
Never zero-fill missing observations. Record the native sampling interval
and evaluate every start on that grid.

Estimate the conditional median of the individual fractions given depth,
season and site. Give each eligible period one contribution before pooling.
Calculate the ratio within each period before taking a median. Dividing two
marginal medians breaks the pairing. Keep the probability of all rain
falling within 30 minutes. Values of one are valid and depend in part on
gauge resolution.

Match the period to the consumer.

- `local_day` is the equivalent storm for daily generation. Use complete
  fixed local standard days, midnight to midnight, including all liquid
  bursts on that date. Split at midnight for both numerator and denominator.
  For a 24-hour wet day, 48 half-hour intervals imply `1/48 ≤ α₀.₅ ≤ 1`.
- `event_6h` is for event replay. Group wet clock hours separated by fewer
  than six dry hours, with six observed dry hours on each side. Use the
  whole event across midnight and assign it to its first wet local hour's
  month. Long events can fall below the daily lower bound. A day generator
  must reject an event curve unless it explicitly generates and allocates
  individual events.

## Proposed versioned interface

The station fitter writes a tagged `precipitation.peak_model` in a new
station document revision (proposed v2, model `monthly_peak_v2`). The
native DuckDB reader and document reader produce the same typed choice.
Require exactly one active branch per station.

| Kind | Required inputs | Consumer |
|---|---|---|
| `mx_0_5_p` | Existing twelve `max_half_hour_intensity` values with v1 units and semantics | Existing conversion and sampler |
| `alpha_0_5_p` | Period basis, twelve depth curves, dispersion model identity and provenance | Explicit native profile only |

In the next DuckDB version, store the selection by station and store the
curves in `station_alpha_0_5` keyed by station, calendar month and
`depth_mm`. Retain `monthly.mx30_mm_h` as a nullable diagnostic for direct
stations. It has no role in that branch. No fabricated maxima, implicit
precedence, or silent fallback on missing data. Preserve v1 and v4 readers
and reject direct input under faithful generation before drawing randomness.

Each direct curve supplies at least two distinct increasing positive depth
knots with dimensionless `alpha_p50`. Require finite values in the range
for the specified basis. Evaluate by linear interpolation in log depth.
Use the nearest endpoint outside the fitted range and count such uses in
diagnostics. Do not assume monotonicity across depth. Report local support,
years, fill fraction, source resolution, phase rule, pooling source, fit
version and uncertainty by knot. A pooled knot can have zero local support.
Missing months require explicit pooled curves. Reject duplicate keys,
unavailable dispersion models and incompatible basis or units. Record the
active choice, curve digest and sampler version in run provenance.

## Estimation and generation

Use complete subhourly sequences for measured targets. For hourly-only
stations estimate the conditional distribution from paired subhourly
gauges and the local hourly series. Respect observed hourly totals when
sampling within each hour. Average the conditional CDFs over periods with
equal period weights, then extract the median. Taking the median of the
per-period medians can lose within-hour uncertainty. Keep reconstructed
and measured support distinct. Do not apply a monthly maxima correction
factor to every storm. Pool sparse local estimates across adjacent months
and similar climates, with the pooling strength chosen on development data.

The direct profile bypasses `r5monb`. It must preserve stochastic variation
around the supplied conditional median. The existing `dstg` rejection
weight peaks at `ai × x = 1` when attainable. With no melt and `ajp = 1`
this maps to `wi`, which generally differs from the median. The existing
profile also takes separate draws for duration and peak. Simply assigning
the median to `wi` would change the meaning of the estimate.

Compare a shared dispersion model anchored at the median with a richer
conditional distribution. Model probability at one explicitly and use
a finite short-storm representation there. The legacy `log(1 − α)` is
singular at one. Test a coherent joint draw for duration and peak. Specify
the stochastic stream, endpoint handling, duration and peak limits, and
phase behavior before implementing a profile. Report infeasible targets
under any retained limits. Check the realized 30-minute depth on the
resulting storm curve, including any clipping.

## Validation before activation

Use independent stations and years reserved before fitting. Compare to
the current MX.5P path on matched rainfall depths and then full 30- and
100-year simulations. Check conditional median error, upper quantiles,
probability at one, annual maxima, duration, rainfall conservation and
erosivity. Include tiny storms, multi-burst days, heavy rainfall, sparse
sites, and leave-one-year-out sensitivity. Verify unchanged faithful
fixtures and RNG order. The [development check](../work-packages/20261230-station-alpha/package.md)
supports testing depth conditioning. It supplies no production curves.
