# SNOTEL station screening and internal gaps

Development on `feat/ghcn` from `f190877`. Use the frozen [NRCS snapshot](../20261229-snotel/package.md) and both weather queues. No new downloads, imputation or edits to published station climate. Keep every station in the inventory. Distinguish missing sensors from within-record outages. Never treat gauge changes as direct precipitation observations.

## Plan

1. Verify receipts, clock boundaries, flags, conflicts and units. Pin station and source counts. Test the leap day, terminal interval and empty channels.
2. Screen 1980–2025 in Rust with Polars and Rayon. Apply the existing GHCNh policy to complete observed spans, and separately to segments split at internal gaps longer than 90 days.
3. Save a standalone DuckDB with source coverage, station-channel eligibility, failure reasons, dates, gaps, seasonality, annual observations and joint candidates. Summarize duration-weighted outages alongside event counts.
4. Independently verify representative data against Parquet, check conservation of missing time, reproduce summaries and record limitations.

## Ran — results

**EXECUTED-COMPLETE.** The local database is `raw/station-screen.duckdb`
(330 MiB). It contains screening results, internal outage intervals
and station metadata. The original station observations remain in
the [acquisition cache](../20261229-snotel/package.md). No value was
imputed. The [specification](../../specifications/SPEC-SNOTEL.md#screening-v1)
defines units, clocks, sensor mapping and the eligibility tests.

### Which stations are usable?

For hourly reconstruction experiments, start with the 643
[hourly-era candidates](artifacts/stations.csv). Keep the 145 strict
full-record candidates as a conservative comparison. Requiring each
channel's entire history to be hourly discards years of dense data at
sites that formerly reported much less often. Within observed
temperature spans the fraction of accepted hours was 4.85% in 1990
and 97.19% in 2024. See [yearly counts](artifacts/annual.csv).

| Test | Sites |
|---|---:|
| Temperature and daily PRCP individually eligible with ≥87,660 hours of common span | 220 |
| Same, also requiring eligible hourly PREC over the overlap | 145 |
| Split at outages over 90 days, temperature and daily PRCP | 299 |
| Split at outages over 90 days, all three channels | 173 |
| Screen simultaneous availability over its full record | 214 |
| Screen simultaneous availability within the period of sustained hourly reporting | 643 |

The last two rows screen one joint mask. They differ from testing
each series separately because each element has its own first and last
valid observation. The last row is a sensitivity test selected after
seeing the reporting patterns. It retains intervening sparse years
between the first and last calendar years with ≥90% joint coverage.
The screen then requires 87,660 accepted hours, ≥90% coverage, no gap
over 90 days and ≤5% of time in gaps of at least 30 days. Of the 643,
136 also pass the strict three-series test. Start years range from
1996 to 2015 with a median of 2006. The median accepted length is 19.57
years at 8,766 hours/year. 555 reach 2025. Never extend a station to
the study endpoints. A retrospective site selection must be frozen
before separate model validation.

[Per-channel failures](artifacts/screening.csv) overlap. Lack of
coverage is more common than a 90-day interruption. Of 910 stations
with temperature data, 596 fall below 90% coverage over their own
spans, 314 have an outage over 90 days and 238 pass every test.
All 934 sites remain in the database, including ten that opened in 2026.

### What is missing?

The 643 windows cover 110,099,752 station-hours. Temperature, cumulative
gauge state and a usable daily precipitation total coincide for
106,951,834 hours (97.14%). This is availability of inputs.
Daily PRCP supplies one constraint for a day, and hourly PREC is a
cumulative reading. Only 2170:NV:SNTL supplies usable direct hourly PRCP.

* [384,042 gaps](artifacts/era-widths.csv) account for 3,147,918 hours.
  125,542 one-hour gaps account for just 4.0% of missing time.
  At 642 sites, 62,478 gaps start at 01 and end at the next midnight.
  This single pattern contributes 1,436,994 hours (45.65%).
* In those 23-hour gaps, 876,396 hours have usable temperature and
  daily precipitation but a finite gauge value rejected by its QC
  flag. Another 421,488 have the same usable inputs and a null gauge.
  These are different validation cases from a missing station report.
  See the [component breakdown](artifacts/era-breakdown.csv) and
  [raw gauge flags](artifacts/era-gauge-flags.csv).
* Across all durations, temperature and the daily control are both
  available for 2,153,735 missing gauge hours. The control is zero for
  1,711,611 of those hours (54.37% of all gaps by duration) and positive
  for 442,124. Separate these cases in the precipitation experiment.
  A positive daily amount cannot determine storm timing. A zero control
  constrains measured mass subject to gauge resolution and editing.
* The [monthly distribution](artifacts/seasonal.csv) peaks in October
  with 784,406 of 9,344,640 hours missing (8.39%). February loses
  1.66%. Stratify validation by local season, water-year transition,
  wet versus dry controls and whether other channels remain available.
  Retain whole-day and multi-day outages as separate stress tests.
* [Reporting cadence](artifacts/cadence.csv) is inferred from timing.
  Across full joint records, 37,022,246 missing hours fall outside
  regular grids detected in individual months. This is diagnostic
  evidence of sparse sampling. It does not identify agency policy
  or authorize relabeling hours as observed.

### Limits on the next experiment

Within the candidate windows, 75 stations have any accepted RH, 102
have wind speed and 97 have solar radiation. Only 18, 28 and 18
respectively cover ≥90% of those same windows. Preserve these
[coverage distinctions](artifacts/era-availability.csv) in future
station and grid experiments. A station with no measured channel
requires separate transfer validation. Ordinal 99 temperature overlaps
only 47,340 missing primary slots, despite its extensive record. Treat
[alternate readings](artifacts/alternates.csv) as potential predictors
subject to leakage checks. No independence is assumed.

The [source inventory](artifacts/acquisition.csv) includes 1,624,209,080
rows across both queues and all durations. Daily and hourly screening
uses 11,772 verified Parquet files. Two acquisition holes affect the
selected elements. RHUMV::1 at 515:WA:SNTL is missing for 2022–2025.
Daily PRCP::2 at 667:MT:SNTL is missing for 1992–2025. The latter's
primary precipitation is present. Other transport failures involve
alternate snow sensors, radiation or diagnostics outside the chosen
channels. A successful empty source response is distinct from a failed
request. Neither supplies a usable measurement.

## Reproduction and verification

From the repository root, run `bash research/ghcn-rs/snotel/screen.sh`
with the existing cache. The Rust/Polars screen used 10 Rayon workers.
The timed replay took 20.3 seconds including source verification, 12.0
seconds in Rust. It regenerated all 12 summary files byte for byte.
The script publishes only after calendar, [manifest](artifacts/source.sha256),
row-count, gap-bound, segment, component and summary checks pass.
Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and
`cargo test` in the repository root, `research/ghcn-rs` and its
`snotel` crate. All passed.

```sql
SELECT id, name, state, era_first, era_last, era_coverage
FROM station_screen WHERE era_candidate ORDER BY state, id;

SELECT start_local, resume_local, hours FROM outages
WHERE id='2170:NV:SNTL' AND field='hourly_era'
ORDER BY hours DESC LIMIT 10;
```

Independent reviewer `continuity_review` checked the working changes
on `f190877`. The initial pass exposed 13 pre-opening hours on the
first day at 1270:AK:SNTL. We clipped hourly labels to the exact
timestamp. Reinspection confirmed the 13:00 boundary. Independent
calculations reproduced all 934 candidate evaluations. All 21,482
station-field summaries conserve missing time. Independent raw-data
queries matched all 108 sampled predictor counts and 219 component
counts across nine sites and the complete gauge QC tallies. No
numerical blockers remain.
