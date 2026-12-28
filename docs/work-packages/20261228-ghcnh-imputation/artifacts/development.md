# First development results

2026-12-28 · Evidence mode Ran · [Replay commands](../../../../research/ghcn-rs/README.md#masked-prediction-and-scoring).
The release binary ran on the ten-core development Mac. These are
retrospective measurements on artificial outages in the development
partition. Target observations outside the masks can inform estimates on
both sides. No model has been selected for independent evaluation.

## Data boundary

The [preflight](preflight.json) reconciled all six fields, block counts by
duration and the 52,988,753 hidden development observations with the
previous national summaries. The Rust exporter rejects duplicate or
unordered answers, visible masked cells, mismatched bounds, missing blocks
and unrecognized fixture digests. Only two fields enter these experiments.
There are 1,234 temperature and 202 rain series. The other eligible channels
are retained in the archive. The 202 development rain sites and the 202
national joint targets refer to different populations.

The [evaluation record](evaluation.json) pins the masked station roster
and private eligibility manifest. Each private record corresponds to a
missing in-support cell. Its block length and optional hidden value allow
the independent scorer to exclude natural gaps. Every predicted hour
must match the expected key. We scored all 12,974,012 hidden temperatures
and 1,731,867 hidden rain values. The scorer rejects modified forecasts,
wrong experiments, missing keys and extra predictions. The nine-site pilot
contributed seven temperature channels and one rain channel. The other
two sites lacked an eligible field. The [50-site subset](fifty.csv)
spreads joint development sites across geographic coordinates, elevation,
visible wet fraction and local station density. It is a timing fixture.

The UTC Gregorian study axis has 403,248 hours. In addition to the existing
[screening tests](../../../../research/ghcn-rs/src/screen.rs), the
development tests cover leap and year transitions, fixed UTC−8 midnight,
the noon UTC PRISM label switch, endpoint clipping, disjoint donor support,
synthetic answer perturbation, tampering and the local pilot window.
These checks do not certify national local-time offsets or PRISM access.
A complete date axis does not make interpolated hours observed.

## Temperature

| Hidden block | [Linear](controls.csv) | [Neighbors](neighbors.csv) | [Endpoint correction](taper.csv) |
| --- | ---: | ---: | ---: |
| 1 hour | 0.481 | 1.213 | 0.540 |
| 6 hours | 1.281 | 1.207 | 0.809 |
| 24 hours | 3.844 | 1.197 | 1.081 |
| 7 days | 4.966 | 1.169 | 1.153 |
| 30 days | 5.609 | 1.175 | 1.171 |
| Pooled MAE, °C | 4.847 | 1.178 | 1.124 |
| Equal-station MAE, °C | 4.812 | 1.132 | 1.081 |

The visible month-by-hour control averaged 3.807 °C pooled MAE. The
[neighbor experiment](neighbor-plan.json) used the nearest eight eligible
development stations within 300 km for temperature and 150 km for rain.
The graph excluded distances at or below 1 km. Each donor's contribution
was weighted by inverse squared distance. Temperature estimates transferred
departures from the donor's UTC month-hour mean to the target mean. There
were 269,610 temperature cases without a same-hour donor. The model fell
back to visible climatology. Missing donors never supplied synthetic values.

The [endpoint experiment](taper-plan.json) added residuals at the visible
edges of the gap with influence declining to zero at six hours. Counts
refer to same-hour donor availability. Endpoint donors may also contribute.
Both the pooled and equal-site temperature errors fell, but isolated holes
still favor linear interpolation. The artificial mixture gives long blocks
far more weight than the observed distribution of outages. Do not extrapolate
this pooled advantage to naturally missing hours.

## Precipitation

The neighbor control missed 69,209 of 108,623 wet hours and added 37,327
false wet hours. It lacked any simultaneous donor in 550,126 cases. Rain
RMSE rose from 0.892 mm for climatology to 0.965 mm for neighbors.
The unconditional mean amount and the probability of wet weather are
separate predictions. Wet classifications use probability ≥ 0.5. Neither
a low dry-control MAE nor good pooled water balance establishes storm skill.

The previous raw audit identified [source 382 measurement Z](../../20261226-ghcn/artifacts/national-rain-regimes.csv).
The local NOAA documentation, section V, describes the convention of
assuming unreported hours dry in qualifying months. Keep these assumed
zeros excluded. No report was reclassified. A station and era audit is
still needed before changing that rule.

## Matched Spokane pilot

This run used the national masks at USW00004136 and 26,304 hours from
2019-01-01 08 UTC through 2022-01-01 08 UTC exclusive. There were 2,361
scored hours per field, including 162 wet hours totaling 141.7 mm.
The historical 2,280-hour pilot used different masks. Comparing their
scores as paired results would be invalid.

[Open-Meteo's ERA5 documentation](https://open-meteo.com/en/docs/historical-weather-api)
places temperature at the clock hour and accumulated precipitation over
the preceding hour. We joined the following timestamp's total to the
interval start. The query verified overlapping annual padding and the
feature digest pins the resulting axis. Eight nearby station requests
added 210,432 station-hours of ERA5 temperature. The nearest station
shared the target grid cell and all overlapping temperatures matched.
See [queries](era5-requests.txt), [source hashes](era5.sha256) and
[the temperature experiment](hybrid-plan.json). The raw JSON responses
can vary in server timing. The pipeline requires exact normalized data.
Station influence on reanalysis is unknown.

| Temperature method | MAE °C | RMSE °C |
| --- | ---: | ---: |
| [Raw ERA5](spokane-era5.csv) | 2.658 | 3.806 |
| [Corrected ERA5](spokane-era5.csv) | 1.487 | 2.115 |
| [Corrected ERA5 plus neighbor residuals](spokane-joint.csv) | 1.380 | 2.008 |
| [Station neighbors with endpoint correction](spokane-taper.csv) | 1.451 | 1.977 |

The station-only methods used the available full masked histories.
Both ERA5 correction variants used only the three-year window. Adding
neighbor departures improved both errors over corrected ERA5, but the
station-only endpoint method had lower RMSE than the combined model.

| Rain method | RMSE mm | Hits | Misses | False wet | Total mm |
| --- | ---: | ---: | ---: | ---: | ---: |
| [Raw ERA5](spokane-era5.csv) | 0.194 | 133 | 29 | 127 | 129.700 |
| [Conditional ERA5](spokane-era5.csv) | 0.213 | 87 | 75 | 23 | 115.498 |
| [Full-history donors](spokane-neighbors.csv) | 0.279 | 0 | 162 | 0 | 118.095 |
| [Short-window gauges](spokane-gauges.csv) | 0.146 | 127 | 35 | 25 | 120.764 |

The nearest qualifying full-history development rain gauge was 150.315 km
away. The 150 km limit forced climatology throughout this pilot. A
[coverage check](spokane-coverage.csv) found five rejected rain histories
with more than 98% coverage during the actual window. The
[short-window experiment](gauge-plan.json) reused the original QC code,
required the accepted counts to agree with the metadata audit, then
removed every station-wide synthetic outage for those donors.
There were multiple gauges available in 2,360 cases and one fallback to
raw ERA5. No donor became a target. This reduced false wet hours but lost
20.936 mm of measured volume. Keep rain replacement on hold.

## Development turnaround

| Experiment | One station | Nine-site roster | Fifty sites | National development |
| --- | ---: | ---: | ---: | ---: |
| [Controls](controls-timing.csv) | 33 ms | 49 ms | 183 ms | 2.415 s |
| [Neighbors](neighbors-timing.csv) | 52 ms | 58 ms | 391 ms | 2.007 s |
| [Endpoint correction](taper-timing.csv) | 51 ms | 60 ms | 397 ms | 1.983 s |

Each row used its own release revision. Timings include a fresh prediction,
sandbox startup, input validation, writes and separate scoring. Exclude
compilation, acquisition and fixture export. Trial zero warmed the file
cache. Local columns are medians of five measured runs. National values
are one measured run per row. The endpoint model reuses the neighbor rain
estimate. Repeats matched prediction hashes and aggregate output.
The fixture occupies about 3 GiB. The nine reports replayed byte for byte
at `522846f`. These are development tasks, not a benchmark of archive
production or training a national ERA5 model.
