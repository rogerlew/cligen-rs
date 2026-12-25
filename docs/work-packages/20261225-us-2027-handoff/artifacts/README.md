# Tahoe climate files for the Blackwood snow example

Use one profile directory at a time. Point the WEPP-Forest run file's
`inputs.climate` at that directory's `tahoe.cli`. Set
`inputs.snow.precipitation_phase` to `"harder_pomeroy_hourly"`. The tested
WEPP-Forest 1.3.3 path reads daily dew point from the text file.
Use the paired `tahoe.cli.parquet` for analysis of the same days in schema
v2. The hourly phase calculation did not read its relative humidity fields.

* `stochastic_parquet_v1` uses the original control generator.
* `stochastic_parquet_wepppy_k10_v1` uses the WEPPpy K10 profile.

Both use the provisional 2027.b6.7 Tahoe station (ca048758.par, 1,898 m)
without adjusting it to a hillslope. The station targets 1996–2025.
The 46 synthetic years have calendar labels 1980–2025 to fit the Blackwood
example. Do not pair them with observed events by date. The historical
wind and storm inputs remain. No calibration or independent validation
of snow partitioning is implied.

Each directory contains the station, run.yaml, daily pair, provenance and
quality report. Fourier interpolation and burn 17 apply to both. A separate
burn-zero control failed the wind-direction check. Quality retries reached
their limit 66 times in the original control and 59 in K10. See the quality
reports for individual warnings. Preserve the files and use a fresh output
directory for each experiment. Keep these provisional inputs for internal use.
