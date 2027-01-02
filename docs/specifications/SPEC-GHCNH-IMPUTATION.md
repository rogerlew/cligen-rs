# GHCNh hourly reconstruction research interface

Proposed revision 1, 2026-12-28. The [work package](../work-packages/20261228-ghcnh-imputation/package.md)
owns this research interface. No CLIGEN reader, generator, station format
or release profile changes. The existing [national screen](SPEC-GHCNH-NATIONAL.md)
defines accepted measurements and the UTC clock.

## Separation of inputs, predictions and scoring

The fixture builder projects only development rows of `masked.inputs`
and `masked.blocks` into a separate read-only input directory. For each
(station, element), array index i denotes first_hour + i hours. The first
and last values must be present. Intersect station blocks with that
element's support. Nulls can predate the synthetic outage. Only the
scorer's answer keys distinguish truly hidden measurements inside blocks.

An approved donor export uses the same time alignment and exclusions.
No original target panels, raw target files, answer paths, unrestricted
database connections or test arrays may enter training, fitting, cache
construction or inference. Compute any learned features after masking.
Exclude the target and its aliases from donors, including donor-derived
features. A variant using external fields with possible exposure to the
target has its own identity and scores.

The development scorer receives frozen output and `development.answers`
(station, element, utc, actual) in a separate process. Provide a read-only
frozen eligibility manifest of case keys, per-element support, outage blocks
and visible flags so the scorer can check membership. Require one output
per requested key and one score per artificial answer. Reject duplicate
keys, truth outside blocks, hidden endpoints and answers present in visible
input. A missing estimate counts as a failure and remains in the coverage
denominator. Do not score natural gaps as if their truth were known.
Never open reserved answers here.

## Hourly research product

Write one Parquet partition per station and run. Use one row per UTC hour
within the union of the station's supported intervals. A short record for
one field cannot shrink another field's record. Use a timezone-free
timestamp in microseconds with documented UTC semantics. Keys
`station` (UTF-8) and `utc` must be unique and ordered. Each field below
is a nullable Float64 with parallel columns `<field>_origin` (UTF-8),
`<field>_method` (nullable UTF-8), `<field>_donors` (UInt16) and nullable
Float64 `<field>_p05`, `<field>_p95` in the same unit.

| Field | Unit and clock |
| --- | --- |
| temperature | °C at clock hour |
| precipitation | mm in [hour, hour + 1 h) |
| dew_point_temperature | °C at clock hour |
| relative_humidity | percent at clock hour |
| wind_speed | m/s at clock hour |
| wind_direction | degrees clockwise from north at clock hour |
| solar_energy | J/m² integrated over [hour, hour + 1 h) |

- `observed` preserves the accepted value exactly. No method or donors.
- `imputed` requires a method, a missing input and strict interior support
  for the station element. Record actual contributing station count. A
  zero-donor fallback still names its method.
- `unresolved` is null within support with a recorded reason.
  `outside_support` is null outside the element's bounds, including absent
  elements. Do not infer endpoints from ERA5 or neighboring stations.
- `forcing` labels separately sourced auxiliary forcing, initially solar,
  within the requested supported target window only. Never use this
  origin to extend a measured channel or to relabel a reconstruction.
- Quantiles apply only to calibrated estimates. Supply both or neither.
  Direction requires circular treatment. Leave linear direction intervals
  null. Optional `wet_probability` is in [0,1] on reconstructed precipitation.
  Reject nonfinite values, negative precipitation, energy or speed,
  humidity outside [0,100] and direction outside [0,360]. Flag inconsistent
  measurements for review. Never change an accepted observation to fix
  an estimate. If consistency is impossible, withhold that export.

The run manifest identifies the station, verified fixed standard-time
offset, bounds per field, source receipts, units, feature and donor versions,
exposure class, split and mask digests, model, configuration, seed, code
revision, build and output hashes. Keep holdout membership in the scorer's
manifest. Do not make it a predictor.

## Daily producer and external comparison

