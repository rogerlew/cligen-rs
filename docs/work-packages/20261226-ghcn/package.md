# Hourly U.S. archive and development benchmark

Status `EXECUTED-COMPLETE` for the regional development pilot, 2026-12-26. Evidence mode Ran. The [national acquisition and evaluation plan](../../exec-plans/20261226-ghcn.md) remains open.

## Objective and scope

Start a reproducible GHCN-Hourly pipeline on `feat/ghcn`. Keep the native U.S. reports for 1980–2025 and identify internal gaps. Exercise the full path from raw reports through a masked estimator and a daily CLIGEN output. Preserve 1996–2025 for future station parameter generation. No changes to production CLIGEN, grades, station products or existing generators.

## Authority and execution

The [replay guide](../../../research/ghcn/README.md) gives the commands, upstream documentation, software versions and storage layout. The [inventory](artifacts/hourly-inventory.csv) counts station-year objects found in the NOAA listing. It is independent of download progress. Require final local receipts before treating the U.S. collection as complete.

The hourly data supersede the preliminary daily experiment for observed runs. For the companion daily database, the extracted-tree build and the independent tar stream agreed on row counts, XOR and sums of DuckDB row hashes for stations, monthly records, screened series, gaps, quality and targets. The daily archive contains 41,265,925 monthly records for 67,950 active IDs, 15,018,647 internal variable gaps and 2,767 provisional joint candidates.

## Calendar and missingness preflight

The nominal 1980–2025 Gregorian axis has 16,802 dates. UTC reports retain minute timestamps in the raw layer. Temperature uses nearest-hour sampling. The hourly precipitation policy in [hours.py](../../../research/ghcn/hours.py) assigns supported accumulations to interval starts and discards unusable reports. Only slots inside each element's accepted observations enter the gap calculation. No leading or trailing fills are authorized.

The [nine-station audit](artifacts/regional-coverage.csv) spans all 342 available station-year files for those sites. Across 51 measured series it found [466,190 internal gaps](artifacts/regional-gaps.csv). The 28 eligible series cover 8,630,491 slots with 8,464,160 accepted and 166,331 missing. Seven sites have an eligible channel, one has both temperature and rain. The regional fixture hides 365,651 additional values in 3,017 station outage blocks. It is separate from the development pilot below.

The [45-file pilot](artifacts/hourly-pilot-files.csv) supplies a time buffer for 2019–2021 in Spokane, UTC−8. Its 26,304 hours include February 29, 2020. There are six natural temperature gaps by hour count and one missing precipitation hour. Hide all target fields for 2,280 additional hours selected without reading the values. That leaves 24,018 temperature and 24,023 rain observations for training. Score only the artificially hidden cells. Restrict the daily comparison to 85 completely hidden local days. Require a complete date axis and complete observed masks before calling a month or year observed. ERA5 auxiliary fields make all 1,096 daily rows forcing-only.

## Development results

The target is Spokane 17 SSW, USW00004136. [Full scores](artifacts/hourly-pilot-scores.json) include bias, wet-hour counts and results by outage length. The hourly fit used ERA5 and eight available temperature and five precipitation donors. The experiment is retrospective and uses training observations on both sides of outages.

| Hourly RMSE | Candidate | ERA5 |
|---|---:|---:|
| Temperature, °C | 1.547 | 3.954 |
| Precipitation, mm | 0.181 | 0.213 |

The estimator recovered 74.17 of 92.90 mm and missed 53 of 114 wet hours. The precipitation deficit is 20.2%. Keep this as a development benchmark. The site does not establish national performance, and lower RMSE alone does not justify operational use.

| Whole-day RMSE | Candidate | WEPPCLIFF post-mask MICE | WEPPCLIFF PHIGI daily stages |
|---|---:|---:|---:|
| Tmin, °C | 1.988 | 6.635 | 4.042 |
| Tmax, °C | 0.776 | 6.818 | 3.652 |
| Precipitation, mm | 1.287 | 7.617 | 2.852 |

