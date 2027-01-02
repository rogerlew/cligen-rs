# Hourly precipitation on the 41 covered development stations

**Both methods completed all 41 stations and 48,261 hidden hours.**
MICE had slightly lower MAE. PHIGI had lower RMSE and a smaller dry
bias. Its batch took 44.194 seconds versus 63.850 seconds for MICE,
plus 0.373 seconds per method for scoring. These are single successful
runs. See [timing and scope](#timed-comparison).

The operator selected the [PRISM-covered stations](prism-audit.csv) and
every original hidden precipitation hour, including dry hours. The
evaluation starts at 2019-01-01 08:00 UTC and ends just before
2022-01-01 08:00 UTC. We kept all 48,261 withheld measurements, including
725 hours outside the complete-day score. We excluded 11,147 natural gaps.
No new masks or reserved observations entered the comparison.

Each hour has equal weight. All errors below are in mm per hour, with
bias equal to prediction minus observation. Replaying the frozen Rust
predictions against the case list reproduced the
[covered rows](prism-score.csv).

| System | MAE | RMSE | Bias |
| --- | ---: | ---: | ---: |
| Zero-fill control | 0.07479 | 0.63848 | −0.07479 |
| Rust bridge | 0.08223 | 0.55007 | −0.00024 |
| Rust with PRISM, corrected half | 0.07749 | 0.51354 | +0.00276 |
| Rust with PRISM, corrected fraction | 0.07607 | 0.52494 | +0.00282 |
| [WEPPCLIFF MICE](hourly-receipts/75adf041-6812-47d8-97a7-19d7e876a5bd.json) | 0.11867 | 0.97548 | −0.02189 |
| [WEPPCLIFF PHIGI](hourly-receipts/811c8870-3ba5-45cd-b3bf-4d6d34eb8263.json) | 0.12218 | 0.86205 | −0.01874 |

The external controls had different predictor access from Rust, and
the Rust corrections were developed on these cases. Interpret these
figures as descriptive system errors on this fixture. The timed runs
below used the same case and input hashes as the initial attempts.

## Initial attempts

Neither method returned a score during the first four attempts. The
failure receipts do not identify a cause. No partial score was released.

The [run index](hourly-receipts/index.json) records the pinned local
WEPPCLIFF-Python 2.1.1 revision, Rust revision, predictor access class
and SHA-256 identities. Each opaque run ID names one closed receipt.
The seed was 20261228. Initial runs used five station workers with a
300-second per-station limit. Only registered failure codes came back
from those initial attempts.

| Input and output checks | MICE | PHIGI |
| --- | --- | --- |
| Hourly export | [output_invalid](hourly-receipts/988de9cc-5e6d-4f6a-84ed-24e7a0bc8680.json) | [run_failed](hourly-receipts/05a3252f-4884-489f-b5c9-fd3550b19bf0.json) |
| Breakpoints | [output_invalid](hourly-receipts/5a0e7ec3-112a-4294-aedc-70eeccfef40d.json) | [run_failed](hourly-receipts/0d112f48-00eb-4677-a28c-8acd77ace06f.json) |
| Clean wheel, hourly export or breakpoints | [output_invalid](hourly-receipts/4f7bab12-e329-447c-9e64-a3e663a2e83f.json) | [run_failed](hourly-receipts/dbfb7886-679c-4d9c-a49a-1516d365c094.json) |
| Daily weather bounds, breakpoints | [output_invalid](hourly-receipts/21497b52-2313-46ef-a973-39fb56edc716.json) | [run_failed](hourly-receipts/f63aae4a-0884-4926-8717-eafaaa68289a.json) |

## Scope and checks

This is a system comparison on a development set. The external runs
received masked station precipitation, site metadata and daily ERA5
temperature extremes, solar radiation, wind speed and direction, and
dew point. The daily fields use a common UTC−08 clock with no daylight
saving adjustment. Rain timestamps mark the end of each hour. The
Rust controls also have neighboring gauge and gridded precipitation
predictors. PRISM may include the target gauge. The same cases informed
the correction, so these errors cannot establish independent skill.

The [dispatch protocol](../benchmark-dispatch.md) requires fresh agents
and one complete receipt per method. The first requests required an
hourly series. The second required a complete WEPP breakpoint file,
including explicit dry days. The third registered both representations.
It looked first for a unique series covering all ordered hour ends with
at least 99% agreement on visible wet hours. If unavailable, it allowed
a complete breakpoint record, with a 90% visible wet hour check.
Both checks used a tolerance of 0.051 mm on visible amounts of at
least 0.1 mm. The breakpoint scorer apportioned each cumulative increment
by interval overlap and checked daily mass conservation. All routes
required every held-out hour. The runner provisioned both output
directories for every station.

The independent reviewer `rain_receipt_review` checked the scorer and
gate against the worktree based on `bbbd267`. The reviewer verified
the fixes for positional JSON arrays and duplicate native offsets.
Synthetic tests covered object shape, counts, duplicate fields, metric
bounds, endpoint alignment and breakpoint integration. The reviewer
also flagged the risk of mixing representations. Neither third request
produced a score. The fourth requests required a single breakpoint file
per station and used the non-rain weather calendar for run boundaries.
The reviewer verified removal of the fallback and reported no open findings.

As an end-to-end control, the scorer read 41 synthetic breakpoint files
with all visible rain preserved and all missing hours set to zero.
The absolute errors summed to the held-out 3,609.4 mm. It rejected a
duplicate station file. Always predicting zero has a lower MAE than the
Rust estimates here, but misses all of that water and has higher RMSE.
Report bias and RMSE alongside MAE for this dry-heavy sample.

## Timed comparison

We held the input and case digests fixed. Each method had a separate
disposable environment to test the public interface with synthetic
weather and known gaps. Synthetic checks had no access to development
answers or candidate forecasts. A fresh runner executed each registered
full-batch request. The independent scorer required one finite,
nonnegative prediction per interval, all 26,304 ordered interval ends
at each site, and at least 90% agreement within 0.051 mm on visible
hours of 0.1 mm or more at each station. It scored the 48,261 hidden
targets only. Independent reviewer `review_receipt` checked the new
scorer and receipt validation at base `2884a9b` and found no issues.

The timed batches ran separately on an Apple M4. Each used up to ten
concurrent station processes. The trusted parent measured elapsed time
from process launch to exit with a monotonic clock. Batch time includes
sandbox startup, station input, CLI execution and output conversion.
It excludes staging, dependency installation, identity checks and the
separately timed scoring process. Station p95 is the 39th of 41 sorted
durations. Failed runs measure time spent attempting the job only.

For a Rust reference we timed the existing 50-site replay with ten
Rayon workers. Each trial regenerated the storm bridge, ran the PRISM
stage against the identical staged bridge and scored the hourly
forecasts. The PRISM stage covers 41 stations and passes through nine
others. The clock includes launch and file I/O, and excludes acquisition,
cache preparation, compilation and digest verification. Every trial
matched both frozen forecast manifests and reproduced the entire
[score table](prism-score.csv). The different station counts, inputs
and executable boundaries rule out a direct speedup claim.

[Native trial times](hourly-native-timing.csv) include one warm-up
followed by five measurements. The median total was 272.171 ms
(range 264.350–273.063 ms). The separate stage medians were 191.884 ms
for storm estimation, 56.850 ms for PRISM and 19.541 ms for scoring.
These medians come from different trials.

[External timing measurements](hourly-timing.json) are in milliseconds.
The table shows seconds. A dash indicates that scoring never started.

| Request | Batch | Station median | Station p95 | Scoring |
| --- | ---: | ---: | ---: | ---: |
| [MICE, failed](hourly-receipts/d0d0757c-e574-4e82-8477-abfef5d066f2.json) | 26.162 | 5.622 | 7.066 | — |
| [PHIGI, failed](hourly-receipts/044369aa-f2a7-49d2-9b2e-dcfb8a124dff.json) | 39.144 | 8.594 | 9.695 | — |
| [PHIGI, complete](hourly-receipts/811c8870-3ba5-45cd-b3bf-4d6d34eb8263.json) | 44.194 | 9.614 | 10.706 | 0.373 |
| [MICE, complete](hourly-receipts/75adf041-6812-47d8-97a7-19d7e876a5bd.json) | 63.850 | 13.459 | 18.633 | 0.373 |
