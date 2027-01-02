# Wind and hillslope climate from a station network

Research decision on `feat/ghcn` at `65fc9dd`, 2026-12-28. Evidence consists
of published studies and an [inventory of available inputs](inventory.md).
No wind model has been fitted or scored. No change to station eligibility,
the observed input contract or the generator.

**Build a point estimator that corrects hourly ERA5 with station departures,
then use the same estimator on representative parts of a hillslope.** A
ridge and a hollow can see the same regional wind and respond differently.
A valley anemometer reading 2 m/s when its sheltered site normally predicts
2 m/s gives no reason to slow the wind on the ridge. If several stations
are slower than expected *for their own sites*, that is useful evidence of
a regional error. This distinction is the main reason to interpolate
departures instead of raw observations.

## Evidence that changes the design

| Evidence | Decision for cligen-rs |
|---|---|
| [Hedrick et al. 2026, section 4.3](https://essd.copernicus.org/articles/18/5531/2026/essd-18-5531-2026.html) distributed hourly weather in Idaho's Reynolds Creek watershed for 40 years on a 10 m grid. They removed station exposure effects, interpolated wind, then applied destination exposure. They had only three wind sites before 1994. | Use the same terrain features at donors and targets. Cache upwind terrain angles. Include years with few donors in the tests. Their 10 m grid spacing says nothing about independently verified accuracy at 10 m. |
| [Winstral, Jonas & Helbig 2017](https://doi.org/10.1175/JHM-D-16-0054.1) found that two Swiss forecast products underestimated exposed winds and overestimated sheltered winds across a network of over 200 stations. Terrain predictors improved speed distributions. | Test directional shelter and relative elevation on speed first. Estimate US coefficients from training stations. There is no corresponding justification here for rotating flow along every valley. |
| [Haiden et al. 2011, INCA](https://doi.org/10.1175/2010WAF2222451.1) interpolated model–station differences in horizontal wind components after accounting for the observation level. | Use vector departures for coherent flow. Keep scalar speed information from stations without direction. Test a simpler analysis without INCA's full 3-D solver. |
| [Tuolumne Basin study, 2021](https://doi.org/10.1029/2020WR028536) compared several wind sources and terrain methods through simulated snow depth. Results depended on the input field and where sensors were sited. | Test background and terrain contributions separately. Snow-depth agreement is indirect evidence for wind. Defer computational flow models until direct holdouts show a consequential failure. |
| [Fiddes & Gruber 2012, TopoSUB](https://gmd.copernicus.org/articles/5/1245/2012/) grouped similar terrain to reduce simulation cost. | Evaluate a few actual DEM cells representing each hillslope, weight by represented area, and measure the approximation against dense evaluation. |
| [Daly et al. 2008](https://prism.oregonstate.edu/pubs/link/2008_daly-etal_ijoc.pdf) used physiographic similarity in climatological mapping. [Tang et al. 2024, GPEP](https://gmd.copernicus.org/articles/17/1153/2024/) separate precipitation occurrence from amount and support changing predictors. | Share geometry and weather inputs across variables. Give each variable its own observation rules, predictors and residual model. Climatological similarity alone cannot identify a particular storm. |

## Three different products

1. **Station outage.** Preserve every accepted reading. Fill only missing
   hours strictly inside the observed bounds of each station element.
   A measured speed with missing direction stays measured. Use visible
   target history for this task only. Keep unsupported estimates null.
2. **Uninstrumented point.** Predict at coordinates using other physical
   sites and background fields. Use a separately specified forcing product,
   even at the coordinates of a station missing the entire channel.
   Never extend a historical station record this way.
3. **Hillslope.** Specify a footprint and one fixed standard-time offset.
   Evaluate the point estimator at representative locations within that
   footprint. Reduce the simultaneous hourly estimates over area before
   calculating daily weather. A centroid request and a polygon mean answer
   different questions.

Use 1980–2025 for observed work. Reserve 1996–2025 for future station
`.par` work. Keep the [hourly](../../specifications/SPEC-GHCNH-IMPUTATION.md)
and [daily](../../specifications/SPEC-OBSERVED-PARQUET.md) contracts intact.
A new spatial forcing interface needs its own spec and fixtures before
implementation. Verify wind reference height for the intended downstream
consumer. For initial spatial tests use a declared 10 m reference wind
over open terrain. A sheltered in-canopy wind needs additional evidence.

## Hourly wind calculation to test

**Prepare observations.** Record physical site, source IDs and aliases,
instrument epoch, location, reference height, units, averaging interval,
time convention, QC and observation origin. Pair speed and direction only
when the source, time support and height are compatible. Distinguish
reported calm, variable direction, missing direction, sustained speed
and gust. Keep rejected values and reasons in the audit. An airport
snapshot, a one-hour average and [USCRN's approximately 1.5 m wind
speed](https://www.ncei.noaa.gov/access/crn/measurements.html) need
separate treatment. Initially restrict donor corrections to comparable
measurements. Do not apply a universal log-law conversion with unknown
roughness, snow depth or canopy displacement.

**Prepare terrain once.** Use the local 2024 one-arcsecond DEM in metric
tiles with a halo as wide as the largest search distance. Correct grid
north to true north. At each site and target cache elevation relative to
the surrounding terrain and the maximum vertical angle to higher or lower
terrain along each upwind ray. Start with the Reynolds Creek 300 m search
and 5° azimuth steps as a reference. Interpolate across sector boundaries
including north. Test a longer fetch only if residuals still depend on
broad exposure. Distances stay in metres when output spacing changes.
Flag voids, truncated rays and large station/DEM elevation discrepancies.
Use the terrain-free model where terrain is unreliable.

**Estimate an expected wind at every location.** Sample colocated
[ERA5 10 m components](https://cds.climate.copernicus.eu/datasets/reanalysis-era5-single-levels)
in a common earth-relative frame. Freeze the same spatial sampler for
stations and targets. Use continuous interpolation for maps and check
cell boundaries. Align timestamps and sampling intervals before comparing.
Use the background *from* direction to select terrain exposure at each
point. For the terrain candidate fit one regularized speed correction on
training sites using background speed, relative elevation and upwind
angle. Measure terrain departures from the background grid footprint to
avoid counting resolved relief twice. Shrink toward no adjustment under
weak flow or extrapolation. Keep background bearing here. Fit no target
intercepts for the spatial task.

**Apply simultaneous observations.** For a meteorological bearing θ
convert to radians and use [ECMWF's convention](https://confluence.ecmwf.int/pages/viewpage.action?pageId=133262398)
`u = −speed sin θ` eastward, `v = −speed cos θ` northward. For each of
speed, u and v separately, test this local update for an hour.

```text
departure_i = accepted_i − expected_i
estimate_x  = expected_x + sum(weight_i × departure_i) / (prior + sum(weight_i))
```

The positive prior gives the background a vote. Use nonnegative weights
that taper to zero at the search radius. Start with distance and observation
reliability. Cap the influence of clusters of colocated sensors. Estimate
the radius and shrinkage within training regions. Compute training errors
out of fold. Use speed-only donors for the scalar correction and compatible
paired winds for the two vector corrections with identical vector weights.
Clamp estimated speed at zero. Recover direction from the corrected vector,
then combine that bearing with scalar speed. Two equally strong opposing
winds can cancel in the vector average even at high scalar speeds. Withhold
an ambiguous bearing when the resultant is weak relative to speed. Never
turn missing direction into north. Confirmed calm contributes zero vector
and zero speed without a bearing.

With no comparable donors, use the eligible background and flag it. With
no background, use a separately tested station-only estimate within its
support or leave the hour unresolved. Save effective donor support, nearest
donor distance, disagreement, terrain extrapolation and fallback reason.
Calibrate uncertainty only on held-out errors. Output precision does not
increase just because the user requests more points.

## Add SNOTEL without duplicating evidence

[NRCS describes enhanced SNOTEL instrumentation](https://www.nrcs.usda.gov/sites/default/files/2023-02/J%20American%20Water%20Resour%20Assoc%20-%202023%20-%20Fleming%20-%20SNOTEL%20%20the%20Soil%20Climate%20Analysis%20Network%20%20and%20water%20supply%20forecasting%20at_1.pdf).
The [catalog inventory](inventory.md) found overlapping hourly average
wind metadata at 176 of 924 SNTL sites with dates touching 1980–2025.
The observations themselves still need screening.

- Query [AWDB](https://wcc.sc.egov.usda.gov/awdbRestApi/swagger-ui/index.html)
  by triplet, element, height/depth, ordinal, duration and validity dates.
  Preserve the data time offset and flags. Verify interval labels and
  direction averaging convention. Keep hourly averages distinct from
  instantaneous reports. Resolve shared instruments across networks first.
- Start with temperature, precipitation and snow state. Check [NRCS sensor
  bias corrections](https://www.nrcs.usda.gov/resources/guides-and-instructions/air-temperature-bias-correction)
  by epoch before fitting lapse rates. Derive increments from accumulated
  precipitation only over verified uninterrupted intervals. Detect resets
  and gauge corrections. Never assign a multi-hour change to the last hour
  or infer rainfall directly from snow water equivalent changes.
- A completed SNOTEL series can drive the local simulation. Only its
  accepted observations add independent station departures. Track source
  lineage through gap fills. If wind at site B came from ERA5 and station
  A, adding B to the network must not give A a second vote. Rebuild any
  dependent features inside each evaluation fold.

## Runtime and spatial resolution

Build the Rust implementation around a reusable **target plan**. Resolve
point or polygon geometry, grid-cell lookups, site epochs, candidate donors,
terrain features and area weights once. Store sparse neighbor lists with
stable order. Key the cache by inputs, DEM revision, projection, geometry,
feature settings and donor exclusions. Keep local Parquet partitions with
JSON sidecars recording source hashes, units, timestamps, model and folds.
Cache ERA5 per unique source cell and time chunk. Keep PRISM daily.

For a hillslope, intersect cells with the polygon and use horizontal
overlap area. Within each forcing neighborhood, group cells by elevation,
topographic position and directional exposure. Pick actual representative
cells so a group cannot invent a site halfway between ridge and valley.
Compare centroid, 4 and 8 representatives and full cells on small basins.
Preserve rare exposed ridges. Choose the smallest count meeting a declared
error budget against full evaluation. This measures numerical approximation
only. Independent instruments are still needed to test the meteorology.

Stream hours in bounded chunks. Compute each station's departure once per
hour, then reuse it across targets. Parallelize independent tiles with
Rayon and use contiguous arrays for the inner loops. Keep Polars reads
bounded and avoid nested thread pools. For H hours, R representatives
and K nearby donors the update costs O(H × R × K). Avoid materializing a
national DEM-cell-by-hour array. Reduce to local days as chunks complete.
Benchmark cold terrain setup, warm inference, I/O, peak memory and wall
time per station-year and hillslope-year separately.

For wind, area-average scalar speeds and vector components separately.
Use the resultant for direction. Apply the existing daily convention over
24 distinct local standard hours, including leap days. If a valid daily
bearing is unavailable omit both optional wind roles for that series and
report generated fallback. Disclose how many runs lose mapped wind.
Validate a separate policy before changing that behavior.

| Other field | Reuse of the plan |
|---|---|
| Temperature | Keep T14/T13 for the station task. Test spatial elevation departures and [valley cold pooling](https://doi.org/10.1029/2008JD009879) by hour and regime. Derive extremes after spatial averaging. |
| Humidity | Transfer moisture jointly with temperature, then derive consistent RH and dew point. Flag inconsistent measured pairs. |
| Precipitation | Retain the storm timing model. Test spatial occurrence separately from intensity. Respect the footprint and clock of daily constraints. Check daily mass, wet area, peaks and event timing after aggregation. Avoid a drizzle hour whenever any one donor is wet. |
| Solar | Retain S2 for gaps and F4 for missing-channel research. Aggregate energy over intervals. No explicit shading model. |

## First wind experiment

1. Use the [development inventory](inventory.md). Audit simultaneous
   pairs by reporting source, height, exposure, season, year and distance
   to the next compatible donor. Check how often a direction is absent
   at zero speed before interpreting direction coverage as sensor loss.
2. Run **interior outages** at 1, 6, 24, 168 and 720 hours. Mask speed
   and direction jointly, then test one-channel losses separately.
   Include nearby-in-time interpolation and visible target history as
   station-only controls. Hide all duplicate reports of masked values.
3. Run **whole-site transfer** with all years and aliases of the target
   withheld from training and donor inputs. Repeat with **whole basins**
   excluded to test sparse terrain. Compare identical sites and hours,
   including failures. Use [spatially blocked validation](https://doi.org/10.1111/ecog.02881).
   Reanalysis and station-based grids may already incorporate the target.
   Describe these tests as conditional on the available background. Seek
   independent ridge and valley instruments with verifiable provenance.
   [Johnston Draw](https://essd.copernicus.org/articles/10/1207/2018/)
   is a candidate only where original measurements are distinguishable
   from published fills. The Reynolds Creek derived grids cannot serve as
   independent observations.
4. Compare **W0** raw ERA5, **W1** station triangulation of speed and
   vector components with an explicit outside-hull fallback, **W2**
   ERA5 plus station departures, **W3** W2 with exposure at both ends.
   Also report the terrain-adjusted background alone to isolate the
   contribution of live donors. Repeat the preferred method with and
   without SNOTEL on identical targets after sensor screening.
5. Report station-balanced speed MAE and bias, vector RMSE, circular
   bearing error on observed noncalms, calm frequency, high-wind tail,
   daily mean speed and directional availability. Count abstentions.
   Examine simultaneous ridge–valley contrasts, sensor height, low donor
   density and early years separately. Check 359°/1° wrap, opposing flow,
   flat terrain, tile seams, donor loss, polygon subdivision and clock
   boundaries. Bootstrap by basin for spatial comparisons.
6. Retain W2 only if it beats the simpler controls. Prefer W3 only if
   it improves on the best simpler method in exposed and sheltered sites
   without material loss in overall skill, extremes, coverage or runtime.
   Freeze tolerances, calm conventions and folds before scoring. Keep
   station and spatial decisions independent. Reserve a separate
   confirmation set. No production selection follows from this review.
