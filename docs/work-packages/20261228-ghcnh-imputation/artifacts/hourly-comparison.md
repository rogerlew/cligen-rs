# Hourly precipitation on the 41 covered development stations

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

**Neither WEPPCLIFF method returned a score.** Four isolated requests
per method targeted all 41 stations. MICE returned `output_invalid` on
each attempt, so the scorer could not validate a complete hourly series.
PHIGI returned `run_failed` on each attempt. The failure receipts do not
identify the cause. No station was dropped, no partial score was released
and no ranking against either method is supported.

The [run index](hourly-receipts/index.json) records the pinned local
WEPPCLIFF-Python 2.1.1 revision, Rust revision, predictor access class
and SHA-256 identities. Each opaque run ID names one closed receipt.
The seed was 20261228. Each method used five station workers with a
300-second per-station limit. Only registered failure codes came back
from the isolated comparison.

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
produced a score. The final requests required a single breakpoint file
per station and used the non-rain weather calendar for run boundaries.
The reviewer verified removal of the fallback and reported no open findings.

As an end-to-end control, the scorer read 41 synthetic breakpoint files
with all visible rain preserved and all missing hours set to zero.
The absolute errors summed to the held-out 3,609.4 mm. It rejected a
duplicate station file. Always predicting zero has a lower MAE than the
Rust estimates here, but misses all of that water and has higher RMSE.
Report bias and RMSE alongside MAE for this dry-heavy sample.
