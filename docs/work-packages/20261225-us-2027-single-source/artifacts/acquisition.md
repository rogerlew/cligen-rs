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
