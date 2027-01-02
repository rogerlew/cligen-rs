# I2 results · paired rainfall measurements

**88,269 events at 166 gauges passed the support and temperature
screens.** Each pair contains a measured subhourly series and the exact
fixed-hour sums of that same series. The [protocol](package.md) and
[evaluation rules](artifacts/evaluation.md) are frozen before fitting.

| Partition | Gauge record | Sites with events | Events |
|---|---|---:|---:|
| Development | USCRN 2019–2022 | 118 | 31,818 |
| Later years | USCRN 2023–2025 | 119 | 24,490 |
| Held regions | USCRN in seven states, 2019–2025 | 21 | 9,785 |
| External | DWD 2019–2025 | 24 | 22,176 |

Of the 121 U.S. stations split by year, 116 contribute to both periods.
Three contribute only to the later period and two only to development.
The 21 spatial holdouts cover Arizona, Florida, Iowa, Maine, Montana,
Oregon and Virginia. One other USCRN gauge falls inside the 150 km buffer.
The [station table](artifacts/events.csv) records every assignment,
including exclusions. A storm here is a gauge event. Two stations may
have recorded the same weather system. The 56,451 reserved observations
do not represent that many independent weather systems.

## Calendar and measurement audit

Downloaded all 1,105 NOAA annual files in the seven directories.
Inventory includes the two ancillary networks below but pairing uses
only USCRN and DWD. The German directory inventory contains 108,918
monthly files for 1,426 IDs. Of 416 sites with full listed coverage
and matching air records, 79 passed the metadata screen. Selected
24 geographically dispersed sites before processing precipitation.
Downloaded 2,016 monthly precipitation files and 24 temperature archives.
The panel intentionally favors stable instruments and locations.

| Network | Sites | Native slots | Accepted | Absent | Missing | Rejected |
|---|---:|---:|---:|---:|---:|---:|
| USCRN | 143 | 105,307,488 | 99,859,643 | 1,950,924 | 3,496,921 | 0 |
| DWD | 24 | 88,369,920 | 88,147,551 | 222,315 | 0 | 54 |
| Alabama USRCRN | 16 | 11,782,656 | 11,596,576 | 0 | 186,080 | 0 |
| Canada | 1 | 736,416 | 734,568 | 0 | 1,848 | 0 |

| Network | Complete hours | Wet hours | Complete local months | Complete local years |
|---|---:|---:|---:|---:|
| USCRN | 8,321,635 | 571,637 | 9,670 | 272 |
| DWD | 1,468,725 | 212,590 | 1,828 | 56 |
| Alabama USRCRN | 966,381 | 56,866 | 959 | 15 |
| Canada | 61,214 | 5,105 | 79 | 4 |

Counts use precipitation masks before event screening. The normalized
axis contains 61,368 UTC hours per site. Months and years count complete
local periods by station. See the [NOAA](artifacts/us.csv) and
[DWD](artifacts/de.csv) inventories for individual offsets and support.
German end labels leave the last UTC hour incomplete. Missingness never
supplies a dry separator.

## Where the events went

Of 129,725 wet fragments at eligible sites, the first applicable rule
excluded 71 at axis boundaries, 1,253 with inadequate gap support,
1,473 without full temperature support, 38,571 at risk of frozen or
mixed precipitation and 88 at the temporal embargo. The 3 °C proxy
can remove cold rain and retain some solid precipitation. Development
will primarily address warm rain. Dry margins can overlap for adjacent
events. Never concatenate the padded arrays as a continuous time series.

The [independent read-back](../../../research/ghcn-rs/intensity/i2/check.sql)
matched every key and all 1,674,244 padded hourly positions at both
resolutions. Rust checked native rolling depths against the I1 bounds.
The 564 paired Parquet files and station counts matched byte for byte
with one and ten Rayon workers. On this machine the cached release
preflights took 3.987 s for NOAA and 3.164 s for DWD. Pairing took
1.757 s with ten workers and 2.885 s with one. Timings exclude transfer,
build, checksum and SQL checks. The local fixture occupies about 13 MiB.

## Review and disposition

Independent reviewer `gauge_review` examined the I2 changes relative to
`8cdcdb6`, source documentation and published aggregate evidence.
The first pass found a missing station-registry download and an
order-dependent temperature minimum that could count incomplete hours.
Added registry acquisition and verified it against a fresh download.
Count distinct five-minute reports and take their order-independent
minimum. Regression tests cover each cold or missing sample position
and incomplete hours. The reviewer confirmed both fixes and independently
reproduced all 184 roles, partition counts, overlap and four manifest
hashes. Clarified uniform forecast precision and bootstrap weights.
No unresolved blockers. Formatting, Clippy with warnings denied and
tests passed in the workspace and standalone research crate.

**EXECUTED-COMPLETE.** Proceed to I3 on development events only.
Compare uniform forcing with rainfall-only reconstruction before adding
atmospheric information. No holdout performance was scored. GHCNh
confirmation remains sealed. This seven-year sample cannot establish
1996–2025 normals or global skill. No change to generation, station
parameters or WEPP-Forest replay.
