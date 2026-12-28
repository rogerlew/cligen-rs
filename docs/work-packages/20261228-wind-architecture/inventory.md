# Wind inventory, 2026-12-28

These are descriptive counts for planning. No hidden values, reserved
station files or external comparison outputs enter the inventory.

## GHCNh

| Development cohort | Stations | Speed series | Direction series | Both series |
|---|---:|---:|---:|---:|
| All | 1,356 | 1,192 | 248 | 245 |
| [Regional panel](../20261228-ghcnh-imputation/artifacts/regional-sites.csv) | 50 | 46 | 3 | 3 |
| Remaining | 1,306 | 1,146 | 245 | 242 |

The series counts agree with the [existing development preflight](../20261228-ghcnh-imputation/artifacts/preflight.json).
The [national screening totals](../20261226-ghcn/artifacts/national-screening.csv)
include more sites. The screen operates separately on speed and direction.
A missing series in this inventory does not establish that a sensor was absent.

In the existing pilot interval [2019-01-01 08Z, 2022-01-01 08Z), **241**
development stations have **5,547,736** station-hours in total with both
fields visible. The Gregorian interval includes February 29, 2020 and has
26,304 hours, indices [341888, 368192) from 1980-01-01 00Z. The query
aligns list offsets before counting non-null pairs. A second count grouped
by absolute hour and filename reproduced both numbers. Coincident fields
still require source, height and interval checks. These counts measure
neither valid bearings at calm nor the number of scorable hidden pairs.

## SNOTEL

| AWDB station dates | Station triplets | With overlapping hourly WSPDV and WDIRV metadata |
|---|---:|---:|
| 1980–2025 | 924 | 176 |
| 2019–2021 | 897 | 143 |

The [NRCS AWDB API](https://wcc.sc.egov.usda.gov/awdbRestApi/v3/api-docs)
returned 934 SNTL triplets overall, including inactive records. Count a
triplet once when its advertised date range intersects the named calendar
years in station time. Require a common intersection with both hourly
average elements for the last column. Include end dates. Check all
ordinals and heights. The returned wind elements had ordinal 1. [Element
definitions](https://wcc.sc.egov.usda.gov/awdbRestApi/services/v1/reference-data?referenceLists=elements)
give average speed in mph and average direction in degrees. A separate
jq intersection reproduced the counts. This is a metadata screen only.
A short overlap qualifies. There is no guarantee of simultaneous valid
values, compatible mounting heights or independent stations. The AWDB
windows use station calendar years and differ from the GHCNh pilot clock.

## Replay

Run from this directory with the existing masked development archive
and DuckDB CLI (tested with 2.0.1). The live catalog can change. Use a
fresh ignored directory for a new snapshot or reuse the cached JSON and
run only the DuckDB command.

```sh
set -eu
mkdir -p raw
url='https://wcc.sc.egov.usda.gov/awdbRestApi/services/v1/stations?stationTriplets=*:*:SNTL&activeOnly=false'
curl -fsSL "$url" -o raw/sntl.json
curl -fsSL "$url&elements=WSPD:*:*,WDIR:*:*,WSPDV:*:*,WDIRV:*:*&returnStationElements=true&durations=HOURLY" -o raw/hourly.json
shasum -a 256 raw/sntl.json raw/hourly.json
duckdb -no-agent -bail -csv :memory: < inventory.sql
```

Original response SHA-256 digests follow.

```text
e90c8ede65af10f55e3b329237259d7bdb37c4edf94de48782570a22cf63bd59  raw/sntl.json
ecac91666979e3c6a02e52dcca35f23eb3f4c3e9ac7bc9eac9f0a666ff854272  raw/hourly.json
```

[Inventory SQL](inventory.sql) reads only development input Parquet,
the regional roster and the two metadata files. The root and standalone
research workspace passed format, Clippy with warnings denied and tests.
