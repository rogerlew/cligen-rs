# I4R · Can the observed storm response recover peak rainfall?

Development protocol on `feat/ghcn` at `b6c3c38`. Compare hourly
weather during and after a storm with [I3 rainfall](../20261229-hourly-peaks-i3/results.md)
and [I4 prestorm matching](../20261229-hourly-peaks-i4/results.md).
Use the [I2 freeze](../20261229-hourly-peaks-i2/artifacts/evaluation.md).
Keep all independent panels and GHCNh confirmation sealed.

## Clock and support

Retain the I3 development fixture of 31,818 gauge events at 118 sites
in 36 states. Use its 35,016-hour UTC axis beginning 2019-01-01 through
2022-12-30 exclusive, including leap day. Keep the same hour and phase
masks and six observed dry hours on both sides. No monthly or annual
inference. Check source hashes and publish feature support before scoring.

Define H as the first wet clock hour, P as the earliest wettest clock
hour, and D as the first hour of the trailing six dry hours. Select all
three from fixed hourly rain alone. Never anchor on the hidden half-hour
peak. For each variable X add three signed changes.

| Change | Interpretation |
|---|---|
| X(P) − X(P−1) | Transition into the wettest hour |
| X(P+1) − X(P) | Immediate response, possibly still raining |
| X(D) − X(H−1) | Net difference between dry hours spanning the event |

For a single wet hour the third change is the sum of the first two.
The net change can include a diurnal cycle or frontal passage, especially
in long events. Weather observed during and after rain can be a consequence
of rain. Only interpret this as historical reconstruction.

Retain [I4 inputs and source rules](../20261229-hourly-peaks-i4/package.md).
Use complete hourly averages of USCRN temperature and RH before deriving
dew point and vapor pressure deficit. No wind, wetness, subhourly timing
features, rain-derived atmospheric variables or ERA5. Keep the same
GHCNh station selected on antecedent pressure support. Require valid
reports at all anchors with a maximum ten-minute spread in within-hour
offsets including the antecedent reports. Never stitch pressure stations.
Do not fill gaps. Pin the development inventory, links and weather file.

## Candidates frozen before evaluation

- **Rain** is the exact I3 multi-pulse ensemble.
- **Local** is primary. Keep both I4 local groups. Add the two changes
  around P as one group with scales 2 °C, 2 °C and 0.4 kPa per change
  for air temperature, dew point and vapor pressure deficit. Add the net
  dry-to-dry change as a group with scales 4 °C, 4 °C and 0.8 kPa.
- **Pressure** adds the I4 pressure group and the three pressure changes
  as one group with scales 1, 1 and 2 hPa. This is a regional proxy.

Use the same clipped mean squared distances, exponential weights, I3
donors, folds, seven-day exclusion, random streams and 256 draws as I4.
Require complete groups and 32 eligible donors. Pressure falls back to
local, then to rain. Verify both channel withdrawals. For each candidate
also set the new changes to zero while retaining nulls. Compare with
these same-donor controls and the original I4 predictions to distinguish
changes in weather from changes in donor availability.

Use equal-site CRPS against I3 and the 5% improvement rule. Keep the
28 mm/h exceedance, interval and tail checks, 2,000 paired site and
seven- and fourteen-day block replicates, state sensitivity, peak timing,
duration, alignment and concentration. Report strong clock hours (≥10 mm)
and observed peak ratios above two separately as diagnostics. No tuning
on those subsets or opening reserved outcomes.

## Replay and provenance

Run from the repository root with the [I4 caches](../20261229-hourly-peaks-i4/package.md#replay).

```sh
bash research/ghcn-rs/intensity/i4r/replay.sh
```

The [entry point](../../../research/ghcn-rs/intensity/i4r/replay.sh)
takes an optional new destination, I3 run and I4 run, in order. It
uses the I3 staged development files and the I4 antecedent measurements
and scores. The shared runner can rebuild missing default runs from the
cached sources. Rust handles feature extraction, weighting, allocation
and paired scoring. DuckDB checks the serialized results. Parquet data,
JSON sidecars and logs remain in ignored `raw/` directories.

1. Verify the 236 I2 development files and pinned I3 and I4 outputs.
   The NOAA USCRN and GHCNh archives, field definitions, development
   allowlist, QC and pressure links are unchanged from I4. Both time
   periods use the same source fields. USCRN end labels count toward
   the preceding five minutes. GHCNh timestamps refer to observations
   inside a half-open hour.
2. `response` writes [weather](artifacts/weather.sha256) and a
   [station inventory](artifacts/inventory.csv). For each of `peak`,
   `next` and `net`, the suffixes `t`, `td`, `vpd` and `p` denote changes
   in °C, °C, kPa and hPa. A missing input masks its entire channel.
   The [clock audit](../../../research/ghcn-rs/intensity/i4r/check.sql)
   reconstructs peak and dry anchors independently, then compares
   eligible antecedent values and pressure source identities to I4.
3. `retrospect` generates [members](artifacts/draws.sha256) from the
   unchanged I3 analog list using the I4 draw layout. `compare` verifies
   [scores](artifacts/scores.sha256) against the exact I3 predictions.
   Verify serial and parallel equivalence before calculating reports.
4. [Channel controls](../../../research/ghcn-rs/intensity/i4r/controls.sh)
   remove each group across all development sites and compare every
   stored member summary and first trajectory with the relevant fallback.
   The matched prestorm control preserves missing values and zeros
   only the twelve new delta fields. `contrasts` aligns scores by model
   and event, then reuses the I3 site and time bootstrap. The
   [contrast audit](../../../research/ghcn-rs/intensity/i4r/contrast.sql)
   checks fallback levels and calculates the paired point estimates.

See the [results and decision](results.md).
