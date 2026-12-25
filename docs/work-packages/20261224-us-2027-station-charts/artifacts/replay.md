# Private review replay

Use the [B3.10 inputs and environment](../../20261224-us-2027-b310/artifacts/replay.md)
on forest with the original B12-1 snapshot, B3-1 monthly catalog, verified
B310-1 arrays, control, run1 and staged downloads. No new acquisition.
Use an empty directory outside Git for monthly summaries and checks.
Run the full site on loopback only. Never serve the work directory.

```bash
set -eo pipefail
umask 077
export PYTHONDONTWRITEBYTECODE=1 OPENBLAS_NUM_THREADS=1
py=/workdir/wepppy/.venv/bin/python
h=$HOME/.local/share/cligen-rs
u=$h/B310-1
z=$(mktemp -d "$h/charts.XXXXXXXX")
t=tools/us2027_b310
q=docs/work-packages/20261224-us-2027-station-charts/artifacts
a=docs/work-packages/20261224-us-2027-b310/artifacts
d=docs/work-packages/20261224-us-2027-b3a-b3b/artifacts
"$py" "$d/preflight.py" | cmp - "$d/preflight.json"
"$py" "$t/calendar_window.py" | cmp - "$a/preflight.json"
"$py" -m unittest discover -s "$t"
"$py" "$t/comparisons.py" "$z/derived"

r=$(mktemp -d "$u/charts-replay.XXXXXXXX")
"$py" "$t/model.py" baseline "$r/control"
diff -qr "$u/control" "$r/control"
"$py" "$t/model.py" update "$r/science"
for name in native.npy grid_reads.json parameters.parquet; do
    cmp "$u/run1/science/$name" "$r/science/$name"
done

args=(--packages "$u/stage" --review "$z/derived/comparisons.json")
"$py" tools/pages/build.py "$z/review" "${args[@]}"
"$py" tools/pages/check.py "$z/review" "${args[@]}"
"$py" "$t/check_comparisons.py" "$z/review" "$u/run1/science" | cmp - "$q/values.json"
"$py" "$t/verify.py" "$z/review" "$u/stage" "$u/run1/science" | cmp - "$a/readback.json"
(cd "$z/review" && find . -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum) > "$z/review.sha256"
(cd "$z" && sha256sum --check "$OLDPWD/$q/manifest.sha256")
"$py" tools/pages/browser.py "$z/review"
```

For the ordinary site checks, repeat the B3.10 notebook commands with
fresh public, repeat, staged and full targets. Omit the obsolete B3.10
site digest comparison since the HTML behavior and stylesheet changed.
The four release digests and B3.10 readback remain fixed. Run the pages
unit tests, Ruff checks, Node syntax check, Prettier check on app.js and
atlas.css, actionlint on the Pages workflow and all three Rust gates.
