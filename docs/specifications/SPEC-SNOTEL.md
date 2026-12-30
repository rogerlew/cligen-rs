# NRCS SNOTEL research archive v1

The [acquisition record](../work-packages/20261229-snotel/package.md)
owns the frozen roster, experimental results and replay commands. No
changes to generator behavior or to the national GHCNh database.

## Archive contract

* Request every published SNTL triplet with `activeOnly=false`. Include
  every catalogued station element through the 2026 inventory year.
  `roster.parquet` preserves coordinates, metric elevation and station
  clock. `sensors.parquet` associates station, duration and
  `code:heightDepth:ordinal` with native units, precision, period and
  derived status. An absent height is an empty string in the key.
* Each line of `queue` specifies an immutable job ID, triplet, duration,
  inclusive first and last years and comma-separated element keys.
  `raw-json/<job>.json.zst` stores unedited AWDB responses. Each frame
  contains a JSON array. Concatenated frames represent disjoint groups
  of sensors in a job. Decode as a stream of arrays. Preserve suspect
  readings, duplicates, edits and nulls.
* `parquet/<duration>/<job>.parquet` uses `station` and `element` strings,
  `period` Int32, `value` and `original` Float64, `qc`, `qa`, `original_qc`
  and `collection_date` strings. Units are native. `period` is local
  standard hours from 1970-01-01 for hourly and daily labels, with daily
  labels at 00. For longer durations it is YYYYMMpp with 01 or 02 for
  the semimonth and zeros for unused components. Retain year labels as
  published for water and calendar years.
* Publish a sibling `.json` receipt last. It records the request, raw and
  Parquet hashes, row counts, element metadata, non-increasing label
  counts and requested keys absent from the reply. An empty reply means
  no data returned. Never interpret it as a zero or as evidence that a
  sensor never existed. `partial/<job>` salvages readable elements after
  failure. Prefer a successful full retry over any partial copy.
* With `prune-verified` enabled, the worker rechecks the request, raw and
  Parquet hashes, then atomically publishes a sibling `.pruned` file
  containing the SHA-256 of the exact receipt before removing the raw
  response. Keep the three files together. Subsequent checks require
  the Parquet hash and either the retained response hash or the matching
  retirement record. A missing source without that record fails verification.
  To recover lost Parquet after pruning, fetch the source again. NRCS
  may have revised its contents since the first capture.
* The original inventory remains intact. `weather/queue` covers the
  outstanding daily weather and secondary hourly sensor-years selected by
  `weather-queue.sql` at the cutover. Each queue passes transport verification
  only when every request in it verifies. Keep absent series separate from
  requests discarded by scope or failed in transport.

## Development DuckDB

`input` and `hourly` share triplet and zero-based hourly index. The panel
starts at local 2019-01-01 00 and stops after 2021-12-31 23. It includes
February 29, 2020. Match hourly grid data in UTC using the station's
fixed offset. Use instantaneous temperature and RH at the labeled hour.
Shift interval-ending mean RH, mean wind, direct rain and gauge changes
back one hour. Prefer instantaneous RH when both are valid. The midnight
following December 31 supplies the final interval end only. Daily AWDB
PRCP labeled D governs D. Its corresponding PREC reading should agree
with the gauge at D+1 midnight. Abort on less than 60,001 pairs or at most
97% agreement across the panel.

Use unambiguous V, C or E values within the explicit physical screens in
`panel.sql`. Convert temperature to °C, precipitation to mm, wind to m/s
and preserve RH in percent and meteorological direction in degrees.
`*_obs` contains retained station values. Only direct PRCP can anchor
observed rain. `*_filled` uses all accepted inputs. Never fill beyond
the first or last usable sample for the channel, or invent a missing
channel. Direction is undefined without positive speed.
`rain_method` 1 uses the grid without a complete daily constraint, 2
allocates a daily amount, 3 retains all direct hours, and 4 preserves
observations that already exceed the daily amount. Null means outside
support. For precipitation, support includes usable adjacent cumulative
readings. The `input.precip` candidate may be a gauge rise. Check
`direct_precip` before treating it as an observation.

