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