Use verified local standard time without seasonal shifts. Require exactly
24 distinct hours per local day and complete civil years for delivery.
Reject partial boundaries and unknown offsets. Keep usable interior years
as separate contiguous runs. Sum interval precipitation and solar energy,
convert solar J/m² to langley/day by dividing by 41,840, take hourly
temperature minima and maxima, and average hourly dew point for the
proposed dew-point mapping. Record the difference between sampled extrema
and independent instrument extrema when available. Average speed as a
scalar and use the resultant meteorological vector for direction. Omit
both optional wind roles for the series if a valid direction is unavailable.
Disclose all omissions. Do not fill unsupported humidity to force export.

Write one `.prn.parquet` per run under
[the existing mapped daily contract](SPEC-OBSERVED-PARQUET.md) with
`masked_gregorian_v1`. Set `source_observed` true only when every contributing
hour of every supplied role is observed. All mapped values remain required
on masked days. Check mapped values and masks after CLIGEN v2 readback.
Keep hourly Parquet alongside daily output. The daily file cannot preserve
within-day storm timing.

Daily controls receive a separate, masked daily projection through
the [fresh-agent protocol](../work-packages/20261228-ghcnh-imputation/benchmark-dispatch.md).
The [daily receipt](ghcnh-comparison-v1.schema.json) is the only allowed
result. Its request digest binds the method, version, inputs and scorer.
A successful receipt reports elapsed milliseconds, unique site count,
complete site-day count and pooled daily signed bias, MAE and RMSE for
Tmin, Tmax and precipitation. Failure receipts contain only the version,
request digest, method and status. No free text is accepted.

The [hourly precipitation receipt](ghcnh-precip-comparison-v1.schema.json)
covers a separate request type. Use every original hidden precipitation
hour with an accepted observation within the frozen station window.
Preserve dry hours. Score each station and hour exactly once, with equal
weight per hour. Exclude naturally missing data. Require identical case
keys across methods. For success replace `days` with `hours` and report
only precipitation errors in millimeters per one-hour interval. Bias is
prediction minus observation. Apply the same failure and isolation rules
as for daily comparisons. The request pins the expected counts and clock.

## Implemented development cache at 522846f

