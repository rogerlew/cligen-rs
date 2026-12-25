# Reproduce 2027.b6.7

Use forest and the [previous acquisition](../../20261225-us-2027-single-source/artifacts/acquisition.md)
and [previous stage](../../20261225-us-2027-single-source/artifacts/replay.md).
The same reviewed location run, pinned executable, humidity grids and
prior comparison tables are required. The prior stage is read only.
Keep the 41 linked development series outside Git. Start at the
repository root with assertions enabled.

```bash
set -eo pipefail
umask 077
py=/workdir/wepppy/.venv/bin/python
t=tools/us2027_b310
export PYTHONPATH="$PWD/$t" PYTHONDONTWRITEBYTECODE=1 OPENBLAS_NUM_THREADS=1
a=docs/work-packages/20261225-us-2027-dew-point/artifacts
prev=docs/work-packages/20261225-us-2027-single-source/artifacts
d=docs/work-packages/20261224-us-2027-b3a-b3b/artifacts
p=docs/work-packages/20261224-us-2027-b310/artifacts
u=$HOME/.local/share/cligen-rs/B310-1
parent="$u/single-source"
"$py" "$d/preflight.py" | cmp - "$d/preflight.json"
"$py" "$t/calendar_window.py" | cmp - "$p/preflight.json"
"$py" -m unittest discover -s "$t"
(cd "$parent/dew" && sha256sum -c "$OLDPWD/$prev/daily.sha256")
"$py" "$t/humidity_points.py"
r=$(mktemp -d "$u/replay-dew.XXXXXXXX")
for run in "$r/one" "$r/two"; do
    "$py" "$t/dew_study.py" "$run-study"
    "$py" "$t/available.py" --paired-dew "$u/elevations/one" "$run"
    "$py" "$t/grades.py" "$run/science"
    "$py" "$t/export.py" "$run/science" "$run/export"
    "$py" "$t/regions.py" "$run/science" "$run/export" "$run/regional"
done
diff -qr "$r/one" "$r/two"
diff -qr "$r/one-study" "$r/two-study"
run="$r/one"
for f in "$run-study"/{study,plots}.json "$run"/science/{dew.json,coverage.json,revision.csv} "$run"/export/{inputs,releases}.json; do
    cmp "$f" "$a/$(basename "$f")"
done
for f in windows station_normals; do cmp "$run/regional/$f.json" "$prev/$f.json"; done
cmp "$run/comparisons.json" "$parent/fit1/comparisons.json"
"$py" "$prev/movement.py" "$parent/fit1/science" "$run/science" | cmp - "$a/movement.json"
mkdir "$r/stage"
cp -r "$parent/stage"/2027.* "$run/export"/2027.* "$r/stage/"
"$py" tools/us2027_b38/replay.py "$r/stage" "$r/projects" | cmp - "$a/project.json"
B6_PACKAGES="$r/stage" "$py" -m unittest discover -s tools/us2027_b6
"$py" "$a/smoke.py" "$r/stage" 2027.b6.7 | cmp - "$a/smoke.json"
args=(--packages "$r/stage" --review "$run/comparisons.json")
"$py" tools/pages/build.py "$r/review" "${args[@]}"
"$py" tools/pages/check.py "$r/review" "${args[@]}"
python3 "$a/check.py" "$parent/next/review" "$r/review" "$r/stage" | cmp - "$a/check.json"
"$py" "$t/verify.py" "$r/review" "$r/stage" "$run/science" | cmp - "$a/readback.json"
"$py" "$t/check_comparisons.py" "$r/review" "$run/science" | cmp - "$a/values.json"
(cd "$r/review" && find . -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum) > "$r/review.sha256"
(cd "$r" && sha256sum -c "$OLDPWD/$a/manifest.sha256")
"$py" tools/pages/browser.py "$r/review"
```

Repeat public, staged and local full checks using the previous
[verification process](../../20261225-us-2027-single-source/artifacts/replay.md).
Only the review build belongs on the private preview.
