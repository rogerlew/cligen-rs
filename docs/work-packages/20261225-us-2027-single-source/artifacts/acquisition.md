# Reproduce the humidity investigation

Use the private environment and the original B12-1, B310-1 and reviewed
location caches from the [previous replay](../../20261225-us-2027-elevations/artifacts/replay.md).
Keep the station order from the pinned B1 table. Use its 298 fit
identities only for the NOAA comparison. No evaluation or calibration
point data are needed. Start from the repository root on forest.

```bash
set -eo pipefail
umask 077
py=/workdir/wepppy/.venv/bin/python
t=tools/us2027_b310
export PYTHONPATH="$PWD/$t" PYTHONDONTWRITEBYTECODE=1 OPENBLAS_NUM_THREADS=1
a=docs/work-packages/20261225-us-2027-single-source/artifacts
d=docs/work-packages/20261224-us-2027-b3a-b3b/artifacts
p=docs/work-packages/20261224-us-2027-b310/artifacts
r=$HOME/.local/share/cligen-rs/B310-1/single-source/dew
"$py" "$d/preflight.py" | cmp - "$d/preflight.json"
"$py" "$t/calendar_window.py" | cmp - "$p/preflight.json"
"$py" -m unittest discover -s "$t"
"$py" "$t/humidity_inputs.py"
"$py" "$t/humidity_grid.py"
cmp "$r/grid.json" "$a/gridmet_files.json"
"$py" "$t/humidity_daily.py" prism
"$py" "$t/humidity_daily.py" daymet
"$py" "$t/humidity_points.py"
"$py" "$t/humidity.py"
dest=$(mktemp -d "$r/run.XXXXXXXX")
"$py" "$t/dew_review.py" "$dest/summary"
cmp "$dest/summary/dew.csv" "$a/dew.csv"
cmp "$dest/summary/dew.json" "$a/dew.json"
(cd "$r" && sha256sum --check "$OLDPWD/$a/daily.sha256")
"$py" "$t/native_series.py"
"$py" "$a/periods.py" "$r" | cmp - "$a/periods.csv"
cmp "$r/native.json" "$a/native.json"
```

The acquisition script verifies and reuses successful receipts. The
[download ledger](downloads.json) lists the 40 files totaling 7,521,537,697
bytes. Recheck identities if provider files change. The annual grid ledger
covers all 210 files including the previous downloads. The private matrix
order is station, variable, Gregorian day. Each source keeps its native
day mask. Coverage in native.json counts station-months by complete years,
including zeros outside product support. P, T, S and H here mean
precipitation, temperatures, solar radiation and humidity.

The separate [solar probe](solar-probe.json) repeated the earlier HTTP 500
at one affected coordinate on tile 11392. All 15 affected sites still have
29 years of Daymet solar energy. All 30 years of vapor pressure are present.
For gridMET, 137 inverted temperature pairs affect 114 station-months,
leaving 27 to 29 complete instances there. These masks do not propagate to
unrelated variables or products.

## Source fields by period

The [field audit](periods.csv) covers all sampled locations before applying
the station identity filter. It separates the retained 1996–2020 years
from the 2021–2025 extension. It counts finite daily values, valid values
and values in full native months, before matching to any development
gauges. For relative humidity, validity here includes the required
temperature pair. Source identities and domains are unchanged by the
individual humidity methods.

| Source | 1996–2020 | 2021–2025 | Included in the candidate |
|---|---|---|---|
| PRISM | Cached | Cached | Rain, daily low and high, solar energy and mean dew point |
| gridMET | Cached weather and RH, new specific humidity | Cached weather, new RH and specific humidity | Rain, daily low and high, solar energy and specific humidity. Both RH extremes are diagnostic only. |
| Daymet | Cached including vapor pressure | Recovered vapor pressure from raw responses | Rain, daily low and high, solar energy and vapor pressure |

Of the 137 inverted gridMET temperature pairs, 101 fall in the retained
years and 36 in the extension. Daymet lacks 5,475 daily solar values in
the extension. No date affected by those issues removes another grid's
valid data. Each estimator uses all of its own complete months. All
estimates meet the 24-year floor. The intersection in coverage.json
records overlapping years for each measure, separate from estimation.
