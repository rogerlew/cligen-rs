# Blind daily wind comparison

Base 2dd85ee on feat/ghcn. Freeze the [W5G second development schedule](../20261228-wind-hybrid/results.md).
Follow the [comparison protocol](../20261228-ghcnh-imputation/benchmark-dispatch.md)
for daily wind alone. Run MICE and PHIGI only via fresh no-context
synthetic checks and a different fresh agent per registered real attempt.
Use local 2.1.1 with the authorized benchmark provisioner. No source
inspection, other implementation context, raw predictions, or private
diagnostics reach developers.

Compare daily systems. Use 169 aviation stations, each with 1,096
Gregorian dates including 2020-02-29, during 2019–2021 in fixed local
standard time. Read only verified previously frozen development data.
Use 7,641 days with 24 distinct hours of newly hidden joint observations.
Speed is scalar mean m/s. Direction is the bearing of the speed-weighted
resultant. Score 7,598 direction days where observed and frozen W5G
resultants each reach 0.1 m/s and all nonzero hourly W5G speeds have
a bearing. Seven days lack sufficient observed resultant and 36 further
days lack usable W5G direction. Report this conditional comparison.
Wrap prediction minus truth into [−180,180) for signed errors. Report
pooled bias, MAE and RMSE per field with one vote per eligible day.

Withhold both daily wind fields when any required measurement is absent
or resultant strength is below 0.1 m/s. Preserve natural gaps and both
earlier masks. External inputs contain station metadata and nearest
ERA5 temperature extrema, mean dew point, shortwave energy and rain.
No ERA5 wind, aliases, candidate results or answers. W5G uses hourly
ERA5 wind, neighboring stations and partial-day observations outside
test days. External predictors and time resolution differ. No equal-input
claim. Require a full ordered calendar, 98% visible agreement per station
and field within 0.1 m/s and 1° circular, all target predictions and
authenticated closed receipts. Limit to ten processes and 300 seconds
per site. Record failures separately. Do not tune on external scores.

## Registered fallback cohorts

The first complete MICE attempt failed before scoring. Preserve that
failure. Predeclare five disjoint groups by number of complete visible
wind days supplied to the comparator. Dense has 280 or more days,
high 250–279, middle 225–249, low 200–224 and sparse below 200.
The ordered (station, speed, direction) counts are (11,546,542),
(37,1814,1798), (39,1966,1957), (42,1830,1825), (40,1485,1476).
Together they cover every original case. Keep the exact daily rows,
predictor access, scoring rules and the first sealed MICE invocation
for this diagnostic. Require fresh agents, request-specific counts,
independent checks and complete coverage within every registered group.
Never release individual records or claim full performance from passing
subsets. A revised invocation passing sparse synthetic checks can also
run on the original full panel as a fresh request.

## Native replay

Start at the repository root with the [wind inputs](../20261228-wind/package.md#implementation-and-replay)
and [guard fixtures](../20261228-wind-hybrid/package.md#reproduce).
Keep the original near-duplicate station exclusion. This replay uses
macOS, DuckDB 2.0.1, Node 26, Rust 1.95 and two standalone data utilities.
No comparator code or archive is needed for this part. Use a new output
directory and optionally copy the pinned `weather.parquet` and
`weather.json` there first to avoid the public download.

```bash
src=$PWD/research/ghcn-rs/wind/comparison
pkg=$PWD/docs/work-packages/20261228-wind-comparison
dest=$pkg/raw/rebuild
mkdir -p "$dest"
npm install --prefix "$dest" --ignore-scripts --save-exact geo-tz@8.1.11 @openmeteo/file-reader@0.0.21
bash "$src/native.sh" "$dest"
if ! test -e "$dest/weather.parquet"; then
    bash "$src/cache.sh" "$dest"
    bash "$src/native.sh" "$dest"
fi
(cd "$dest" && shasum -a256 -c "$pkg/artifacts/sources.sha256")
(cd "$dest/data" && shasum -a256 -c "$pkg/artifacts/fixture.sha256")
cmp "$dest/data/native.json" "$pkg/artifacts/native.json"
node "$src/verify.mjs"
```

`sites.cjs` uses the January UTC offset at each location, requiring
agreement across all three years and all candidate time zones.
`cache.sh` downloads nearest 0.25° [ERA5 cells distributed by Open-Meteo](https://openmeteo.s3.amazonaws.com/data/copernicus_era5/)
using its OM reader. Source data from Copernicus Climate Change Service,
processed here. Fetch 2019–2021 plus the UTC tail in chunk 904.
Use the interval ending at hour h+1 for precipitation and radiation at h.
Check complete local calendar days including both endpoints and leap day.
No month or year eligibility threshold applies. Only the daily masks
determine eligibility. Treat any input digest change as a new fixture.

For the group checks, pass the data directory, a fresh empty directory
and the group name to `bash "$src/cohort.sh"`. Compare its `fixture.sha256`
and `data/native.json` with the corresponding group artifacts.
The shared project scorer and gate are bound to the wind schema by
`prepare.mjs`. The offline verifier checks the released aggregates and
request identities. It cannot recreate the one-use private signing key.
All live comparison attempts require the isolated dispatch protocol.