Use `held` and `scores` for development errors. Each target station is
masked separately, with other stations visible. `*_truth` excludes missing
observations and support endpoints. `*_era`, `*_local` and `*_hybrid` are
development estimates. Never score `*_filled` against its inputs. Block
length zero in `scores` denotes the pooled result. `rain_days` checks mass
independently of timing skill. There is no month or year eligibility grade.

## Screening v1

The [screening record](../work-packages/20261229-snotel-screen/package.md) uses
the 934-site roster. Include local 1980-01-01 00 through 2025-12-31 23
and clip to inclusive station operating dates. Daily labels represent
whole local days. Accept the following midnight for interval-ending
values only. Do not backfill an absent station or mask away differences
in channel start and end dates.

Within each channel's first and last usable labels, count every interior
missing slot. Express lengths in hours. A daily slot contributes 24
hours of daily support but supplies no hourly observation. Follow the
GHCNh full-span rule of at least 87,660 accepted hours, at least 90%
coverage, longest gap at most 2,160 hours, and at most 5% of the span
in gaps lasting at least 720 hours. Compare a separate sensitivity run
that splits at gaps longer than 2,160 hours and reapplies the same tests
inside each segment. A segment cannot authorize bridging its boundary.

Require individually eligible air temperature and daily PRCP with
at least 87,660 hours of common span for a temperature and daily rain
candidate. Also report the subset with eligible hourly PREC and the
same three-way overlap. These groups indicate potential forcing
coverage only. Report observed joint availability independently.
Preserve secondary sensors separately. Never pool them to claim
primary eligibility. Report calendar counts and missing time by
month of occurrence. Assign each gap event to its start month.

### Field definitions

Use station standard clocks. On the hourly axis intersect the study
window with the published start and end timestamps, inclusive at the
source resolution. Exclude intervals starting before opening or ending
after closure. Apply the inclusive operating dates to daily labels.
Only a terminal interval end may come from 2026. The seven instantaneous
or mean weather inputs follow the development rules above. Accept V, C
or E and finite values, collapse agreeing copies and reject labels with
conflicting accepted values before range checks. See `CHANNELS` in
`research/ghcn-rs/snotel/src/screen.rs` for the full list of elements,
native units, ordinals and inclusive limits. Agency edits and estimates
may contribute. Coverage alone cannot establish sensor fidelity.

* `temp` is TOBS. `rain_day` is daily PRCP. `gauge` is the instantaneous
  PREC state. `gauge_pair` requires consecutive PREC, a 0–6 inch
  change and no October 1 reset. It measures availability of potential
  timing information only. `rain_direct` is hourly PRCP.
* `humidity` accepts RHUM at the hour or the following end-stamped
  RHUMV. `dewpoint` uses DPTP. `wind_speed` uses mean WSPDV.
  `wind_vector` requires speed and either calm or valid WDIRV.
  `solar` accepts either SRADV or SWINV, retained at the interval start.
* `swe` and `snow_depth` use WTEQ and SNWD. `swe_day` and `depth_day`
  are their daily counterparts. `tmin_day` and `tmax_day` are independent
  accepted labels. `extrema_day` requires both with minimum ≤ maximum.
* `temp_99`, `temp_2`, `gauge_2` and `rain_day_2` track alternate ordinals.
  Do not assume independence from primary values.
* `joint` requires simultaneously accepted hourly temperature, hourly
  gauge state and that day's total. `hourly_era` restricts this mask to
  the first through last calendar years having joint values on ≥90%
  of **all** calendar hours. Retain every intervening year. Trim only
  the two outer boundaries to jointly accepted observations. Apply
  the same full-span tests to that window. This is a retrospective
  selection diagnostic. It does not replace the full-record rules.
* `monthly.period_h` is a descriptive test. With ≥28 days of in-support
  time, try periods 1, 2, 3, 4, 6, 8, 12 and 24 hours and all possible
  local phases. Require ≥90% of observations on the grid and ≥90% of
  the grid observed. Zero means no match or insufficient evidence.
  `off_schedule_missing_h` counts missing hours outside the matched
  grid. No hour changes its observed status because of this test.

### Standalone database

Run `bash research/ghcn-rs/snotel/screen.sh`. In `station-screen.duckdb`,
`quality` holds one row for every station and field including zero-support
channels. `segments` uses the same schema. `first_h` and `end_h` are
relative to 1980-01-01 00 local, start inclusive and end exclusive.
`last_local` names the last accepted slot. `gaps` uses start index and
duration. `outages` adds timestamps and `gap_summary` groups events by
local start month and duration. `monthly` and `annual` allocate missing
time to the actual months and years intersected. Exposure in these
tables excludes unsupported tails, while `annual.calendar_h` includes
the entire year.

