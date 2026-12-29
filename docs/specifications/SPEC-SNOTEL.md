# NRCS SNOTEL research archive v1

The [acquisition record](../work-packages/20261229-snotel/package.md)
owns the frozen roster, experimental results and replay commands. No
changes to generator behavior or to the national GHCNh database.

## Archive contract

* Request every published SNTL triplet with `activeOnly=false`. Include
  every catalogued station element through the 2026 inventory year.
  `roster.parquet` preserves coordinates, metric elevation and station
  clock. `sensors.parquet` associates station, duration and
  `code:heightDepth:ordinal` with native units, precision, period and
  derived status. An absent height is an empty string in the key.
* Each line of `queue` specifies an immutable job ID, triplet, duration,
  inclusive first and last years and comma-separated element keys.
  `raw-json/<job>.json.zst` stores unedited AWDB responses. Each frame
  contains a JSON array. Concatenated frames represent disjoint groups
  of sensors in a job. Decode as a stream of arrays. Preserve suspect
  readings, duplicates, edits and nulls.
* `parquet/<duration>/<job>.parquet` uses `station` and `element` strings,
  `period` Int32, `value` and `original` Float64, `qc`, `qa`, `original_qc`
  and `collection_date` strings. Units are native. `period` is local
  standard hours from 1970-01-01 for hourly and daily labels, with daily
  labels at 00. For longer durations it is YYYYMMpp with 01 or 02 for
  the semimonth and zeros for unused components. Retain year labels as
  published for water and calendar years.
* Publish a sibling `.json` receipt last. It records the request, raw and
  Parquet hashes, row counts, element metadata, non-increasing label
  counts and requested keys absent from the reply. An empty reply means
  no data returned. Never interpret it as a zero or as evidence that a
  sensor never existed. `partial/<job>` salvages readable elements after
  failure. Prefer a successful full retry over any partial copy.
* With `prune-verified` enabled, the worker rechecks the request, raw and
  Parquet hashes, then atomically publishes a sibling `.pruned` file
  containing the SHA-256 of the exact receipt before removing the raw
  response. Keep the three files together. Subsequent checks require
  the Parquet hash and either the retained response hash or the matching
  retirement record. A missing source without that record fails verification.
  To recover lost Parquet after pruning, fetch the source again. NRCS
  may have revised its contents since the first capture.
* The original inventory remains intact. `weather/queue` covers the
  outstanding daily weather and secondary hourly sensor-years selected by
  `weather-queue.sql` at the cutover. Each queue passes transport verification
  only when every request in it verifies. Keep absent series separate from
  requests discarded by scope or failed in transport.

## Development DuckDB

`input` and `hourly` share triplet and zero-based hourly index. The panel
starts at local 2019-01-01 00 and stops after 2021-12-31 23. It includes
February 29, 2020. Match hourly grid data in UTC using the station's
fixed offset. Use instantaneous temperature and RH at the labeled hour.
Shift interval-ending mean RH, mean wind, direct rain and gauge changes
back one hour. Prefer instantaneous RH when both are valid. The midnight
following December 31 supplies the final interval end only. Daily AWDB
PRCP labeled D governs D. Its corresponding PREC reading should agree
with the gauge at D+1 midnight. Abort on less than 60,001 pairs or at most
97% agreement across the panel.

Use unambiguous V, C or E values within the explicit physical screens in
`panel.sql`. Convert temperature to °C, precipitation to mm, wind to m/s
and preserve RH in percent and meteorological direction in degrees.
`*_obs` contains retained station values. Only direct PRCP can anchor
observed rain. `*_filled` uses all accepted inputs. Never fill beyond
the first or last usable sample for the channel, or invent a missing
channel. Direction is undefined without positive speed.
`rain_method` 1 uses the grid without a complete daily constraint, 2
allocates a daily amount, 3 retains all direct hours, and 4 preserves
observations that already exceed the daily amount. Null means outside
support. For precipitation, support includes usable adjacent cumulative
readings. The `input.precip` candidate may be a gauge rise. Check
`direct_precip` before treating it as an observation.

Use `held` and `scores` for development errors. Each target station is
masked separately, with other stations visible. `*_truth` excludes missing
observations and support endpoints. `*_era`, `*_local` and `*_hybrid` are
development estimates. Never score `*_filled` against its inputs. Block
length zero in `scores` denotes the pooled result. `rain_days` checks mass
independently of timing skill. There is no month or year eligibility grade.