The WEPPCLIFF baselines receive masked daily aggregates and ERA5 solar. The candidate receives hourly predictors and neighboring observations. Interpret this as a system comparison. Control predictor access and evaluate multiple climates before attributing improvements to the method. The hourly fixture does not identify within-hour rainfall intensity.

## Verification and independent review

- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` passed. No production functions changed.
- The twelve Python tests and Ruff checks passed. Two pilot runs agreed on aggregate metrics within 1e-10. CLIGEN readback preserved all seven mapped weather values in the 23-column daily output. Source hashes are in [sources.sha256](artifacts/sources.sha256).
- Independent reviewer `ghcn_review` inspected the research changes on base `bc719ff` assembled in `fc3aab2`. No blocking issue remained for exploratory use. The reviewer verified all regional answers, boundaries, masks, unchanged observations, and the hourly clock against same-network USCRN records. They did not access reserved answers. Two coincident donor pairs in the earlier daily setup prompted a 1 km exclusion. The nine hourly sites are distinct. Quality flags alone do not screen all extremes. Revisit the reported 508 mm Pullman value and older coding regimes before nationwide fitting. No national skill or hourly storm-intensity claim is authorized by this experiment.

## Daily PRISM development comparison

The operator authorized daily PRISM for gap filling. The hypothesis was
that adding daily precipitation, Tmin and Tmax to the same hourly regressors
would reduce hourly error. The [input contract](../../specifications/SPEC-GHCNH-PRISM.md)
and boundary fixtures precede the comparison. Replay using the [pilot
guide](../../../research/ghcn/README.md). This is a retrospective development
test. The PRISM Climate Group at Oregon State University uses station data
in [its daily grids](https://prism.oregonstate.edu/data/). Synthetic masking
does not remove any contribution from Spokane to the grid.

The 800 m AN91d cell r302c899 has 1,097 complete daily triples from
2019-01-01 through 2022-01-01. The first grid day covers four pilot hours
and the last covers twenty. The intervening days each cover 24 hours.
The preflight verified 26,304 target hours and the same 24,018 temperature
and 24,023 rain training cells. The month and year mask rules above still
apply. All accepted values matched the original run exactly and the masked
daily input to WEPPCLIFF was byte identical. No reserved answers were used.

| RMSE on the same withheld data | Original | With PRISM |
|---|---:|---:|
| Hourly temperature, °C | 1.547 | 1.420 |
| Hourly precipitation, mm | 0.181 | 0.185 |
| Daily Tmin, °C | 1.988 | 1.773 |
| Daily Tmax, °C | 0.776 | 0.753 |
| Daily precipitation, mm | 1.287 | 1.218 |

The [new scores](artifacts/hourly-prism-scores.json) cover the same
2,280 hours and 85 whole days. Reconstructed rain rose from 74.17 to
75.44 mm of 92.90 mm. Wet hits fell from 61 to 60 of 114 and false wet
hours increased from 19 to 24. Temperature improved here. Evidence for
rainfall timing is unfavorable. Keep PRISM optional and retain the original
baseline. Neither result supports national selection.

### Verification of the PRISM comparison

All 14 Python tests, Ruff checks, cargo fmt, Clippy and cargo test passed.
Both pilot runs reproduced the original hourly frames and scores within
1e-10 on replay. All seven source hashes matched. Independent reviewer
`prism_review` checked `2f17d1d` against `f936b1c` and found no blockers
or other findings. The review verified all three grid fields across 26,304
hours, noon UTC boundaries, masks, observation preservation, errors and
wet-hour counts. The reviewer accessed no reserved answers. Retain the
development-only disposition because target exposure remains possible.

## NED 2024 terrain acquisition

Interpret the operator's 2024 NED 30 m request as the latest dated
[USGS 3DEP one arc-second GeoTIFF](https://data.usgs.gov/datacatalog/data/USGS%3A35f9c4d4-b113-4c8d-8691-47c428c29a5b)
for each tile through 2024-12-31. Use the date in the historical product
filename. Source surveys span multiple years. The selection reconstructs
a product vintage, without claiming to reproduce the exact files served
on December 31. Two selected objects were modified in 2025.

The listing contains 6,881 dated TIFFs at acquisition. The 3,811 selected
tile IDs match the [WEPPpy mosaic](../20261224-us-2027-b1-b2/artifacts/sources.md)
exactly. Its index hash is
`c34ea4a0675f060801e6fbe2c31d45c62faf2fed611466b5d3c1766467e463a1`.
Its URLs refer to the mutable USGS current collection. At acquisition,
644 current TIFFs had modification dates after 2024. Keep the full USGS
footprint including coverage beyond U.S. station locations. Use the
historical GeoTIFFs' own transforms to build a local NAD83 mosaic.
No station height, eligibility or imputation model changes follow from
acquisition.

### Reproduce and verify

From the repository root, activate the [hourly environment](../../../research/ghcn/README.md)
and put GDAL command line tools on PATH. Allow 130,053,795,987 bytes for
the rasters plus filesystem overhead, free space for the hourly acquisition
and a 16 GiB reserve. Run the same command to resume.

```sh
python docs/work-packages/20261226-ghcn/artifacts/ned.py
cd docs/work-packages/20261226-ghcn/raw/ned1/2024
cat status.json
shasum -a 256 -c SHA256SUMS
gdallocationinfo -wgs84 -valonly ned1-2024.vrt -117.5264 47.4175
```

Two independent listings reproduced the same manifest SHA-256
`4ffb87d1a71876c3b9d1ef13c782b3502b2915a897f0ae93edcab34d0099ac81`.
Keep the original manifest locally. If the upstream listing changes, inspect
the difference before starting a separate snapshot. The downloader checks
sizes and single-part ETags, revalidates existing files, and records
SHA-256 for each tile. A failed check requires inspecting the file before
moving it aside and retrying. Require a complete status, 3,811 verified
tiles and a VRT with the same 3,811 relative paths before use. The Spokane
reference pixel in tile n48w118 dated 2024-09-18 reads 691.540710449219 m.

### Terrain verification

The transfer completed on 2026-12-27 at 03:34 UTC. All 3,811 files
passed size and ETag checks. A separate disk read validated all 130,053,795,987
bytes against the per-file SHA-256 receipts. GDAL 3.13.0 built an offline
1,296,006 × 356,412 Float32 VRT using the 3,811 relative paths, NAD83
coordinates and nodata −999999. The Spokane mosaic pixel matched the
source tile. A six-tile replay rejected a bad manifest and a corrupt tile.
Ruff, cargo fmt, Clippy and cargo test passed.

The local launch job restarted after success. Stopped the redundant check,
retained its partial status as `restart-status.json` and restored the
completed record from the download log. The job is no longer registered.
Run the documented foreground command to resume or recheck.

The SHA-256 of `SHA256SUMS` is
`e25a2fa52922e80ce0f63a7b70703dc574ba6c6b200a2ecb57c0f23f514a03e3`.
The SHA-256 of `ned1-2024.vrt` is
`9b141080f1cd83bf7040178e5763429851786299eabdce9299343526e4d49e50`.
GDAL versions can produce different VRT serializations.

Independent reviewer `ned_review` checked `c24c8fb` against `18c8086`.
The reviewer confirmed the filename cutoff, WEPPpy footprint and all final
tile sizes, receipt entries and local VRT paths. Thirteen final SHA-256
samples passed and GDAL returned the same Spokane pixel from both sources.
No blocking findings. The additional current listing outside the selected
one-arc-second product was excluded from the 644 count.

## National processing

The [national replay](../../../research/ghcn/README.md#national-screening-and-holdout-replay)
uses the original screening policy. Calendar preflight matched all 46
years, 166,575 station-year files, 5,543 station IDs, 85,149,768,186 bytes
and 3,690,678,711 source reports. The refreshed catalog resolved every
station, and every receipt matched the pinned inventory by ID, year and
size. The study axis has 403,248 UTC hours. Report counts include subhourly
records. Only accepted hours inside each element's support enter coverage.
Use the same month and year mask rules as in the pilot.

The Rust build at `52d3c92` verified each original file against the manifest
ETag, receipt SHA-256, byte and row counts, station ID and year. It screened
all 5,543 stations. Of these, 5,533 had at least one accepted observation
among the six fields. Each series stops at its first and last accepted
hours. Imputation outside those bounds is prohibited.

### National results

- [Screening](artifacts/national-screening.csv) retained 6,151 of 20,898
  station series at 1,672 stations. Failure counts can overlap. We required
  87,660 valid hours, 90% coverage, no gap over 2,160 hours and at most 5%
  of the span in gaps of at least 720 hours.
- [Outage durations](artifacts/national-gaps.csv) cover 113,439,021 internal
  gaps. Eligible series had 1,527,344,000 valid hours in a combined span of
  1,575,451,853 hours. Their 14,940,215 gaps account for 48,107,853 missing
  hours. Single hours make up 68.6% of gaps and 21.3% of missing hours.
  The [monthly table](artifacts/national-outage-starts.csv) assigns each
  entire gap to its UTC start month.
- [Precipitation reporting](artifacts/national-rain-regimes.csv) limits the
  joint sample. Among 841,095,070 non-null precipitation reports, 358,544,634
  carry source 382 and measurement code Z through 2014. We excluded those
  assumed zeros. Several reports can refer to one hour, so this count
  cannot measure how many hours the exclusion cost.
- [Segment sensitivity](artifacts/national-segments.csv) shows that 1,517
  stations qualify for temperature and 257 for precipitation. Only 202
  qualify for both with at least 87,660 overlapping hours. Splitting at
  gaps longer than 90 days, applying the same criteria per segment and
  requiring the same overlap raises the joint count to 401. The published
  fixture retains the full-record policy pending review.
- [Holdouts](artifacts/national-holdout.csv) cover 1,356 development and
  316 provisional test stations. The 573,234 station-wide blocks span
  17,408,448 station-hours. Subtracting visible values from accepted counts
  in the [masked inputs](artifacts/national-inputs.csv) gives 52,988,753
  hidden development values and 12,671,994 hidden test values across all
  elements. Only the development answers were queried for verification.
  Spatial alias, temporal and predictor exposure audits remain open.

### Runtime and verification

The 10-worker release build took 186.98 seconds wall time with a fresh
output directory. Screening took 157.62 seconds, masking 22.76 seconds and
DuckDB publication 6.32 seconds. A national checkpoint check took 0.33
seconds without publication. The [development timings and replay](../../../research/ghcn-rs/README.md)
separate work on new masks from cache checks. The panels and inputs views
require the backing screen and mask directories at their original paths.

The panel, gap, block and segment checks passed. All six summary files
matched the preceding build byte for byte. The SQL precipitation audit
reproduced the raw report counts byte for byte. Bidirectional multiset
comparisons found zero differences from the earlier nine-site reference
for quality, gaps, panels, inputs, blocks and development answers. Root
and research formatting, Clippy and test gates passed.

Independent reviewer `national_review` examined the initial partitioned
approach at `155eef3`, Rust replacement `4108e4c` and follow-up `52d3c92`.
The Rust replacement removed the stale partition reuse risk. The reviewer
independently confirmed regional parity. We documented the backing Parquet
dependency, distinguished raw reports from missing hours and added ETag
and station checks. No blocking findings remained. For complete source
verification use a fresh output directory, since checkpoint reuse checks
filenames and lengths only. These results qualify the development fixture.
National imputation skill and eligibility for production remain open.