`station_screen` provides the roster and candidate flags. `candidates`
contains common windows under the full and split policies. For the
hourly-era candidates, `era_availability` separates unsupported from
missing hours inside the candidate window. `era_missing` counts each
missing joint hour exactly once, including its component statuses,
reported wet/dry day and whether it belongs to a gap from 01 through
23. `era_gauge_flags` counts raw gauge rows before range checks.
`input_qc` counts source labels within the analysis calendar, including
the end stamp, before clipping to station lifetimes. `alternates`
uses native slots. `sources` and `acquisition` preserve queue history.
All grade flags here describe record availability only.

## Precipitation holdout v1

The [fixture](../work-packages/20261229-snotel-precip/package.md) uses
local hours since 1980-01-01, with end-exclusive bounds. A gauge state
and temperature are point observations. Direct PRCP is assigned to the
preceding hour. A daily control belongs to its labeled day. Use only
full local days for target selection. Preserve all natural gaps, do
not mask the first or last accepted sample of a channel, and do not
synthesize observations outside support. Convert inches to mm and °F
to °C. V, C and E are accepted under the screen and distinguished in
the answer keys. Use V as the primary observed benchmark and report
agency-corrected and estimated labels separately.

One masked input panel spans the union of the selected station windows.
Classify a block into a cohort only if its guarded footprint fits.
When both cohorts apply, their scores are paired. Do not count a
block twice in a pooled statistic. Use a fixed station holdout and
a 2022–2025 exclusion for later years. Omit 2019–2021 targets at
reserved stations because these years have already been explored.

Choose disjoint local dates deterministically. Include wet and dry
01:00–midnight gauge gaps, shorter outages, the water-year change and
3-, 7- and 30-day outages. The first three retain daily controls.
The last suppress all panel channels and add a guard day at each end.
Never select a hidden daily amount by magnitude. Keep other gauge
ordinals, unmasked raw panels and same-station derivatives out of
model inputs. Retrospective boundary readings and available daily
controls are legitimate constraints, never independent truth.

### Masked database and key separation

`fixture.duckdb` is self-contained. Join `hourly` and `daily` on
`(id,t)`, where daily indices denote local midnight. `stations` carries
geography, `utc_offset`, the panel bounds `lo,hi`, hourly-era bounds
`era_lo,era_hi` (zero if absent), `strict_site` and `reserved_site`.
`hourly` has `temp_c`, cumulative `gauge_mm` and interval `direct_mm`.
`daily` has `daily_mm`. All precipitation fields have corresponding
`*_qc` columns. Null both value and grade wherever a reading is hidden.
Use `training_hourly` and `training_daily` for fitting. They exclude all
reserved sites and all observations from 2022 forward. The broader
masked tables supply retrospective inference context only.

`blocks` identifies each holdout by `block`, station, `fold`, `kind`
and cohort flags. The `core_*` interval defines the scoring dates,
`mask_*` includes guards and `gauge_*` is the exact hidden state
interval. All three use half-open local hour indices. `targets` adds
local timestamps, UTC hour indices (local minus offset), days and
gauge gap length. `development_blocks` restricts this view to development.
For prediction, generate the requested channel over the full applicable
interval without consulting answer availability.

Use a separate scoring process after fixing predictions. Each key has
`answers(block,t,field,mm,qc)` with unique `(block,t,field)`, `observed`
for V only, and `complete_direct_days` for 24 distinct V intervals.
`field` is `gauge`, `daily` or `direct`. Only score accepted core
readings. Natural gaps, guards, temperature and direct observations
suppressed during short gauge gaps carry no labels. Keep the reserved
key closed during development. The split tests transfer of fitted
parameters with local context available. It does not simulate stations
with no history.

## Precipitation development baselines

