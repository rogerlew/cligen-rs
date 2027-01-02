# E2 · Local station records

Use the [refresh preflight](../20261231-station-explorer-refresh/artifacts/axis.csv)
and [boundary fixtures](../20261231-station-explorer-refresh/artifacts/boundaries.csv).
Expect 325,427,975 unique consecutive hourly starts and 13,560,476
station-dates. Match input totals for every channel and network. Preserve
every partial day and every 29 February. Use UTC + fixed station offset
exactly once. Outside each station span, emit no download rows or values.

Exercise a sensor start, a retained warning, an adjusted precipitation
day and Porter Canyon on 14–15 July 2024. Verify native values, raw nulls,
masks, grades and daily evidence against both read-only archives. Test
direct local links, offline navigation and switching dates without stale
hours. Ship the existing station page with an Hourly record link. No change to
reconstruction, imputation or existing seasonal statistics.

## Delivered

From a station summary or a selected monthly cell, open **Hourly record**.
The six rows use the same fixed local calendar as the source. Choose a
year, month, day and hour. Read the original report and assembled series
together, with the corresponding UTC time. Copy the selected hour as a
link. The original directory, station summaries and evidence views remain
available. This is local retrospective research software.

The [coverage check](artifacts/coverage.csv) matches all 446,127 station-months
against Q0. There are 37,837 local-year files and 1,729 complete daily
files. Of 13,560,476 dates, 13,558,354 have 24 hours. All 9,446 leap
dates and 2,122 partial dates remain visible. No rows extend the source
record. Only the selected year's trace loads when inspecting hours.

- Each daily or annual download uses Zstandard-compressed Parquet. Hourly
  and daily times use integer hours and days since the corresponding
  1970 epoch. The [schema](../../../research/ghcn-rs/station-explorer/record/schema.json)
  explains units, time conversion, agency codes, warning bits, precipitation
  controls and station-level provenance. The [catalog digest](artifacts/catalog.sha256)
  binds all station manifests, which include the download digests.
- The browser receives lossless binary64 columns compressed with gzip.
  Absent raw reports remain null. Separate bits represent internal fills,
  supplemental hours and review warnings. Among the remaining hours, the
  calendar separates agency estimates from unfilled inputs. Wind flags
  refer to the vector. The speed grade determines the calendar class and
  both grades appear in the inspector.
- The 80,861 linked files occupy 20,707,432,252 bytes. The largest year
  script is 554,484 bytes. Hard links keep the installed site and the
  private records on one volume without duplicating the payload. Keep
  generated files immutable. Replace site directories on rebuild.

## Reproduce

First [rebuild Q0 through Q2](../20261231-station-explorer-refresh/package.md#reproduction-and-verification).
Use the existing DuckDB 2.0.1 CLI, jq, Rust and Node toolchain, GDAL
for the local relief layer, and Playwright with Chromium. Set NODE_PATH
and CHROMIUM if the module and browser are outside their default locations.
Run from the repository root.

```sh
bash research/ghcn-rs/station-explorer/record/replay.sh
node tools/station-explorer/build.cjs
node tools/station-explorer/verify.cjs
node tools/station-explorer/verify-records.cjs
```

The site entry is `docs/work-packages/20261231-station-explorer-refresh/raw/site/index.html`.
The exporter reads the pinned GHCN v4 and SNOTEL v3 archives read-only,
stages by station, sorts and checks every key, verifies daily lengths and
writes year files using bounded Rust workers. Allow room for DuckDB
spill and staging during a rebuild. Staging took about five minutes on
the development Mac. The final Rust export took 61 seconds using nine
Rayon workers and two Polars threads. An initial unbounded task queue
retained too many live frames. Limiting queued stations to two per worker
resolved that issue. Temporary files were reclaimed.

## Verification and independent review

The [browser checks](../../../tools/station-explorer/verify-records.cjs)
passed 15 cases at 1440 and 390 pixels with external access blocked.
Desktop comparisons covered 323 hourly positions against DuckDB and
the download. Cases include the midnight solar boundary at USW00063831,
a retained SNOTEL temperature warning, a full day at 100% RH, leap day,
both ends of a partial record, a missing monthly sample and precipitation
recovery, revision, weak timing and rejection. On 6 April 2018 Porter
Canyon's reported 27.432 mm became 25.4 mm. Both missing July 2024
primary controls remained missing. All 39,566 download hashes matched.
The 37,837 yearly Parquet digests matched between exports. The second
export additionally preserved rejected pulses and daily temperature
controls. A fresh end-to-end publication rehearsal belongs to E4.

Independent reviewer explorer_review checked the changes against
7ff4c3fa. Every station manifest, year, month and hour count reconciled.
Independent decoding matched 80,494 hours across ten station-years and
3,356 days, including 14 source and assembled values and 13 metadata
fields per hour. The reviewer identified incomplete exclusion labels,
the missing 254 mm rejected pulse at 719:OR:SNTL on 2 April 2022 and
ambiguous wind support. We added all exclusion codes, preserved the
rejection in downloads and the inspector, and explained vector support
and the two grades. The reviewer verified these fixes. A final suggestion
about repeated axis labels led to a flat-day fixture and an assertion
that all five ticks differ on every test plot. See [shared gates](../20261231-station-explorer-refresh/package.md#reproduction-and-verification).
