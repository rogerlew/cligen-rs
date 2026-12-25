# Replay the reviewed location release

Use the [positive-event inputs](../../20261225-us-2027-positive-events/artifacts/replay.md)
and the [previous review build](../../20261225-us-2027-stationgrid-omissions/package.md)
at 249fdbe. Keep the B12 source archive pinned to its original version.
Use the private forest caches and environment from those runs, including
the B5 executable, PRISM adapter and WEPPpy NED VRT. Preserve the input
directories and receipts. Fresh upstream responses can change, so compare
the digests in grid_reads.json before interpreting a new run.

From the repository root, check the calendar first. For initial acquisition
only, place us-2015-2026.07.1.tar.gz from the station-db-2026.07 release
in the elevations directory. After preflight, run relocate_inputs.py with
each of ned, grid, day and prism as its argument. The grid step samples
the pinned annual NetCDF files locally. Skip acquisition for cached replay.

```bash
set -eo pipefail
umask 077
export PYTHONDONTWRITEBYTECODE=1 OPENBLAS_NUM_THREADS=1
py=/workdir/wepppy/.venv/bin/python
u=$HOME/.local/share/cligen-rs/B310-1
t=tools/us2027_b310
export PYTHONPATH="$PWD/$t"
a=docs/work-packages/20261225-us-2027-elevations/artifacts
d=docs/work-packages/20261224-us-2027-b3a-b3b/artifacts
p=docs/work-packages/20261224-us-2027-b310/artifacts
"$py" "$d/preflight.py" | cmp - "$d/preflight.json"
"$py" "$t/calendar_window.py" | cmp - "$p/preflight.json"
"$py" -m unittest discover -s "$t"
r=$(mktemp -d "$u/elevations/replay.XXXXXXXX")
"$py" "$t/relocate.py" "$r/one" --control
for run in "$r/one" "$r/two"; do
    "$py" "$t/relocate.py" "$run"
    "$py" "$t/grades.py" "$run/science"
    "$py" "$t/export.py" "$run/science" "$run/export"
    "$py" "$t/regions.py" "$run/science" "$run/export" "$run/regional"
done
diff -qr "$r/one" "$r/two"
run="$r/one"
for f in "$run"/science/{locations.json,grid_reads.json,coverage.json,revision.csv} "$run"/export/{inputs,releases}.json "$run"/regional/{station_normals,windows}.json "$run/sparse.json"; do
    cmp "$f" "$a/$(basename "$f")"
done
sha256sum "$run/comparisons.json" | cut -d' ' -f1 | cmp - "$a/comparisons.sha256"
mkdir "$r/stage"
cp -r "$u/positive-events/stage"/2027.* "$run/export"/2027.* "$r/stage/"
"$py" tools/us2027_b38/replay.py "$r/stage" "$r/projects" | cmp - "$a/project.json"
B6_PACKAGES="$r/stage" "$py" -m unittest discover -s tools/us2027_b6
bash "$a/smoke.sh" "$r/stage" | cmp - "$a/smoke.sha256"
args=(--packages "$r/stage" --review "$run/comparisons.json")
"$py" tools/pages/build.py "$r/review" "${args[@]}"
"$py" tools/pages/check.py "$r/review" "${args[@]}"
python3 "$a/check.py" "$r/stage" "$u/stationgrid-omissions/site/review" "$r/review" | cmp - "$a/changes.csv"
"$py" "$t/verify.py" "$r/review" "$r/stage" "$run/science" | cmp - "$a/readback.json"
"$py" "$t/check_comparisons.py" "$r/review" "$run/science" | cmp - "$a/values.json"
(cd "$r/review" && find . -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum) > "$r/review.sha256"
(cd "$r" && sha256sum --check "$OLDPWD/$a/manifest.sha256")
"$py" tools/pages/browser.py "$r/review"
```

Repeat the public, repeat, staged and local full builds, browser checks
and [color verification](../../20261224-us-2027-precip-map/package.md#verification)
with the new stage. Only the review build goes on the private preview.
Keep the full diagnostic site on loopback. Keep comparison bundles,
daily grids and station archives outside Git.