The [baseline package](../work-packages/20261229-snotel-baselines/package.md)
uses only the training views and development block geometry. The Rust
`baselines` command consumes a masked Parquet export of those views and
writes hourly predictions keyed by block and local hour. Each method
supplies a cumulative gauge state and interval rain in mm. Score gauge
states only inside their masks. Derive daily estimates by summing 24
predicted intervals. Never convert a falling gauge into negative rainfall
or difference through the October reset. Daily controls and cumulative
states can disagree, so evaluate them separately. Run scoring in a new
process after hashing predictions. Only the scorer may read the development
key.

## P3–P5 development experiments

The [experiment](../work-packages/20261229-snotel-p345/package.md)
uses P2's masked roster and fixed guard budgets. `rain-grid` packs the
404 development cells as precipitation in mm with JSON sidecars.
Each series begins at 1996-01-01 00 UTC, includes 227,928 hours through
2021 and nine more intervals to cover the final local day. Use a single
one-hour shift from interval end to interval start. Reject missing,
misaligned or corrupt grid data. Neither local reporting days nor
station support change with the addition of ERA5.

`experiments` reads the same masked views as `baselines` plus station
elevations and grid precipitation. P3–P5 preserve observed daily totals
and the P2 guarded gauge budget whenever available. Return `g3–g5`
for masked gauge states and `p3–p5` for interval rain on every
development core hour. Score in a separate process paired to frozen
P2 predictions by block and local hour.

## P6 development comparison

[`p6`](../work-packages/20261229-snotel-p6/package.md) reads the same
masked station panel and ERA5 cells as P5. With a hidden daily amount,
use 75% P2 peer mean and 25% grid precipitation before budget scaling.
Use the grid alone on days without a reporting peer. Skip the wet-day
taper and all station-pair adjustments. Reuse P5's hourly timing and
P2's guard and water-year rules. Emit `g6` and `p6` in mm by `block,t`
and compare with the frozen P2 and P5 files on identical keys.

## P7 development comparison

[`p7`](../work-packages/20261229-snotel-p7/package.md) uses the P6
peer and grid blend. Before gauge normalization apply P5's occurrence
taper using the unadjusted peer weights. Keep grid-only days unchanged
before normalization. Preserve the P5/P6 hourly distribution and all
visible controls. Emit `g7` and `p7` in mm on the same `block,t` keys
as P5 and P6.

## P8–P10 PRISM development comparison

[`prism`](../work-packages/20261229-snotel-prism/package.md) runs on
the masked P7 calendar. Check the PRISM AN91d daily precipitation
cache for 508 continental sites, 9,498 labels per site from 1996-01-01
through 2022-01-01, including seven leap days. Units are mm.
The grid day ends at 12 UTC on the date shown. At the continental
sites with offset −8, the first four local hours belong to that date's
grid day and the next twenty to the following grid day. Use ERA5
intervals already shifted to their start hour. Require both complete
grid days for alignment. Exclude partial edge days from calibration.
Keep the station windows and all observed amounts fixed. Alaska uses P7.

Emit `g8`, `g9`, `g10` and `p8`, `p9`, `p10` in mm by `block,t`.
P8 uses PRISM amounts with ERA5 timing. P9 and P10 use P7 timing
with raw and site-corrected PRISM daily weights respectively.
Keep PRISM-exposed development results separate from independent
evidence.

## Fixed P8 and P7 validation

The [protocol](../work-packages/20261229-snotel-validation/protocol.md)
defines the reserved station, time and joint comparisons. Run `validation.sh`
to reconstruct forecasts and verify checksums without scoring. Use
`validation-grid` for the 479-cell ERA5 cache. Require ten overlapping
end stamps at the 2022 seam. Retain 263,001 intervals from 1996-01-01 UTC,
including the nine-hour tail. Join daily PRISM at 622 sites on the
1996–2025 calendar and check the 508 overlapping 2022-01-01 records.
Fail if either input has holes. Treat Alaska as outside PRISM coverage.

`validate-rain` reads only the masked context and grids. Exclude reserved
sites before ranking donors. Skip all calibration. Run P7 as a reference
and use its output for Alaska and for a positive guarded outage budget
with zero aligned PRISM signal. Preserve the P8 rule for a controlled day
without grid rain. Use local ERA5 timing or uniform weights if ERA5 is dry.
Emit `block,t,donors,timed,bounded,fallback,g7,g8,p7,p8` for every core hour.
`bounded` means that the two gauge anchors provide a usable outage budget.
`fallback` flags the entire block when P7 replaces P8. The g columns are
gauge states in mm on hidden intervals, and the p columns are hourly
precipitation in mm. Score only with the separate aggregate SQL after
freezing the inputs, code, protocol and predictions.

