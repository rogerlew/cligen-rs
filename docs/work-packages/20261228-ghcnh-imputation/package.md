# Reconstruct missing U.S. hourly station weather in Rust

Status `IN PROGRESS` · 2026-12-28 · Evidence mode **Mixed**.
The [development record](artifacts/development.md) covers the executed
Rust controls, spatial estimates, endpoint corrections and Spokane ERA5
and gauge experiments. [Replay](../../../research/ghcn-rs/README.md#masked-prediction-and-scoring)
the nine reports using the cached fixture. The [earlier package](../20261226-ghcn/package.md#national-processing)
owns the measured archive, pilot results and screening times.

The [joint humidity experiment](../20261228-humidity/results.md) compares ten
methods on 47 development stations. H8 led the planned comparison. The
exploratory H9 preserved the temperature scores.
The [H10 validation](../20261228-humidity-validation/results.md) supports
H9 on continental stations with and without PRISM. H6 remains provisional
in Alaska and Hawaii.
The [H11 trial](../20261228-h11/results.md) on 48 new continental sites
found lower hourly RH error during grid outages, with a small increase
in daily RH and dew-point errors. The primary interval included zero.
The [H12 duration trial](../20261228-h12/results.md) found that H9
also helped near the ends of long gaps. H12 beat H10 in the continental
outage comparison and had lower daily errors than H11.
The [H13 transition trial](../20261228-h13/results.md) blended H9
and H6 near observed moisture. It beat H12 on both planned RH tests
at 18 new sites and reduced average daily errors. H11 retained a
small hourly RH advantage with an interval spanning zero.
The [partial PRISM outage trial](../20261228-prism-outages/results.md)
found better daily extrema with intermittent coverage, but switching
between T13 and T14 raised air change MAE by 0.256 °C. Test a gradual
transition before adopting partial coverage.
The [six-hour air taper trial](../20261228-air-taper/results.md)
found an uncertain switch gain with a small adjoining penalty when
extrema were protected. Neither taper met all adoption criteria.

The separate [64-station validation](../20261228-temperature-validation/results.md)
evaluated T14 with T13 fallback. Preserve that split outside development.

The [temperature study](artifacts/temperature-results.md) evaluated ten
configurations. In the [hybrid follow-up](artifacts/temperature-hybrid-results.md),
T12 gave the lowest daily error and T14 the lowest hourly error on the
41 covered sites. Keep T14 and the T13 fallback for further testing.
The current storm model remains unchanged.

The [Epistat MICE evaluation](artifacts/epistat-results.md) compares three
predictor sets across the 41 covered stations. Retain the storm model.
The [source register](artifacts/source-register.md) records the pinned
statistical dependency and attribution.

The [annual rain gauge experiment](artifacts/window-results.md) extends
the development network across all 202 precipitation targets. It records
the 50-site ERA5 sensitivity, performance and independent review.

The [regional study](artifacts/regional-development.md) tested three-year
gauge coverage, terrain, station correction, joint ERA5 and gauge estimates,
rainfall quantiles and storm timing. It includes the scoped independent
review and [replay commands](../../../research/ghcn-rs/README.md#regional-storm-diagnostics).
The joint method missed 822 of 1,205 complete observed wet spells. Keep
the controls while investigating storm timing.

The [conditional storm experiment](artifacts/storm-results.md) checks
neighboring hours, visible gap boundaries and 32 sampled sequences per
site. Boundary conditions helped most on short outages. Samples improved
heavy-rain statistics but frequently placed storms at the wrong time.

The [daily PRISM study](artifacts/prism-results.md) tested missing-hour
rainfall budgets at 41 sites, with the bridge unchanged at nine others.
Correcting daily totals improved 30-day gaps. Target exposure through
the grid remains possible.

The [local Parquet cache](artifacts/weather-cache.md) covers ERA5 and
PRISM for the development window. Every station series has a JSON
sidecar. Source and prediction parity passed after CSV retirement.

## Objective

Recover weather during internal outages without modifying measurements.
Deliver an auditable hourly series and a complete daily forcing file for
cligen-rs. Make a model edit cheap to test on one station before scaling to
the country. The first experiment asks whether neighboring station
temperature departures improve on a station-corrected ERA5 baseline.
The highest-risk outcome is rainfall. In Spokane the pilot missed 53 of
114 wet hours and lost 20.2% of the withheld volume despite improving RMSE.

## Scope and authority

- Repository `cligen-rs`, existing operator branch `feat/ghcn`, starting
  evidence `b1d404840a30e07645f2face8445042fcbd83d5b`. The only push target
  for implementation is `origin/feat/ghcn` when requested. Review and
  benchmark agents have no push target.
- Follow the [living plan](../../exec-plans/20261226-ghcn.md),
  [screen](../../specifications/SPEC-GHCNH-NATIONAL.md) and
  [proposed research interface](../../specifications/SPEC-GHCNH-IMPUTATION.md).
  Develop in [research/ghcn-rs](../../../research/ghcn-rs/README.md).
  Use Rust, Rayon, Polars and native DuckDB. Keep large files in ignored
  `raw/`. No Python or pandas in the engine, scoring or data preparation.
- U.S. hourly observations cover 1980–2025. Reserve 1996–2025 for future
  normals and station parameter files. No parameter generation, production
  profile changes, release, grade changes, subhourly erosivity claims or
  access to reserved truth in this package.
- Permissively licensed meteorological source is eligible after the
  [source check](artifacts/source-register.md). Do not inspect WEPPCLIFF
  MICE or PHIGI implementations, forks, local adapters or internal
  descriptions. Never use them as design references. Every comparison
  and retry follows the [fresh-agent protocol](benchmark-dispatch.md).
  Do not use prior comparison scripts. A missing comparison limits the
  claim and does not block native development.

## Data calendar and missingness preflight

Start with the [pinned inputs](artifacts/input.sha256) and the verified
NOAA snapshot. Before training or acquiring a large predictor archive,
produce `artifacts/preflight.json` from a Rust verifier with the following
checks. The counts below are expectations from the earlier build, not a
preflight pass for a new model.

| Check | Expected |
| --- | --- |
| Transform `ghcnh_utc_hour_v1` | Gregorian [1980-01-01 00 UTC, 2026-01-01 00 UTC), 16,802 days, 403,248 hours |
| Source identity | 166,575 station-year files, 5,543 IDs, 3,690,678,711 reports |
| Eligible station elements | 6,151 across 1,672 sites, 202 joint temperature and rain targets |
| Sum of supported hours | 1,575,451,853 = 1,527,344,000 valid + 48,107,853 naturally missing |
| Development | 1,356 sites, 4,986 series, 52,988,753 hidden measurements |
| Provisional test | 316 sites, 1,165 series, 12,671,994 hidden values inferred from counts only |
| Station-wide synthetic outages | 573,234 blocks of 1, 6, 24, 168 or 720 hours |

Verify [per-field counts](../20261226-ghcn/artifacts/national-inputs.csv)
and [block totals](../20261226-ghcn/artifacts/national-holdout.csv) against
the frozen summaries. Audit the development export independently. Record
exact per-run counts of valid, naturally missing, masked, visible and
unresolved cells and fully supported days. A block can cover a natural
gap or several fields. Only hidden accepted values count toward accuracy.
For a changed screen, keep the original and issue a separately reviewed
fixture ID and counts before running the new experiment.

Exercise 1980 and 2025 clipping, Feb 29 in 2000 and 2020, an ordinary
February, Dec/Jan rollover, end-stamped rainfall, half-hour ties, missing
first/last donor hours, disjoint element support, partial local days,
fixed-offset summer/winter dates and PRISM's noon UTC boundary. Check
every endpoint and value-preservation invariant on synthetic fixtures.
A supplied day is observed only if every contributing hour is observed.
A month or year is observationally complete only if all its days qualify.
Retain incomplete observational counts even when forcing is complete.

## Plan and acceptance at each stage

### 1. Build the fast test loop first

Add a separate `ghcn-impute` binary in the research crate. Keep existing
screening and publication commands unchanged. Implement read-only development
export, preflight, a deterministic baseline, prediction and independent
scoring before optimizing any estimator. Start with Spokane USW00004136,
then the nine pilot IDs (seven have eligible fields). Pin a 50-site
development roster stratified by region, elevation, wetness and donor
density using training data only. Count and explain unavailable channels.

The first vertical slice masks one interior temperature observation,
predicts by interpolation between visible endpoints and scores a known
error. Test that replacing hidden truth leaves predictions unchanged and
changes only the score. Repeat on real development masks. Fail if any
answer path is reachable by the estimator. Include zero donors, alias
donors, all-null neighboring windows and cache invalidation tests.

### 2. Audit station eligibility and freeze evaluation

The full-record screen admits 1,517 temperature and 257 precipitation
stations. Splitting at outages over 2,160 hours raises joint coverage from
202 to 401. Compare coverage, climate and exposure by segment. Never bridge
a break treated as a segment boundary. Separately audit the 358,544,634
source 382 code Z reports by year, station, overlapping independent
measurements and accumulation practice. Keep assumed zeros excluded unless
the evidence supports a versioned rule. Investigate the reported 508 mm
Pullman value. Preserve raw flags and document rejections.

Separate target and donor eligibility. Allow short donor histories only
where overlap, measurement conventions and quality can be verified.
Group station moves, aliases and coincident sensors before splitting.
Exclude same-site and suspect duplicates, including pairs within 1 km
pending review. Freeze station groups, donor availability, calendar folds
and embargoes before estimating relationships. Keep the current test split
provisional. An independent confirmation package must own any final split.

Within development, hold out geographic groups and contiguous years.
Fit pooled parameters outside each evaluation fold. For retrospective
reconstruction permit visible target context on either side of a gap.
Document that access and evaluate a separate strict time exclusion.
Estimate outage distributions using training sites only. Add single-sensor,
simultaneous regional and seasonally sampled outages alongside the existing
fixed blocks. Never use the test partition for tuning or donor learning.

### 3. Cache reusable spatial and atmospheric inputs

Build a coordinate index and retain up to 64 geographically nearest
candidate stations. Start with distance, elevation, valid overlap and
seasonal residual correlation. Compare the nearest 32 with 64. Keep separate
temperature and precipitation donor rankings. Compute station elevation
differences, valley position and intervening relief from the
[2024 terrain mosaic](../20261226-ghcn/package.md#ned-2024-terrain-acquisition).
Flag absent DEM coverage and retain metadata elevation. Test terrain
features only after establishing a distance-only baseline.

Stage ERA5 for the pilot first. Pin product, source, cell coordinates,
retrieval dates, units, accumulation convention, time coverage and
checksums. Validate temperature, precipitation, dew point, wind components
and solar fields. Estimate national storage and throughput from actual
pilot bytes, deduplicate shared grid cells and extend by region. Keep
1980 and uncovered stations runnable without PRISM. Treat
[PRISM](../../specifications/SPEC-GHCNH-PRISM.md) from 1981 as a separate
experiment. Document whether each product may include target observations.
For retrospective temperature reconstruction, the operator accepts unknown
station contributions to PRISM and ERA5. Describe the holdout as independent
of model development and disclose possible reuse in the grids. Never
substitute a grid value for an accepted observation.

### 4. Reconstruct temperature

Score temporal interpolation, seasonal station climatology, raw ERA5 and
a training-only station bias correction by month and local hour. Compare
a weighted estimate of neighboring observed-minus-ERA5 departures on the
same cells. Fit weights only on visible overlap. Report results with no
donors, one donor and multiple donors. Test whether tapering the residual
toward observed endpoints helps short gaps. If simpler methods fail in a
specific regime, preregister one change at a time, such as residual kriging
or boosted trees. Require an improvement on withheld stations and a measured
runtime cost before retaining added complexity.

### 5. Reconstruct precipitation and storm timing

Begin with raw ERA5, a corrected ERA5 baseline and a neighboring gauge
baseline. Estimate wet occurrence separately from positive amount. Fit
wet probability calibration and decision thresholds on training folds.
Use observed neighboring events and bounded time lags learned on training
storms to test event alignment. Compare with a zero-lag control. Evaluate
the frequency of false drizzle, missed events and extreme underestimation.

For independently verified daily gauge intervals, subtract accepted hourly
amounts from the daily total. Allocate a nonnegative remainder only among
missing supported hours using estimated storm weights. Reject inconsistent
or ambiguous periods and flag zero-weight wet totals. Keep both observed
and unconstrained estimates for comparison. Never impose a grid total.
Withhold or recompute daily inputs derived from masked targets. Report
daily-constrained skill separately from blind hourly skill.

### 6. Complete the weather vector and report uncertainty

Fit dew-point depression with temperature, validate relative humidity and
test wind as east/north components across the 359°/1° boundary and calm
periods. Audit solar energy units, nighttime values and day totals. Keep
auxiliary forcing identifiable. Start with deterministic estimates.
Calibrate interval coverage using separate development folds by variable,
gap length and donor support. Report empirical coverage and width. Leave
unsupported intervals absent. Retain method, actual donor count and
quality flags per estimate.

### 7. Evaluate and project to CLIGEN

Freeze candidate predictions and apply the scorecard below. Benchmark
external daily controls through the isolated dispatch only. Compare daily
extrema and precipitation on identical fully hidden local days. Hourly
skill comes from hourly observations. Verify complete local civil years,
preserve the hourly sequence and read the mapped daily file back through
[cligen-rs v2](../../specifications/SPEC-OBSERVED-PARQUET.md). Check every
supplied role and mask. Reject unsupported delivery years explicitly.
Keep the pilot's borrowed storm parameters out of performance claims.

The operator also requested a separate [hourly precipitation comparison](artifacts/hourly-comparison.md)
on all original hidden hours at the 41 PRISM-covered stations. MICE and PHIGI
both passed the hourly receipt checks. The [daily thermal comparison](../20261228-thermo-comparison/results.md)
matched temperature extrema and mean dew point on 615 site-days.
The combined daily rain and temperature receipt remains separate.

## Scorecard and decision rule

Freeze the roster, masks, access class, units, wet threshold, event
separation rule, baseline selection, score definitions and numerical
tolerances in `artifacts/evaluation.json` before evaluating candidates.
Use wet > 0 mm for the initial development comparison with traces marked
separately. Define an event as consecutive wet hours for the first test.
Censor events at unknown boundaries. Report all eligible cases, prediction
coverage, explicit failures and paired common-case scores. Never award
better performance by dropping hard cases.

| Quantity | Measures |
| --- | --- |
| Temperature | MAE, RMSE, signed bias, extrema, diurnal range and freezing crossings |
| Rain occurrence | Precision, recall, false wet hours, missed events and Brier score |
| Rain amount | Bias, MAE, RMSE, water balance, wet-hour p95/p99 and rolling 1/6/24-hour maxima |
| Storm structure | Onset error for overlapping events, duration, wet/dry spells and unmatched events |
| Humidity, wind, solar | Bias and MAE in native units, circular direction error outside calms, daily energy balance |
| CLIGEN relevance | Paired changes to monthly means, precipitation skew and wet-after-wet and wet-after-dry probabilities on complete paired periods |

Use prediction minus observation for signed errors. Report undefined ratios
when the denominator is zero. Show equal-station summaries alongside pooled
errors, separated by gap duration, region, season, era, donor count and
exposure. Estimate paired uncertainty by resampling station groups with
a frozen seed. Never treat millions of hours as independent replicates.
For the initial development decision require full prediction coverage on
the frozen target set, lower station-average temperature MAE against the
selected native baseline, and no deterioration in rain recall, precision,
absolute volume bias or upper-tail error for a rain replacement. Report
tradeoffs and retain the relevant baseline on failure. Freeze any further
acceptance margins before the next experiment. No national claim follows
from development scores.

## Runtime and recovery

| Release run | Proposed warm prediction plus scoring budget |
| --- | ---: |
| One station | 100 ms |
| Nine-site roster | 1 s |
| Fixed 50-site roster | 10 s |
| National development partition | 5 min |

Measure complete prediction and scoring work on fixed inputs. Disable
prediction reuse during timing. Report compilation, cold feature build,
fitting, warm inference, scoring and publication separately. Record release
flags, machine, worker count, run sizes, elapsed time, peak memory and bytes
read/written. Use five timed local trials after warmup and report median
and range. Record at least one full development pass. A missed budget
requires a profile and a bounded optimization experiment before scaling.

Use contiguous arrays and parallelize over independent station tasks with
all available CPUs, one inner Polars thread and no nested worker pools.
Precompute only source-independent geometry globally. Key each derived
shard by upstream digests, station/window, element, policy, masks, split,
feature code and settings. Include training identity, seed and model
revision for fits. A model edit must reuse unaffected arrays. A mask change
must invalidate every downstream learned artifact. Use stable ordering and
test single-thread versus full-thread results. No fast-math.

Stage local files under `raw/<run-id>/` and rename after checks. Preserve
the prior publication and its absolute Parquet paths. Bound writes using
measured space and the existing 12 GiB reserve. Resume only from verified
receipts. Send a failed shard to a new run directory. Never delete the only
copy of a source or silently reuse changed inputs.

## Execution and dispatch

The implementation agent owns native work. The independent scorer sees
frozen predictions, development truth and a read-only eligibility manifest
with case keys, support, outage blocks and visible flags. The external runner is
single-use and never implements or reviews this engine. Keep benchmark
requests, credentials, predictions, source grids and large outputs out
of git. See the [ExecPlan](../../exec-plans/20261226-ghcn.md#concrete-steps)
for runnable commands. The baseline stages and the bounded temperature and rain experiments have
run. The remaining stages are open.

## Gates and independent review

Run root `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`
and `cargo test`, plus [research checks](../../../research/ghcn-rs/README.md#verification).
Exercise receipt rejection, support limits, immutable measurements,
mask leakage, calendar checks, cache dependencies, deterministic replay,
physical constraints, paired denominators and v2 readback. Never run
external comparison commands in CI. Require independent review of all
numerical, eligibility, stochastic, model and large data changes under
[repository policy](../../../AGENTS.md#independent-agent-review-and-disposition).
Record reviewer, revision, inputs, findings, disposition and verification
of blocking fixes before closing. No production functions or grades change
in the scaffold.

### Independent execution review

Independent reviewer `national_review` checked the development code and
aggregate evidence. The first pass at `2c3b60e` found that the roster
digest was being checked too late. We verified each input before decoding,
rejected nonregular inputs, restricted sandbox file access, pinned both
manifests before publication and added a tampering test. The reviewer
confirmed the fix at `26ac65c`. Spatial controls and the endpoint experiment
through `9dc8c1d` passed, as did the ERA5 pilot at `6f45daa` and gauge
extension at `522846f`. We recorded same-hour donor counts separately
from endpoint contributions, the different training windows, the separate
gauge export step, single national timing trials and the rainfall tradeoff.
No blocking findings remain for development use.

Root and standalone formatting, Clippy with warnings denied and test suites
passed. Thirteen standalone tests passed. Nine aggregate reports replayed
byte for byte. No reserved scoring or external comparison ran. The
[implementation hashes](artifacts/implementation.sha256) apply to the
initial development revision at `522846f`. The initial input manifest remains anchored at
`b1d4048`. The trusted donor export added a command to the original binary
without changing the screening policy or cache keys.

### Open work

Keep the national screen unchanged. Before selecting an estimator, audit
historical station moves and aliases, the Pullman extreme and source 382
reporting, freeze geographic and time exclusions, and test whether
training storms identify useful gauge lags against a zero-lag control.
Extend ERA5 by unique cell and test daily PRISM exposure separately. Rain occurrence, event timing, upper tails
and water balance need further work. Auxiliary channels, uncertainty,
the hourly product, daily v2 delivery and fresh-agent comparisons remain
open. No reserve or external run is authorized by the pilot results.

## Exit criteria and artifacts

`EXECUTED-COMPLETE` requires reviewed development evidence for the
preflight, fixture isolation, native comparisons, performance, scorecard,
uncertainty limitations, daily handoff and external comparison disposition.
An unavailable external control must be explicitly marked unmeasured.
No external advantage can be claimed without matching validated receipts.
A baseline can win. Record a hold for unresolved leakage, support violations,
unusable output or missing required evidence and identify the smallest
corrective experiment. Independent confirmation and release require a new
work package with frozen candidacy and an untouched evaluation set.

Commit only small reviewed artifacts. Expected records are the preflight
and evaluation manifests, donor and exposure audit, predictor inventory,
timing table, aggregate scores, validated external receipts or documented
absence, daily readback checks and review. See the [input checksums](artifacts/input.sha256),
[source register](artifacts/source-register.md) and
[scaffold checks and review](artifacts/scaffold.md).
