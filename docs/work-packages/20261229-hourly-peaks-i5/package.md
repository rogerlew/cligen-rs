# I5 · Atmospheric controls on hourly storm reconstruction

Base `aeda3c3` on `feat/ghcn`. Development only. Compare ERA5 with
[I3 multiple pulses](../20261229-hourly-peaks-i3/results.md) under the
[I2 freeze](../20261229-hourly-peaks-i2/artifacts/evaluation.md).
Keep I3's 31,818 events at 118 sites, state folds, 150 km exclusion,
seven-day time guard, 64 donors, trajectories and 256 common draws.
The [surface test](../20261229-hourly-peaks-i4r/results.md) did not
advance. Do not add those fields. No reserved panels or confirmation
inputs. No ERA5 rainfall, hydrologic output or generation change.

## Data and assimilation audit before fitting

Use the [WeatherBench 2 ERA5 archive][wb] in Google Cloud Storage,
`weatherbench2/datasets/era5/1959-2023_01_10-6h-240x121_equiangular_with_poles_conservative.zarr`.
The older store ending at the beginning of 2022 lacks the final development
year. The existing surface caches lack the pressure-level fields.
These are conservative spatial averages, sampled at the nearest 1.5°
grid center, without station elevation adjustments. They describe regional
conditions. No claim of a storm-scale updraft or observed track.

Verify six-hour timestamps and pressure, longitude and latitude axes.
Use UTC hours since 2019-01-01 00:00. Retain [0,35016), through
2022-12-30 00:00 exclusive, including leap day. Require 5,836 synoptic
samples per site, 688,648 site-times, with all seven source fields and
no missing cells. Check below-ground support independently of array
completeness. Use I2's event mask. No monthly or annual eligibility
inference. Pin point extracts, normalized columns and support before
drawing. Missing event features must never be imputed from targets.

- **Primary historical clock.** P is the earliest maximum fixed-hour
  depth. Take the latest of 00, 06, 12 and 18 UTC at or before the start
  of P. This is a retrospective analysis even when its valid time
  precedes P. No interpolation or subhourly timing information.
- **Earlier clock.** H is the first wet hour. Take the last 06 or 18 UTC
  analysis whose [12-hour assimilation window][assim] ended strictly
  before H, at 09 or 21 UTC. This gives a lag of 4–15 hours. If outside
  the axis, use rain. Apply the same rule independently to every donor.
  The complete hourly storm still enters I3, so this is not a forecast.
- ECMWF documents [U.S. radar and rain-gauge product use since 2009][ecv].
  The analysis can carry information about rainfall indirectly through
  assimilation, even with precipitation fields excluded. The archive
  does not trace individual USCRN reports through the assimilation.
  Gauge independence cannot be certified. The earlier clock limits
  overlap with the target storm but also changes lead time and the
  reference hour. Interpret the comparison as a sensitivity test.

## Fixed experiment

I5 changes donor probabilities only. The four independent experiments
use the following instantaneous fields. Scales are fixed design choices.
Each group distance is the mean squared donor minus target difference
after division by its scale and clipping to ±3.

| Group | Features | Scales |
|---|---|---|
| Instability | [Total Totals][tt] = T850 + Td850 − 2 T500 | 8 K |
| Moisture | Total column water vapour | 12 kg/m² |
| Ascent | [Pressure velocity][w] at 700 and 500 hPa, negative for ascent | 0.25, 0.25 Pa/s |
| Motion | Speed of mean 700 and 500 hPa wind vector and magnitude of their vector difference | 8, 8 m/s |

Use q850 in kg/kg and e = 850 q / (0.622 + 0.378 q) in hPa. Apply
I4's inverse liquid-water formula with reference 6.112 hPa to get Td850
in °C. Total Totals is an instability proxy. This archive does not
supply CAPE. Require surface pressure strictly greater than 850 hPa for
instability and 700 hPa for ascent and motion. Column water requires
only a valid surface column. Never interpret a below-ground level.

**Joint** is the primary candidate. Sum all four group distances.
**Earlier joint** is its timing sensitivity. For each of the six tests,
weight by exp(−0.5 distance) and normalize over usable I3 donors.
Require the same channels at query and donor, at least 32 usable donors,
and otherwise return I3 exactly. Compare both joint models with uniform
weights over the identical above-ground donor sets to quantify the
effect of the support restriction. Withhold weather entirely to test
fallback. Keep the I3 counter mapping, inverse CDF sampling and exact
integer volume checks. No tuning or choosing a winner by test panels.

Use equal-site half-hour peak CRPS against I3, with 2,000 paired site
and common seven-day block draws, fourteen-day sensitivity, pooled
results, state omission, 28 mm/h strict threshold, timing, tail and
coverage gates. Require 5% gain before considering confirmation.
Report clock-hour depths ≥10 mm and observed ratios above two separately.
These diagnostics do not select models.