## Temperature development v1

Run [temperature.sh](../../research/ghcn-rs/snotel/temperature.sh) after
preparing the screened snapshot and v1 cohort. The [experiment](../work-packages/20261229-snotel-temperature/package.md)
uses only the 534 development station windows before 2022. Use TOBS::1,
TMIN::1 and TMAX::1 in °C. Preserve visible V, C and E. A daily pair
is eligible only when ordered. Exclude E daily controls from S6 and S7.
Use monthly calibration on fully visible intervals with at least 30
pairs. Daily extrema in the archive are the extrema of the hourly series.

`temperature-mask` writes the simultaneous mask and separate development
labels. `temperature-grid` caches 404 instantaneous ERA5 cells. Use the
station UTC offset with no interval shift. PRISM is continental only.
The 24 hours starting 04 local belong to the label ending the following
day at 12 UTC. `temperature-predict` reads masked inputs. Compare checksums
before scoring. `temperature-restore` rejoins the development labels after
scoring. `temperature-fill` refits using observed records. Publish only
internal temperatures from first through last accepted observation.

The local `raw/temperature.duckdb` contains `metadata`, `stations`,
`methods`, `samples` and `daily`. Use `station_hours` for station ID,
local time, observed °C, QC, final °C, method and review flag. Use
`station_days` for local date, extrema, review and filled hour counts
on complete days. The integer hour axis in `hourly` starts at local
1980-01-01. `stations.first_t` and `stop_t` bound temperature support
with an exclusive stop. QC 3, 2 and 1 mean V, C and E. QC 0 means filled.
The method identifies the last adjustment that changed the estimate.
Review flags mark >15 °C disagreement with locally corrected ERA5 before
the final fallback. They do not establish that an observation is wrong.

## S7 temperature validation

Run [thermal-validation.sh](../../research/ghcn-rs/snotel/thermal-validation.sh)
with the screened roster, precipitation fixture and temperature development
caches. Follow the [protocol](../work-packages/20261229-snotel-temperature-validation/protocol.md).
Rebuild inputs and forecasts in a private temporary directory. Never run
the reserved scorer in a replay.

`thermal-validation-mask` reuses the development gap sampler on eligible
reserved station-years only. It separates masked hourly data, native daily
controls, block geometry and sealed hourly labels. `thermal-validation-grid`
extends the instantaneous ERA5 history to 479 cells and 263,001 hours.
Check all nine overlapping UTC hours at reused cells. PRISM supplies
10,958 labels per continental site. Verify coordinates, physical date
order and agreement across the 2022-01-01 overlap.

`thermal-validation-predict` excludes all 118 reserved stations before
donor ranking. It estimates station-local corrections from visible
pre-2022 data. It emits S2, S3, S4, S6, S7 and `outage` at each interior
missing hour. The latter is S7 without the native daily adjustment or
its calibration. It keeps PRISM in continental predictions. All methods
preserve observations. Only the separately frozen aggregate scorer
may match predictions to the sealed target labels.

## S8 estimated daily controls

Run `bash research/ghcn-rs/snotel/s8.sh` with the development caches.
The separate Rust example `s8 challenge` adds 24-hour masks to the
development panel. `s8 predict` consumes only masked station hours, daily
controls, ERA5, the station roster and frozen S0–S7 trajectories. Emit
`s8/{sid}.parquet` with `sid,t,s8,route` on every interior missing hour.
Route 0 keeps S7 outside ordered estimated pairs, 1 lacks complete support
or calibration, 2 fails a consistency check, 3 fails a safety check, 4
admits a partial day and 5 admits a full day. See the
[development protocol](../work-packages/20261229-snotel-s8/protocol.md).
The separate development DuckDB retains S7 flags and methods, adding
method 5 only for changed values. No production or validation input changes.

## S8 validation

`bash research/ghcn-rs/snotel/s8-validation.sh` replays the
[transfer protocol](../work-packages/20261229-snotel-s8-validation/protocol.md)
without scoring. Extend the 652-site thermal panel with 41 temperature-only
sites. Preserve the v1 calendar and masked hours, generate new local-day
targets, and fit both S8 calibrations only through 2021. Keep the same
prediction and route schema. Only the separate aggregate scorer reads the
new sealed projection.

