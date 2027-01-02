# Solar forcing without a station radiation history

Start at 2348257 on feat/ghcn. Test the missing-channel problem separately
from the [S2 gap experiment](../20261228-solar-validation/results.md).
Treat the entire target as uninstrumented. S2 cannot be used here.
No DEM, shade model, changes to the generator or external comparison.

## Protocol before screening

Use the national CRN catalog intersection with NOAA hourly02 files
from 2019–2022. Check WBAN, coordinates, fixed local clock and every
Gregorian interval. Use good nonnegative SOLARAD with flag zero,
including accepted extremes. Require accepted observations at both
ends and at least 85% hourly support. Evaluate every accepted hour,
including zeroes, on [2019-01-01 08Z, 2022-01-01 08Z), indices
[341888,368192) since 1980. This is 26,304 one-hour periods with
February 29, 2020. Use the same nearest-cell ERA5 alignment as S2.
Both hourly energy sources refer to the preceding hour. No extrapolation.
No monthly or yearly completeness inference. Use only complete local
standard days with 24 accepted hours for daily energy.

Set aside all 19 station IDs absent from both earlier solar panels
before examining their radiation. No use for development or training,
even as donors. The eligible remainder supplies five station folds
by SHA-256 of station ID. Each prediction sandbox receives only
target coordinates and grid radiation, and donor series from other
folds. Exclude matching station IDs across all years and ignore
donors within 25 km or in the same ERA5 cell. No station offsets,
quality indicators, histories, fitted parameters or proxies derived
from hidden measurements enter target features. Keep a separate
private DuckDB archive for answers and fold membership.

## Frozen candidates

- F0 takes hourly ERA5 directly.
- F1 learns a pooled correction from other sites in 2019–2021, binned
  by the same ±7-day hour-of-day ERA5 maximum as S2 and fraction of
  that maximum. This models bias under different light conditions.
- F2 localizes F1 with distance-weighted station corrections, retaining
  pooled support where nearby evidence is sparse.
- F3 adds a distance-decaying correction from available same-hour
  donor anomalies around their fitted means. Fall back to F2.
- F4 transfers the F2 calibration from **only** visible 2015–2017
  solar validation inputs at other stations. It requires no contemporary
  measured radiation. The earlier hidden answers remain sealed.

All corrections operate in W/m². No negative energy and no positive
output when the grid envelope is zero. Fall back to the raw grid if
calibration is unsupported. This is retrospective forcing, not a
real-time prediction test. ERA5 is not guaranteed station-independent.

## Decision and reporting

Rank by equal-station daylight MAE (envelope >20 W/m²) subject to
station mean daily MAE no worse than F0 on the five-fold development
panel. Freeze the winner before scoring the held-out panel. Require
an upper paired 95% station bootstrap limit below zero versus F0 on
daylight MAE and nonworsening mean daily MAE there before recommending
a correction. Resample stations 10,000 times with replacement, seed
20261228. Report pooled and equal-station scores, site wins, low light,
daily totals and geographic donor support. Report F4 separately for
earlier-year transfer. Do not use the confirmation results to select
another candidate. F0 is the fallback without accepted evidence.
Exercise the chosen policy on the 18 thermal development targets
with no measured solar channel in our inputs. Keep forcing separate
from observed weather and limit the example to their established span.

## Preflight lock

[Screening](artifacts/preflight.csv) found 124 eligible stations,
3,241,412 accepted hours. Five development folds have 19, 23, 17,
23 and 24 sites (2,768,863 accepted hours). The 18 confirmation
stations have 472,549 accepted hours. Two stations lack endpoint
support. Sixteen more have zero accepted radiation in this window
but other weather spans the entire period. Add these 16 to the
18 unmeasured examples, after checking support. No answers exist
for this application panel. The historical arm can use at most
69 eligible 2015–2017 series after applying current station exclusions.
Freeze all [partitions](artifacts/inputs.sha256) before model fitting.

Use 80 W/m² light bins and ten grid-to-light fraction bins. Scale
residuals by max(light,80), clip to ±1, and shrink each site-bin mean
toward zero with eight pseudo-observations. F1 averages supported site
effects equally. For F2 and F4 use weights (1+(km/250)²)^−1.5 and
one unit of pooled weight. For F3 use eligible simultaneous residuals
after donor site-bin adjustment at light >20 within 350 km, weighted
by (1−km/350)² with one unit of zero residual. F3 skips the extra
term at target light ≤20. Freeze all settings before scoring.

## Selection before confirmation

F4 meets the daily criterion and has the lowest daylight MAE across
the five folds at 67.812 W/m², versus 68.042 for F3 and 75.395 for F0.
Freeze F4 versus F0. F3 has lower bias and slightly better daily MAE
in development. Do not switch based on confirmation. St. Mary and
Darrington have suspicious dark-hour values. Preserve all observations
for primary scores. Run a separate deletion check on development only.