[wb]: https://weatherbench2.readthedocs.io/en/latest/data-guide.html
[assim]: https://confluence.ecmwf.int/spaces/CKB/pages/76414402/ERA5%2Bdata%2Bdocumentation
[ecv]: https://confluence.ecmwf.int/spaces/CKB/pages/250030334/Essential%2BClimate%2BVariables%2Bfor%2Bassessment%2Bof%2Bclimate%2Bvariability%2Bfrom%2B1979%2Bto%2Bpresent%2BProduct%2Buser%2Bguide
[tt]: https://www.weather.gov/lmk/indices
[w]: https://codes.ecmwf.int/grib/param-db/?id=135

## Exploratory terrain extension

After the atmospheric results, before running terrain, add the
[planned terrain comparison](../20261229-event-reconstruction/artifacts/experiments.md)
as a separate pair against I3. Keep all previous forecasts fixed.
Use the [2024 USGS mosaic](../20261226-ghcn/package.md#ned-2024-terrain-acquisition)
at the I2 coordinates and four cardinal offsets of approximately 10 km.
Estimate broad eastward and northward slopes by centered differences
over 20 km. Define uplift as their dot product with ERA5 (u850,v850)
at the primary clock and exposure as center elevation minus the mean
of the four offset elevations. Use the mean squared standardized
distance for uplift and exposure, scales 0.10 m/s and 250 m, with
the same clipping and weights as above. Positive values indicate
upslope flow and relative high ground respectively. Use a matched
uniform control. Require all five terrain values and surface pressure
above 850 hPa. Fall back to I3 under the same 32-donor rule.
The offsets use a 6,371 km sphere and local longitude scaling.
I2 coordinates are rounded to 0.01°. This proxy cannot resolve local
station exposure, terrain blocking or the actual flow around a ridge.
Report separately. No optimization or independent panel access.

## Replay and provenance

From the repository root, with the [I2 fixture](../20261229-hourly-peaks-i2/package.md#replay)
and [2024 NED mosaic](../20261226-ghcn/package.md#ned-2024-terrain-acquisition)
available, run

```sh
JOBS=16 bash research/ghcn-rs/intensity/i5/replay.sh
```

The optional positional arguments are a new output directory and an
existing I3 run directory. The default builds the I3 run if absent.
Use the locked research crate, Rust 2024 edition, DuckDB CLI 2.0.1,
GDAL 3.13.0, curl, shasum and system c-blosc 1.21.6 (BSD).
Set `BLOSC_LIB` for installations outside `/opt/homebrew/lib`.
`JOBS` controls download concurrency. Rayon uses the available CPUs,
then one worker. Polars uses one thread for reproducible serialization.

The first pass streams 5,110 global Zarr chunks through the Rust extractor.
Budget tens of GB of network traffic. `I5_CACHE` defaults to the ignored
`raw/` directory. Each of seven fields has 730 eight-step blocks holding
only the selected station slices. A retry uses the existing blocks.
[Axis hashes](artifacts/axes.sha256) include the source metadata and
ordered station points. [Field hashes](artifacts/strips.sha256) cover
the concatenation in increasing chunk order for each field. Each block
is little-endian f32 in time, station, level order, with 500, 700 and
850 hPa for profiles. Boundary samples outside the time range are dropped
during conversion. If a hash differs, investigate the source and cache
before retrying.

The verified run writes `era5.parquet` and `features.parquet`, plus
terrain features, paired draws, scores and JSON sidecars. The ERA5
file preserves source values even below ground. Only the masked
features enter weighting. `hour` is the integer UTC offset. Pressure
is in Pa, temperature in K, specific humidity in kg/kg and wind
components in m/s. See the table above for other units.
The [terrain hashes](artifacts/terrain.sha256) pin the extracted
heights in center, east, west, north, south order and derived features.
The replay checks the exact VRT hash, so regenerating the VRT with a
different GDAL version may require a serialization audit.

The replay verifies I2 development hashes, the pinned I3 run, extracted
data and forecast hashes before scoring. It checks all 11 sets of scores
including the common baseline, compares serial and parallel runs and
recomputes every tracked CSV. Only development summaries and receipts
are tracked. The research executable has no production API.

USCRN measurements come from [NOAA NCEI](https://www.ncei.noaa.gov/pub/data/uscrn/products/subhourly01/).
Terrain comes from USGS 3DEP. Contains modified Copernicus Climate Change
Service information, ERA5 [pressure levels](https://doi.org/10.24381/cds.bd0915c6)
and [single levels](https://doi.org/10.24381/cds.adbb2d47) for 2019–2022
via [WeatherBench 2][wb]. The project sampled and transformed the
regridded fields. Neither the European Commission nor ECMWF is responsible
for this use. See [results and review](results.md).