## Humidity development

Run `bash research/ghcn-rs/snotel/humidity.sh` with the S8 development
archive and temperature grids. Use the [joint holdout protocol](../work-packages/20261229-snotel-humidity/protocol.md).
Rust example `humidity` provides `grid`, `mask`, `predict` and `fill` stages.
The research DuckDB uses `sid,t` on the S8 local standard clock. Keep
instantaneous and interval-mean RH source codes and independent grades.
RH is percent, temperature and dew point °C, pressure and vapor pressure
deficit kPa. Distinguish measured support and stations without humidity
sensors in views. Preserve observed values and mark inconsistencies.

## R5 and R6 validation

`bash research/ghcn-rs/snotel/r-validation.sh` rebuilds the
[humidity validation](../work-packages/20261229-snotel-humidity-validation/protocol.md)
masks and both sets of predictions without opening moisture answers.
The validation run uses the 693-site temperature roster. Keep prior
temperature masks in force. Apply weather calibration only through
2021. Use 47 eligible humidity donors. The scorer reads the separate
answer projection once after freezing the paired predictions.

## SNOTEL wind development

Run `bash research/ghcn-rs/snotel/wind-archive.sh` with the screened AWDB snapshot and S8 development database. The [protocol](../work-packages/20261229-snotel-wind/protocol.md) fixes the tests and selection rule. Rust example `wind` packs the grid, masks both channels, predicts the held intervals and refits on all available development observations. The grid contains Copernicus ERA5 10 m eastward and northward components in m/s, sampled through 09 UTC 1 January 2022. Average the two bracketing vectors for each local hourly interval.

Use the S8 `sid,t` keys. `s_first,s_stop` and `d_first,d_stop` are separate half-open channel ranges. Restrict measured channels to those ranges. Model missing speed at direction-only sites over the direction record. At sites with neither sensor label estimates separately and stay within S8 air support. Preserve WSPDV converted from mph with factor 0.44704 and WDIRV in degrees, with `qs,qd` codes 3 verified, 2 corrected, 1 estimated and 0 missing. Retain original 0 and 360 bearings. The `direction` view column is the meteorological direction from which wind blows, normalized to [0,360) for positive speeds only. Calm has zero vector components and undefined direction. No sensor height is inferred.

Use `reviewed_hours` for the additional post-fit wind checks. Join the same station and hour to `wind_review` for flagged hours only. In `review_flags`, set bit 1 for speed ≥30 m/s, bit 2 if speed exceeds the WSPDX::1 maximum by more than 5 m/s and bit 4 on a run of at least 24 consecutive reported zero speeds. Apply the same local clock, grades and duplicate rules to hourly maxima and screen to 0–200 mph. The diagnostic is available at paired sites only and does not change the reconstruction. See `wind_review_reasons` in the archive.

## N2 and N4 validation

`bash research/ghcn-rs/snotel/n-validation.sh` replays [independent validation](../work-packages/20261229-snotel-wind-validation/protocol.md) without scoring. Use the S8 validation roster and wind-only masks. Keep the 77 development donor sites fixed and exclude self. Fit on visible observations through 2021, retain retrospective endpoints and test N4 again without the target's wind history or channel dates. Compare each model separately to ERA5 on station-averaged speed MAE and vector RMSE. Source flags and maximum wind are diagnostics only.

## Limited-history wind development

`bash research/ghcn-rs/snotel/wind-hybrid.sh` replays the [N5–N7 experiment](../work-packages/20261229-snotel-wind-hybrid/protocol.md) on development stations. Never reuse original target days. Keep the same immediate endpoints for each trial and count usable calibration vectors strictly before the left endpoint. Compare N2, N4 and the three hybrids on identical targets. Freeze the choice before scoring the second group of stations. The experiment does not change the wind archive.

## Wind policy for subsequent S8 builds

Run `bash research/ghcn-rs/snotel/wind-policy.sh [new.duckdb]` to check the policy against the pinned development panel. Without an output path discard the scratch database. Publish only to a new path. The historical replay and archive remain v1.

