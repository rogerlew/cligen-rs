# I4 · Does the air before the storm help reconstruct rainfall?

Base `4ac87a3` on `feat/ghcn`. Compare prestorm surface conditions
against the [I3 rainfall control](../20261229-hourly-peaks-i3/results.md)
under the [I2 evaluation freeze](../20261229-hourly-peaks-i2/artifacts/evaluation.md).
This is a development test. Do not open any reserved event panels or
GHCNh confirmation inputs. No ERA5, concurrent or following weather,
generation changes or consumer claims.

## Calendar and inputs

Keep all 31,818 events at the 118 I3 sites. Keep the exact I3 hourly
inputs, folds, donor lists, seed, members, trajectories per donor and
scoring rules. The development UTC axis starts 2019-01-01 00:00 and
ends before hour 35,016 (2022-12-30 00:00), including leap day 2020.
Use three sampled hours within the four dry hours before the first wet hour.
For each feature take the final dry hour and subtract the hours one and
three hours earlier. The intermediate hour is not needed. These are
observed historical covariates. The hourly rain sequence still includes
the whole storm. Do not interpret results as forecasts before onset.
Apply the I2 event eligibility mask, never infer a complete month or year.

- Reuse the I2 NOAA USCRN five-minute annual archives. Use air
  temperature and relative humidity only, with valid temperature,
  0 < RH ≤ 100 and RH flag zero. Check UTC end labels. Require twelve
  distinct five-minute samples of each for an hourly mean. Derive dew
  point and vapor pressure deficit from the paired hourly means with
  the project's liquid-water Bolton convention.
- USCRN supplies no pressure channel here. Use a separate test with
  nearby GHCNh development station pressure, a regional proxy. Restrict
  the file projection to UTC timestamp, station pressure and its QC.
  Use up to five nearest USW stations within 100 km from the existing
  development whitelist, excluding all I2 gauges. Choose the closest
  with three usable reports for the event. For each hour use the last
  valid observation strictly before its end. Require the minute offsets
  from the clock hour to agree within ten minutes, no conflicting
  duplicates, 500–1100 hPa and blank or passing 0/1/4/5 flags.
  Difference within the same station. Never use absolute pressure,
  station ID or distance as model features. No GHCNh rainfall or other
  meteorological fields enter the experiment.
- Missing or partial channels are unavailable. Publish a separate
  preflight inventory with hashes and support counts before scoring.

## Prespecified comparison

Use the same 64 nearest rain analogs in the same order, sampling with
replacement. Change only the probabilities. For each available group
compute the mean squared difference of the listed features divided by
their fixed scales, clipping individual scaled differences to ±3 before
squaring. Weight a donor by exp(−0.5 times the sum of group distances).
Scales are design choices in physical units, independent of the outcomes.

| Group | Features | Scales in feature order |
|---|---|---|
| Local state | T, dew point, vapor pressure deficit | 8 °C, 8 °C, 1 kPa |
| Local change | 1 h changes then 3 h changes in that order | 2 °C, 2 °C, 0.4 kPa, 4 °C, 4 °C, 0.8 kPa |
| Pressure change | 1 h and 3 h changes | 1 hPa, 2 hPa |

Compare **rain** (exact I3 multiple pulses), **local** (first two groups)
and **pressure** (all three, primary). Require at least 32 jointly
supported donors for each weather model. Assign zero weight to donors
without the required features. If local support is inadequate return
rain. If only pressure support is inadequate return local. Withhold
each weather channel in checks and compare fallback outputs. Use the
same underlying uniform variate across the three inverse-CDF draws.

Use the original all-event gate against rain. Also report the incremental
pressure contrast and matched support subsets. Retain the original
28 mm/h strict exceedance, 256 draws, 2,000 paired site and time
bootstrap replicates, seven- and fourteen-day blocks, state sensitivity,
timing, wet duration, concentration and clock diagnostics. Treat
ratio-above-two and tail groups as outcome-defined diagnostics only.
No post hoc bandwidth tuning or independent promotion on these events.

## Replay

Use the [I2 NOAA cache](../20261229-hourly-peaks-i2/package.md#replay),
[I3 development fixture](../20261229-hourly-peaks-i3/package.md#replay-and-representation)
and [national GHCNh archive](../../../research/ghcn/README.md).
The national mask is `mask-1397b0e217b4e086`. Only the station directory
names under `dev` supply the pressure allowlist. The selector excludes
I2 gauges even when an ID also appears in that list. See the
[USCRN guide](https://www.ncei.noaa.gov/pub/data/uscrn/products/subhourly01/README.txt)
and [GHCNh documentation](https://www.ncei.noaa.gov/oa/global-historical-climatology-network/hourly/doc/ghcnh_DOCUMENTATION.pdf).
NOAA NCEI supplied both measured products. No new download is required
with these caches.

```sh
bash research/ghcn-rs/intensity/i4/replay.sh
```

The [script](../../../research/ghcn-rs/intensity/i4/replay.sh) accepts
a new run directory and optional I3 run path. It checks all 236
development inputs, both I2 station tables, the NOAA manifest and
the [I3 output hashes](../20261229-hourly-peaks-i3/artifacts/outputs.sha256).
Each step is a separate Rust process. Changes in the selected station
links, inventory or normalized weather fail the preflight before
prediction. Data files and JSON sidecars stay under ignored `raw/`.

1. `surface` creates [weather](artifacts/weather.sha256) keyed like I3.
   The local fields are °C and kPa. Pressure changes are hPa. For
   temperature T use eₛ = 0.6112 exp(17.67 T / (243.5 + T)) in kPa,
   e = RH eₛ / 100 and VPD = eₛ − e. Invert the same equation for dew
   point. Each derived hour needs all twelve paired samples with
   −90 ≤ T ≤ 60 °C. If onset is hour H, the input hours start at
   H−1, H−2 and H−4. H−3 is unused. A pressure report exactly at H
   is ineligible. An air interval ending at H is fully antecedent.
2. `condition` preserves the I3 key and counter. Its upper 53 bits
   give a uniform variate on [0,1). The first six bits still select the
   original donor under equal weights. [Forecasts](artifacts/draws.sha256)
   follow the I3 interleaved layout with local then pressure summaries
   and both first trajectories. Levels 0, 1 and 2 denote rain fallback,
   local only and pressure available. Effective donor count equals
   squared total weight divided by sum of squared weights.
3. `compare` reads pinned I3 and I4 forecasts and development references
   to produce [scores](artifacts/scores.sha256). The
   [audit](../../../research/ghcn-rs/intensity/i4/report.sql) compares
   every rain score with I3 and checks support and fallback predictions.
   [Channel tests](../../../research/ghcn-rs/intensity/i4/controls.sh)
   remove all local predictors or all pressure changes, comparing every
   stored summary and first trajectory against the fallback. A separate
   post hoc check sets both pressure changes to zero wherever present.
   That preserves donor eligibility and isolates the pressure weighting
   effect. It uses the same paired bootstrap. No diagnostic selects or
   retunes a candidate.

See the [results and disposition](results.md).
