# Replay positive-event support

Use the [station chart environment](../../20261224-us-2027-station-charts/artifacts/replay.md),
its verified private bundle, the [agreement replay](../../20261224-us-2027-period-fix/package.md)
and the B3.10 read-only inputs and four staged snapshots. Use the
pinned B5 binary in target/release/cligen. No point data or network
acquisition. Start from the repository root on forest.

```bash
set -eo pipefail
umask 077
export PYTHONDONTWRITEBYTECODE=1 OPENBLAS_NUM_THREADS=1
py=/workdir/wepppy/.venv/bin/python
h=$HOME/.local/share/cligen-rs
u=$h/B310-1
t=tools/us2027_b310
a=docs/work-packages/20261225-us-2027-positive-events/artifacts
d=docs/work-packages/20261224-us-2027-b3a-b3b/artifacts
p=docs/work-packages/20261224-us-2027-b310/artifacts
r=$(mktemp -d "$u/positive.XXXXXXXX")
"$py" "$d/preflight.py" | cmp - "$d/preflight.json"
"$py" "$t/calendar_window.py" | cmp - "$p/preflight.json"
"$py" -m unittest discover -s "$t"
for run in "$r/one" "$r/two"; do
    mkdir "$run"
    "$py" "$t/positive.py" "$u/period-fix/science" "$run/science"
    "$py" "$t/grades.py" "$run/science"
    "$py" "$t/export.py" "$run/science" "$run/export"
    "$py" "$t/regions.py" "$run/science" "$run/export" "$run/regional"
done
diff -qr "$r/one" "$r/two"
run="$r/one"
for f in "$run"/science/{coverage.json,revision.csv} "$run"/export/{inputs,releases}.json "$run"/regional/{station_normals,windows}.json; do
    cmp "$f" "$a/$(basename "$f")"
done
mkdir "$run/stage"
cp -r "$u/stage"/2027.* "$run/export"/2027.* "$run/stage/"
"$py" "$t/positive_check.py" "$run" "$h/B310-charts/derived/comparisons.json"
cmp "$run/sparse.json" "$a/sparse.json"
"$py" tools/us2027_b38/replay.py "$run/stage" "$run/projects" | cmp - "$a/project.json"
B6_PACKAGES="$run/stage" "$py" -m unittest discover -s tools/us2027_b6
"$py" "$a/simulate.py" "$run" 100
cmp "$run/short.csv" "$a/short.csv"
"$py" "$a/simulate.py" "$run" 1000
cmp "$run/simulation.csv" "$a/simulation.csv"
args=(--packages "$run/stage" --review "$run/comparisons.json")
"$py" tools/pages/build.py "$r/review" "${args[@]}"
"$py" tools/pages/check.py "$r/review" "${args[@]}"
"$py" "$t/verify.py" "$r/review" "$run/stage" "$run/science" | cmp - "$a/readback.json"
"$py" "$t/check_comparisons.py" "$r/review" "$run/science" | cmp - "$a/values.json"
(cd "$r/review" && find . -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum) > "$r/review.sha256"
(cd "$r" && sha256sum --check "$OLDPWD/$a/manifest.sha256")
"$py" tools/pages/browser.py "$r/review"
```

Repeat the public, repeat, staged and local full builds, browser checks
and [color verification](../../20261224-us-2027-precip-map/package.md#verification)
with the new stage. Keep the diagnostic site on loopback. Keep both
comparison bundles, source arrays and station differences outside Git.