For a paired site, consider each complete run of missing speed inside its speed record. Require missing bearing throughout, coverage inside the bearing record and usable observed wind at both adjacent hours. Count valid observed vectors strictly before the left anchor, including calm without bearing. At exactly 0 or 6 use N7 with those vectors, the two anchors and N4 peers. Use N2 elsewhere. Keep N4 for absent speed sensors and the circular bridge for direction-only gaps.

In the policy database, `startup_prior` is nullable. It records 0 or 6 only on N7 rows. Code 7 in `speed_method` or `bearing_method` denotes an emitted N7 estimate. Calm has no inferred bearing. The metadata fields `interior`, `external` and `direction_only` describe defaults. See the [acceptance checks](../work-packages/20261229-snotel-wind-policy/protocol.md).

The internal `wind-policy-stage.sh` takes a fresh working directory containing preflighted `stations.parquet`, `source/sid=*/data_0.parquet` and `grid/` in the same format as `wind-input.sql` and the S8 grid cache. Require dense zero-based station indices in order, at least one bearing sensor and no speed-only sites. Keep the S8 grid coverage and clocks. It writes `filled/` and `policy.duckdb` for further QC. The outer replay owns snapshot identity, warning checks and publication.

## SNOTEL solar development

Run `bash research/ghcn-rs/snotel/solar.sh` for the [shortwave development panel](../work-packages/20261229-snotel-solar/protocol.md). The solar archive uses S8 `sid,t`, local standard hour beginning, W/m² hourly mean downwelling shortwave, and MJ/m² for complete local days. Use the original grades 3 verified, 2 corrected, 1 agency edit, 0 missing. Keep measured records inside their half-open channel ranges. Separate `modeled` estimates over air support for sites without any in-window reading. Preserve source values and warning flags. No inferred sensor installation date.

In `solar.duckdb`, `station_hours` includes `watts`, `observed_wm2`, `energy_mj_m2`, `q`, `method`, `daylight` and `flags`. Use `reconstructed` for station records and `modeled` for windows lacking any sensor history. `station_days` requires 24 hourly rows. `reported_hours` and `verified_hours` distinguish observed completeness. `spatial_support.potential_peers` is an upper bound on donors. Method 5 falls back to ERA5 when no eligible station can supply regional information. `review_reasons` defines the warning bits. `metadata.solar_clock` marks the interval-end interpretation provisional pending independent tests of the [timing discrepancy](../work-packages/20261229-snotel-solar/clock.md).

## Independent solar validation

`bash research/ghcn-rs/snotel/l-validation.sh` replays the [L3 and L5 validation](../work-packages/20261229-snotel-solar-validation/protocol.md) without scoring. Pair by station and source hour, compare the nominal interval end with the alternative interval start, and separate SRADV from SWINV. Use the union of both daylight windows and keep the same physical targets. No change to the development archive.

## SNOTEL solar v2

Run `bash research/ghcn-rs/snotel/solar-v2.sh` for the [interval-start archive](../work-packages/20261229-snotel-solar-v2/package.md). This is the current 534-site S8 solar database. The previous `solar.sh` workflow remains available for v1 reproduction. For radiation only, assign AWDB `period − 87648` to `t` before intersecting with the station window. Use the ERA5 flux ending at `t + west + 1` UTC, where `west` is 8 or 9 hours. Keep the existing `station_hours` and `station_days` interfaces, methods 3, 5 and 6, observed grades and review definitions. Calculate energy over complete local dates from midnight through the hour beginning at 23. Archive metadata identifies the interpretation and epoch conversion.

## Station climate archive

Use schema snotel-climate-v1, a SNOTEL adaptation of [the national tables](SPEC-STATION-CLIMATE.md). Key stations by AWDB triplet. Convert AWDB hours since 1970 to local standard hours since 1980 by subtracting 87648. Subtract one further hour for interval-ending direct precipitation, RHUMV and wind. Keep solar interval starts, instantaneous air, dew, RHUM and gauge timestamps. Use daily PRCP for the labeled local date. Subtract the station UTC offset to produce hourly.utc_start. Use the screened joint window clipped to accepted air support. Distinguish supplemental forcing outside a sensor record from within-record gaps and preserve observation grades. Never count gauge differences as direct rain. Preserve direct reports, daily controls where feasible, October resets and quality warnings.