The [research commands](../../research/ghcn-rs/README.md#masked-prediction-and-scoring)
implement a local intermediate format for paired experiments. No daily or
production weather product is emitted by this binary. The trusted exporter
selects the development partitions backing the DuckDB views, verifies all
six field totals and projects only temperature and precipitation. Each
key is an 11-character station ID, a dot and the element name.

- `inputs/roster.csv` pins the keys, timing subset and input SHA-256.
  Each input file contains a little-endian u32 starting UTC hour followed
  by little-endian f64 observations. NaN represents a missing input.
  `inputs/graph.csv` lists target, donor and rounded distance in meters.
  Optional ERA5 tables use UTC hour indices. The narrow gauge export
  stores five station IDs each followed by 26,304 masked f64 rain values.
- `private/manifest.csv` identifies the same input and private file by
  SHA-256 per key. The latter starts with u32 start and length and has a
  record for each missing hour, in order. Each record has u32 hour, u32
  block length (zero outside synthetic blocks), then f64 actual (NaN for
  a natural gap). The complement of the missing list within the inclusive
  support identifies visible hours. The predictor cannot read this directory.
- `predict` writes a new directory with the literal selection in `scope`
  and the key, input digest and forecast digest in `frozen.csv`. Each
  sparse row is u32 hour, f64 control, f64 estimate and f64 wet probability.
  Spatial trials append one u8 count of same-hour donors. For temperature
  the probability slot is unused. Dry and raw ERA5 rain controls classify
  positive amounts as wet. The candidate's probability is evaluated
  independently of its estimated mean amount.
- `score` checks input identity, scope and coverage in a separate process.
  `score-window` restricts Spokane comparisons to [341888, 368192).
  Emit one aggregate row per nonempty method, field and synthetic block
  duration plus the pooled result. Bias is estimated minus actual. Empty
  metric fields mean inapplicable. The controls and Spokane trials use the
  [frozen rules](../work-packages/20261228-ghcnh-imputation/artifacts/evaluation.json).
  These research CSVs stay separate from the external receipt interface.

A changed graph, mask, roster or support requires a distinct reviewed
fixture and digest set. A changed model requires new predictions. Never
replace the national archive or edit the held-out values to fit a run.

### Annual precipitation experiment

`ghcn-hourly HOURLY OUTPUT --annual-donors ACCEPTED_CSV` exports the
approved development-only gauge years. Each file is a sequence of
little-endian i32 years followed by one f64 per UTC hour of that year.
Nonfinite entries are unavailable. The manifest pins every gauge.
The [staging script](../../research/ghcn-rs/stage-annual.sh) adds
the distance graph and normalized ERA5 under `inputs/annual`.

`ghcn-rain predict INPUTS NEW_DIRECTORY SCOPE` requires the isolated
launcher. Select a precipitation station ID or `all` for full support.
Use `fifty` for the paired 50-site interval [341888, 368192), or `prior`
for the same keys with all target fits restricted to hours below 341880.
All offsets count from 1980-01-01 00:00 UTC. Each missing hour inside
support has one little-endian u32 offset followed by method triples
of expected mm (f64), wet probability (f64) and gauge count (u8).
The order is full, annual, calibrated, scaled. The two 50-site modes
append ERA5 and annual with ERA5 fallback. The count is zero for ERA5.
`frozen.csv` records station IDs and prediction digests.

`ghcn-rain score FIXTURE DIRECTORY SCOPE` checks scope, prediction
digests, ordering and coverage, then emits station and pooled CSV
records for hidden accepted values. [Evaluation details](../work-packages/20261228-ghcnh-imputation/artifacts/window-results.md)
define training periods and metrics. These sparse files are internal
development artifacts. They cannot serve as CLIGEN forcing.

### Conditional storm experiment

Use the annual precipitation launcher with scope `storm`. This uses the
same 50 stations, hours, masks and binary encoding as `fifty`, with five
method triples in order of ERA5, local, context, free and bridge.
The [frozen experiment](../work-packages/20261228-ghcnh-imputation/artifacts/storm-plan.json)
defines fitting, terms and controls. `score` uses the annual CSV format.
Scorer actions `events`, `blocks` and `thresholds` take the same arguments
and only accept storm scope. Emit the regional event table, annual CSV
with block length in place of station ID and the regional threshold table
for bridge respectively. Include a second bridge event diagnostic at
one third, without changing expected amounts or the primary wet threshold.

### Regional three-year precipitation and temperature experiment

The [regional replay](../../research/ghcn-rs/replay-regions.sh) uses the
same fifty development sites in [341888, 368192). Its graph is fixed
over the entire interval. All numeric records are little-endian.

- `ghcn-hourly HOURLY FILE --regional-gauges` exports 85 supplementary
  gauges as an 11-byte ID followed by 26,304 masked f64 rain amounts each.
- `ghcn-regions pack INPUTS CACHE` combines `observations.bin`, normalized
  `era.csv` and the verified masked observations. The digest-pinned
  `inputs/regions.bin` stores records with a 15-byte key `station.k.g`
  followed by 26,304 f64 values. Field k is 0 for temperature and 1 for
  precipitation. Source g is 0 for masked observations and 1 for ERA5.
  NaN identifies an unavailable observation.
- `ghcn-regions predict INPUTS NEW_DIRECTORY regions` requires the isolated
  launcher. Each station-element output has one u32 offset per missing
  hour followed by method triples of f64 amount, f64 wet probability
  and u8 donor count. Temperature ignores the probability slot. Both
  fields start with ERA5 and corrected ERA5. Rain then has full, expanded,
  terrain, scaled, scaled terrain, joint, joint scaled and rank estimates.
  The headerless `frozen.csv` pins the forecast SHA-256 for every key.
- `ghcn-regions score PRIVATE DIRECTORY` verifies both manifests and every
  forecast, requires a complete ordered join and emits hourly aggregate
  scores to stdout. The `events` and `thresholds` subcommands take the
  same arguments and report wet spells and cutoff sensitivity using
  [frozen definitions](../work-packages/20261228-ghcnh-imputation/artifacts/regional-development.md#storm-limits).
  These commands are limited to the frozen experiment. Changed estimates
  require a separate experiment identity and prediction digest.

### Conditional storm draws

Scope `draws` uses the same development window and missing keys as
`storm`. Each forecast has 32 method triples in ascending member order
starting at zero. The amount is the sampled nonnegative mm and the
probability slot holds its binary occurrence. Each series uses a common
station-specific transition fit. Actions `score` and `events` pool all
50 stations separately by member, then report the ensemble mean amounts
and wet frequencies under `mean`. See the [sampling plan](../work-packages/20261228-ghcnh-imputation/artifacts/storm-draws-plan.json).

### Daily PRISM rain constraints

Scope `prism` reuses the annual experiment's 50-site window and
`inputs/prism` cache. It checks the normalized PRISM data and frozen
storm forecast manifest and each station file before use. Use the
[noon UTC convention](SPEC-GHCNH-PRISM.md) on hour starts. This
precipitation-only extension uses 41 CONUS sites. Retain bridge unchanged
elsewhere and on both incomplete boundary days. Sparse outputs use the
annual format in order bridge, strict, half, fraction as defined in the
[plan](../work-packages/20261228-ghcnh-imputation/artifacts/prism-plan.json).

The existing isolated launcher and scorer commands accept this scope.
`score` reports station, covered and pooled station-hour scores.
`events` and `blocks` report the covered sample with the same rules as
the conditional storm experiment. `daily` compares reconstructed totals
on covered complete evaluation days that have synthetic gaps and no
natural gaps. `audit` summarizes eligible and excluded days, including
conflicts between the grid and visible gauges. This experiment is
potentially exposed to the hidden station measurements through PRISM.

The [second PRISM experiment](../work-packages/20261228-ghcnh-imputation/artifacts/prism-correction.json)
appends corrected_half and corrected_fraction triples to the original
four in the same scope. Audit additionally reports visible training
totals and ratios for the covered stations. Uncovered rows have empty
training fields. Rebuild predictions when switching between revisions.

### Local weather cache v1

Under the isolated fixture's inputs directory, store each normalized
series as `weather-v1/{era5,era5-donors,prism}/STATION.parquet` with
a matching `STATION.json`. Keep external weather separate from station
observations, masks, fits and private answers. The 50 ERA5 stations
use 26,304 UTC start hours [341888,368192) since 1980-01-01 and store
2 m temperature and hourly precipitation. Eight additional ERA5 donors
use the same clock and temperature only. The 41 PRISM sites use the
1,097 ISO dates from 2019-01-01 through 2022-01-01, with each label
ending at noon UTC. Use f64 for degrees C and mm. Do not round.

`ghcn-weather build INPUTS PRODUCT` consumes the corresponding pinned
normalization on stdin. Validate identity, complete time axes, fields,
units, finite values and logical hashes before publishing a complete
product directory by rename. `verify` checks a local product offline.
Sidecars identify site, coordinates, source, temporal conventions, units,
schema, coverage, normalized source digest and Parquet digest. Reject
missing, changed, reordered or incompatible input. Use the original
forecast identities and reports to test migration. Never substitute one
product for the other. Keep predictions and scoring separate.

## Two-part chained imputation experiment

The [epistat plan](../work-packages/20261228-ghcnh-imputation/artifacts/epistat-plan.json)
defines the research scopes `mice-station`, `mice-weather` and `mice-prism`
of `ghcn-rain`. Appending `-no-anchors` removes both adjacent wet indicators
for the [sensitivity check](../work-packages/20261228-ghcnh-imputation/artifacts/epistat-sensitivity.json).
Each uses the 41 covered stations from the regional
roster. A forecast row has the existing little-endian hour index and
two 17-byte estimates, the ensemble mean followed by its first realization.
Each estimate stores depth in mm, wet probability and contributing
gauge count. Publish only missing hours within station support. Require
the original accepted hidden station-hour keys before reporting scores,
gap-length groups or wet events. Training uses visible values in the same
three-year window. These scopes do not authorize confirmation or delivery.

## Temperature extremes experiment

The [temperature plan](../work-packages/20261228-ghcnh-imputation/artifacts/temperature-plan.json)
defines T0–T9 and the paired daily populations. `ghcn-temperature` uses
`predict INPUTS NEW_DIRECTORY Tn` in the isolated predictor and
`score FIXTURE DIRECTORY Tn` in the separate development scorer.
`preflight FIXTURE` freezes case counts and identities. Each forecast
file stores ordered little-endian u32 UTC hour indices and f64 °C for
the missing hours. For T9 store the UTC index of local midnight and
two f64 extrema only on complete local days requiring imputation.
Validate keys, membership and finite values against the original masks.
Keep sampled extrema separate from independent instrument extremes.

### Temperature hybrid experiment

The [hybrid plan](../work-packages/20261228-ghcnh-imputation/artifacts/temperature-hybrid-plan.json)
extends the development-only predictor with hourly T10–T14 and adds
`diagnose FIXTURE DIRECTORY Tn` to the scorer. Keep `score` compatible
with the T0–T9 results. All hybrid decisions must use visible observations
and fixed site coverage. The diagnostic groups include the nine stations
outside PRISM coverage, isolated missing hours, fully missing local days
and signed errors of consecutive hourly differences across local midnight.

## Separate temperature validation

The [validation package](../work-packages/20261228-temperature-validation/package.md)
owns the selected 64 test channels in a later window. The development
commands remain restricted to their original split. Use `predict` with
V2, V6, V7, V8, V13 or V14 inside the same isolated launcher and only the
validation input directory. V14 routes to T14 or T13 according to static
coverage and V8 routes to T8 or T7. The other methods retain their
original definitions. All emit hourly records with absolute UTC indices.
`audit-validation FIXTURE FORECASTS` checks the entire prediction set
and counts eligible days using only the independent missingness index.
The separate `validation/score.sh` verifies frozen implementation, forecast
and case receipts, projects only the selected station-temperature hours
and invokes `validate FIXTURE FORECASTS`. It must never provide answers
to the predictor. Any future model change requires a different holdout.

## Development humidity

The [joint humidity study](../work-packages/20261228-humidity/package.md)
uses `ghcn-humidity predict INPUTS NEW_DIRECTORY C|D` inside the macOS
sandbox. One pass fits H0–H8 and exploratory H9. The conditional C inputs may include station
temperature within artificial blocks. D receives only masked station
series and frozen temperature predictions. No masked moisture labels
enter either run. A separate `score FIXTURE C_DIRECTORY D_DIRECTORY`
process validates manifests, compares against development answers and
evaluates A/B conversion controls. Store internal missing hours by site
and method in Parquet with JSON metadata. Preserve accepted inputs. Mark
modeled, derived and observed components, distinguish latent dew point
when a station lacks a supported channel and never label it observed.
This is a research format, separate from the delivery interface.

Each output row identifies the integer method (0–9) and absolute UTC
hour since 1980-01-01. Store air temperature `t` and dew point `td` in
°C, `rh` in percent, vapor pressure `e` and deficit `vpd` in kPa. Write
rows when T, RH or supported Td was missing in the masked record.
The low three bits of `flags` mark estimates for T, RH and Td in order.
Bit 3 identifies latent Td, bit 4 a conversion from companions, bit 5
an inconsistent observation pair and bit 6 a zero RH report that has
no finite logarithmic inverse. Preserve observed values in those cases.

## Humidity validation

[H10](../work-packages/20261228-humidity-validation/package.md) selects
the complete H9 hourly state when the station has PRISM tdmean and H6
otherwise. Choose from input coverage before scoring. Keep the component
method and the full state together. A partial or corrupt grid fails the
cache checks. The separate no-PRISM arm supplies neither daily temperature
nor dew-point grids. No hidden temperature is supplied. Only the separate
scoring process can read the selected RH and supported dew-point answers
after checking frozen predictions. No production interface changes.

## H11 regional humidity policy

[H11](../work-packages/20261228-h11/package.md) selects H9 for continental
U.S. stations and H6 for Alaska and Hawaii, independent of daily grid
availability. If the daily grids are withheld, T13 supplies air and H9
skips its PRISM dew-point adjustment. The research output keeps H6, H9,
H10 and H11 as separate method rows for exact comparison. No production
schema or default changes.

## H12 humidity gap duration

[H12](../work-packages/20261228-h12/package.md) chooses H9 wherever
the PRISM dew-point grid is supplied or when a missing interval of at
most six hours has visible moisture anchors at both ends. It uses H6
otherwise. The predictor receives only masked station channels and the
same gridded inputs and air estimates as H11. Original block widths
are available only to the scorer. This is a research arm.

## H13 moisture transition

[H13](../work-packages/20261228-h13/package.md) keeps H9 with PRISM.
Without it, weight H9 at 1 through three hours from a visible moisture
anchor and at 0 from seven hours inward, using cubic smoothstep between
the two. Blend resolved dew point at fixed temperature in bracketed
gaps. Preserve H6 at censored edges. Restore visible components and
compute RH and vapor pressure from the resulting state. The separate
scorer evaluates consecutive changes without crossing natural gaps.

## Partial PRISM outages

The [outage experiment](../work-packages/20261228-prism-outages/package.md)
masks whole PRISM labels before fitting. Use both overlapping labels
to choose the air model for each local standard day. Use the current
12Z label for moisture. A missing label cannot contribute to bias
estimates or daily constraint training. Compare signed changes against
simultaneously hidden consecutive observations on the same switch times
in all three coverage scenarios.

## Covered-side temperature taper

The [air taper experiment](../work-packages/20261228-air-taper/package.md)
tests a cubic transition over six covered hours on either side of a
partial PRISM outage. Preserve the T13 outage path, original reports
and, in the guarded arm, the hard-switch daily temperature extrema.
Pass the resulting air estimates to H13. Check signed hourly changes
on the switch and each neighboring covered pair.

## Daily thermal comparison

The [blind development comparison](../work-packages/20261228-thermo-comparison/package.md)
requires matching full local-day manifests for Tmin, Tmax and mean
observed Td. Use the [closed aggregate schema](ghcnh-thermo-v1.schema.json)
and validate the method, request digest, complete key coverage,
scorer attestation and finite metric bounds before release.

## Solar development experiment

[Hourly solar](../work-packages/20261228-solar/package.md) uses a private
research binary, ghcn-solar. Stage writes one Parquet file per site in
each of inputs and private with a JSON digest sidecar. Each ordered UTC
hour has an explicit index. The input contains masked USCRN solar and
ERA5 shortwave in W/m². Private data carry the original accepted channel,
block lengths and local standard clock offset. Predict reads inputs only,
preserves observations and returns S0–S5 hourly means in W/m². It rejects inputs
without visible endpoints. Multiply by 3,600 for J/m². Scoring uses private
data only after prediction. This does not change climate Parquet or
assign an observed channel to sites lacking a radiation sensor.

### Solar validation

The private [solar validation](../work-packages/20261228-solar-validation/package.md)
uses `stage-validation RAW MASK_ROOT` with annual 2015–2018 grid strips
and the same station and unit checks as development. Station metadata
include the mask role. The fixed standard offset comes from the first
NOAA interval and must agree throughout. Exclude stations without
visible endpoints or 85% visible hours. `predict INPUTS OUT validation`
requires pinned masked inputs, emits S0–S2 only and has no access to
block lengths or answers. The validation scorer uses locked predictions.

### Daily solar comparison

The [solar benchmark](../work-packages/20261228-solar-comparison/package.md)
binds the daily gate to 27 stations and 1,008 station-days. A station
submission contains exactly date and solar_mj in MJ/m² for 1,096
chronological days. Unresolved dates outside the scored keys may be
blank. Reject missing targets, negative energy, values over 60 MJ/m²
and visible agreement below 98% within 0.1 MJ/m² at any station.
Only the scorer authenticates a successful aggregate. It contains the
version, request digest, method, status, sites, days, elapsed_ms and
solar_mj with pooled bias, MAE and RMSE. Failure receipts contain only
version, request digest, method and status. Timing is recorded separately.

A diagnostic request can bind the same checks to one of the two
predeclared partitions of the daily manifest (20 sites and 769 days,
or 7 sites and 239 days). Each requires a fresh registration, exact
coverage of its partition and the original per-site agreement check.
A partition cannot issue a full-panel result.

## Solar forcing experiment

The [whole-station holdout](../work-packages/20261228-solar-forcing/package.md)
uses the private Rust research binary ghcn-solar-forcing. Pack creates
one source Parquet per USCRN station. Separate prediction directories
contain target station coordinates and ERA5 hourly shortwave, plus
permitted training stations in Parquet. All axes are ordered UTC
interval starts. F0–F4 research estimates are hourly means in W/m².
The standalone application export stores explicitly labeled forcing
energy in J/m², method and donor counts. An unmeasured station has no
observed or imputed radiation rows. No change to the climate v2 schema.

### Transfer to an uninstrumented site

The private command `predict INPUTS OUT transfer` takes the earlier
2015–2017 donor cache and an explicitly bounded targets.parquet.
Targets have exactly station (US ID), lat and lon (double degrees),
start_hour and stop_hour (Int32, half-open hours since 1980-01-01 UTC)
and era (list of double ERA5 W/m² values). A caller must supply the
supported interval, with one finite grid value per hour. Never infer
support from the grid. Use only on unmeasured channels. Emit one
station Parquet with hour, solar_energy in J/m², origin, method and
calibration_sites. F0 indicates a grid fallback including dark hours.
The count refers to distinct contributing historical stations. The
JSON sidecar binds target, donor and output identities. This is a
retrospective research interface within 1980–2025, validated only
over the three-year test window.

## Wind development scope

[W0–W3](../work-packages/20261228-wind/package.md) add a separate visible-only
research experiment. `ghcn-wind pack WORK` reads the sorted development
location table, DEM ray samples and little-endian hourly OM extracts.
It writes station/hour ERA5 east and north components (m/s) as Parquet
with a JSON receipt and a station terrain table. `ghcn-wind predict
INPUTS DEST SCOPE` runs under the existing macOS sandbox per gap,
station or HUC2 fold. Inputs are the common external fields, ordered
station roles with inclusive support bounds and visible training triples
(station, UTC hour, speed and meteorological bearing). Missing keys are
unavailable. Calm bearing is internally ignored. No target reports enter
spatial inputs. DEST contains one Parquet per target with contiguous
supported hours, scalar speed, nullable from-bearing, resultant magnitude
and donor diagnostics. These are counterfactual development predictions.
Only the scorer intersects them with eligible holdout keys. They never
replace observations or feed the daily writer.

### W4 and W5 station-only experiments

[Hybrid protocol](../work-packages/20261228-wind-hybrid/package.md).
Scope `hybrid` uses the wind sandbox with a fresh visible-only G fold.
Inputs retain the W0–W3 roles, ERA5 cache and sorted training Parquet.
The temporal and calibration calculations see neither block identities
nor scoring keys. Output one Parquet per site covering every interior
missing pair and no visible hour. Each key has UTC `hr`, actual contiguous
`gap_hours`, visible `calibration_pairs`, `donors` and W2, TIME, W4 and W5
triples of `_s` speed, `_r` resultant and nullable `_d` meteorological
bearing. Never use spatial folds or a partial station with missing
boundary observations for this experiment. Keep counterfactual estimates
separate from the accepted records.

Scope `hybrid-guard` adds a W5G triple on a separate mask. Use the W4
triple when the W5 change in calm classification fails the station
support check in the protocol. Rebuild all controls using the same
reduced network. No earlier holdout keys are eligible as truth or
training.

### Blind daily wind comparison

The [wind benchmark](../work-packages/20261228-wind-comparison/package.md)
uses the [closed daily receipt](ghcnh-wind-v1.schema.json). Use all
7,641 eligible scalar wind days at 169 stations with a fixed 7,598-day
subset for bearings. A submission contains exactly date, wind_ms and
wind_deg for all 1,096 dates per site. A missing estimate on a required
key rejects the batch. Speed must be within [0,100] m/s and bearing
within [0,360] degrees. Omitted nontarget values may be blank. Require
98% per-site agreement on visible data within 0.1 m/s and 1° circular
with 0.000001 numerical tolerance. Wrap signed degree differences into
[−180,180) before scoring, pool days equally and report the separate
denominators. The gate verifies metric and timing bounds, authentication,
request identity and closed shape. Keep timing on failures separate
and retain no private comparator output.

After a full run failure, the five [fixed station groups](../work-packages/20261228-wind-comparison/package.md#registered-fallback-cohorts)
may also be registered individually. Bind each request to its own exact
counts and fixture digests. Only complete groups receive metrics.
