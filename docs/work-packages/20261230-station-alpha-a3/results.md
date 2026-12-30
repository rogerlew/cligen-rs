# A3 · Daily depth and rainfall concentration

**Keep Region for ordinary rain. Test a transition to the saturating
intensity relationship for heavy rain.** A single parametric curve
across all depths lost accuracy on common days. Saturation had the
lowest median intensity error above 100 mm, followed closely by Hill.

## Comparing the depth relationships

[I₃₀ error](artifacts/metrics.csv) is the mean absolute error of the
predicted median 30-minute rate in mm/h. These are the same USCRN
development years used by [A2](../20261230-station-alpha-a2/results.md),
with each year withheld across all stations in turn. All estimates use
measured daily depth and the same regional calibration.

| Model | All 32,143 | ≥25 mm (3,000) | ≥50 mm (709) | >100 mm (92) |
|---|---:|---:|---:|---:|
| Region | 2.591 | 10.91 | 15.88 | 20.69 |
| Power | 2.647 | 10.96 | 14.97 | 18.57 |
| Hill | 2.637 | 10.89 | 14.58 | 15.34 |
| Saturation | 2.645 | 10.90 | 14.57 | 14.90 |
| Spline | 2.592 | 10.88 | 15.40 | 18.45 |
| Region with spline extrapolation | 2.588 | 10.88 | 15.75 | 19.70 |
| Exploratory blend | 2.565 | 10.63 | 14.72 | 14.90 |

Extending only the last slope made a modest difference. Allowing the
fit to use the full depth range helped at the high end. Over 100 mm,
Saturation's mean signed error of the median fell to +1.11 mm/h from
Region's +8.10. It improved absolute error in all four years, with just
nine cases in 2022. Hill improved [30 of 39 sites](artifacts/stations.csv)
and Saturation 29 of 39. The difference of 0.44 mm/h between the two
pooled errors is too small to make a strong selection from 92 days.

In the reviewer’s sample enriched for deep rain, Saturation reached
the imposed Pc ceiling of 1,000 mm in 88 of 409 evaluations. Several
dates can share a fit. Treat Pc as a curve parameter with uncertain
physical meaning. This count is not a network prevalence estimate.

Over 25 to <50 mm, Region scored 9.37 versus 9.76 for Saturation.
At 50–100 mm the ranking reversed, 15.16 versus 14.52. These results
motivated the [exploratory blend](package.md#implementation-and-exploratory-follow-up).
Its I₃₀ error dropped 1.0% overall and 28.0% above 100 mm relative to
Region. It improved all four pooled year scores. Across the full sample,
59 sites improved, 22 worsened and 37 tied. Across all 34,056 direct
targets including those lacking an MX comparison, error was 2.552
versus 2.578 for Region.

[Removing the strongest remaining training year](artifacts/sensitivity.csv)
moved Blend's median intensity by 0.296 mm/h on average versus 0.305 for
Region on 29,487 dates. On the 80 retained dates above 100 mm, mean
movement fell from 5.17 to 3.67 mm/h. This is a sensitivity check on a
short record.

## Why energy-weighted error persists

For each date multiply the measured five-minute energy by predicted
I₃₀. Sum over dates and divide by the sum using observed I₃₀. The
[decomposition](artifacts/energy.csv) splits the percentage bias into
the contribution from the fitted median and the shift from that median
to the fitted distribution mean.

| Above 100 mm | Median contribution | Mean minus median | Total bias |
|---|---:|---:|---:|
| Region | +15.09 pp | +22.31 pp | +37.40% |
| Hill | +7.35 pp | +24.46 pp | +31.80% |
| Saturation or Blend | +1.07 pp | +26.52 pp | +27.59% |

A nearly balanced aggregate median can coexist with large daily errors.
The mean exceeds the median for a right-skewed distribution. A3 held
the A2 shape at its 100 mm knot before recentering. On these 92 days
only one observation exceeded the predicted P90 and none exceeded P99
for either Region or Saturation. This points to testing upper spread at
large depths. It does not justify eliminating storm variability.

Across all days, Blend reduced mean absolute fixed-energy error from
14.72 to 14.24 MJ mm/(ha h), while aggregate bias worsened from −2.02%
to −3.31%. Region's overprediction at the high end had offset negative
bias on shallower days. The calculation holds observed energy fixed.
It does not evaluate full synthetic erosivity.

## Next check

Freeze the blend and compare depth-conditioned dispersion with the
A2 shape, keeping the medians fixed. Use additional stations and years
for independent confirmation and test transfer to hourly-only inputs.
Keep the production station and generation profiles unchanged.
