# Which dew-point inputs cover 1996–2025?

Each product supplies 30 complete instances of each calendar month for
dew point wherever it covers the catalog, using specific humidity for
gridMET. At 51 resolved Daymet-only locations, that adds 612 contemporary
monthly estimates. This does not resolve identities or move coordinates.

## Data and calculation

We downloaded [40 annual gridMET files](downloads.json), ten RH files for
2021–2025 and 30 daily specific-humidity files. We re-extracted all
[210 annual fields](gridmet_files.json) at the current coordinates. The
archived [Daymet responses](https://doi.org/10.3334/ORNLDAAC/2129) already
contained vapor pressure, including the 2025 requests without solar energy.
Reused the verified PRISM fields and resampled locations from 2027.b6.5.
All units and counts are in [the audit](dew.json).

- PRISM supplies daily mean dew point directly.
- Daymet supplies vapor pressure in Pa. Use the daily Magnus inversion
  with x = ln(e/611.2) and Td = 243.5x/(17.67−x) in degrees Celsius.
  [Daymet derives humidity](https://daymet.ornl.gov/overview) from modeled
  weather. Vapor pressure is not a separate gauge observation.
- For [gridMET](https://www.climatologylab.org/gridmet.html) RH, estimate
  daily vapor pressure from the two temperature and humidity extrema
  using [FAO-56 equations 11 and 17](https://www.fao.org/4/X0490E/x0490e07.htm).
  For specific humidity q in kg/kg, estimate pressure p at grid height
  using FAO-56 equation 7 and use e = pq/(0.622 + 0.378q), in Pa.
  The [humidity conversion](https://unidata.github.io/MetPy/latest/api/generated/metpy.calc.dewpoint_from_specific_humidity.html)
  requires pressure. Grid height gives a standard-atmosphere approximation.
  Invert daily e using the same formula as Daymet. Count gridMET once.

Daily mean vapor pressure cannot recover the exact mean of subdaily dew
points. We have no paired subdaily series to isolate that approximation.
A separate aggregation test shows that converting the monthly mean Daymet
pressure instead of averaging daily conversions raises the monthly normal
by 0.76 °C on average. We used daily conversions and retained daily
values above Tmin.

## Differences from NOAA daily mean dew point

Only the 298 original development identities were eligible. Forty-one
had linked ADPT data, with 279,278 accepted station-days. Matched
comparisons require a complete month in each product and NOAA before
intersecting dates, then at least ten occurrences of that month. The
492 station-month comparisons give equal weight to each site and month.

| Estimate | Mean difference °C | Mean absolute difference °C | RMSE °C |
|---|---:|---:|---:|
| PRISM | +0.14 | 0.21 | 0.52 |
| gridMET specific humidity | −0.52 | 0.66 | 0.78 |
| gridMET RH extrema | −1.51 | 1.53 | 1.71 |
| Daymet vapor pressure | −0.81 | 1.67 | 2.52 |
| B3.8 blend | −0.50 | 0.93 | 1.35 |

The operator selected the existing family weights of 25% PRISM, 25%
gridMET specific humidity and 50% Daymet. The blend had a larger mean
absolute difference than either PRISM or gridMET alone in this sample.
We use all three estimates for the agreement range before weighting.

The products may share stations with NOAA. The sample is geographically
uneven and cannot establish independent accuracy or validate transfer to
Daymet-only sites. No reserved point data entered the investigation.

## Regional differences

Across 2,617 resolved stations with all three grids, mean absolute
differences from PRISM were 0.75 °C for gridMET specific humidity,
1.63 °C for gridMET RH and 1.75 °C for Daymet. Using each product's
own dates instead of shared dates changed the differences by about
0.001 °C on average in absolute terms. The comparison uses the full
period and includes declared nonpermanent values in gridMET. Masking
those 120 dates changed RH normals by 0.013 °C on average in absolute
terms. The specific-humidity files declare no cutoff. Absence of a cutoff
does not establish final status.

| Group | Stations | Daymet minus PRISM °C | gridMET q minus PRISM °C |
|---|---:|---:|---:|
| California and Nevada, June–August | 198 | −5.24 | −0.44 |
| PRISM annual precipitation below 250 mm | 167 | −2.65 | −0.27 |
| Reported elevation at least 1,500 m | 249 | −0.88 | −0.35 |
| NED local relief at least 300 m | 40 | +0.35 | −0.92 |

The [regional and seasonal table](dew.csv) reports signed differences,
absolute differences, RMSE and the 95th percentile of absolute differences.
Annual rows pool all calendar months. Regional summaries require at
least three stations. PRISM is a comparison product with its own errors.
