# Daily SNOTEL development protocol D1

Freeze before scoring on feat/ghcn at 8c1a12be. Keep all reserved folds retired.
Use the 534-site S8 development roster only. No changes to archive, model,
eligibility or grades. Follow the [dispatch boundary](../20261228-ghcnh-imputation/benchmark-dispatch.md).
Require fresh agents with denied repository, network, credentials, peer
runs and answer access. Without that boundary record isolation_unavailable
and continue only native evaluation. No success inferred from a preflight.

## Time and measurements

Use fixed local hours since 1980, [140256,368184) in 1996–2021, including
seven leap dates. Intersect with actual station and channel support.
No month or year screen. Require 24 distinct hidden V hours, midnight
through 23, one vote per station-date. No scores for partial days,
calendar padding, or missing forecasts. Test both endpoints, Feb 29,
duplicates, masks, units and visible alignment. Keep flags and zeros.
All targets are development data. Never select stations by error.

* Temperature only, independent of the GHCN joint protocol. Verify the
  original S7 and S8 development forecast and mask digests including
  the S8 challenge component of the original combined hash. Use only
  original TOBS times (period − 87648), Fahrenheit to Celsius. Suppress
  both station daily controls and grades on days lacking 24 visible
  readings or a complete control pair before rerunning unchanged S8.
  This tests the no-control route on hidden dates. Do not score the
  original potentially dependent extrema. Require 21,324 dates at 156
  stations for both daily minimum and maximum. Retain ERA5, peers and
  PRISM, which can incorporate station information.
* Wind uses the original N2 paired sites and masks. WSPDV and WDIRV
  end stamps use period − 87649, mph × 0.44704. Use scalar mean speed
  in m/s on every complete verified pair day. Freeze direction support
  where both speed-weighted mean vectors reach 0.1 m/s with bearings
  for moving hours. Use circular angles. Withhold both visible fields
  when observations are incomplete or the resultant is weak.
* Solar uses the original physical SRADV holdouts and the frozen +1 h
  replay, checked against solar v2 period − 87648. Shift keys and
  masks together. Retain only new complete local days. Verify v1 and
  shifted L3 digests. Preserve the original replay's clipped visible
  inputs. Sum all 24 W/m² values × 0.0036 to MJ/m².
* The [public thermal interface record](../20261228-thermo-comparison/results.md)
  provides direct dew point only for moisture. No inferred RH. Porter
  Canyon alone supplies direct Td here. Omit that diagnostic and rain.

## Scoring and timing

Freeze predictions, keys, truth, visible fields and calendar before
computing pooled daily prediction minus observation bias, MAE and RMSE.
Require full panels, no fallback subgroups. A future external request
must separately bind method, executable, runtime, sealed invocation,
seed, inputs, units, identities, scorer and timeout. No station controls,
aliases or target grids in exports. Require ordered exact local calendars,
finite predictions, 98% visible agreement per station per field within
0.3 °C, 0.1 m/s, 1° circular or 0.1 MJ/m² respectively. Require
authenticated closed receipts, only approved aggregates may leave.
Time warm cached Rust prediction batches with four Rayon workers and
one Polars thread, one warm-up and five trials including launch, input
and Parquet output. Verify all trial digests. Time scoring separately.
Report shared batch workloads separately from external station processes.
No speed ratios. Publish no unmatched external comparison.