Calculate daily climate only on 24 valid hours, monthly maxima only over complete calendar months, and whole years only on complete calendars including leap days. Count original observations independently by field. Include complete dates from partial months in pooled daily climate. Limit parameter statistics to 1996–2025. Reproduce via research/ghcn-rs/snotel/climate/build.sh. The file is unmasked retrospective research data.

### Reading snotel-climate-v1

Use `stations.station` for the stable triplet. The integer `sid` is local to this file. Both local endpoints are inclusive. The integer bounds `lo,stop` (screen), `first_t,stop_t` (air), and the sensor-specific first and stop fields are local hours since 1980 with exclusive stops. The database orders rows by station and hour. Request `ORDER BY utc_start` for series.

Read hourly `temp_c,dew_c,rh_pct,wind_ms,wind_deg,precip_mm,solar_j_m2` for assembled forcing. Wind direction is from north, clockwise, null in calm. The observed direction retains the original bearing if reported. `obs_gauge_mm` is instantaneous accumulated precipitation. Daily precipitation controls appear in `controls` and `daily_controls`. In a conflict, direct hourly reports take precedence. See the [reconciliation policy](../work-packages/20261230-snotel-climate/package.md#precipitation). `grades` decodes the numeric agency grades retained with the observation fields. `methods` decodes the hourly model routes. Solar methods are observed, L3 and L5. Unknown source probability and donor counts are not fabricated.

`flags` defines field bits for three masks. `fill_mask` covers internal estimates, including rain distributed from station controls. `outside_mask` identifies supplemental humidity, dew, wind or solar estimates outside that sensor's span within station limits. They are disjoint. A wind bit describes the vector, so consult the two original grades separately. The presence of a station gauge or daily total does not make hourly precipitation observed. `review_mask` can overlap either estimates or observations. It marks large air deviations, humidity inconsistencies and zeros, rain conflicts, the rejected daily pulse, estimated or reported precipitation over 50 mm in one hour, wind warnings and questionable solar records. `diagnostics` decodes additional flags including rain timing and budget indicators. `wind_review` gives co-stamped maxima where available. `prolonged_zero` marks runs of at least 24 consecutive reported zero RH hours.

`monthly` contains station climate parameters. `mx1_mm_h` averages the highest hourly rate in each complete calendar month. `mx30_mm_h` multiplies it by the published climate-class factor and stays null for unsupported classes. `observed_monthly` requires complete direct daily inputs by variable. For precipitation this restricts the hourly baseline to Porter Canyon. Use `daily_controls` to compare with the much broader daily gauge network. `support` and `annual` record availability, `element_support` counts accepted observations within the original screening window, and `sources` and `predictors` give input provenance.

### Station climate archive with I7 estimates

Schema `snotel-climate-v2` retains v1 and adds `stations.mx30_factor` and `stations.mx30_method`. Use the published Fullhart factors where present. At all 139 Dsb sites use the retained I7 liquid month estimates and their paired fixed-hour maxima to estimate a single station multiplier. The [Dsb estimator](../work-packages/20261230-snotel-i7/package.md) defines support and weighting. Preserve the null Fullhart-specific fields. `monthly.mx30_mm_h` uses that station factor on `monthly.mx1_mm_h`. The tables `i7_factors` and `i7_monthly` expose the estimates, support and ensemble diagnostics. The hourly series and observed baseline stay unchanged.

### Porter Canyon reconciliation

Schema `snotel-climate-v3` supersedes direct-first precipitation only at 2170:NV:SNTL. See [Porter Canyon](../work-packages/20261230-snotel-porter/package.md). Use AWDB hourly PRCP labels as interval starts here. Keep `obs_precip_mm` and `rain_grade` on that clock. The screen counts remain historical. Prefer the primary daily control for assembled forcing. Mark adjusted hours with the rain fill bit and rain methods 9 (scaled down) or 10 (supplemented). Method 11 identifies missing hours forced to zero by an exhausted budget. Unchanged direct values retain method 0. Rain flag 16 records daily reconciliation and 32 marks cumulative gauge timing of the added residual only. Bit 8 remains reserved for unresolved conflicts. The station-specific table `porter_daily` retains both daily readings and grades (p1/q1, p2/q2), the old total, aligned direct support, final total and action. Observed parameters use the unadjusted readings on the corrected clock. Other stations retain v2 semantics.
