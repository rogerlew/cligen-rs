# US Climate Station Explorer

Q0–Q3 and E0–E2 complete · research interface · 31 December 2026 · [Roadmap](../ROADMAP.md#combined-ghcn-and-snotel-explorer) · [Execution plan](../exec-plans/20261230-station-explorer.md)

## Purpose

Use one map to find a climate station, check which observations support a monthly value and compare nearby records across networks. A user choosing a station for a hillslope should be able to see elevation, record length, precipitation timing evidence and the extent of modeled weather before downloading a series.

Follow the [US 2027 explorer](../../tools/pages/static/index.html) for navigation, the linked map and directory, keyboard selection of monthly cells, and versioned links. Its [agreement grades](SPEC-US-2027-AGREEMENT.md) measure agreement between sources. This explorer reports observational support, sample size and reconstruction evidence separately. The [Q3 assessment](../work-packages/20261231-station-explorer-q3/package.md) retains descriptive evidence for every parameter. None of the 24 validation results establishes monthly error by proposed grade.

## Inputs and authority

The Rust builder reads two independent, read-only DuckDB archives. Their specifications govern units, time, eligibility, method codes and provenance. The static site consumes versioned extracts. Preserve the existing US 2027 site, both archives and generator behavior.

| Network | Source schema | Stations | Monthly profiles | Hourly records | Default marker |
|---|---|---:|---:|---:|---|
| GHCN | [station-climate-v4](SPEC-STATION-CLIMATE.md) | 1,077 | 12,924 | 213,529,709 | Green circle `#21865B` |
| SNOTEL | [snotel-climate-v3](SPEC-SNOTEL.md#porter-canyon-reconciliation) | 652 | 7,824 | 111,898,266 | Purple triangle `#8054C7` |
| Combined | Current research snapshot | 1,729 | 20,748 | 325,427,975 | Both visible |

These counts are regression fixtures for the named builds. A future release declares its own inventory. Each station contributes 12 climatological profiles. A row in `support` describes one year and month, while a row in `monthly` summarizes a calendar month across years. The parameter window is 1996–2025 inclusive. Display each station's actual endpoints and whole years. Do not imply 30 years of observations or extend this release to the separate 1980–2025 observed-run window.

Use `(network, station)` throughout. Preserve the exact NOAA ID or AWDB triplet, including leading zeros. Never join on a name, position or local integer `sid`. Distinct instruments at nearly identical positions remain separately selectable. Use UTC interval starts for synchronized hourly charts and the archive's fixed-offset local calendar for daily and monthly statistics. Expose the offset. Preserve leap days, incomplete boundary days and missing values.

## User experience

### Stations

The [US 2027 station and directory conventions](../work-packages/20261230-station-explorer-consistency/package.md) apply throughout this site. Use the [US 2027 interface](../../tools/pages/static/app.js) and [stylesheet](../../tools/pages/static/atlas.css) as the default for each explorer page. Reuse shared controls and their behavior. The directory shows six station links per page. Filters reset to page one. Enter opens the only matching station. A row or unambiguous marker opens the station directly. The overlap picker offers the same direct links. All stations returns to the station on the map. Preserve the filtered list page and browser history.

Start with both networks enabled, a subdued relief map, state outlines, an explicit shape and color legend, and a linked searchable list. Search name, ID, coordinates or state. Filter network, elevation, record length and variable coverage. A near-overlap picker must expose every station. List users must be able to navigate without the map. Restore filters, map extent and list position on return.

The default map encodes network alone. Optional layers show annual precipitation, mean temperature, elevation, whole years, variable support, monthly intensity or climate class. Keep the network marker shape and outline, show units, period and missing-data symbols, and explain each aggregation. Use full calendar years for annual summaries and show their count. Give controls and station names priority on small screens. Provide a usable map without third-party tile access and credit any licensed geography.

### Station

Follow the US 2027 station summary. Pair one seasonal line chart with the twelve-row numeric table. Switch between precipitation and temperature with the annual indicator tabs. Show monthly evidence and the selected parameter line chart together below that summary. Retain direct cell URLs. Use this pattern for additional fields instead of a grid of charts.

Use complete local calendar years for the seasonal summary. Report the mean of monthly and annual precipitation totals and wet-day counts (>0 mm) and the pooled means of daily maximum and minimum temperature, including leap days. Give the actual years. The evidence matrix retains the published full-record statistics, including eligible days in partial years.

The header shows network, ID, name, location, elevation, local dates, whole years and archive version. A persistent period label distinguishes climatology from a selected historical year.

| Section | User action and evidence |
|---|---|
| Climate | Inspect monthly precipitation, wet-day frequency, amounts and transitions, maximum and minimum temperature and RH, dew point, solar energy, wind speed and sectors, and peak rates. Show variability, units and sample sizes alongside the values. |
| Monthly evidence | Select a parameter and month in a twelve-column matrix. Open the value, denominator, support, warnings, method and applicable validation evidence. Copy a stable cell link. |
| Record | Follow variable rows from years through months and days to an hourly plot. Distinguish direct input, agency estimates, internal fills, supplemental estimates and time beyond the station record. Overlay review marks separately. |
| Nearby | Compare distance, elevation difference, common observation period and climate across networks. Add a station to the comparison without losing the current selection. |
| Provenance | Inspect archive versions, source grades where present, model routes, peak correction and station decisions. Link Porter Canyon to its two daily series and reconciliation actions. |

Where available, plot the complete-observation baseline beside the reconstructed climatology. Show the contributing dates or counts for each. Different samples can produce different means even with error-free filling. Label the difference as a sensitivity diagnostic. A missing baseline gets an explanation.

### Compare and supporting pages

Compare two to four stations. Default to the common period for the selected variable. Recompute on the intersection of eligible local dates for daily statistics and complete common months for peaks. Require consecutive eligible dates for transitions. Use common UTC intervals for hourly comparisons. Report dates and denominators. An empty intersection shows “No shared period” and offers a clearly labeled full-record view. Never align by row position or present full-record differences as matched comparisons.

Provide a Quality page for evidence definitions and distributions, Methods for network-specific assumptions, and Versions for source identities, changes and downloads. Surface the retrospective research scope on each release. Hillslope interpolation and new station reconstructions are separate work.

## Monthly evidence

Neither input contains a quality grade per monthly parameter. Keep the published values in `monthly` authoritative for the full record. Build a separate evidence record keyed by release, network, station, parameter and month (1–12). The matrix must work with counts and source descriptions before any grades exist.

| Evidence | Required interpretation |
|---|---|
| Observational support | Count eligible input hours by direct, internally filled and outside-sensor status. Count accepted daily controls separately. Preserve agency-estimated, corrected and verified distinctions where available. |
| Statistical support | Give the statistic's own denominator, contributing years, complete months where relevant, longest internal gap and missing baseline reason. Show event and antecedent counts for conditional statistics. |
| Reconstruction evidence | Identify methods, review reasons and applicable validation results with network, variable, gap type, evaluation period, metric, units, sample and limitations. Explain missing or inapplicable evidence. |

Read `support` and `annual` for coverage. Decode `fill_mask`, `outside_mask` and `review_mask` against each archive's `flags`. The first two masks are disjoint for a variable. Subtracting both counts from the span gives unmarked forcing hours. Count raw availability separately using the observation and grade fields. Review may overlap. GHCN review indicates replacement after screening. SNOTEL review can include a retained reading. The `support.reviewed` count spans variables. Derive variable-specific review counts from hourly bits. A raw reading may be preserved even when the assembled value was adjusted.

### Denominators by parameter

| Parameter family | Evidence to expose |
|---|---|
| Temperature and humidity extrema, dew point | Complete local days, complete observed days, estimated hours and daily extrema controls where available. Separate derived moisture from direct readings. |
| Precipitation amount and occurrence | Complete days, wet days, accepted daily totals by grade, days lacking a control, and complete direct hourly days. Preserve rejected pulses separately. |
| Wet-day moments and transitions | Positive amounts for wet-day moments. For each transition use the appropriate wet or dry antecedents, including eligible prior dates across month boundaries. Missing antecedents are unknown. |
| Hourly and 30-minute maxima | Complete calendar months, timing support, hourly peak and correction source. Verify both networks’ native `mx1_mm_h` against complete months in `support.month_peak_mm`. Label `mx30_mm_h` as estimated. Identify Fullhart or I7 and show available I7 support and spread. |
| Solar and wind | Report daylight coverage for radiation alongside all-hour coverage. Separate observed and modeled routes. For wind distinguish scalar speed from paired vectors, calm and sector sample counts. Retain the archive's partial-day convention for sectors. |

For SNOTEL, a locally measured daily amount can coexist with entirely reconstructed hourly timing. For example, the current archive has 4,657,480 complete days with accepted daily precipitation controls out of 4,662,393 complete days. Only Porter Canyon has direct hourly PRCP. A daily control cannot establish an hourly peak. Preserve its 110 uniform residual days as a timing limitation. For GHCN, the absence of a SNOTEL daily control is inapplicable. Do not penalize a network for lacking another network's metadata.

Use `observed_monthly` and `monthly_change` only for fields they actually supply. A zero denominator yields an unavailable value with a reason. Keep “modeled without local sensor history”, “no applicable validation”, “insufficient sample” and “missing source” distinct. A modeled source describes provenance. It does not establish accuracy. Keep unmasked release data out of holdout scoring. Report possible station reuse through PRISM or ERA5. A validation result for a cohort is not a station-specific error bound.

## Delivery contract

Build static assets offline with Rust and DuckDB. Serve through ordinary static HTTP. Fetch the catalog once, then only the selected station, comparison inputs and requested time slices. Keep hourly payloads off the initial page and full databases out of the static build.

| Proposed asset | Contents |
|---|---|
| `manifest.json` | Release and format IDs, source schema IDs and fingerprints, build revision, policy versions, inventory, relative asset paths, sizes and checksums. |
| `catalog.json` | Network-qualified keys, coordinates, elevation in m, state, searchable labels, actual span, whole years, climate class and map summaries. |
| `profiles/<sha256>.js` | E1 loads one JSON payload in a script wrapper so local files work offline. It contains the complete-year summary, monthly values, observed baselines, evidence, wind sectors and applicable validation results. The catalog pins the payload checksum. |
| Station detail partitions | Daily inputs for common-period comparisons and on-demand hourly data partitioned by station and year. Offer compressed Parquet downloads with units, masks and a provenance manifest. |

Use a versioned link such as `?release=ghcn-v4-snotel-v3&network=SNOTEL&station=2170%3ANV%3ASNTL&field=mx30_mm_h&month=7`. Encode the station as one URL component. Keep source IDs unchanged in data. A missing release, unknown key, checksum mismatch or incompatible schema must produce an explicit error. Never silently load another station or version. Keep generated assets and source databases out of Git. Track code, specifications and small verification receipts.

## Work packages

The [Q0 read model](#q0-read-model), [Q1 evidence](#q1-evidence), [Q2 validation links](../work-packages/20261230-station-explorer-q2/package.md), [E0 explorer](../work-packages/20261230-station-explorer-e0/package.md) and [E1 profiles](../work-packages/20261230-station-explorer-e1/package.md) are implemented. The [refresh](../work-packages/20261231-station-explorer-refresh/package.md) binds these outputs to the B5 pair. E3 and E4 remain. For each package, create a dated execution record and pin fixtures before implementation. The [execution plan](../exec-plans/20261230-station-explorer.md) coordinates delivery.

| ID | Depends on | Deliverable and acceptance test |
|---|---|---|
| Q0 | Source archives | Bind both schemas, units, masks, keys, calendars and inventory. Reproduce the table above. Reject duplicate keys, unexpected versions and missing source tables. |
| Q1 | Q0 | Produce parameter-specific support records. Reconcile hourly counts to native summaries. Verify leap days, partial months, missing sensors, zero denominators and Porter Canyon. |
| Q2 | Q1 | Link applicable independent validation receipts to model routes. Demonstrate supported, unsupported and mixed-method cells. Preserve the distinction between cohort results and individual stations. |
| Q3 | Q2 | Evaluate whether evidence justifies parameter-specific grades. Freeze any proposed rules before evaluation, report distributions and sensitivity by network, and obtain independent review. If evidence is insufficient, retain the evidence-only display and document the limitation. |
| E0 | Q0 | Deliver the map, search and linked directory. Verify both marker styles, all 1,729 entries, network counts, filters, keyboard navigation and the Niwot–Boulder near-overlap. |
| E1 | Q1, E0 | Deliver profiles, climate charts and the monthly evidence matrix. Round-trip a cell link, compare displayed values with DuckDB and show unavailable evidence explicitly. Add Q2 and reviewed Q3 results when available. |
| E2 | E1 | Deliver the record calendar and hourly drill-down. Check a leap day, a sensor boundary, a reviewed observation and a reconciled precipitation day against source rows. |
| E3 | E1, E2 | Deliver cross-network comparisons. Verify matched dates, full-record mode, different offsets, missing overlap and the four-station limit with independent queries. |
| E4 | E2, E3, Q2 and Q3 disposition | Package versioned static assets, downloads, methods and release notes. Rebuild from pinned sources, verify checksums and run desktop, mobile, keyboard and broken-link tests. A documented decision to withhold grades is a valid disposition. |

E2 record inspection and Q3 review are complete. E3 can proceed with matched-period comparisons. Public deployment is a separate decision.

## Q0 read model

[Builder](../../research/ghcn-rs/station-explorer/src/main.rs) · [SQL views](../../research/ghcn-rs/station-explorer/views.sql) · [Build and verification](../work-packages/20261230-station-explorer-q0/package.md#replay)

The offline `station-explorer` Rust command accepts GHCN and SNOTEL DuckDB paths and a new destination directory, in that order. It uses the DuckDB 2.0.1 CLI on read-only inputs. See the [current fixtures](../work-packages/20261231-station-explorer-refresh/package.md). This stage produces internal inputs to the static builder.

- `catalog.json` is an array ordered by network and unmodified station ID. Include state, name, coordinates in decimal degrees, elevation in meters, climate class, offset hours east of UTC, first and last local interval starts, span hours, whole years, method choices and peak factor provenance. UI layers and quality summaries follow in separate packages.
- `monthly.parquet` contains the full native climatology, keyed by network, station and month. Keep both archives’ native `mx1_mm_h` fields. An hourly depth in mm over one fixed hour is numerically the rate in mm/h. Verify peak factors against native `mx30_mm_h`. Retain the SNOTEL values exactly. Export wet-day and antecedent counts as signed 64-bit integers so Parquet retains their integer type.
- `support.parquet`, `annual.parquet` and `observed_monthly.parquet` retain native columns plus network. Use the SQL adapters with attached aliases `g` and `s` to read daily and hourly data on demand. Keep agency codes, controls and reconciliation data in the corresponding source. Unavailable network-specific columns remain null.
- `fields.json` defines monthly quantities and denominators, hourly mask bits, review semantics and calendar convention. `manifest.json` binds schema and source fingerprints, inventory, builder revision and asset digests. Q0 does not introduce a grade policy.
- Check the pinned layouts, keys, month and year coverage, calendar and masks against both sources before publishing. Reject inconsistent inputs. Build into a fresh directory beside the destination and publish by rename after all checks pass. A failed run must leave any prior publication intact.

## Q1 evidence

[Build and verify Q1](../work-packages/20261230-station-explorer-q1/package.md) · [Field dictionary](../../research/ghcn-rs/station-explorer/evidence/dictionary.json)

Produce long-form `evidence.parquet` keyed by release, network, station, month and parameter for every monthly quantity with a sample field in `fields.json` plus wet-day frequency. Include the published value, unit, actual sample count and contributing years, observed comparison and its own denominator where available. Report undefined quantities as null with a reason. Compare samples descriptively. No grades or validation assignments in Q1.

Count input evidence over complete days for ordinary fields, positive days for wet moments, current days with the indicated eligible predecessor for transitions, and complete months for peaks. Include the prior date across calendar boundaries in transition eligibility. Report contributing fixed-hour peaks separately. Keep sector samples including partial dates and full-span channel counts in companion tables. Record raw availability separately from unmarked, internally filled, supplemental and overlapping review counts. The longest internal run counts consecutive fill hours within the eligible dates of a single year-month. Supplemental hours break a run. Report reconciled hours and agency grades separately.

Combine SNOTEL daily temperature or rain controls with their appropriate parameters. Never count a rejected pulse as an accepted control. Distinguish missing sensor history over the station span from absent observations in the selected sample. Use the native SNOTEL daylight flag. For GHCN use an explicitly labeled local solar-time midpoint daylight approximation from station coordinates and seasonal declination. Neither is a terrain shading estimate. Expose wind speed and vector availability, dew/RH companion derivation, solar routes and method and support for peak factors. An I7 monthly diagnostic may be absent even when a station factor applies.

## Q2 validation links

[Build and verify Q2](../work-packages/20261230-station-explorer-q2/package.md) · [Inspect the E1 profiles](../work-packages/20261230-station-explorer-e1/package.md)

Bind each Q1 key to a list of independent aggregate receipts for reconstruction components actually used on eligible dates. The list can be empty. Show the tested cohort, period, method, gap scenario, variable, error metric, unit, sample size, limitations and source. A linked component supplies context only. Never display it as a station-specific error bound, monthly validation score or grade. Exclude development-only scores. Preserve predictor reuse caveats and the distinction between internal gaps, absent sensors and observed or derived values.

The Q2 bundle supplies `links.parquet` with network, station, month, parameter, status, receipt_ids and limitations. `observed` identifies inputs requiring no tested fill and may include recovered reports, `linked` identifies matching component evidence, `partial` indicates additional unsupported routes or transformations, and `unavailable` indicates no applicable independent result. `receipts.json` holds unique evidence records. `manifest.json` pins the release, Q1 manifest and asset hashes. Reject orphaned links and network mismatches. The E1 cell must expose limitations even when there is no score.

## E2 record partitions

The [record package](../work-packages/20261231-station-explorer-e2/package.md)
delivers a station manifest, a daily Parquet file and one hourly Parquet
file per local year. Retain the full network and station identifiers inside
the manifest. The year is local and the time key is the UTC interval start.
The [dictionary](../../research/ghcn-rs/station-explorer/record/schema.json)
defines units, grade and mask semantics. Missing intervals at the ends of
a record stay empty. Daily downloads include partial dates with their hour
counts. Exclude partial dates when computing daily comparisons.

Load an index only when opening Hourly record. An indexed calendar cell
counts unfilled inputs excluding agency estimates, agency estimates,
internal estimates and supplemental hours. Count independent review flags
over the same denominator. Wind uses the paired vector mask and speed
grade. Inspect both grades at the hour. Separate SNOTEL daily pulse
rejection and GHCN timing review from hourly masks. Display the raw trace
beside the assembled one. For undefined monthly statistics, report the
missing sample or undefined result before discussing evidence.

## Reader pages

See the [implementation and reader review](../work-packages/20261230-station-explorer-reader/package.md) for the tested examples and terminology.

Provide relative links from every view to Guide (`guide.htm`), Methods (`methods.html`) and About (`about.html`). Use the US 2027 notebook template and stylesheet with the combined explorer navigation. The pages must open directly from disk and support keyboard navigation, named sections and browser history.

Explain Assembled and Observed beside the station matrix and in a worked example. Label the selected value and distinguish hourly coverage from sample counts, daily constraints and validation. The guide defines fields and unfamiliar terms. Methods starts with the common reconstruction process and then documents each archive’s inputs, choices, fallbacks, limitations and derived statistics. Link the displayed method codes to their explanations. About uses the US 2027 sequence of purpose, motivation, construction and transparency. Keep the reading pages independent of station data downloads.

### Holdout benchmarks

Link [Benchmarks](../work-packages/20261231-station-explorer-benchmarks/package.md)
from the shared navigation and Methods. Use the notebook shell and static
tables, with no station payload. Identify each comparison's network, held
measure, sample, units, aggregation, reference method and input limitations.
Show accepted external results only for matched subsets. Separate independent
validation from development comparisons and measured batch times from
accuracy. Cite the original WEPPCLIFF paper and both software repositories.

For the [SNOTEL daily development sample](../work-packages/20261231-snotel-daily-benchmarks/package.md),
show complete verified local dates by measure. Keep sample counts separate
from wider prediction workloads. Require the same dates and one vote per
station-day for every system in a row. Show errors and external timings
only for accepted batches. Flag the zero-equivalent solar diagnostic.
Preserve the independent validation rows.

For [matched cligen-rs batch times](../work-packages/20261231-matched-native-timings/package.md),
verify the station and day counts against each accuracy row. Show the
median of five trials after a warm-up. Identify the worker counts,
daily conversion and any wider workloads separately.
