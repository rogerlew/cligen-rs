# Hourly wind development experiment

Start at 664c9f6 on feat/ghcn. Implement the [wind design](../20261228-wind-architecture/package.md)
as development research. No confirmation, product integration, elevation
conversion, other meteorological source code or external benchmark.
See [results](results.md) for execution and limitations.

## Frozen before prediction

Use ghcnh_utc_hour_v1, UTC Gregorian [341888,368192) since 1980-01-01,
2019-01-01 08Z through 2022-01-01 08Z exclusive. This gives 26,304
hours including leap day [352056,352080). Pin the inventory at 241
development sites with 5,547,736 visible pairs. Exclude 70 USL marine
sites and USW00000412 outside the US watershed coverage. Verify identical
visible values against simultaneous aviation reports FM15/FM16 within
10 minutes with matching source, report, alias and normal measurements.
Include accepted visible zero speeds with explicit calm or normal codes
as zero vectors even without a valid bearing. Reject variable bearings,
gusts and unknown source IDs. Seven normal zero-speed cases enter as
calms. Never use their direction for scoring. Require no shared source
aliases. Exclude USM00074455 near USW00094982 (under 1 km). Remaining
169 sites have 4,110,273 usable hours including 313,950 calms and
3,862 leap-day measurements. Score only eligible hours, no inferred
complete month or year. The observation height and averaging interval
are unresolved. Target reported aviation winds, without claiming verified
10 m measurements. Use the 2024 3DEP DEM where all samples are valid
and station elevation agrees within 100 m.

Use visible observations only. Retain all existing masked gaps. Add
one disjoint interior outage of each length 1/6/24/168/720 in each
year per station, with offsets based only on ID and year. Score hidden
usable pairs. Compare linear interpolation in time as an extra control.
For spatial tests remove an entire fifth of sites by deterministic ID
hash or one USGS WBD HUC2 drainage region from *all* station inputs.
Score all usable hours. No hidden target measurements in the prediction
sandbox. Restrict predictions to station support. Holdouts are conditional
on ERA5, which may have assimilated station observations.

W0 bilinearly samples ERA5. W1 uses local Delaunay interpolation of
speed and east/north components with three-neighbor inverse squared
distance fallback outside a usable triangle or when a vertex is missing.
Use a 450 km radius. Fall back to ERA5 with no donor. W2 adds simultaneous
departures tapered by exp(−distance/120 km) times the squared remaining
fraction of the radius, with unit prior. W3 adjusts W2's expected speed
at both ends with a pooled regularized regression on 300 m upwind shelter
and 1 km relative elevation. No intercept. Balance sites, bound the
adjustment at 40% and taper it in weak flow. Also score terrain alone.
No tuning on the evaluation scores. Direction from resultant components,
abstain if resultant < 0.1 m/s or <10% of positive scalar speed. Use
a 0.5 m/s estimated-calm threshold for diagnostics only.

Primary comparison uses station-balanced scalar MAE and vector RMSE.
Use mean absolute circular error on reference speeds >=2 m/s with coverage,
signed speed bias, upper-decile speed bias and calm rates as diagnostics.
Require both spatial tasks to improve mean MAE and vector RMSE by >=1%
over both controls before recommending a residual model for further
testing. Require the same improvement for terrain over W2, no more
than 1° extra bearing error, 1 percentage point bearing coverage loss
or 0.1 m/s additional absolute tail bias. Require sheltered and exposed
improvement before selecting W3. Allow at most twice W2 warm inference
cost for W3. No production recommendation or change to grades.

## Implementation and replay

The [Rust model](../../../research/ghcn-rs/src/bin/ghcn-wind/model.rs)
uses east/north components with meteorological from-bearings. W1 builds
a static triangulation on a spherical local azimuthal equidistant plane
with the target at the origin. W2 and W3 add a weighted mean of simultaneous
station errors to the target background with a unit-weight zero departure.
All three interpolate scalar speed separately. Clamp negative estimates
to zero. Use the resultant direction only when sufficiently coherent.
The time control uses two-sided linear interpolation across the available
brackets with ERA5 fallback if unbracketed.

For W3 sample 72 bearings and ten 30 m steps per bearing. Take maximum
upwind angle and linearly interpolate adjacent bearings at the ERA5
direction. Subtract the mean elevation of a 24-point 1 km ring from
station DEM elevation. Scale position by 50 m and angle by 10°, clip
each to ±1 and multiply by min(speed,10) × min(speed/2,1). Fit speed
departures by ridge regression with penalty 0.1 after averaging losses
over stations. Adjust background magnitude and retain grid bearing.
Apply this at both donor and target before computing departures.

Run from the repository root on macOS with Rust, GDAL, the national
DuckDB CLI, existing GHCNh development mask, hourly Parquet and local
2024 3DEP VRT. The clean replay uses cached OM grid extracts and the
watershed snapshot in the second argument. Choose a fresh destination.

```sh
p=docs/work-packages/20261228-wind
bash research/ghcn-rs/wind/replay.sh "$p/raw/new-run" "$p/raw"
```

Omit the second argument for fresh public acquisition. This needs curl,
Node and npm. The original run used the installed OM file reader 0.0.21
as a standalone external data decoder. The fresh-install route was not
part of the offline replay. Data revisions or tool version changes can
alter digests. Check differences before refreshing a pinned run.

Sources include the project's [NOAA national archive](../20261226-ghcn/package.md),
USGS 3DEP and [WBD HUC2 boundaries](https://hydro.nationalmap.gov/arcgis/rest/services/wbd/MapServer/1),
and modified Copernicus Climate Change Service [ERA5](https://doi.org/10.24381/cds.adbb2d47)
10 m wind fields via [Open-Meteo](https://open-meteo.com/) under
[CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Neither the
European Commission nor ECMWF is responsible for this use. Use annual
2019–2021 arrays and the first eight hours of 2022 from 504-hour Unix
chunk 904, offset 216. The Rust packer uses four 0.25° grid nodes.
At the nearest cell to USW00014910 the first three pilot hours and
first three hours of 2022 agreed with the previously cached components.
No external meteorological implementation source was consulted. The
Rust triangulation dependency is delaunator 1.1.0 (ISC).
