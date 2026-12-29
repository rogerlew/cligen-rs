# I2 · Paired subhourly and hourly precipitation

Protocol from `8cdcdb6` on `feat/ghcn`. Build the [I2 fixture](../20261229-event-reconstruction/artifacts/experiments.md#i2-assemble-independent-measurements)
in Rust for 2019–2025. Inventory and split only. No fit, tuning,
holdout performance disclosure, GHCNh answers or production changes.

## Acquisition and calendar preflight

Use the NOAA USCRN subhourly annual directory for each year. Inventory
all files, keeping US sites in the USCRN network. Separate Canadian and
Alabama regional records. Preserve native 0.1 mm reports. An end stamp
00:05 UTC supplies [00:00,00:05). Check every US local standard time
against its simultaneous UTC stamp and retain the fixed offset.

Inventory each German DWD historical archive listing. Require 84 listed
months and a matching hourly temperature archive. Screen the station
histories for one unchanged location and one rain[e]H3 instrument
covering all seven years, with UTC RS_01. Choose 24 sites solely by
metadata. Start with the lowest eligible ID, then maximize the minimum
distance in latitude and longitude scaled by 0.63, breaking ties by ID.
The smaller external panel spans the country without downloading the
entire German archive. DWD rain[e]H3 labels minute ends, RS_01 uses
0.01 mm units here. Expand explicit inclusive zero runs. Never spread a
positive accumulation over an unknown interval. Exclude other instruments
including delayed Pluvio. Use fixed CET (UTC+1) for local dates.

The common axis is [2019-01-01 00:00, 2026-01-01 00:00) UTC, 61,368
hours, containing leap days in 2020 and 2024. Each station has 736,416
five-minute or 3,682,080 one-minute slots including all missing positions.
No filling, clock extrapolation or clipping rain into another interval.
Use integral hundredths of a millimeter. Require every contributing
native interval for a fixed clock hour. Never substitute dry hours for
missing, conflicting or invalid observations. Count complete local
calendar months and years only inside the observed domain with every
hour present. Run a separate preflight and pin the full inventory and
input digests before extracting events.

## Event and split definitions

Identify events on complete fixed UTC hours to avoid leaking hidden
minute edges. Group wet hours separated by fewer than six consecutive
dry hours. Require six observed dry hours on each side. Censor at
missing hours and record edges. Search across years, local midnight and
files. Include the dry margins in both input and answer arrays. No
target-dependent event keys. Use positive recorded depth. Do not infer
sub-resolution traces. For a conservative liquid proxy require air
temperature above 3 °C throughout sampled wet hours. Require all twelve
US temperatures or both DWD hourly endpoints. Report cold/mixed-risk
and missing-temperature exclusions. This is a proxy, not observed phase.

Reserve DWD as an external network. Reserve US sites in AZ, FL, IA,
ME, MT, OR and VA for whole-region testing. Exclude other sites within
150 km of those gauges as a guard against shared storms. For remaining
US stations use 2019–2022 for development and 2023–2025 for temporal
testing with a 48-hour embargo on either side of the split. Keep the
whole event including margins in one partition or exclude it. Never
split a trajectory into calendar fragments. Distance and time guards
reduce leakage but cannot guarantee synoptic independence.

Retain native depth sequences and matched five-minute sequences separately
from predictor data. Reference rolling maxima use every native start,
including starts across midnight. Earliest start wins ties. Keep the
earliest peak minute and the latest equally high minute for timing
uncertainty. Retain five-minute rolling counterparts and check [I1 limits](../20261229-hourly-peaks-i1/results.md).
The [planned evaluations](artifacts/evaluation.md) require independent
scoring after predictions are frozen.

## Source rules and attribution

Acquired 2026-12-29 UTC. The [NOAA NCEI subhourly01 guide][noaa]
and [station registry][registry] describe the derived five-minute reports
and network designations. These are weighing gauges. Parse UTC, local
standard time, WBAN, coordinates, precipitation and air temperature.
Reject duplicate times, changing offsets and coordinate changes of
0.025 degrees or more in either axis relative to the first report.
This detects substantial shifts but does not establish that every gauge
was stationary. NOAA encodes rejected values as missing. Check all 12
distinct temperatures per hour, including when reports arrive out of order.

Deutscher Wetterdienst, Climate Data Center, © 2024, [CC BY 4.0][cc].
We selected stations, normalized observation times, expanded dry runs,
filtered, aggregated and split these products. The versions below
identify the product descriptions. Historical files can be revised.

- [1-minute station observations of precipitation for Germany, v24.3][de].
  Require QN 3 and use RS_01 for depth and wetness. Do not substitute
  RTH_01 or RWH_01. Reject a positive depth with RS_IND_01 equal to 2
  or with a multi-minute reporting span. A zero amount stays zero even
  if the separate indicator suggests trace rain. Reported increments
  describe file precision, not accuracy or the detection limit. The
  opening minute label belongs to 2018. The final minute of 2025 needs
  a 2026 end label outside the selected archives. Its hour is incomplete
  at all 24 gauges.
- [Hourly station observations of 2 m air temperature and humidity for
  Germany, v24.03][air]. Check TT_TU clock metadata against UTC. Accept
  QN_9 of 3 or 10. Ignore relative humidity. For both networks treat
  temperatures outside −90 to 60 °C as unknown. Hourly endpoints cannot
  rule out a freezing interval between them.

No ERA5, other atmospheric predictors, external station series or
imputed values enter the event pairs. Acquisition retains other source
columns only in the archives. Ambient temperature is a selection variable.

## Replay

Run from the repository root with Rust, Bash, curl, gzip, unzip,
shasum and DuckDB CLI (tested with 2.0.1).

```sh
bash research/ghcn-rs/intensity/i2/replay.sh
```

The [script](../../../research/ghcn-rs/intensity/i2/replay.sh) takes an
optional new output directory and optional source cache, defaulting to
a new run under this package's ignored `raw/` and a shared `raw/` cache.
Download volume includes 15.64 GB of NOAA text compressed locally.
Keep the indexes and archives for exact replay. If upstream files or
selection metadata change, the replay stops on a mismatch. Review any
changes before establishing a new snapshot. Never overwrite the pins
during replay.

[Source list hashes](artifacts/sources.sha256) cover the NOAA manifest
with file lengths, DWD candidate IDs and DWD data URLs. Compare
[screening](artifacts/metadata.csv) and [selection](artifacts/selected).
The [normalized file hashes](artifacts/native.sha256) cover the actual
observations used, independent of archive compression. Each preflight
file contains native hundredths of mm with −1 absent, −2 missing and
−3 rejected, plus temperature in tenths of °C with −9999 unknown.
The extra temperature endpoint is unknown. The inventories use zero-based
`first` and exclusive `stop` clock hours with complete rain. `air` counts
complete US hourly minima or available German hourly readings.

Pair only after the inventories and hashes match. [Fixture
metadata](artifacts/fixture.json) defines the Parquet fields and
[hashes](artifacts/paired.sha256) pin predictors and references separately.
The [read-back audit](../../../research/ghcn-rs/intensity/i2/check.sql)
checks both parallel and serial output. Keep `reference/` and preflight
data out of predictor jobs. Use `hourly/dev/` and `reference/dev/` for
development. See [results](results.md) for the inventory and disposition.

[noaa]: https://www.ncei.noaa.gov/pub/data/uscrn/products/subhourly01/README.txt
[registry]: https://www.ncei.noaa.gov/pub/data/uscrn/products/stations.tsv
[de]: https://opendata.dwd.de/climate_environment/CDC/observations_germany/climate/1_minute/precipitation/DESCRIPTION_obsgermany-climate-1min-rr_en.pdf
[air]: https://opendata.dwd.de/climate_environment/CDC/observations_germany/climate/hourly/air_temperature/DESCRIPTION_obsgermany_climate_hourly_air_temperature_en.pdf
[cc]: https://creativecommons.org/licenses/by/4.0/
