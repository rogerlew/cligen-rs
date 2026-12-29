# SNOTEL acquisition and exploratory imputation

Work in progress on `feat/ghcn` from `cd4f5b6`. Pull all NRCS AWDB
SNTL data, including inactive sites, all sensors, heights, depths, ordinals,
quality flags, available original readings and reporting intervals.
Keep the raw period of record separate from the 1980–2025 observed
application and the 1996–2025 station climate window.

## Acquisition

Freeze the 934-station inventory before requesting values. The December
29, 2026 inventory has 141,161 series and 53 element codes. It includes
928 hourly, 933 daily, 934 semimonthly, 934 monthly, 933 water-year and
930 calendar-year stations. Source metadata dates reach 1919 for monthly
series and 1963 for hourly series. A metadata start does not establish
observational coverage. See the [series counts](artifacts/inventory.csv).

Use the [AWDB REST API](https://wcc.sc.egov.usda.gov/awdbRestApi/swagger-ui.html)
and the [NRCS product guide](https://www.nrcs.usda.gov/programs-initiatives/sswsf-snow-survey-and-water-supply-forecasting-program/snow-and-water-products).
The catalog includes both algorithmically derived and direct series.
Use the published station clock, UTC−8 or UTC−9 throughout the year.
Retain the published time label on interval-ending observations. Read
the [NRCS flag descriptions](https://www.nrcs.usda.gov/resources/data-and-reports/report-generator)
and [midnight editing guidance](https://www.nrcs.usda.gov/state-offices/montana/montana-snow-survey/frequently-asked-snow-survey-questions-montana)
when interpreting edits. Values remain subject to agency revision.

## Ran — capture in progress

The [archive contract](../../specifications/SPEC-SNOTEL.md) separates
source labels from reconstructed intervals. The schedule covers all
141,161 series at 934 sites including 15 inactive sites. The
[queue digest](artifacts/queue.sha256) pins 24,950 jobs. Some jobs
return no values for one or more requested keys. A single-key retry
for 898:WA:SNTL WDIRV::1 in 2019–2021 also returned an empty array.

During acquisition, the audit at 06:26 UTC found 997 full receipts
with both hashes verified, four partial responses, and 116,366,785
rows including partials. This is a checkpoint. Two hourly requests
had upstream unit errors for 328:MT:SNTL SRAD::1 and 797:CO:SNTL
DIAG::3. NRCS also returned HTTP 500 for semimonthly SNDN::1 at
1259:WA:SNTL and 672:WA:SNTL. Keep the successful siblings, retry
failed elements and reconcile remaining gaps at the end of the pull.

### Replay from repository root

Requires Rust with Cargo, Bash, curl, jq, zstd, shasum and DuckDB
(tested with 2.0.1). The grid transport also needs Node and npm.
The cache and all databases remain ignored. Catalog replay compares
inventory and queue identity. Keep an existing snapshot to reproduce
research results exactly. A later live download may differ.

```bash
src="$PWD/research/ghcn-rs/snotel"
work="$PWD/docs/work-packages/20261229-snotel/raw"
export PATH="$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national/bin:$PATH"
export CARGO_TARGET_DIR="$PWD/target/ghcn-rs" POLARS_MAX_THREADS=1
bin="$CARGO_TARGET_DIR/release/ghcn-snotel"
cargo build --manifest-path "$src/Cargo.toml" --release --locked
bash "$src/catalog.sh" "$work"
bash "$src/start.sh" "$work" "$bin"
```

The macOS launcher snapshots its scripts and executable for this
login session. To resume a stopped job in the same session, run the
last command again. After logout or reboot, start it again from
the same cache. For foreground use run `bash "$src/receive.sh" "$work" "$bin"`
instead of the launcher. Use one writer. The 16 workers reuse published
files, subdivide failed requests by sensor and retry incomplete jobs
in up to three passes. They stop accepting work below 6 GiB free.
Inspect `bulk.err`, `unresolved.log` and the live audit. Error logs
include earlier attempts. The audit gives the current state.

```bash
bash "$src/audit.sh" "$work" "$bin"
# After the writer finishes, verify the entire queue.
(cd "$work" && "$bin" verify)
# With the writer stopped, rebuild missing Parquet from retained raw frames.
(cd "$work" && "$bin" pack && "$bin" verify)
```

The audit checks file row counts, lists incomplete jobs in
`audit/remaining.parquet` and records missing sensor responses in
`audit/absent.parquet`. Omit the last argument to skip hashing completed
jobs. The bulk run writes `verified` only on successful full transport.

## Ran — 2019–2021 development

Run `bash research/ghcn-rs/snotel/cohort.sh` after the 881 primary
weather jobs have usable data. This first replays the 64-site pilot,
then the entire development panel. Keep the [pilot](artifacts/pilot-ids.txt)
fixed by inventory richness. The larger panel includes the usable part
of 328:MT:SNTL. The missing solar channel has no role here. Neither
panel is independent validation. No external comparator or reserved
GHCNh fixtures enter this work.

We rebuilt 624 [ERA5](https://doi.org/10.24381/cds.adbb2d47) grid cells
from Open-Meteo files and used the nearest 0.25° cell. Control totals
come from NRCS daily PRCP. Check local time, leap dates, the last
midnight boundary and observed counts before fitting. The 64-site panel
has 1,683,456 hours. The [expanded panel](artifacts/cohort-counts.csv)
has 23,173,824 calendar rows, 26,304 per station. No month or year
becomes eligible by virtue of having a dense axis.

One SHA-256-seeded block per station-month cycles through 1, 6, 24 and
72 hours. Block length is confounded with season. The estimates use
visible observations on either side of the gap. The local correction
shrinks monthly hourly bias toward station bias with weight eight.
The hybrid adds peer residuals centered on each peer's mean for
temperature, RH and speed, then nearby temporal residuals within
12 hours. Select up to eight sites at 1–300 km, weighting distance and
elevation difference at scales of 100 km and 800 m. Bearing uses
circular residuals and the grid baseline. A station's mask applies
only when it is the target. ERA5 may incorporate station observations.

| Field | Sites scored | Hidden hours | ERA5 MAE | Local MAE | Hybrid MAE |
|---|---:|---:|---:|---:|---:|
| Rain, mm/h | 1 | 926 | 0.041 | 0.073 | 0.073 |
| Temperature, °C | 878 | 788,061 | 3.016 | 1.825 | 1.488 |
| RH, percentage points | 65 | 51,473 | 14.290 | 10.912 | 9.173 |
| Wind speed, m/s | 131 | 107,526 | 1.665 | 0.837 | 0.733 |
| Direction, degrees | 130 | 96,188 | 68.03 | 68.03 | 62.56 |

[Initial](artifacts/cohort-initial.csv) and [revised](artifacts/cohort-scores.csv)
experiments share cases. Centering peer residuals reduced temperature
bias from −0.663°C to +0.028°C. Fixing observed rain before allocating
the remainder worsened precipitation error from 0.056 to 0.073 mm/h.
The one direct site, 2170:NV:SNTL, supplies only 25 wet hidden hours.
Keep rain timing experimental. Daily totals can reflect the gauge
being evaluated. Never use these scores to claim independent skill.

[Mass checks](artifacts/cohort-gauges.csv) show that summing positive
changes in cumulative PREC gives 13.43 million mm over 950,304
station-days against 2.39 million mm of controls. Rebounds overwhelm
the signal. Use adjacent nonnegative changes only for timing, exclude
the October reset and discard implausible rises. With a daily total,
blend normalized eligible rises and grid amounts equally when both
exist. Use the available shape alone or distribute uniformly when
neither exists. On the direct site, distribute the remaining amount
over missing hours by grid shape alone. Respect visible amounts even
when they exceed the daily control.

936,015 days without direct hours and 14 mixed days conserve within
5.7e−14 mm. Of 1,081 fully measured days, 292 differ from daily
controls. One mixed day also exceeds the control. We retain all
direct observations. Inspect `raw/cohort/pilot/dev.duckdb` for the
full panel or `raw/pilot/dev.duckdb` for the small one. Warm replay
of the larger panel took 8.8 s for preparation, 7.9 s in Rust and
31.9 s for scoring and DuckDB materialization.

## Verification and review

Ran formatting, Clippy with warnings denied and tests in the main
workspace, research crate and standalone SNOTEL crate. The cached
catalog regenerated the same queue. Repacking the first 64 source
responses reproduced byte-identical Parquet. Both DuckDB replays
matched all count, gauge and score receipts.

Independent reviewer `continuity_review` checked the working revision
on `cd4f5b6`. The initial review caught a one-day error in daily control
alignment. We matched daily PREC to next midnight, shifted the controls
and included the terminal midnight reading. Review of the revised
881-site run reproduced all 75 score rows and checked channel bounds,
mass balance, peer centering and preservation of measured values.
No numerical blockers remain for development. The reviewer confirmed
that the archive is incomplete and the cohort is exploratory.

## Exit criteria

Reconcile all outstanding requests and document any unrecoverable
source omissions. Screen 1980–2025 by channel and gap length. Reserve
independent dates and stations before selecting production methods.
Check storm timing against independent hourly gauges, then validate
temperature, humidity and wind. Keep SNOTEL separate from the national
database until those checks pass.
